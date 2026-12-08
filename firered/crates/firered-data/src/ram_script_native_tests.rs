use super::*;
use crate::mystery_gift_native::Wc3Receipt;

#[test]
fn init_clears_before_oversize_failure_and_no_object_clamps_like_original_c() {
    let mut ram = RamScript1004(Box::new([0xa5; 1004]));
    assert!(!ram.init(&[0x02; 996], 1, 2, 3));
    assert_eq!(ram, RamScript1004::cleared());
    assert!(ram.init(&[0x02, 0x99], 1, 2, 3));
    assert_eq!(&ram.0[4..10], &[51, 1, 2, 3, 2, 0x99]);
    assert!(ram.0[10..].iter().all(|b| *b == 0));
    assert!(!ram.validate(), "object-specific scripts are not saved Wonder Card scripts");
    ram.init_no_object_event(&[0x02; 1100]);
    assert_eq!(ram.script(), &[0x02; 995]);
    assert!(ram.validate());
    let checksum = ram.checksum();
    ram.0[1003] = 0xea;
    assert_eq!(ram.calculate_checksum(), checksum, "tail padding is outside sizeof(RamScriptData)");
    assert!(ram.validate());
    ram.0[2] = 1;
    assert!(!ram.validate(), "native stored checksum is a full u32");
}

#[test]
fn matching_object_bad_crc_clears_but_mismatched_object_does_not_touch_bank() {
    let mut ram = RamScript1004::cleared();
    assert!(ram.init(&[2], 3, 4, 5));
    ram.0[0] ^= 1;
    let before = ram.clone();
    assert!(ram.for_object(3, 4, 6).is_none());
    assert_eq!(ram, before);
    assert!(ram.for_object(3, 4, 5).is_none());
    assert_eq!(ram, RamScript1004::cleared());
    assert!(ram.init(&[2], 3, 4, 5));
    assert_eq!(ram.for_object(3, 4, 5).unwrap().decode(0).unwrap().command, Command::End);
}

#[test]
fn both_real_payloads_admit_only_reachable_code_and_require_actual_standard_zero() {
    let cases: [(&[u8], &[usize]); 2] = [
        (include_bytes!("../../../assets/recreation-mystery-gift/native/aurora-eng-us.wc3"),
         &[0,5,6,7,10,16,19,25,30,35,41,46,47,48,53,58,64,69,74,76,79,82,87,88,89,90,91,96,97,98,99,100,105,106,107,108]),
        (include_bytes!("../../../assets/recreation-mystery-gift/native/mystic-eng-us.wc3"),
         &[0,5,6,7,10,16,19,25,28,34,39,44,50,55,56,57,62,67,73,78,83,85,88,91,96,97,98,99,100,105,106,107,108,109,114,115,116,117]),
    ];
    for (packet, expected) in cases {
        let receipt = Wc3Receipt::parse(packet).unwrap();
        let program = Program::new(receipt.script).unwrap();
        let flow = program.admit().unwrap();
        assert_eq!(flow.instruction_offsets, expected);
        assert_eq!(flow.standard_scripts, [0]);
        let first = program.decode(0).unwrap();
        let Command::SetVAddress(address) = first.command else { panic!("expected original setvaddress"); };
        let mut relocation = VirtualAddress::default();
        relocation.set(address, 0);
        for pc in flow.instruction_offsets {
            let instruction = program.decode(pc).unwrap();
            if let Command::VMessage(pointer) = instruction.command {
                let offset = relocation.resolve(pointer, receipt.script.len()).unwrap();
                let text = program.text_at(offset).unwrap();
                assert_eq!(text.last(), Some(&0xff));
                assert!(std::ptr::eq(text.as_ptr(), receipt.script[offset..].as_ptr()), "text is borrowed from the original bank");
            }
        }
    }
}

