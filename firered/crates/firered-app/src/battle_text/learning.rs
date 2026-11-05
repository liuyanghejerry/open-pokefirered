//! BattleScript_AskToLearnMove and Cmd_yesnoboxlearnmove's original strings.
use super::{Message, Policy};

pub(crate) fn message(id: u16, mon: &str, move_name: &str, policy: Policy) -> Message {
    let template: &[u8] = match id {
        16 => include_bytes!("../../../../assets/battle_native_text/learn_intro.bin"),
        17 => include_bytes!("../../../../assets/battle_native_text/learn_full.bin"),
        18 => include_bytes!("../../../../assets/battle_native_text/learn_replace.bin"),
        20 => include_bytes!("../../../../assets/battle_native_text/learn_stop.bin"),
        319 => include_bytes!("../../../../assets/battle_native_text/learn_hm.bin"),
        219 => include_bytes!("../../../../assets/battle_native_text/learn_poof.bin"),
        19 => include_bytes!("../../../../assets/battle_native_text/learn_forgot.bin"),
        220 => include_bytes!("../../../../assets/battle_native_text/learn_and.bin"),
        15 => include_bytes!("../../../../assets/battle_native_text/learn_learned.bin"),
        21 => include_bytes!("../../../../assets/battle_native_text/learn_declined.bin"),
        _ => unreachable!("live learning prompt string"),
    };
    let values = [super::expanded(mon), super::expanded(move_name)];
    let mut raw = Vec::new();
    let mut at = 0;
    while at < template.len() {
        if template[at] == 0xfd {
            // B_BUFF1 (the EXP getter's nickname), B_BUFF2 (the move name).
            // Copied names are never scanned as additional control codes.
            raw.extend_from_slice(&values[usize::from(template[at + 1])]);
            at += 2;
        } else {
            raw.push(template[at]);
            at += 1;
        }
    }
    Message::from_raw(id, raw, policy)
}
