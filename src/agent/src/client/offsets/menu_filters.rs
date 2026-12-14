use decode::menu::{Condition, EntityFilter, Filter, FollowerFilter, Test};
use iced_x86::{ConditionCode, MemorySize};

use super::*;

const MIN_FILTERS: usize = 8;
const MAX_PREDICATE: usize = 16;
const MAX_FOLLOWER_PREDICATE: usize = 40;
const MAX_LIST_CHECK: usize = 12;
const LIST_SLOT_SCALE: u32 = 4;

fn negated(code: ConditionCode) -> Option<Test> {
    Some(match code {
        ConditionCode::e => Test::Ne,
        ConditionCode::ne => Test::Eq,
        ConditionCode::l => Test::Ge,
        ConditionCode::ge => Test::Lt,
        ConditionCode::g => Test::Le,
        ConditionCode::le => Test::Gt,
        _ => return None,
    })
}

fn returns(pe: &Pe, at: u64, value: u64) -> bool {
    let instrs = decode_at(pe, at as u32, 2);
    let [set, ret] = instrs.as_slice() else {
        return false;
    };
    let zero = set.mnemonic() == Mnemonic::Xor
        && set.op0_register() == Register::AL
        && set.op1_kind() == OpKind::Register
        && set.op1_register() == Register::AL;
    let one = set.mnemonic() == Mnemonic::Mov
        && set.op0_register() == Register::AL
        && immediate(set) == Some(1);
    (if value == 0 { zero } else { one }) && is_ret(ret)
}

fn is_ret(i: &Instruction) -> bool {
    i.mnemonic() == Mnemonic::Ret
}

fn width(size: MemorySize) -> Option<u8> {
    Some(match size {
        MemorySize::UInt8 | MemorySize::Int8 => 1,
        MemorySize::UInt16 | MemorySize::Int16 => 2,
        MemorySize::UInt32 | MemorySize::Int32 => 4,
        _ => return None,
    })
}

pub(super) fn predicate(pe: &Pe, start: u32) -> Option<Filter> {
    let mut at = start;
    let mut owner = None;
    let mut filter = Filter::default();
    let mut pending: Option<(bool, Condition)> = None;
    for _ in 0..2 {
        let instrs = decode_at(pe, at, MAX_PREDICATE);
        let mut next = None;
        for i in &instrs {
            match i.mnemonic() {
                Mnemonic::Mov
                    if i.op0_kind() == OpKind::Register
                        && i.op1_kind() == OpKind::Memory
                        && i.memory_base() == Register::RCX
                        && i.memory_index() == Register::None
                        && i.memory_displacement64() == 0
                        && i.memory_size() == MemorySize::UInt64 =>
                {
                    owner = Some(i.op0_register());
                }
                Mnemonic::Cmp if i.op0_kind() == OpKind::Memory => {
                    let base = i.memory_base();
                    let on_owner = Some(base) == owner;
                    if !on_owner && base != Register::RDX || i.memory_index() != Register::None {
                        return None;
                    }
                    let size = width(i.memory_size())?;
                    let value = match i.op1_kind() {
                        OpKind::Immediate8
                        | OpKind::Immediate16
                        | OpKind::Immediate8to16
                        | OpKind::Immediate8to32
                        | OpKind::Immediate32 => i.immediate(1) as i64 as i32,
                        _ => return None,
                    };
                    pending = Some((
                        on_owner,
                        Condition {
                            field: u16::try_from(i.memory_displacement64()).ok()?,
                            size,
                            test: Test::Eq,
                            value,
                        },
                    ));
                }
                Mnemonic::Je
                | Mnemonic::Jne
                | Mnemonic::Jl
                | Mnemonic::Jge
                | Mnemonic::Jg
                | Mnemonic::Jle => {
                    let (on_owner, mut condition) = pending.take()?;
                    if !returns(pe, i.near_branch_target(), 0) {
                        return None;
                    }
                    condition.test = negated(i.condition_code())?;
                    if on_owner {
                        filter.setting.push(condition);
                    } else {
                        filter.line.push(condition);
                    }
                }
                Mnemonic::Mov if i.op0_register() == Register::AL => {
                    return (returns(pe, i.ip(), 1)
                        && pending.is_none()
                        && !filter.setting.is_empty()
                        && !filter.line.is_empty())
                    .then_some(filter);
                }
                Mnemonic::Jmp if i.op0_kind() == OpKind::NearBranch64 => {
                    next = Some(i.near_branch_target() as u32);
                    break;
                }
                _ => return None,
            }
        }
        at = next?;
    }
    None
}

