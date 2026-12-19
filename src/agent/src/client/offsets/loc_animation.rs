use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct LocAnimation {
    pub vtable: u32,
    pub sequence: u32,
}

const SETTER_HEAD: usize = 10;
const PLAYER_STRIDE: u32 = 0x20;
const FRAME_STATE: u32 = 0x14;
const FRAME_STATE_INIT: u64 = 0xffff_0000;
const LEA_WINDOW: usize = 8;

fn setter_sequence(instrs: &[Instruction]) -> Option<u32> {
    let test = instrs.iter().position(|i| {
        i.mnemonic() == Mnemonic::Test
            && i.op0_kind() == OpKind::Register
            && i.op0_register() == Register::EDX
            && i.op1_kind() == OpKind::Register
            && i.op1_register() == Register::EDX
    })?;
    let [js, cmp, je, store] = instrs.get(test + 1..test + 5)? else {
        return None;
    };
    let compared = (cmp.mnemonic() == Mnemonic::Cmp
        && cmp.op0_kind() == OpKind::Memory
        && cmp.memory_base() == Register::RCX
        && cmp.memory_index() == Register::None
        && cmp.op1_kind() == OpKind::Register
        && cmp.op1_register() == Register::EDX)
        .then(|| cmp.memory_displacement64() as u32)?;
    (js.mnemonic() == Mnemonic::Js
        && je.mnemonic() == Mnemonic::Je
        && dword_store(store, Register::RCX)
        && store.op1_register() == Register::EDX
        && store.memory_displacement64() as u32 == compared)
        .then_some(compared)
}

fn player_lea(instrs: &[Instruction], call: usize) -> Option<(Register, u32)> {
    instrs[call.saturating_sub(LEA_WINDOW)..call]
        .iter()
        .rev()
        .find(|i| i.op0_kind() == OpKind::Register && i.op0_register() == Register::RCX)
        .filter(|i| {
            i.mnemonic() == Mnemonic::Lea
                && !i.is_ip_rel_memory_operand()
                && i.memory_index() == Register::None
        })
        .map(|i| (i.memory_base(), i.memory_displacement64() as u32))
}

fn frame_state_init(instrs: &[Instruction], this: Register, player: u32) -> bool {
    instrs.iter().any(|i| {
        i.mnemonic() == Mnemonic::Mov
            && i.op0_kind() == OpKind::Memory
            && i.memory_base() == this
            && i.memory_index() == Register::None
            && i.memory_displacement64() as u32 == player + FRAME_STATE
            && immediate(i) == Some(FRAME_STATE_INIT)
    })
}

fn vtable_store(instrs: &[Instruction], this: Register) -> Option<u32> {
    instrs.windows(2).find_map(|w| {
        let table = rip_lea(&w[0])?;
        (w[1].mnemonic() == Mnemonic::Mov
            && w[1].op0_kind() == OpKind::Memory
            && w[1].memory_base() == this
            && w[1].memory_index() == Register::None
            && w[1].memory_displacement64() == 0
            && w[1].op1_kind() == OpKind::Register
            && w[1].op1_register() == w[0].op0_register())
        .then_some(table)
    })
}

fn constructor(instrs: &[Instruction], setter: u32, sequence: u32) -> Option<LocAnimation> {
    let players: Vec<(Register, u32)> = calls(instrs)
        .filter(|&(_, target)| target == setter)
        .filter_map(|(at, _)| player_lea(instrs, at))
        .collect();
    let [(this, first), (other, second)] = players.as_slice() else {
        return None;
    };
    if this != other
        || *second != first + PLAYER_STRIDE
        || !frame_state_init(instrs, *this, *first)
        || !frame_state_init(instrs, *this, *second)
    {
        return None;
    }
    Some(LocAnimation {
        vtable: vtable_store(instrs, *this)?,
        sequence: first + sequence,
    })
}

pub fn find_loc_animation(pe: &Pe) -> Result<LocAnimation, ScanError> {
    let setters: Vec<(u32, u32)> = pe
        .functions
        .iter()
        .filter_map(|&(begin, end)| {
            Some((
                begin,
                setter_sequence(&function_head(pe, begin, end, SETTER_HEAD))?,
            ))
        })
        .collect();
    let mut found = Vec::new();
    for (setter, sequence) in setters {
        let mut functions: Vec<(u32, u32)> = caller_functions(pe, setter).collect();
        functions.sort_unstable();
        functions.dedup();
        for (begin, end) in functions {
            found.extend(constructor(
                &function_instrs(pe, begin, end),
                setter,
                sequence,
            ));
        }
    }
    one(found)
}
