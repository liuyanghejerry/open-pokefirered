//! Original RAM script bytes and a borrowed native bytecode decoder.
use crate::mystery_gift_native::{calc_crc16, deserialize_raw_boxed, serialize_raw};

pub const RAM_SCRIPT_BYTES: usize = 1004;
pub const RAM_SCRIPT_DATA_BYTES: usize = 999;
pub const RAM_SCRIPT_CAPACITY: usize = 995;
pub const RAM_SCRIPT_MAGIC: u8 = 51;

#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(transparent)]
pub struct RamScript1004(pub Box<[u8; RAM_SCRIPT_BYTES]>);
impl serde::Serialize for RamScript1004 {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { serialize_raw(&self.0, serializer) }
}
impl<'de> serde::Deserialize<'de> for RamScript1004 {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> { deserialize_raw_boxed(deserializer).map(Self) }
}
impl Default for RamScript1004 { fn default() -> Self { Self::cleared() } }
impl RamScript1004 {
    pub fn cleared() -> Self { Self(Box::new([0; RAM_SCRIPT_BYTES])) }
    pub fn clear(&mut self) { self.0.fill(0); }
    pub fn checksum(&self) -> u32 { u32::from_le_bytes(self.0[..4].try_into().unwrap()) }
    pub fn calculate_checksum(&self) -> u32 { u32::from(calc_crc16(&self.0[4..1003])) }
    pub fn validate(&self) -> bool {
        self.0[4..8] == [RAM_SCRIPT_MAGIC, 0xff, 0xff, 0xff]
            && self.checksum() == self.calculate_checksum()
    }
    pub fn init(&mut self, script: &[u8], map_group: u8, map_num: u8, object_id: u8) -> bool {
        self.clear();
        if script.len() > RAM_SCRIPT_CAPACITY { return false; }
        self.0[4..8].copy_from_slice(&[RAM_SCRIPT_MAGIC, map_group, map_num, object_id]);
        self.0[8..8 + script.len()].copy_from_slice(script);
        let checksum = self.calculate_checksum();
        self.0[..4].copy_from_slice(&checksum.to_le_bytes());
        true
    }
    pub fn init_no_object_event(&mut self, script: &[u8]) {
        self.init(&script[..script.len().min(RAM_SCRIPT_CAPACITY)], 0xff, 0xff, 0xff);
    }
    pub fn script(&self) -> &[u8; RAM_SCRIPT_CAPACITY] { self.0[8..1003].try_into().unwrap() }
    pub fn program(&self) -> Program<'_> { Program { bytes: self.script() } }
    /// GetRamScript's matching object path: mismatch preserves every byte;
    /// matching bad CRC clears the bank. Caller resets the independent RAM
    /// return pointer before this and sets it only for a returned RAM program.
    pub fn for_object(&mut self, map_group: u8, map_num: u8, object_id: u8) -> Option<Program<'_>> {
        if self.0[4..8] != [RAM_SCRIPT_MAGIC, map_group, map_num, object_id] { return None; }
        if self.checksum() != self.calculate_checksum() {
            self.clear();
            return None;
        }
        Some(self.program())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodeError { pub offset: usize, pub reason: String }
impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "RAM script +{:#x}: {}", self.offset, self.reason) }
}
impl std::error::Error for DecodeError {}
impl DecodeError {
    fn new(offset: usize, reason: impl Into<String>) -> Self { Self { offset, reason: reason.into() } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    End, Return, ReturnRam, EndRam,
    CallStd(u8),
    SetOrCopyVar { destination: u16, source: u16 },
    CompareVarToValue { variable: u16, value: u16 },
    SetFlag(u16), CheckFlag(u16),
    CheckItemSpace { item: u16, quantity: u16 },
    CheckItem { item: u16, quantity: u16 },
    FacePlayer, WaitMessage, Lock, Release, WaitButtonPress,
    SetVAddress(u32), VGoto(u32), VCall(u32),
    VGotoIf { condition: u8, target: u32 },
    VCallIf { condition: u8, target: u32 },
    VMessage(u32), VBufferMessage(u32), VBufferString { buffer: u8, address: u32 },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Instruction { pub offset: usize, pub next: usize, pub command: Command }

/// sAddressOffset in original scrcmd.c, using a bank-relative logical origin.
/// Its lifetime belongs to the VM's shared command state, not a call frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct VirtualAddress { pub offset: u32 }
impl VirtualAddress {
    pub fn set(&mut self, address: u32, opcode_offset: usize) { self.offset = address.wrapping_sub(opcode_offset as u32); }
    pub fn resolve(self, address: u32, bank_len: usize) -> Result<usize, DecodeError> {
        let offset = address.wrapping_sub(self.offset) as usize;
        if offset >= bank_len {
            Err(DecodeError::new(offset, format!("virtual address {address:#010x} resolves outside {bank_len}-byte bank")))
        } else { Ok(offset) }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControlFlow {
    pub instruction_offsets: Vec<usize>,
    pub standard_scripts: Vec<u8>,
    pub standard_call_depths: Vec<(u8, usize)>,
    pub max_return_depth: usize,
    pub text_offsets: Vec<usize>,
}
#[derive(Clone, Copy, Debug)]
pub struct Program<'a> { bytes: &'a [u8] }
impl<'a> Program<'a> {
    pub fn new(bytes: &'a [u8]) -> Result<Self, DecodeError> {
        if bytes.is_empty() || bytes.len() > RAM_SCRIPT_CAPACITY {
            return Err(DecodeError::new(0, format!("program length must be 1..={RAM_SCRIPT_CAPACITY}, got {}", bytes.len())));
        }
        Ok(Self { bytes })
    }
    pub fn bytes(self) -> &'a [u8] { self.bytes }
    pub fn decode(self, pc: usize) -> Result<Instruction, DecodeError> {
        use Command::*;
        let opcode = *self.bytes.get(pc).ok_or_else(|| DecodeError::new(pc, "instruction outside bank"))?;
        let byte = |offset| self.operand::<1>(pc, offset).map(|b| b[0]);
        let half = |offset| self.operand::<2>(pc, offset).map(u16::from_le_bytes);
        let word = |offset| self.operand::<4>(pc, offset).map(u32::from_le_bytes);
        let (command, size) = match opcode {
            0x02 => (End, 1),
            0x03 => (Return, 1),
            0x09 => (CallStd(byte(1)?), 2),
            0x0c => (ReturnRam, 1),
            0x0d => (EndRam, 1),
            0x1a => (SetOrCopyVar { destination: half(1)?, source: half(3)? }, 5),
            0x21 => (CompareVarToValue { variable: half(1)?, value: half(3)? }, 5),
            0x29 => (SetFlag(half(1)?), 3),
            0x2b => (CheckFlag(half(1)?), 3),
            0x46 => (CheckItemSpace { item: half(1)?, quantity: half(3)? }, 5),
            0x47 => (CheckItem { item: half(1)?, quantity: half(3)? }, 5),
            0x5a => (FacePlayer, 1),
            0x66 => (WaitMessage, 1),
            0x6a => (Lock, 1),
            0x6c => (Release, 1),
            0x6d => (WaitButtonPress, 1),
            0xb8 => (SetVAddress(word(1)?), 5),
            0xb9 => (VGoto(word(1)?), 5),
            0xba => (VCall(word(1)?), 5),
            0xbb => (VGotoIf { condition: byte(1)?, target: word(2)? }, 6),
            0xbc => (VCallIf { condition: byte(1)?, target: word(2)? }, 6),
            0xbd => (VMessage(word(1)?), 5),
            0xbe => (VBufferMessage(word(1)?), 5),
            0xbf => (VBufferString { buffer: byte(1)?, address: word(2)? }, 6),
            _ => return Err(DecodeError::new(pc, format!("unsupported reachable native opcode {opcode:#04x}"))),
        };
        if let VGotoIf { condition, .. } | VCallIf { condition, .. } = command {
            condition_matches(condition, 0).map_err(|e| DecodeError::new(pc, e.reason))?;
        }
        if let VBufferString { buffer, .. } = command {
            if buffer > 2 { return Err(DecodeError::new(pc, "string variable index is outside original three buffers")); }
        }
        Ok(Instruction { offset: pc, next: pc + size, command })
    }
    fn operand<const N: usize>(self, pc: usize, offset: usize) -> Result<[u8; N], DecodeError> {
        let bytes = pc.checked_add(offset).and_then(|start| start.checked_add(N).and_then(|end| self.bytes.get(start..end)));
        bytes.map(|b| b.try_into().unwrap()).ok_or_else(|| DecodeError::new(pc, "truncated instruction operand"))
    }
    /// Includes the original FF EOS byte; source never becomes a static str.
    pub fn text_at(self, offset: usize) -> Result<&'a [u8], DecodeError> {
        let suffix = self.bytes.get(offset..).ok_or_else(|| DecodeError::new(offset, "text pointer outside bank"))?;
        let end = suffix.iter().position(|b| *b == 0xff).ok_or_else(|| DecodeError::new(offset, "native text has no FF terminator within bank"))?;
        Ok(&suffix[..=end])
    }
    /// Validate reachable native code and both conditional successors. Opaque
    /// stale bytes after the reached code/text remain data, never instructions.
    /// Caller admits the returned standard-script closures before mutation.
    pub fn admit(self) -> Result<ControlFlow, DecodeError> {
        use std::collections::BTreeSet;
        use Command::*;
        // The original ScriptContext stack has 20 entries but its Push tests
        // depth + 1 >= 20, so only 19 nested return positions can be stored.
        // Admission is bounded independently of a VM frame/instruction budget.
        const MAX_RETURN_DEPTH: usize = 19;
        const MAX_CFG_STATES: usize = 65_536;
        let mut pending = vec![(0usize, VirtualAddress::default(), Vec::<usize>::new())];
        let mut visited = BTreeSet::new();
        let mut instructions = BTreeSet::new();
        let mut max_return_depth = 0;
        let mut standards = BTreeSet::new();
        let mut standard_depths = BTreeSet::new();
        let mut texts = BTreeSet::new();
        let mut code_owner = vec![None; self.bytes.len()];
        let mut text_bytes = vec![false; self.bytes.len()];
        while let Some((pc, mut relocation, mut returns)) = pending.pop() {
            if !visited.insert((pc, relocation, returns.clone())) { continue; }
            if visited.len() > MAX_CFG_STATES {
                return Err(DecodeError::new(pc, "reachable control-flow state budget exceeded"));
            }
            max_return_depth = max_return_depth.max(returns.len());
            let instruction = self.decode(pc)?;
            for i in pc..instruction.next {
                if text_bytes[i] || code_owner[i].is_some_and(|owner| owner != pc) {
                    return Err(DecodeError::new(pc, "instruction overlaps text or another instruction's operands"));
                }
                code_owner[i] = Some(pc);
            }
            instructions.insert(pc);
            let next = instruction.next;
            match instruction.command {
                End | EndRam | ReturnRam => (),
                Return => {
                    if let Some(target) = returns.pop() { pending.push((target, relocation, returns)); }
                }
                SetVAddress(address) => {
                    relocation.set(address, pc);
                    pending.push((next, relocation, returns));
                }
                VGoto(address) => pending.push((relocation.resolve(address, self.bytes.len())?, relocation, returns)),
                VCall(address) => {
                    if returns.len() >= MAX_RETURN_DEPTH { return Err(DecodeError::new(pc, "native script return stack would overflow")); }
                    returns.push(next);
                    pending.push((relocation.resolve(address, self.bytes.len())?, relocation, returns));
                }
                VGotoIf { target, .. } => {
                    let target = relocation.resolve(target, self.bytes.len())?;
                    pending.push((next, relocation, returns.clone()));
                    pending.push((target, relocation, returns));
                }
                VCallIf { target, .. } => {
                    if returns.len() >= MAX_RETURN_DEPTH { return Err(DecodeError::new(pc, "native script return stack would overflow")); }
                    let target = relocation.resolve(target, self.bytes.len())?;
                    pending.push((next, relocation, returns.clone()));
                    returns.push(next);
                    pending.push((target, relocation, returns));
                }
                VMessage(address) | VBufferMessage(address) | VBufferString { address, .. } => {
                    let target = relocation.resolve(address, self.bytes.len())?;
                    let text = self.text_at(target)?;
                    for i in target..target + text.len() {
                        if code_owner[i].is_some() { return Err(DecodeError::new(pc, "text overlaps reachable instruction bytes")); }
                        text_bytes[i] = true;
                    }
                    texts.insert(target);
                    pending.push((next, relocation, returns));
                }
                CallStd(id) => {
                    // The actual standard closure is not RAM bytecode. Its
                    // owner must admit it, including any shared relocation
                    // writes, before starting this program; both ticket
                    // packets call unchanged Std_ObtainItem (no setvaddress).
                    standards.insert(id);
                    standard_depths.insert((id, returns.len()));
                    pending.push((next, relocation, returns));
                }
                _ => pending.push((next, relocation, returns)),
            }
        }
        Ok(ControlFlow { instruction_offsets: instructions.into_iter().collect(), standard_scripts: standards.into_iter().collect(), standard_call_depths: standard_depths.into_iter().collect(), max_return_depth, text_offsets: texts.into_iter().collect() })
    }
}
pub fn condition_matches(condition: u8, comparison: u8) -> Result<bool, DecodeError> {
    const TABLE: [[bool; 3]; 6] = [
        [true, false, false], [false, true, false], [false, false, true],
        [true, true, false], [false, true, true], [true, false, true],
    ];
    TABLE.get(usize::from(condition)).and_then(|row| row.get(usize::from(comparison))).copied()
        .ok_or_else(|| DecodeError::new(0, "invalid original condition/comparison table index"))
}

#[cfg(test)]
#[path = "ram_script_native_tests.rs"]
mod tests;
