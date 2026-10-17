//! The original MOVE ITEMS task callbacks, with synchronous storage services.
//!
//! `pokemon_storage_system_tasks.c` owns the task/state transitions. The host
//! owns the selected physical Mon, bag, icon callbacks, windows and DMA/fade
//! services. An item service mutates its owner during that call, before the
//! following state assignment; no payload operation is queued for later.
//! The normal caller runs the returned task handoff on the next callback and
//! animates sprites after this callback, like CB2_PokeStorage.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ItemTaskKind {
    Take,
    GiveMoving,
    ToBag,
    Switch,
    ShowInfo,
    CloseHolding,
    CantMail,
    FromBag,
}

/// PrintStorageMessage IDs from the original storage message table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Message {
    IsSelected2 = 23,
    GiveToMon = 24,
    PlacedInBag = 25,
    BagFull = 26,
    PutInBag = 27,
    ItemIsHeld = 28,
    ChangedToItem = 29,
    CantStoreMail = 30,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum CursorAnim {
    Bounce = 0,
    Still = 1,
    Open = 2,
    Fist = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ItemIdSource {
    Displayed,
    Moving,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum YesNoResult {
    Waiting,
    Cancel,
    Yes,
    No,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Handoff {
    None,
    Main,
    CantMail,
    /// Set sWhichToReshow=2 and screenChangeType=3, then Task_ChangeScreen.
    ChangeScreenFromBag,
}

pub(crate) trait ItemTaskHost {
    fn displayed_item_is_mail(&self) -> bool;
    fn add_bag_item(&mut self, source: ItemIdSource) -> bool;
    fn clear_bottom_window(&mut self);
    fn print_message(&mut self, message: Message);
    fn start_cursor_anim(&mut self, animation: CursorAnim);
    fn item_from_mon_to_moving(&mut self);
    fn item_give_moving_to_mon(&mut self);
    fn item_take_mons(&mut self);
    fn item_switch_mons_with_moving(&mut self);
    fn move_item_from_cursor_to_bag(&mut self);
    fn item_icon_anim_active(&self) -> bool;
    fn try_set_display_mon_data(&mut self);
    fn print_display_mon_info(&mut self);
    fn dma_busy(&self) -> bool;
    fn print_item_description(&mut self);
    fn init_info_window(&mut self);
    /// True while the original slide update remains busy.
    fn update_info_slide_in(&mut self) -> bool;
    fn update_info_slide_out(&mut self) -> bool;
    fn play_se(&mut self, id: u16);
    /// ShowYesNoWindow creates initial NO (1), then adds cursor_delta using
    /// Menu_MoveCursorNoWrapAround. Argument 0 therefore keeps NO, not YES.
    fn show_yes_no_window(&mut self, cursor_delta: u8);
    /// Original no-wrap input/clear primitive, including its own SELECT SFX.
    /// B is silent. The host consumes exactly the supplied NEW channel.
    fn process_yes_no_no_wrap_clear(&mut self, new_keys: u16) -> YesNoResult;
    fn begin_normal_palette_fade(&mut self);
    /// The original UpdatePaletteFade result: true until fade is complete.
    fn update_palette_fade(&mut self) -> bool;
}

#[derive(Debug)]
pub(crate) struct ItemTask {
    pub(crate) kind: ItemTaskKind,
    pub(crate) state: u8,
}

impl ItemTask {
    pub(crate) fn new(kind: ItemTaskKind) -> Self {
        Self { kind, state: 0 }
    }

    pub(crate) fn state(&self) -> u8 {
        self.state
    }

    /// One original RunTasks invocation. Repeated/held channels cannot ack.
    pub(crate) fn tick(&mut self, new_keys: u16, host: &mut impl ItemTaskHost) -> Handoff {
        use Handoff::{CantMail, ChangeScreenFromBag, Main, None};
        let acknowledge = new_keys & 0x00f3 != 0; // A | B | DPAD_ANY
        match (self.kind, self.state) {
            (ItemTaskKind::Take, 0) => {
                if host.displayed_item_is_mail() {
                    return CantMail;
                }
                host.clear_bottom_window();
                self.state = 1;
            }
            (ItemTaskKind::Take, 1) => {
                host.start_cursor_anim(CursorAnim::Open);
                host.item_from_mon_to_moving();
                self.state = 2;
            }
            (ItemTaskKind::Take, 2) if !host.item_icon_anim_active() => {
                host.start_cursor_anim(CursorAnim::Fist);
                host.clear_bottom_window();
                host.try_set_display_mon_data();
                host.print_display_mon_info();
                self.state = 3;
            }
            (ItemTaskKind::Take, 3) if !host.dma_busy() => return Main,

            (ItemTaskKind::GiveMoving, 0) => {
                host.clear_bottom_window();
                self.state = 1;
            }
            (ItemTaskKind::GiveMoving, 1) => {
                host.start_cursor_anim(CursorAnim::Open);
                host.item_give_moving_to_mon();
                self.state = 2;
            }
            (ItemTaskKind::GiveMoving, 2) if !host.item_icon_anim_active() => {
                host.start_cursor_anim(CursorAnim::Bounce);
                host.try_set_display_mon_data();
                host.print_display_mon_info();
                host.print_message(Message::ItemIsHeld);
                self.state = 3;
            }
            (ItemTaskKind::GiveMoving, 3) if acknowledge => {
                host.clear_bottom_window();
                self.state = 4;
            }
            (ItemTaskKind::GiveMoving, 4) if !host.dma_busy() => return Main,

            (ItemTaskKind::ToBag, 0) => {
                if host.add_bag_item(ItemIdSource::Displayed) {
                    host.play_se(5);
                    host.item_take_mons();
                    self.state = 1;
                } else {
                    host.play_se(26);
                    host.print_message(Message::BagFull);
                    self.state = 3;
                }
            }
            (ItemTaskKind::ToBag, 1) if !host.item_icon_anim_active() => {
                host.print_message(Message::PlacedInBag);
                self.state = 2;
            }
            (ItemTaskKind::ToBag, 2) if acknowledge => {
                host.clear_bottom_window();
                host.try_set_display_mon_data();
                host.print_display_mon_info();
                self.state = 4;
            }
            (ItemTaskKind::ToBag, 3) if acknowledge => {
                host.clear_bottom_window();
                return Main;
            }
            (ItemTaskKind::ToBag, 4) if !host.dma_busy() => return Main,

            (ItemTaskKind::Switch, 0) => {
                if host.displayed_item_is_mail() {
                    return CantMail;
                }
                host.clear_bottom_window();
                self.state = 1;
            }
            (ItemTaskKind::Switch, 1) => {
                host.start_cursor_anim(CursorAnim::Open);
                host.item_switch_mons_with_moving();
                self.state = 2;
            }
            (ItemTaskKind::Switch, 2) if !host.item_icon_anim_active() => {
                host.start_cursor_anim(CursorAnim::Fist);
                host.try_set_display_mon_data();
                host.print_display_mon_info();
                host.print_message(Message::ChangedToItem);
                self.state = 3;
            }
            (ItemTaskKind::Switch, 3) if acknowledge => {
                host.clear_bottom_window();
                self.state = 4;
            }
            (ItemTaskKind::Switch, 4) if !host.dma_busy() => return Main,

            (ItemTaskKind::ShowInfo, 0) => {
                host.clear_bottom_window();
                self.state = 1;
            }
            (ItemTaskKind::ShowInfo, 1) if !host.dma_busy() => {
                host.play_se(6);
                host.print_item_description();
                host.init_info_window();
                self.state = 2;
            }
            (ItemTaskKind::ShowInfo, 2) if !host.update_info_slide_in() => self.state = 3,
            (ItemTaskKind::ShowInfo, 3) if !host.dma_busy() => self.state = 4,
            (ItemTaskKind::ShowInfo, 4) if acknowledge => {
                host.play_se(6);
                self.state = 5;
            }
            (ItemTaskKind::ShowInfo, 5) if !host.update_info_slide_out() => self.state = 6,
            (ItemTaskKind::ShowInfo, 6) if !host.dma_busy() => return Main,

            (ItemTaskKind::CloseHolding, 0) => {
                host.play_se(5);
                host.print_message(Message::PutInBag);
                host.show_yes_no_window(0);
                self.state = 1;
            }
            (ItemTaskKind::CloseHolding, 1) => match host.process_yes_no_no_wrap_clear(new_keys) {
                YesNoResult::Cancel | YesNoResult::No => {
                    host.clear_bottom_window();
                    return Main;
                }
                YesNoResult::Yes => {
                    if host.add_bag_item(ItemIdSource::Moving) {
                        host.clear_bottom_window();
                        self.state = 3;
                    } else {
                        host.print_message(Message::BagFull);
                        self.state = 2;
                    }
                }
                YesNoResult::Waiting => {}
            },
            (ItemTaskKind::CloseHolding, 2) if acknowledge => {
                host.clear_bottom_window();
                self.state = 5;
            }
            (ItemTaskKind::CloseHolding, 3) => {
                host.move_item_from_cursor_to_bag();
                self.state = 4;
            }
            (ItemTaskKind::CloseHolding, 4) if !host.item_icon_anim_active() => {
                host.start_cursor_anim(CursorAnim::Bounce);
                return Main;
            }
            (ItemTaskKind::CloseHolding, 5) if !host.dma_busy() => return Main,

            (ItemTaskKind::CantMail, 0) => {
                host.print_message(Message::CantStoreMail);
                self.state = 1;
            }
            (ItemTaskKind::CantMail, 1) if !host.dma_busy() => self.state = 2,
            (ItemTaskKind::CantMail, 2) if acknowledge => {
                host.clear_bottom_window();
                self.state = 3;
            }
            (ItemTaskKind::CantMail, 3) if !host.dma_busy() => return Main,

            (ItemTaskKind::FromBag, 0) => {
                host.begin_normal_palette_fade();
                self.state = 1;
            }
            (ItemTaskKind::FromBag, 1) if !host.update_palette_fade() => {
                return ChangeScreenFromBag;
            }
            _ => {}
        }
        None
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-storage-items/integration/task-tests.rs"]
mod original_storage_items_task_tests;
