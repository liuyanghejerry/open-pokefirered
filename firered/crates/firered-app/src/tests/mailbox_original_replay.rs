use crate::mailbox::controller;
use controller::native::{NativeMail, NativeMailBank};
use controller::*;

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
    fn i16(&mut self) -> i16 {
        i16::from_le_bytes(self.array())
    }
    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.array())
    }
    fn i32(&mut self) -> i32 {
        i32::from_le_bytes(self.array())
    }
    fn text(&mut self) -> String {
        let n = self.u16() as usize;
        std::str::from_utf8(self.take(n)).unwrap().to_string()
    }
    fn finish(&self) {
        assert_eq!(self.at, self.bytes.len())
    }
}

struct Snapshot {
    task: String,
    active: bool,
    data: [i16; 16],
    manager: Manager,
    bank: NativeMailBank,
    var1: [u8; 16],
    message: String,
    next: String,
    read_return: String,
    field: String,
    main: String,
    fade: bool,
    leaves: Leaves,
    effects: String,
}
impl Snapshot {
    fn read(r: &mut Reader) -> Self {
        let task = r.text();
        let active = r.u8() != 0;
        let data = std::array::from_fn(|_| r.i16());
        let manager = Manager(r.array());
        let bank = NativeMailBank(std::array::from_fn(|_| NativeMail(r.array())));
        let var1 = r.array();
        let message = r.text();
        let next = r.text();
        let read_return = r.text();
        let field = r.text();
        let main = r.text();
        let fade = r.u8() != 0;
        let weather_ready = r.u8() != 0;
        let party_count = r.u8();
        let buffer_available = r.u8() != 0;
        let bag_available = r.u8() != 0;
        assert_eq!(r.u8(), 0);
        let result = r.i32();
        let scroll = r.u16();
        let row = r.u16();
        let menu = r.u8() as i8;
        let effects = r.text();
        Self {
            task,
            active,
            data,
            manager,
            bank,
            var1,
            message,
            next,
            read_return,
            field,
            main,
            fade,
            leaves: Leaves {
                buffer_available,
                bag_available,
                party_count,
                weather_ready,
                list: ListInput {
                    result,
                    scroll,
                    row,
                },
                menu,
            },
            effects,
        }
    }
    fn assert_matches(&self, c: &mut MailboxController, label: &str, effects_prefix: &str) {
        for request in &c.requests {
            match request {
                Request::ListInput { id, .. }
                | Request::GetScrollAndRow { id, .. }
                | Request::DestroyList { id, .. } => assert_eq!(
                    *id, c.task_data[11] as u8,
                    "{label} service uses owned list task ID"
                ),
                _ => {}
            }
        }
        let effects = effects_prefix.to_string() + &c.drain_trace();
        assert_eq!(effects, self.effects, "{label} ordered effects");
        assert_eq!(c.task.name(), self.task, "{label} task");
        assert_eq!(c.active, self.active, "{label} task_active");
        assert_eq!(c.task_data, self.data, "{label} task_data");
        assert_eq!(c.manager, self.manager, "{label} raw16B manager");
        assert_eq!(c.bank, self.bank, "{label} full16x34B bank");
        assert_eq!(
            c.string_var1[..16],
            self.var1,
            "{label} retained sender bytes"
        );
        assert_eq!(
            c.message.map(Text::name).unwrap_or("NULL"),
            self.message,
            "{label} message"
        );
        assert_eq!(
            c.message_next.map(Task::name).unwrap_or("NULL"),
            self.next,
            "{label} message callback"
        );
        assert_eq!(
            c.read_return.map(ReadReturn::name).unwrap_or("NULL"),
            self.read_return,
            "{label} read return"
        );
        assert_eq!(
            c.field_callback.map(FieldCallback::name).unwrap_or("NULL"),
            self.field,
            "{label} field callback"
        );
        assert_eq!(
            c.main_callback.map(MainCallback::name).unwrap_or("NULL"),
            self.main,
            "{label} main callback"
        );
        assert_eq!(c.fade_active, self.fade, "{label} fade active");
        assert_eq!(c.leaves, self.leaves, "{label} leaf response state");
    }
}

#[test]
fn replay_all_2518_cases_and_19877_original_c_task_rows() {
    replay_trace(
        include_bytes!("../../../../../assets/recreation-mailbox/drafts/mailbox-controller/player-pc-original-001-replay.bin"),
        Services::default(),
    );
}

#[test]
fn replay_all_original_tasks_with_independent_alternate_engine_service_responses() {
    replay_trace(
        include_bytes!("../../../../../assets/recreation-mailbox/drafts/mailbox-controller/player-pc-services-original-001-replay.bin"),
        Services {
            top_window: 22,
            mailbox_windows: [3, 4, 5],
            list_task: 6,
            arrows: 13,
            cursor_dimension: 7,
            font_spacing: 2,
            mailbox_title_width: 56,
        },
    );
}

