//! Source task conformance against the actual frozen original C callbacks.
//! Scalar host outcomes are the oracle's declared services, not live icon or
//! bag payload proof. Root's Core flow and sprite/bag suites cover those owners.
use super::*;
use std::cell::RefCell;
use std::collections::BTreeSet;

struct Host {
    mail: bool,
    bag_result: bool,
    icon_busy: bool,
    dma_busy: bool,
    fade_busy: bool,
    slide_busy: bool,
    choice: u8,
    message: i32,
    cursor: i32,
    yesno_visible: bool,
    events: RefCell<Vec<String>>,
}
impl Host {
    fn event(&self, event: impl Into<String>) {
        self.events.borrow_mut().push(event.into());
    }
}
impl ItemTaskHost for Host {
    fn displayed_item_is_mail(&self) -> bool {
        self.event("mail");
        self.mail
    }
    fn add_bag_item(&mut self, source: ItemIdSource) -> bool {
        self.event(match source {
            ItemIdSource::Displayed => "bag:displayed",
            ItemIdSource::Moving => "bag:moving",
        });
        self.bag_result
    }
    fn clear_bottom_window(&mut self) {
        self.event("clear");
    }
    fn print_message(&mut self, message: Message) {
        self.message = i32::from(message as u8);
        self.event(format!("message:{}", self.message));
    }
    fn start_cursor_anim(&mut self, animation: CursorAnim) {
        self.cursor = i32::from(animation as u8);
        self.event(format!("cursor:{}", self.cursor));
    }
    fn item_from_mon_to_moving(&mut self) {
        self.event("from_mon");
    }
    fn item_give_moving_to_mon(&mut self) {
        self.event("give");
    }
    fn item_take_mons(&mut self) {
        self.event("take");
    }
    fn item_switch_mons_with_moving(&mut self) {
        self.event("switch");
    }
    fn move_item_from_cursor_to_bag(&mut self) {
        self.event("to_bag");
    }
    fn item_icon_anim_active(&self) -> bool {
        self.event("icon_busy");
        self.icon_busy
    }
    fn try_set_display_mon_data(&mut self) {
        self.event("display");
    }
    fn print_display_mon_info(&mut self) {
        self.event("print_info");
    }
    fn dma_busy(&self) -> bool {
        self.event("dma");
        self.dma_busy
    }
    fn print_item_description(&mut self) {
        self.event("description");
    }
    fn init_info_window(&mut self) {
        self.event("init_info");
    }
    fn update_info_slide_in(&mut self) -> bool {
        self.event("slide_in");
        self.slide_busy
    }
    fn update_info_slide_out(&mut self) -> bool {
        self.event("slide_out");
        self.slide_busy
    }
    fn play_se(&mut self, id: u16) {
        self.event(format!("se:{id}"));
    }
    fn show_yes_no_window(&mut self, cursor_delta: u8) {
        self.event(format!("show_yesno:{cursor_delta}"));
        // Actual complete CreateYesNoMenu initial1 followed by relative delta.
        self.choice = (1 + cursor_delta).min(1);
        self.yesno_visible = true;
    }
    fn process_yes_no_no_wrap_clear(&mut self, new_keys: u16) -> YesNoResult {
        self.event("yes_no");
        if new_keys & 1 != 0 {
            self.play_se(5);
            self.yesno_visible = false;
            if self.choice == 0 {
                YesNoResult::Yes
            } else {
                YesNoResult::No
            }
        } else if new_keys & 2 != 0 {
            self.yesno_visible = false;
            YesNoResult::Cancel
        } else {
            // Menu_ProcessInputNoWrapAround tests UP before DOWN even when
            // UP is already at the no-wrap boundary. B produces no SELECT.
            if new_keys & 0x40 != 0 {
                if self.choice > 0 {
                    self.choice -= 1;
                    self.play_se(5);
                }
            } else if new_keys & 0x80 != 0 && self.choice < 1 {
                self.choice += 1;
                self.play_se(5);
            }
            YesNoResult::Waiting
        }
    }
    fn begin_normal_palette_fade(&mut self) {
        self.event("fade_begin");
    }
    fn update_palette_fade(&mut self) -> bool {
        self.event("fade_update");
        self.fade_busy
    }
}

