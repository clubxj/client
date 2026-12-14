use iced_x86::MemorySize;

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuEditor {
    pub entry_size: u32,
    pub entries: u32,
    pub kind: u32,
    pub target: u32,
    pub option: u32,
    pub path: u32,
    pub walk_kind: i32,
    pub controls: u32,
    pub style: u32,
    pub alt: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct RowText {
    function: u32,
    entry_size: u32,
    entries: u32,
    kind: u32,
    target: u32,
    option: u32,
}

fn lea_rdx(i: &Instruction, base: Register) -> Option<u32> {
    (i.mnemonic() == Mnemonic::Lea
        && i.op0_register() == Register::RDX
        && i.memory_base() == base
        && i.memory_index() == Register::None)
        .then(|| i.memory_displacement64() as u32)
}

fn row_text(function: u32, instrs: &[Instruction]) -> Option<RowText> {
    instrs.windows(5).find_map(|w| {
        let [scale, add, compare, branch, target] = w else {
            return None;
        };
        let entry = scale.op0_register();
        let entry_size = (scale.mnemonic() == Mnemonic::Imul
            && scale.op_count() == 3
            && scale.op1_kind() == OpKind::Memory
            && scale.memory_index() == Register::None
            && scale.memory_displacement64() == 8)
            .then(|| scale.immediate(2) as u32)?;
        let entries = (add.mnemonic() == Mnemonic::Add
            && add.op0_register() == entry
            && add.op1_kind() == OpKind::Memory
            && add.memory_index() == Register::None)
            .then(|| add.memory_displacement64() as u32)?;
        let kind = (compare.mnemonic() == Mnemonic::Cmp
            && compare.op0_kind() == OpKind::Memory
            && compare.memory_base() == entry
            && compare.memory_size() == MemorySize::UInt32
            && immediate(compare).map(|v| v as u32) == Some(u32::MAX))
        .then(|| compare.memory_displacement64() as u32)?;
        if branch.mnemonic() != Mnemonic::Jne || branch.op0_kind() != OpKind::NearBranch64 {
            return None;
        }
        let target = lea_rdx(target, entry)?;
        let option = instrs
            .iter()
            .find(|i| i.ip() == branch.near_branch_target())
            .and_then(|i| lea_rdx(i, entry))?;
        Some(RowText {
            function,
            entry_size,
            entries,
            kind,
            target,
            option,
        })
    })
}

fn walk_compare(instrs: &[Instruction], kind: u32) -> Option<i32> {
    instrs.windows(4).find_map(|w| {
        let [load, test, sign, compare] = w else {
            return None;
        };
        let reg = load.op0_register();
        let loads = load.mnemonic() == Mnemonic::Mov
            && load.op1_kind() == OpKind::Memory
            && load.memory_index() == Register::None
            && load.memory_size() == MemorySize::UInt32
            && load.memory_displacement64() == kind as u64;
        let tests = test.mnemonic() == Mnemonic::Test
            && test.op0_register() == reg
            && test.op1_kind() == OpKind::Register
            && test.op1_register() == reg;
        let compares = sign.mnemonic() == Mnemonic::Js
            && compare.mnemonic() == Mnemonic::Cmp
            && compare.op0_kind() == OpKind::Register
            && compare.op0_register() == reg;
        (loads && tests && compares)
            .then(|| imm32(compare))
            .flatten()
            .map(|v| v as i32)
    })
}

fn is_control_boxes(instrs: &[Instruction]) -> bool {
    let head = &instrs[..instrs.len().min(40)];
    let three = head.iter().any(|i| {
        i.mnemonic() == Mnemonic::Mov && i.op0_kind() == OpKind::Register && immediate(i) == Some(3)
    });
    let stride = head.iter().any(|i| {
        i.mnemonic() == Mnemonic::Add
            && i.op0_kind() == OpKind::Register
            && immediate(i) == Some(0x10)
    });
    let size = head.iter().any(|i| {
        i.mnemonic() == Mnemonic::Call
            && i.op0_kind() == OpKind::Memory
            && i.memory_base() == Register::RAX
            && i.memory_index() == Register::None
            && i.memory_displacement64() == 0
    });
    three && stride && size
}

fn entry_path(instrs: &[Instruction]) -> Option<u32> {
    let head = &instrs[..instrs.len().min(16)];
    let nested = head.windows(2).any(|w| {
        w[0].mnemonic() == Mnemonic::Sar
            && immediate(&w[0]) == Some(3)
            && w[1].mnemonic() == Mnemonic::Cmp
            && immediate(&w[1]) == Some(2)
    });
    if !nested {
        return None;
    }
    let loads: Vec<u32> = head
        .iter()
        .filter(|i| i.op0_register().size() == 8)
        .filter_map(|i| load_from(i, Register::RCX))
        .collect();
    loads
        .iter()
        .copied()
        .find(|&begin| loads.contains(&(begin + 8)))
}

fn alt_flag(instrs: &[Instruction]) -> Option<(u32, u32)> {
    let head = &instrs[..instrs.len().min(12)];
    head.windows(2).find_map(|w| {
        let [load, compare] = w else {
            return None;
        };
        let style = (load.mnemonic() == Mnemonic::Mov
            && load.op0_register() == Register::RAX
            && load.op1_kind() == OpKind::Memory
            && load.memory_index() == Register::None
            && !matches!(
                load.memory_base(),
                Register::RSP | Register::RBP | Register::RIP | Register::RAX
            ))
        .then(|| load.memory_displacement64() as u32)?;
        (compare.mnemonic() == Mnemonic::Cmp
            && compare.op0_kind() == OpKind::Memory
            && compare.memory_base() == Register::RAX
            && compare.memory_size() == MemorySize::UInt8
            && immediate(compare) == Some(0))
        .then(|| (style, compare.memory_displacement64() as u32))
    })
}

fn callee_rule<T: Ord + Copy>(
    pe: &Pe,
    callees: &HashSet<u32>,
    rule: impl Fn(&[Instruction]) -> Option<T>,
) -> Result<T, ScanError> {
    one(callees
        .iter()
        .filter_map(|&callee| rule(&decode_at(pe, callee, 60)))
        .collect())
}

pub fn find_menu_editor(pe: &Pe, layout: &MenuLayout) -> Result<MenuEditor, ScanError> {
    let text = one(pe
        .functions
        .iter()
        .filter_map(|&(begin, end)| row_text(begin, &function_head(pe, begin, end, 80)))
        .collect())?;
    let draws: Vec<(u32, i32)> = pe
        .functions
        .iter()
        .filter_map(|&(begin, end)| {
            let instrs = function_instrs(pe, begin, end);
            let targets: HashSet<u32> = calls(&instrs).map(|(_, target)| target).collect();
            (targets.contains(&layout.function) && targets.contains(&text.function))
                .then(|| walk_compare(&instrs, text.kind))
                .flatten()
                .map(|walk| (begin, walk))
        })
        .collect();
    let (draw, walk_kind) = one(draws)?;
    let (_, end) = pe.function_containing(draw).ok_or(ScanError::NotFound)?;
    let callees: HashSet<u32> = calls(&function_instrs(pe, draw, end))
        .map(|(_, target)| target)
        .collect();
    let controls = callee_rule(pe, &callees, |instrs| {
        is_control_boxes(instrs).then(|| instrs.first().map(|i| i.ip() as u32))?
    })?;
    let path = callee_rule(pe, &callees, entry_path)?;
    let (style, alt) = callee_rule(pe, &callees, alt_flag)?;
    Ok(MenuEditor {
        entry_size: text.entry_size,
        entries: text.entries,
        kind: text.kind,
        target: text.target,
        option: text.option,
        path,
        walk_kind,
        controls,
        style,
        alt,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::offsets::tests::{for_each_archived_build, found};

    #[test]
    fn finds_menu_editor_in_archived_builds() {
        for_each_archived_build(|build, pe| {
            if string_rvas(pe, "Edit Options").is_empty() {
                return;
            }
            let menu = found("menu", build, find_menu(pe));
            let click = found("menu click", build, find_menu_click(pe, &menu));
            let layout = found("menu layout", build, find_menu_layout(pe, &click));
            let editor = found("menu editor", build, find_menu_editor(pe, &layout));
            assert_eq!(editor.kind % 4, 0);
            assert!(editor.target < editor.option && editor.option < editor.entry_size);
        });
    }
}
