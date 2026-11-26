use super::*;
use firered_data::native_mail::{Access, MailMon, NativeMail, NativeMailBank};
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}
impl<'a> Reader<'a> {
    fn bytes(&mut self, n: usize) -> &'a [u8] {
        let b = &self.bytes[self.at..self.at + n];
        self.at += n;
        b
    }
    fn byte(&mut self) -> u8 {
        self.bytes(1)[0]
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes(self.bytes(2).try_into().unwrap())
    }
    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.bytes(4).try_into().unwrap())
    }
    fn string(&mut self) -> String {
        let n = self.u16() as usize;
        String::from_utf8(self.bytes(n).to_vec()).unwrap()
    }
    fn bank(&mut self) -> NativeMailBank {
        NativeMailBank(std::array::from_fn(|_| {
            NativeMail(self.bytes(34).try_into().unwrap())
        }))
    }
}
struct Leaves {
    printer: bool,
    bag: bool,
    link: bool,
}
impl ServiceAdapter for Leaves {
    fn printer_active(&mut self) -> bool {
        self.printer
    }
    fn add_bag(&mut self, _item: u16, count: u16) -> bool {
        assert_eq!(count, 1);
        self.bag
    }
    fn link_active(&mut self) -> bool {
        self.link
    }
}
fn access_trace(access: &[Access]) -> String {
    access
        .iter()
        .map(|value| match value {
            Access::GetMon(field, value) => format!("GetMonData:{field}={value};"),
            Access::GetBox(field, value) => format!("GetBoxMonData:{field}={value};"),
            Access::SetMon(field, value) => format!("SetMonData:{field}={value};"),
        })
        .collect()
}
#[test]
fn replay_every_4608_actual_original_c_party_take_row() {
    let raw = include_bytes!("../../../../../assets/recreation-mailbox/drafts/party-mail-take/original-replay.bin");
    let mut all = Reader { bytes: raw, at: 0 };
    assert_eq!(all.bytes(8), b"PMAILTK1");
    assert_eq!(all.u32(), 4608);
    for row in 0..4608 {
        let len = all.u16() as usize;
        let bytes = all.bytes(len);
        let mut input = Reader { bytes, at: 0 };
        let kind = input.byte();
        let slot = input.byte();
        let item = input.u16();
        let printer = input.byte() != 0;
        let bag = input.byte() != 0;
        let link = input.byte() != 0;
        let new_keys = input.u16();
        let cursor = input.byte();
        let callback = input.byte();
        let end_cursor = input.byte();
        let held = input.u16();
        let mail_id = input.byte();
        let windows = [input.byte(), input.byte()];
        let before = input.bank();
        let after = input.bank();
        let effects = input.string();
        let access = input.string();
        assert_eq!(input.at, input.bytes.len());
        let mon = MailMon {
            species: 25,
            personality: 0,
            held_item: item,
            mail_id: slot,
            guard: 0x89abcdef,
        };
        let mut take = PartyTake::new(before, mon, slot, [7, 9]).unwrap();
        take.task = Task::from_native_index(kind).unwrap();
        take.cursor = cursor;
        take.tick(new_keys, &mut Leaves { printer, bag, link })
            .unwrap();
        assert_eq!(take.task as u8, callback, "row{row} task");
        assert_eq!(take.cursor, end_cursor, "row{row} cursor");
        assert_eq!(take.windows, windows, "row{row} windows");
        assert_eq!(take.mon.held_item, held, "row{row} held");
        assert_eq!(take.mon.mail_id, mail_id, "row{row} mail reference");
        assert_eq!(take.mon.species, 25, "row{row} readonly species");
        assert_eq!(take.mon.personality, 0, "row{row} readonly personality");
        assert_eq!(take.mon.guard, 0x89abcdef, "row{row} readonly guard");
        assert_eq!(
            take.bank, after,
            "row{row} all544 original bytes, including stale/foreign sender and words"
        );
        let actual: String = take.effects.iter().map(Effect::original_trace).collect();
        assert_eq!(actual, effects, "row{row} exact ordered original services");
        assert_eq!(
            access_trace(&take.access),
            access,
            "row{row} exact original Get/SetMonData accesses"
        );
    }
    assert_eq!(all.at, raw.len());
}

