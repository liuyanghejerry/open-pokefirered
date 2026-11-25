use super::*;

struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    fn byte(&mut self) -> u8 { let value = self.0[0]; self.0 = &self.0[1..]; value }
    fn u16(&mut self) -> u16 { u16::from_le_bytes([self.byte(), self.byte()]) }
    fn u32(&mut self) -> u32 { u32::from_le_bytes([self.byte(), self.byte(), self.byte(), self.byte()]) }
}

#[test]
fn all_original_single_layout_give_input_records_match_actual_module() {
    let raw = include_bytes!("../../../../../assets/recreation-mailbox/oracle/mailbox-party-input-original-001/run-1.bin");
    assert_eq!(&raw[..4], b"PMI1");
    let mut reader = Reader(&raw[4..]);
    let count = reader.u32();
    assert_eq!(count, 499_968);
    for case in 0..count {
        let party_count = reader.byte();
        let old_slot = reader.byte();
        let old_last = reader.byte();
        let new = reader.u16();
        let repeated = reader.u16();
        let button_mode = reader.byte();
        let egg = reader.byte();
        let expected_action = reader.byte();
        let expected_slot = reader.byte();
        let expected_last = reader.byte();
        let expected_sound = reader.u16();
        let mon_reads = reader.byte();
        let animate_from = reader.byte();
        let animate_to = reader.byte();
        let chosen = reader.byte();
        let special_var = reader.u16();
        let use_exit = reader.byte();
        let lr = reader.byte();
        assert_eq!(lr_from_repeat(button_mode, repeated), lr, "LR case {case}");
        let mut cursor = Cursor { slot: old_slot, last_selected: old_last };
        let result = cursor.step(party_count, new, repeated, lr, egg != 0).unwrap();
        let action = match result.action {
            Action::Ignored => 0, Action::Move { from, to } => {
                assert_eq!((from, to), (animate_from, animate_to), "animations case {case}"); 1
            },
            Action::Choose(slot) => { assert_eq!(slot, chosen, "chosen case {case}"); 2 },
            Action::Cancel => 3,
        };
        assert_eq!((action, cursor.slot, cursor.last_selected, result.sound.unwrap_or(65535)),
                   (expected_action, expected_slot, expected_last, expected_sound),
                   "case {case}: count={party_count} slot={old_slot} last={old_last} new={new:x} repeat={repeated:x} lr={lr} egg={egg}");
        assert_eq!(mon_reads, u8::from(matches!(result.action, Action::Choose(_)) || result.sound == Some(26)), "egg gate case {case}");
        assert_eq!(special_var, if result.action == Action::Cancel { 7 } else { 0xbeef }, "cancel var case {case}");
        assert_eq!(use_exit, u8::from(result.action != Action::Cancel), "exit flag case {case}");
    }
    assert!(reader.0.is_empty());
}

#[test]
fn native_cancel_restore_and_same_frame_input_boundaries() {
    let mut cursor = Cursor::new();
    assert_eq!(cursor.step(6, 0x40, 0x40, 0, false).unwrap().action, Action::Move { from: 0, to: 7 });
    assert_eq!(cursor.step(6, 3, 3, 0, false).unwrap().action, Action::Cancel);
    cursor = Cursor { slot: 4, last_selected: 0 };
    cursor.step(6, 0x20, 0x20, 0, false).unwrap();
    assert_eq!(cursor, Cursor { slot: 0, last_selected: 4 });
    cursor.step(6, 0x10, 0x10, 0, false).unwrap();
    assert_eq!(cursor.slot, 4);
    cursor = Cursor::new();
    assert_eq!(cursor.step(6, 0x81, 0x81, 0, false).unwrap().action, Action::Choose(0));
    assert_eq!(cursor.step(6, 3, 3, 0, false).unwrap().action, Action::Ignored);
    assert_eq!(cursor.step(6, 0x88, 0x88, 0, false).unwrap().action, Action::Ignored);
    assert_eq!(cursor, Cursor::new());
}

#[test]
fn invalid_boundaries_are_atomic_and_lr_mode_is_explicit() {
    let mut cursor = Cursor::new();
    assert_eq!(cursor.step(0, 1, 1, 0, false), Err(Error::PartyCount(0)));
    assert_eq!(cursor, Cursor::new());
    cursor.slot = 6;
    assert_eq!(cursor.step(6, 1, 1, 0, false), Err(Error::Slot(6)));
    cursor = Cursor { slot: 0, last_selected: 5 };
    assert_eq!(cursor.step(2, 0x10, 0x10, 0, false), Err(Error::LastSelected(5)));
    for mode in [0, 2, 255] { assert_eq!(lr_from_repeat(mode, 0x300), 0); }
    assert_eq!(lr_from_repeat(1, 0x300), 1);
    assert_eq!(lr_from_repeat(1, 0x100), 2);
    assert_eq!(lr_from_repeat(1, 0), 0);
}