#[test]
fn typed_decode_preserves_u16_u32_operands_and_native_instruction_boundaries() {
    use Command::*;
    let cases: &[(&[u8], Command)] = &[
        (&[2], End), (&[3], Return), (&[0x0c], ReturnRam), (&[0x0d], EndRam),
        (&[9, 0], CallStd(0)), (&[0x1a, 0, 0x80, 0x72, 1], SetOrCopyVar {destination:0x8000,source:0x172}),
        (&[0x21, 0x0d, 0x80, 1, 0], CompareVarToValue {variable:0x800d,value:1}),
        (&[0x29, 0xa7, 2], SetFlag(0x2a7)), (&[0x2b, 0xa8, 2], CheckFlag(0x2a8)),
        (&[0x46, 0x72, 1, 1, 0], CheckItemSpace {item:0x172,quantity:1}),
        (&[0x47, 0x73, 1, 1, 0], CheckItem {item:0x173,quantity:1}),
        (&[0x5a], FacePlayer), (&[0x66], WaitMessage), (&[0x6a], Lock), (&[0x6c], Release), (&[0x6d], WaitButtonPress),
        (&[0xb8, 0x28, 0x27, 1, 8], SetVAddress(0x08012728)),
        (&[0xb9, 0x28, 0x27, 1, 8], VGoto(0x08012728)),
        (&[0xba, 0x28, 0x27, 1, 8], VCall(0x08012728)),
        (&[0xbb, 1, 0x28, 0x27, 1, 8], VGotoIf {condition:1,target:0x08012728}),
        (&[0xbc, 5, 0x28, 0x27, 1, 8], VCallIf {condition:5,target:0x08012728}),
        (&[0xbd, 0x28, 0x27, 1, 8], VMessage(0x08012728)),
        (&[0xbe, 0x28, 0x27, 1, 8], VBufferMessage(0x08012728)),
        (&[0xbf, 2, 0x28, 0x27, 1, 8], VBufferString {buffer:2,address:0x08012728}),
    ];
    for (raw, expected) in cases {
        let instruction = Program::new(raw).unwrap().decode(0).unwrap();
        assert_eq!(instruction, Instruction {offset:0,next:raw.len(),command:*expected});
        if raw.len() > 1 { assert!(Program::new(&raw[..raw.len()-1]).unwrap().decode(0).is_err()); }
    }
    assert!(Program::new(&[0xfe]).unwrap().decode(0).is_err());
    assert!(Program::new(&[2]).unwrap().decode(1).is_err());
    assert!(Program::new(&[]).is_err());
    assert!(Program::new(&[2; 996]).is_err());
}

#[test]
fn virtual_relocation_uses_wrapping_u32_and_original_condition_table() {
    let mut relocation = VirtualAddress::default();
    relocation.set(0xfffffff8, 7);
    assert_eq!(relocation.resolve(0xfffffffa, 995).unwrap(), 9);
    assert_eq!(relocation.resolve(0, 995).unwrap(), 15);
    assert!(relocation.resolve(0xffff0000, 995).is_err());
    let table = [[true,false,false],[false,true,false],[false,false,true],[true,true,false],[false,true,true],[true,false,true]];
    for condition in 0..6 { for comparison in 0..3 {
        assert_eq!(condition_matches(condition, comparison).unwrap(), table[condition as usize][comparison as usize]);
    }}
    assert!(condition_matches(6, 0).is_err());
    assert!(condition_matches(0, 3).is_err());
}

#[test]
fn admission_rejects_reachable_unknown_instruction_interior_bad_pointer_and_unterminated_text() {
    assert!(Program::new(&[0xfe]).unwrap().admit().is_err());
    assert!(Program::new(&[0xb8,0,0,0,8,0xb9,1,0,0,8]).unwrap().admit().is_err(), "target inside setvaddress operand");
    assert!(Program::new(&[0xb8,0,0,0,8,0xbb,6,11,0,0,8,2]).unwrap().admit().is_err(), "invalid condition table index");
    assert!(Program::new(&[0xb8,0,0,0,8,0xb9,255,255,255,8]).unwrap().admit().is_err());
    assert!(Program::new(&[0xb8,0,0,0,8,0xbd,11,0,0,8,2,0x41]).unwrap().admit().is_err());
    let valid = [0xb8,0,0,0,8,0xbd,11,0,0,8,2,0x41,0xff,0xfe];
    assert_eq!(Program::new(&valid).unwrap().admit().unwrap().instruction_offsets, [0,5,10]);
    assert_eq!(Program::new(&valid).unwrap().text_at(11).unwrap(), [0x41,0xff]);
}

#[test]
fn admission_follows_virtual_calls_and_returns_without_reading_opaque_tail_as_code() {
    let raw = [0xb8,0,0,0,8,0xba,11,0,0,8,2,0x5a,3,0xfe];
    assert_eq!(Program::new(&raw).unwrap().admit().unwrap().instruction_offsets, [0,5,10,11,12]);
}