struct Host {
    busy: bool,
    bag: bool,
    bag_calls: usize,
    printer_queries: usize,
    change_second_query: bool,
}
impl Host {
    fn new() -> Self {
        Self {
            busy: false,
            bag: true,
            bag_calls: 0,
            printer_queries: 0,
            change_second_query: false,
        }
    }
    fn finish_printing(&mut self) {
        self.busy = false;
    }
}
impl ServiceAdapter for Host {
    fn observe(&mut self, e: &Effect) {
        if matches!(e, Effect::Message { .. }) {
            self.busy = true;
        }
    }
    fn printer_active(&mut self) -> bool {
        self.printer_queries += 1;
        if self.change_second_query && self.printer_queries == 2 {
            true
        } else {
            self.busy
        }
    }
    fn add_bag(&mut self, _item: u16, count: u16) -> bool {
        assert_eq!(count, 1);
        self.bag_calls += 1;
        self.bag
    }
    fn link_active(&mut self) -> bool {
        false
    }
}
fn fixture() -> PartyTake {
    let mut bank = NativeMailBank::cleared();
    let mut foreign = NativeMail(std::array::from_fn(|i| {
        (i as u8).wrapping_mul(31).wrapping_add(7)
    }));
    foreign.set_item(130);
    bank.0[4] = foreign;
    PartyTake::new(
        bank,
        MailMon {
            species: 30027,
            personality: 0x11223344,
            held_item: 130,
            mail_id: 4,
            guard: 0x23456789,
        },
        4,
        [21, 31],
    )
    .unwrap()
}
#[test]
fn printer_service_must_finish_both_questions_and_result_before_host_return() {
    let mut take = fixture();
    let source = take.bank.0[4];
    let mut host = Host::new();
    take.tick(0, &mut host).unwrap();
    assert_eq!(take.task, Task::WaitSendQuestion);
    assert_eq!(take.windows, [255, 255]);
    assert!(host.busy);
    take.tick(1, &mut host).unwrap();
    assert_eq!(take.task, Task::WaitSendQuestion);
    assert!(!take.effects.contains(&Effect::CreateYesNo));
    host.finish_printing();
    take.tick(1, &mut host).unwrap();
    assert_eq!(take.task, Task::SendQuestionInput);
    // The fresh A seen while the question finished is not reused in that same callback.
    assert_eq!(take.mon.held_item, 130);
    take.tick(1, &mut host).unwrap();
    assert_eq!(take.task, Task::UpdateHeldSprite);
    assert_eq!(take.bank.0[6], source);
    assert_eq!(&take.bank.0[4].0[..32], &source.0[..32]);
    assert_eq!(take.bank.0[4].item(), 0);
    assert_eq!(take.mon.mail_id, 255);
    assert_eq!(take.mon.held_item, 0);
    take.tick(0, &mut host).unwrap();
    assert_eq!(take.task, Task::UpdateHeldSprite);
    host.finish_printing();
    let events_at = take.effects.len();
    take.tick(0, &mut host).unwrap();
    assert_eq!(take.task, Task::ChooseMon);
    assert_eq!(
        &take.effects[events_at..],
        &[
            Effect::PrinterActive(false),
            Effect::HeldSprite {
                slot: 4,
                held_item: 0
            },
            Effect::PrinterActive(false),
            Effect::ClearFrame {
                window: 6,
                copy_to_vram: false
            },
            Effect::ClearTilemap(6),
            Effect::LinkActive(false),
            Effect::ChooseMonMessage
        ]
    );
    assert_eq!(host.bag_calls, 0);
    assert_eq!(
        take.tick(0, &mut host),
        Err(Error::HandoffBoundary(Task::ChooseMon))
    );
}
#[test]
fn discard_bag_refusal_preserves_every_raw_byte_and_real_mon_reference() {
    let mut take = fixture();
    let original = take.bank.clone();
    let mon = take.mon;
    let mut host = Host::new();
    host.bag = false;
    take.tick(0, &mut host).unwrap();
    host.finish_printing();
    take.tick(0, &mut host).unwrap();
    take.tick(2, &mut host).unwrap();
    assert_eq!(take.task, Task::WaitDiscardQuestion);
    take.tick(1, &mut host).unwrap();
    assert_eq!(take.task, Task::WaitDiscardQuestion);
    host.finish_printing();
    take.tick(0, &mut host).unwrap();
    assert_eq!(take.task, Task::DiscardQuestionInput);
    take.tick(1, &mut host).unwrap();
    assert_eq!(take.task, Task::ReturnAfterText);
    assert_eq!(take.bank, original);
    assert_eq!(take.mon, mon);
    assert_eq!(host.bag_calls, 1);
    take.tick(0, &mut host).unwrap();
    assert_eq!(take.task, Task::ReturnAfterText);
    host.finish_printing();
    take.tick(0, &mut host).unwrap();
    assert_eq!(take.task, Task::ChooseMon);
}
#[test]
fn inline_return_requeries_printer_instead_of_reusing_first_result() {
    let mut take = fixture();
    take.task = Task::UpdateHeldSprite;
    let mut host = Host::new();
    host.change_second_query = true;
    take.tick(0, &mut host).unwrap();
    assert_eq!(take.task, Task::UpdateHeldSprite);
    assert_eq!(
        take.effects,
        vec![
            Effect::PrinterActive(false),
            Effect::HeldSprite {
                slot: 4,
                held_item: 130
            },
            Effect::PrinterActive(true)
        ]
    );
}
#[test]
fn invalid_party_reference_rejected_without_host_or_bank_action() {
    let take = fixture();
    let mon = take.mon;
    assert!(matches!(
        PartyTake::new(take.bank.clone(), mon, 6, [1, 2]),
        Err(Error::PartySlotOutOfRange(6))
    ));
    assert!(matches!(
        PartyTake::new(
            take.bank.clone(),
            MailMon {
                mail_id: 255,
                ..mon
            },
            0,
            [1, 2]
        ),
        Err(Error::SourceMailIdOutOfPartyRange(255))
    ));
    assert!(matches!(
        PartyTake::new(
            take.bank,
            MailMon {
                held_item: 20,
                ..mon
            },
            0,
            [1, 2]
        ),
        Err(Error::NotHoldingMail(20))
    ));
}