fn replay_trace(bytes: &[u8], services: Services) {
    let mut input = Reader::new(bytes);
    assert_eq!(input.take(8), b"PCMAIL01");
    let rows = input.u32();
    let cases = input.u32();
    assert_eq!((rows, cases), (19877, 2518));
    let mut controller: Option<MailboxController> = None;
    let mut case_seen = 0;
    let mut previous_case = 0;
    for row in 0..rows {
        let length = input.u32() as usize;
        let mut frame = Reader::new(input.take(length));
        let case = frame.u32();
        let step = frame.u16();
        let kind = frame.u8();
        let mask = frame.u16();
        let group = frame.text();
        let action = frame.text();
        let set_list = frame.u8() != 0;
        let configure_fade = frame.u8() != 0;
        let consume = frame.u8() != 0;
        let expected = Snapshot::read(&mut frame);
        frame.finish();
        let label = format!("row {row} case {case} step {step} {group}/{action}");
        let prefix;
        if kind == 0 {
            assert_ne!(case, previous_case);
            previous_case = case;
            case_seen += 1;
            controller = Some(MailboxController::new(
                expected.bank.clone(),
                expected.manager.not_in_room(),
            ));
            controller.as_mut().unwrap().services = services;
            prefix = format!(
                "Fixture(mask={mask},room={});",
                u8::from(expected.manager.not_in_room())
            );
        } else {
            prefix = String::new();
            let c = controller.as_mut().unwrap();
            // Only declared external leaves are supplied. Internal fade/list
            // results, manager/callback state and bank bytes are never loaded.
            c.leaves.buffer_available = expected.leaves.buffer_available;
            c.leaves.bag_available = expected.leaves.bag_available;
            c.leaves.party_count = expected.leaves.party_count;
            c.leaves.weather_ready = expected.leaves.weather_ready;
            c.leaves.menu = expected.leaves.menu;
            if set_list {
                c.set_list_input(expected.leaves.list).unwrap();
            }
            if configure_fade {
                c.fade_active = expected.fade;
            }
            match kind {
                1 => c.acknowledge_message().unwrap(),
                2 => c.acknowledge_fade(),
                3 => c.open_pc(c.manager.not_in_room()),
                4 => c
                    .set_page_variables(expected.data[2], expected.manager.count())
                    .unwrap(),
                5 => c.complete_read().unwrap(),
                6 => c.party_outcome(consume).unwrap(),
                7 => c.return_from_party(),
                8 => c.field_loaded(true).unwrap(),
                9 => c.field_loaded(false).unwrap(),
                10 => c.tick().unwrap(),
                _ => panic!("unknown event kind {kind}"),
            }
        }
        expected.assert_matches(controller.as_mut().unwrap(), &label, &prefix);
    }
    input.finish();
    assert_eq!(case_seen, cases);
    println!("ORIGINAL_PC_TASK_REPLAY cases={cases} rows={rows} raw_manager_bytes=16 mail_records=16 mail_bytes=34 ordered_effects=compared services={services:?}");
}

#[test]
fn message_completion_is_external_and_invalid_ack_is_rejected() {
    let bank = NativeMailBank([NativeMail::cleared(); 16]);
    let mut c = MailboxController::new(bank, false);
    assert_eq!(c.acknowledge_message(), Err(Error::NoMessage));
    c.tick().unwrap();
    assert_eq!(c.task, Task::MessagePending);
    assert_eq!(c.message, Some(Text::NoMail));
    let manager = c.manager;
    let bank = c.bank.clone();
    c.drain_trace();
    for _ in 0..8 {
        c.tick().unwrap();
        assert_eq!(c.task, Task::MessagePending);
        assert_eq!(c.bank, bank);
        assert_eq!(c.manager, manager);
    }
    c.acknowledge_message().unwrap();
    assert_eq!(c.message, Some(Text::WhatToDo));
    assert_eq!(c.message_next, Some(Task::DrawTop));
}

#[test]
fn out_of_domain_list_input_is_rejected_without_bank_or_manager_changes() {
    let mut bank = NativeMailBank([NativeMail::cleared(); 16]);
    bank.0[6].set_item(121);
    let mut c = MailboxController::new(bank, false);
    c.tick().unwrap();
    let manager = c.manager;
    let bank = c.bank.clone();
    assert_eq!(
        c.set_list_input(ListInput {
            result: 20,
            scroll: 12,
            row: 8
        }),
        Err(Error::InvalidList)
    );
    assert_eq!(c.manager, manager);
    assert_eq!(c.bank, bank);
    assert_eq!(
        c.set_list_input(ListInput {
            result: 0,
            scroll: 0,
            row: 0
        }),
        Ok(())
    );
}
