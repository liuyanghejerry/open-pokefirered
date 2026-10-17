use super::*;

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}
impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0 }
    }
    fn take(&mut self, n: usize) -> &'a [u8] {
        let p = &self.bytes[self.at..self.at + n];
        self.at += n;
        p
    }
    fn array<const N: usize>(&mut self) -> [u8; N] {
        self.take(N).try_into().unwrap()
    }
    fn u8(&mut self) -> u8 {
        self.array::<1>()[0]
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes(self.array())
    }
    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.array())
    }
    fn mon(&mut self) -> MailMon {
        MailMon {
            species: self.u16(),
            personality: self.u32(),
            held_item: self.u16(),
            mail_id: self.u8(),
            guard: self.u32(),
        }
    }
    fn bank(&mut self) -> NativeMailBank {
        NativeMailBank(std::array::from_fn(|_| NativeMail(self.array())))
    }
    fn finish(&self) {
        assert_eq!(self.at, self.bytes.len());
    }
}

fn trace_text(trace: &[Access]) -> String {
    use std::fmt::Write;
    let mut text = String::new();
    for access in trace {
        let (name, field, value) = match *access {
            Access::GetMon(f, v) => ("GetMonData", f, v),
            Access::GetBox(f, v) => ("GetBoxMonData", f, v),
            Access::SetMon(f, v) => ("SetMonData", f, v),
        };
        write!(&mut text, "{name}:{field}={value};").unwrap();
    }
    text
}

#[test]
fn replay_all_6866_actual_original_c002_rows() {
    let mut input = Reader::new(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../assets/recreation-mailbox/drafts/native-mail/data-original-002-replay.bin"
    )));
    assert_eq!(input.take(8), b"MAILC002");
    let count = input.u32();
    assert_eq!(count, 6866);
    let mut kinds = [0usize; 5];
    for row in 0..count {
        let kind = input.u8();
        let length = input.u32() as usize;
        let mut frame = Reader::new(input.take(length));
        kinds[usize::from(kind)] += 1;
        match kind {
            0 => {
                assert_eq!(frame.u16(), std::mem::size_of::<NativeMail>() as u16);
                assert_eq!(frame.u16(), MAIL_SLOTS as u16);
                assert_eq!(frame.u16(), PARTY_SLOTS as u16);
                assert_eq!(frame.u16(), (MAIL_SLOTS - PARTY_SLOTS) as u16);
                assert_eq!(
                    [
                        frame.u16(),
                        frame.u16(),
                        frame.u16(),
                        frame.u16(),
                        frame.u16()
                    ],
                    [0, 18, 26, 30, 32]
                );
            }
            1 => {
                let label_length = frame.u16() as usize;
                let label = std::str::from_utf8(frame.take(label_length)).unwrap();
                let op = frame.u8();
                let param = frame.u16();
                let foreign = NativeMail(frame.array());
                let owner = MailOwner {
                    name: frame.array(),
                    trainer_id: frame.array(),
                };
                let mut mon = frame.mon();
                let expected_mon = frame.mon();
                let mut bank = frame.bank();
                let expected_bank = frame.bank();
                let expected_result = frame.u16();
                let trace_length = frame.u16() as usize;
                let expected_trace = std::str::from_utf8(frame.take(trace_length)).unwrap();
                let mut trace = Vec::new();
                let result = match op {
                    0 => {
                        bank.slot_mut(param as u8).unwrap().clear();
                        0
                    }
                    1 => {
                        bank.clear();
                        0
                    }
                    2 => {
                        bank.clear_item(param as u8).unwrap();
                        0
                    }
                    3 => u16::from(mon_has_mail(&mon, &mut trace)),
                    4 => u16::from(bank.give(&mut mon, &owner, param, &mut trace)),
                    5 => {
                        bank.take_erase(&mut mon, &mut trace).unwrap();
                        0
                    }
                    6 => u16::from(bank.take_to_pc(&mut mon, &mut trace).unwrap()),
                    7 => u16::from(bank.give_foreign(&mut mon, &owner, foreign, &mut trace)),
                    8 => u16::from(bank.count_pc()),
                    9 => {
                        bank.compact_pc();
                        u16::from(bank.count_pc())
                    }
                    10 => {
                        let result = bank.count_pc();
                        bank.compact_pc();
                        u16::from(result)
                    }
                    _ => panic!("unknown op {op}"),
                };
                assert_eq!(result, expected_result, "row {row} {label} result");
                assert_eq!(mon, expected_mon, "row {row} {label} mon");
                assert_eq!(bank, expected_bank, "row {row} {label} full raw bank");
                assert_eq!(
                    trace_text(&trace),
                    expected_trace,
                    "row {row} {label} exact engine access order"
                );
            }
            2 => {
                let packed = frame.take(8192);
                for item in 0u32..65536 {
                    let expected = packed[item as usize / 8] >> (item % 8) & 1 != 0;
                    assert_eq!(item_is_mail(item as u16), expected, "item {item}");
                }
            }
            3 => {
                let personality = frame.u32();
                let expected_stored = frame.u16();
                let expected_species = frame.u16();
                let expected_letter = frame.u16();
                let expected_icon = frame.u16();
                let stored = species_to_mail_species(201, personality);
                let mut letter = 0xbeef;
                assert_eq!(stored, expected_stored);
                assert_eq!(
                    mail_species_to_species(stored, &mut letter),
                    expected_species
                );
                assert_eq!(letter, expected_letter);
                assert_eq!(mail_species_to_icon_species(stored), Ok(expected_icon));
            }
            4 => {
                for stored in 0u32..65536 {
                    let expected_species = frame.u16();
                    let expected_letter = frame.u16();
                    let expected_icon = frame.u16();
                    let mut letter = 0xbeef;
                    assert_eq!(
                        mail_species_to_species(stored as u16, &mut letter),
                        expected_species,
                        "decode {stored}"
                    );
                    assert_eq!(letter, expected_letter, "letter output {stored}");
                    if stored == 201 {
                        assert_eq!(expected_icon, 0xffff); // Explicit unqualified native-C sentinel.
                        assert_eq!(
                            mail_species_to_icon_species(201),
                            Err(MailError::UnencodedUnownIcon)
                        );
                    } else {
                        assert_eq!(
                            mail_species_to_icon_species(stored as u16),
                            Ok(expected_icon),
                            "icon {stored}"
                        );
                    }
                }
            }
            _ => panic!("unknown frame kind {kind}"),
        }
        frame.finish();
    }
    input.finish();
    assert_eq!(kinds, [1, 6351, 1, 512, 1]);
    println!("ORIGINAL_C002_REPLAY rows={count} state_rows={} item_ids=65536 decoded_u16=65536 icon_defined_inputs=65535 unown_personalities=512", kinds[1]);
}