#[test]
fn native_party_take_messages_keep_original_printer_controls_and_container_variable() {
    assert!(Message::SentToPc.native_bytes().ends_with(&[0xfc, 9, 255]));
    assert!(Message::PcFull.native_bytes().ends_with(&[0xfc, 9, 255]));
    assert!(Message::Taken.native_bytes().ends_with(&[0xfc, 9, 255]));
    assert!(!Message::SendToPc
        .native_bytes()
        .windows(2)
        .any(|b| b == [0xfc, 9]));
    assert!(!Message::DiscardWarning
        .native_bytes()
        .windows(2)
        .any(|b| b == [0xfc, 9]));
    let bag = mail_bag_full_message();
    assert_eq!(Message::ExpandedBagFull.native_bytes(), bag);
    assert!(bag.ends_with(&[0xfc, 9, 255]));
    assert!(!bag.windows(2).any(|b| b == [0xfd, 2]));
    // The original placeholder insertion preserves the supplied native bytes;
    // it never changes a container to the player, item or sender name.
    let other_native = [0xfc, 0x15, 0x01, 0x02, 0xfc, 0x16, 255, 0x77];
    let expanded = bag_full_message(&other_native).unwrap();
    assert!(expanded.windows(6).any(|b| b == &other_native[..6]));
    assert!(!expanded.contains(&0x77));
    assert_eq!(
        bag_full_message(&[0xbb, 0xbc]),
        Err(TextError::UnterminatedPocketName)
    );
    assert_eq!(choose_mon_message().last(), Some(&255));
}