fn byte_compare(i: &Instruction, base: Register, value: u64) -> Option<u32> {
    (i.mnemonic() == Mnemonic::Cmp
        && i.op0_kind() == OpKind::Memory
        && i.memory_base() == base
        && i.memory_index() == Register::None
        && i.memory_size() == MemorySize::UInt8
        && immediate(i) == Some(value))
    .then(|| i.memory_displacement64() as u32)
}

fn local_follower_list(pe: &Pe, at: u32) -> Option<(u32, u32)> {
    let instrs = decode_at(pe, at, MAX_LIST_CHECK);
    let list = instrs.iter().find_map(|i| {
        (i.mnemonic() == Mnemonic::Mov
            && i.op0_kind() == OpKind::Register
            && i.op1_kind() == OpKind::Memory
            && i.memory_base() == Register::RCX
            && i.memory_index() == Register::None
            && i.memory_size() == MemorySize::UInt64)
            .then(|| i.memory_displacement64() as u32)
    })?;
    let table = instrs
        .iter()
        .find(|i| i.mnemonic() == Mnemonic::Mov && i.is_ip_rel_memory_operand())
        .map(|i| i.ip_rel_memory_address() as u32)?;
    let by_slot = instrs.iter().any(|i| {
        i.mnemonic() == Mnemonic::Movzx
            && i.op1_kind() == OpKind::Memory
            && i.memory_size() == MemorySize::UInt16
            && i.memory_index_scale() == LIST_SLOT_SCALE
    });
    by_slot.then_some((list, table))
}

fn past_thunk(pe: &Pe, start: u32) -> u32 {
    match decode_at(pe, start, 1).first() {
        Some(i) if i.mnemonic() == Mnemonic::Jmp && i.op0_kind() == OpKind::NearBranch64 => {
            i.near_branch_target() as u32
        }
        _ => start,
    }
}

fn client_offset(
    i: &Instruction,
    client: Register,
    mnemonic: Mnemonic,
    size: MemorySize,
) -> Option<u32> {
    (i.mnemonic() == mnemonic
        && i.op1_kind() == OpKind::Memory
        && i.memory_base() == client
        && i.memory_index() == Register::None
        && (mnemonic == Mnemonic::Lea || i.memory_size() == size))
        .then(|| i.memory_displacement64() as u32)
}

pub(super) fn entity_predicate(pe: &Pe, start: u32) -> Option<EntityFilter> {
    let instrs = decode_at(pe, past_thunk(pe, start), MAX_FOLLOWER_PREDICATE);
    let first = instrs.iter().find(|i| i.op1_kind() == OpKind::Memory)?;
    let line_entity = (first.mnemonic() == Mnemonic::Movsx
        && first.memory_base() == Register::RDX
        && first.memory_size() == MemorySize::Int16)
        .then(|| first.memory_displacement64())?;
    let client = instrs
        .iter()
        .find(|i| i.mnemonic() == Mnemonic::Mov && i.is_ip_rel_memory_operand())?
        .op0_register();
    let masks = instrs.windows(2).find_map(|pair| {
        let [lea, call] = pair else { return None };
        call_target(call)?;
        client_offset(lea, client, Mnemonic::Lea, MemorySize::Unknown)
    })?;
    let view = instrs
        .iter()
        .find_map(|i| client_offset(i, client, Mnemonic::Mov, MemorySize::UInt64))?;
    let local_entity = instrs.iter().find_map(|i| {
        (i.op0_kind() == OpKind::Register)
            .then(|| client_offset(i, client, Mnemonic::Cmp, MemorySize::UInt32))
            .flatten()
    })?;
    Some(EntityFilter {
        line_entity: u16::try_from(line_entity).ok()?,
        masks,
        view,
        local_entity,
    })
}

pub(super) fn follower_predicate(pe: &Pe, start: u32) -> Option<FollowerFilter> {
    let instrs = decode_at(pe, past_thunk(pe, start), MAX_FOLLOWER_PREDICATE);
    let npc = u64::from(ipc::state::menu_kind::NPC);
    instrs
        .iter()
        .find_map(|i| byte_compare(i, Register::RDX, npc))?;
    let (local_list, index_table) = instrs.windows(2).find_map(|pair| {
        let [load, call] = pair else { return None };
        (load.mnemonic() == Mnemonic::Mov
            && load.op0_register() == Register::RCX
            && load.is_ip_rel_memory_operand())
        .then_some(())?;
        local_follower_list(pe, call_target(call)?)
    })?;
    let type_flag = instrs
        .iter()
        .find_map(|i| byte_compare(i, Register::RCX, 0))?;
    Some(FollowerFilter {
        type_flag: u16::try_from(type_flag).ok()?,
        local_list,
        index_table,
    })
}