fn kind(id: u8) -> ItemTaskKind {
    match id {
        0 => ItemTaskKind::Take,
        1 => ItemTaskKind::GiveMoving,
        2 => ItemTaskKind::ToBag,
        3 => ItemTaskKind::Switch,
        4 => ItemTaskKind::ShowInfo,
        5 => ItemTaskKind::CloseHolding,
        6 => ItemTaskKind::CantMail,
        7 => ItemTaskKind::FromBag,
        _ => panic!("unexpected original kind {id}"),
    }
}

#[test]
fn all_368640_original_storage_items_callbacks_keep_38_states_services_and_new_only_keys() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../assets/recreation-storage-items/oracle/fixtures/tasks.csv");
    let source = std::fs::read_to_string(path).expect("frozen original C task fixture");
    let mut lines = source.lines();
    assert_eq!(lines.next(), Some("case,kind,state_before,new,repeated,mail,bag_result,icon_busy,dma_busy,fade_busy,slide_busy,choice_before,task_after,state_after,choice_after,message,cursor,events,which_reshow,screen_change_type,yesno_visible"));
    let mut count = 0;
    let mut states = BTreeSet::new();
    let mut profiles = BTreeSet::new();
    for line in lines {
        let row: Vec<_> = line.split(',').collect();
        assert_eq!(row.len(), 21, "row{count}");
        let n = |index: usize| row[index].parse::<i32>().expect("numeric oracle field");
        assert_eq!(n(0), count);
        let before = n(1) as u8;
        let state = n(2) as u8;
        states.insert((before, state));
        profiles.insert((before, state, n(5), n(6), n(7), n(8), n(9), n(10)));
        let new_keys = n(3) as u16;
        let repeated = n(4) as u16;
        assert!(new_keys <= 0x3ff && repeated <= 0x3ff);
        let mut host = Host {
            mail: n(5) != 0,
            bag_result: n(6) != 0,
            icon_busy: n(7) != 0,
            dma_busy: n(8) != 0,
            fade_busy: n(9) != 0,
            slide_busy: n(10) != 0,
            choice: n(11) as u8,
            message: -1,
            cursor: -1,
            yesno_visible: true,
            events: RefCell::new(Vec::new()),
        };
        let mut task = ItemTask::new(kind(before));
        task.state = state;
        // REPT is deliberately not substituted for the original NEW channel.
        let handoff = task.tick(new_keys, &mut host);
        let (after, current_state, reshow, screen_change) = match handoff {
            Handoff::None => (before, task.state(), 7, 9),
            Handoff::Main => (8, 0, 7, 9),
            Handoff::CantMail => (6, 0, 7, 9),
            // Caller applies these field assignments and task/state reset in
            // this same callback, before the next task's body can execute.
            Handoff::ChangeScreenFromBag => (9, 0, 2, 3),
        };
        assert_eq!(i32::from(after), n(12), "task row{count}");
        assert_eq!(i32::from(current_state), n(13), "state row{count}");
        assert_eq!(i32::from(host.choice), n(14), "choice row{count}");
        assert_eq!(host.message, n(15), "message row{count}");
        assert_eq!(host.cursor, n(16), "cursor row{count}");
        assert_eq!(
            host.events.into_inner().join("|"),
            row[17],
            "services row{count}"
        );
        assert_eq!(reshow, n(18), "reshow row{count}");
        assert_eq!(screen_change, n(19), "screen change row{count}");
        assert_eq!(i32::from(host.yesno_visible), n(20), "window row{count}");
        count += 1;
    }
    assert_eq!(count, 368640);
    assert_eq!(states.len(), 38);
    assert_eq!(profiles.len(), 60);
}