#[test]
fn invalid_bank_references_fail_explicitly_before_mutation() {
    let mut bank = NativeMailBank([NativeMail::cleared(); MAIL_SLOTS]);
    let before = bank.clone();
    let mut mon = MailMon {
        species: 25,
        personality: 0,
        held_item: 121,
        mail_id: 16,
        guard: 0x1234,
    };
    let before_mon = mon;
    let mut trace = Vec::new();
    assert_eq!(
        bank.take_erase(&mut mon, &mut trace),
        Err(MailError::BankIndexOutOfRange(16))
    );
    assert_eq!(bank, before);
    assert_eq!(mon, before_mon);
    assert_eq!(
        bank.take_to_pc(&mut mon, &mut trace),
        Err(MailError::BankIndexOutOfRange(16))
    );
    assert_eq!(bank, before);
    assert_eq!(mon, before_mon);
    assert_eq!(
        bank.clear_item(255),
        Err(MailError::BankIndexOutOfRange(255))
    );
    assert_eq!(bank, before);
    // The native full-bank early return never dereferences even a stale mail ID.
    for record in &mut bank.0[6..] {
        record.set_item(121);
    }
    mon.mail_id = 255;
    trace.clear();
    let before = bank.clone();
    assert_eq!(bank.take_to_pc(&mut mon, &mut trace), Ok(255));
    assert!(trace.is_empty());
    assert_eq!(bank, before);
}

#[test]
fn raw_unknown_sender_and_species_bytes_are_lossless() {
    let raw = std::array::from_fn(|i| (i * 37 + 19) as u8);
    let mut record = NativeMail(raw);
    assert_eq!(record.sender(), &raw[18..26]);
    assert_eq!(record.trainer_id(), &raw[26..30]);
    assert_eq!(record.word(0), u16::from_le_bytes([raw[0], raw[1]]));
    assert_eq!(record.species(), u16::from_le_bytes([raw[30], raw[31]]));
    record.set_species(201);
    assert_eq!(record.species(), 201);
    assert_eq!(&record.0[..30], &raw[..30]);
    assert_eq!(&record.0[32..], &raw[32..]);
    let mut letter = 0xbeef;
    assert_eq!(mail_species_to_species(201, &mut letter), 201);
    assert_eq!(letter, 0xbeef);
    assert_eq!(
        mail_species_to_icon_species(201),
        Err(MailError::UnencodedUnownIcon)
    );
}
