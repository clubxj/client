use iced_x86::MemorySize;

use super::*;
use menu::Menu;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuSwaps {
    pub alt: u32,
    pub active: u32,
    pub flag: u32,
}

const EXAMINE_PRIORITY: u64 = 0x7fff_fffe;
const PLAYER_KIND: u64 = 6;

fn active_set(instrs: &[Instruction]) -> Option<(u32, u32)> {
    instrs.windows(3).find_map(|w| {
        let [lea, pick, store] = w else {
            return None;
        };
        let base = lea.memory_base();
        let alt = (lea.mnemonic() == Mnemonic::Lea
            && !matches!(base, Register::RIP | Register::RSP | Register::RBP)
            && lea.memory_index() == Register::None
            && (0x10..0x100).contains(&lea.memory_displacement64()))
        .then(|| lea.memory_displacement64() as u32)?;
        let picked = lea.op0_register();
        let active = (matches!(pick.mnemonic(), Mnemonic::Cmove | Mnemonic::Cmovne)
            && pick.op0_register() == picked
            && pick.op1_kind() == OpKind::Register
            && pick.op1_register() == base
            && store.mnemonic() == Mnemonic::Mov
            && store.op0_kind() == OpKind::Memory
            && store.memory_base() == base
            && store.memory_index() == Register::None
            && store.memory_size() == MemorySize::UInt64
            && store.op1_kind() == OpKind::Register
            && store.op1_register() == picked
            && (0x100..0x2000).contains(&store.memory_displacement64()))
        .then(|| store.memory_displacement64() as u32)?;
        Some((alt, active))
    })
}

fn eligible_flag(instrs: &[Instruction], menu: &Menu) -> Option<u32> {
    let first = instrs.first()?;
    let entry = first.memory_base();
    let loads_priority = first.mnemonic() == Mnemonic::Mov
        && first.op1_kind() == OpKind::Memory
        && entry != Register::RIP
        && first.memory_displacement64() as u32 == menu.priority;
    let examine = instrs
        .iter()
        .any(|i| i.mnemonic() == Mnemonic::Cmp && immediate(i) == Some(EXAMINE_PRIORITY));
    let player = instrs.iter().any(|i| {
        i.mnemonic() == Mnemonic::Cmp
            && i.op0_kind() == OpKind::Register
            && immediate(i) == Some(PLAYER_KIND)
    });
    let kind = instrs
        .iter()
        .any(|i| byte_load(i) == Some(menu.kind) && i.memory_base() == entry);
    if !(loads_priority && examine && player && kind) {
        return None;
    }
    instrs.windows(2).find_map(|w| {
        let [compare, set] = w else {
            return None;
        };
        (compare.mnemonic() == Mnemonic::Cmp
            && compare.op0_kind() == OpKind::Memory
            && compare.memory_base() == entry
            && compare.memory_size() == MemorySize::UInt8
            && immediate(compare) == Some(0)
            && set.mnemonic() == Mnemonic::Sete)
            .then(|| compare.memory_displacement64() as u32)
    })
}

fn byte_load(i: &Instruction) -> Option<u32> {
    (i.mnemonic() == Mnemonic::Movzx
        && i.op1_kind() == OpKind::Memory
        && i.memory_size() == MemorySize::UInt8)
        .then(|| i.memory_displacement64() as u32)
}

pub fn find_menu_swaps(pe: &Pe, menu: &Menu) -> Result<MenuSwaps, ScanError> {
    let mut sets = Vec::new();
    let mut flags = Vec::new();
    for &(begin, end) in &pe.functions {
        let head = function_head(pe, begin, end, 24);
        sets.extend(active_set(&head));
        flags.extend(eligible_flag(&head, menu));
    }
    let (alt, active) = one(sets)?;
    let flag = one(flags)?;
    Ok(MenuSwaps { alt, active, flag })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::offsets::tests::{for_each_build_with_menu_editor, found};

    #[test]
    fn finds_menu_swaps_in_builds_with_the_menu_editor() {
        for_each_build_with_menu_editor(|build, pe| {
            let menu = found("menu", build, find_menu(pe));
            let click = found("menu click", build, find_menu_click(pe, &menu));
            let open = found("menu open", build, find_menu_open(pe, &click));
            let swaps = found("menu swaps", build, find_menu_swaps(pe, &menu));
            assert_eq!(
                swaps,
                MenuSwaps {
                    alt: 0x30,
                    active: open + 8,
                    flag: 0x14e,
                },
                "{}",
                build.display()
            );
        });
    }
}