fn filter_list(pe: &Pe) -> Result<Vec<u32>, ScanError> {
    let mut found = Vec::new();
    for &(begin, end) in &pe.functions {
        let targets: Vec<u32> = function_instrs(pe, begin, end)
            .iter()
            .filter_map(rip_lea)
            .collect();
        let filters = targets
            .iter()
            .filter(|&&target| predicate(pe, target).is_some())
            .count();
        if filters >= MIN_FILTERS {
            found.push(targets);
        }
    }
    match found.len() {
        0 => Err(ScanError::NotFound),
        1 => Ok(found.pop().unwrap_or_default()),
        n => Err(ScanError::Ambiguous(n)),
    }
}

pub fn find_menu_filters(pe: &Pe) -> Result<Vec<Filter>, ScanError> {
    Ok(filter_list(pe)?
        .into_iter()
        .filter_map(|target| predicate(pe, target))
        .collect())
}

fn one_predicate<T: PartialEq + Copy>(
    pe: &Pe,
    parse: impl Fn(&Pe, u32) -> Option<T>,
) -> Result<T, ScanError> {
    let mut found: Vec<T> = filter_list(pe)?
        .into_iter()
        .filter_map(|target| parse(pe, target))
        .collect();
    found.dedup();
    match found.len() {
        0 => Err(ScanError::NotFound),
        1 => Ok(found[0]),
        n => Err(ScanError::Ambiguous(n)),
    }
}

pub fn find_follower_filter(pe: &Pe) -> Result<FollowerFilter, ScanError> {
    one_predicate(pe, follower_predicate)
}

pub fn find_entity_filter(pe: &Pe) -> Result<EntityFilter, ScanError> {
    one_predicate(pe, entity_predicate)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::offsets::tests::{for_each_archived_build, found};

    fn condition(field: u16, size: u8, test: Test, value: i32) -> Condition {
        Condition {
            field,
            size,
            test,
            value,
        }
    }

    #[test]
    fn finds_menu_filters_in_archived_builds() {
        for_each_archived_build(|build, pe| {
            if string_rvas(pe, "Edit Options").is_empty() {
                return;
            }
            let filters = found("menu filters", build, find_menu_filters(pe));
            let examine = Filter {
                setting: vec![condition(0x286, 1, Test::Ne, 0)],
                line: vec![condition(0x134, 4, Test::Eq, 0x7fff_fffe)],
            };
            let player_attack = Filter {
                setting: vec![condition(0x278, 1, Test::Eq, 3)],
                line: vec![condition(0x147, 1, Test::Eq, 3)],
            };
            let ranged = Filter {
                setting: vec![condition(0x280, 1, Test::Ne, 0)],
                line: vec![
                    condition(0x144, 2, Test::Ge, 0),
                    condition(0x146, 1, Test::Ne, 1),
                ],
            };
            assert!(
                filters.contains(&examine),
                "{}: {filters:?}",
                build.display()
            );
            assert!(
                filters.contains(&player_attack),
                "{}: {filters:?}",
                build.display()
            );
            assert!(
                filters.contains(&ranged),
                "{}: {filters:?}",
                build.display()
            );
            assert_eq!(filters.len(), 17, "{}: {filters:?}", build.display());
        });
    }

    #[test]
    fn finds_the_world_entity_filter_in_archived_builds() {
        for_each_archived_build(|build, pe| {
            if string_rvas(pe, "Edit Options").is_empty() {
                return;
            }
            let entity = found("world entity filter", build, find_entity_filter(pe));
            assert_eq!(entity.line_entity, 0x144, "{}", build.display());
            if build.ends_with("osclient-243.2.exe") {
                assert_eq!(
                    entity,
                    EntityFilter {
                        line_entity: 0x144,
                        masks: 0xca08,
                        view: 0xcad0,
                        local_entity: 0xcca0,
                    }
                );
            }
        });
    }

    #[test]
    fn finds_the_follower_filter_in_archived_builds() {
        for_each_archived_build(|build, pe| {
            if string_rvas(pe, "Edit Options").is_empty() {
                return;
            }
            let follower = found("follower filter", build, find_follower_filter(pe));
            assert_eq!(follower.type_flag, 0x15a, "{}", build.display());
            if build.ends_with("osclient-243.2.exe") {
                assert_eq!(
                    follower,
                    FollowerFilter {
                        type_flag: 0x15a,
                        local_list: 0xcca8,
                        index_table: 0x15b_7560,
                    }
                );
            }
        });
    }
}
