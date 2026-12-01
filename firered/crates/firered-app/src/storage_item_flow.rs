//! MOVE ITEMS adapters to the actual physical Mon, bag and sprite owners.
use super::*;
use crate::storage_item_icons::CursorPose;
use crate::storage_item_tasks::{CursorAnim, Handoff, ItemIdSource, ItemTaskHost, Message, YesNoResult};

fn item_id(name: Option<&str>) -> u16 {
    name.and_then(|n| firered_data::ItemDb::shared().index_of(n))
        .unwrap_or(0) as u16
}

fn item_name(id: u16) -> Option<&'static str> {
    if id == 0 { return None; }
    firered_data::ItemDb::shared().iter().nth(usize::from(id)).map(|i| i.name.as_str())
}

fn is_mail(id: u16) -> bool {
    item_name(id).and_then(|n| firered_data::ItemDb::shared().get(n))
        .is_some_and(|i| i.item_type.as_deref() == Some("MAIL"))
}

impl StorageRuntime {
    pub(crate) fn items(&self) -> Option<&ItemIcons> { self.items.as_deref() }
    pub(crate) fn is_item_mode(&self) -> bool { self.option == 3 }

    pub(crate) fn owns_storage_callback(&self) -> bool {
        self.item_bag.is_none() && self.summary.is_none() && self.naming.is_none()
            && self.task != Task::ScreenReturn
    }
    pub(crate) fn resets_item_bg_coords(&self) -> bool {
        matches!(self.task, Task::ItemReopen(3, _) | Task::Reopen(3, _))
    }
    pub(crate) fn item_palette_coefficients(&self) -> (u8, u8) {
        if matches!(self.task, Task::ItemReshow(0) | Task::Reshow(0)) { return (16, 16); }
        self.item_fade.as_ref().map_or((0, 0), |f| (f.bg_coeff(), f.obj_coeff()))
    }
    pub(crate) fn draw_item_bag(&self, fb: &mut FrameBuffer, bag: &firered_data::Bag) -> bool {
        if let Some(screen) = &self.item_bag {
            fb.clear(Rgba::BLACK);
            screen.draw(fb, bag, firered_data::ItemDb::shared());
            return true;
        }
        if matches!(self.task, Task::ItemReopen(..) | Task::Reopen(..) | Task::ScreenReturn) {
            // DISPCNT is cleared until Init state10 installs the VBlank.
            fb.clear(Rgba::BLACK);
            return true;
        }
        false
    }

    pub(super) fn free_item_graphics(&mut self) {
        self.item_saved_hand = if self.moving_item() {
            self.items.as_ref().unwrap().moving_item()
        } else { 0 };
        self.item_chosen_bag = 0;
        // FreePokeStorageData ends the old graphics/sprite owners. Static
        // cursor coordinates, quick mode, party visibility and current box
        // survive; CB2_ReturnToPokeStorage will recreate their presentation.
        self.items = None;
        self.graphics = None;
        self.item_display = None;
        self.item_info = None;
        self.clear();
    }

    pub(super) fn item_bag_change(&mut self, game: &mut FireRedGame) {
        self.free_item_graphics();
        self.item_bag = Some(Box::new(crate::storage_item_bag::PcItemBag::new_with_memory(
            game.player_female, game.bag_menu_memory.clone())));
        game.bag_menu_memory=self.item_bag.as_ref().unwrap().memory();
    }
    pub(super) fn tick_item_bag(&mut self, input: &InputState, repeated: u16, game: &mut FireRedGame) {
        let screen = self.item_bag.as_mut().unwrap();
        screen.set_button_mode(game.button_mode);
        screen.set_text_speed(game.text_speed);
        screen.set_held_keys(input.raw_current());
        let selected=screen.tick(input.pressed_mask(), repeated, &mut game.bag,
                                      firered_data::ItemDb::shared(), &mut game.sfx);
        game.bag_menu_memory=screen.memory();
        if let Some(item) = selected {
            self.item_chosen_bag = item;
            self.item_bag = None;
            self.task = Task::ItemReopen(0, 0);
        }
    }

    /// The actual storage callback resumes on the callback after Bag exit.
    /// CPU-decoded graphics copies are ready synchronously; the eleven Init
    /// states and five priority2 InitBox callbacks still gate input separately.
    pub(super) fn tick_item_reopen(&mut self, game: &mut FireRedGame) {
        self.tick_shared_reopen(game);
    }

    pub(super) fn commit_chosen_pc_bag_item(&mut self, game: &mut FireRedGame) {
        self.set_selected_item(game, self.item_chosen_bag);
        if let Some(name) = item_name(self.item_chosen_bag) { game.bag.take(name); }
    }

    pub(crate) fn initialize_items(&mut self, game: &FireRedGame) {
        if self.items.is_some() {
            self.refresh_item_display(game);
            let (area, slot) = (self.cursor.area(), self.cursor.slot());
            self.load_item_at(area, slot, game);
        }
    }

    pub(super) fn refresh_item_display(&mut self, game: &FireRedGame) {
        self.item_display = Some(self.selected(&game.party, &game.pc_boxes, game.pc_box_cursor)
            .cloned().map(Box::new));
    }

    fn display_item_id(&self) -> u16 {
        item_id(self.item_display.as_ref().and_then(|m| m.as_deref())
            .and_then(|m| m.held_item.as_deref()))
    }

    fn moving_item(&self) -> bool {
        self.items.as_ref().is_some_and(|i| i.is_active_item_moving())
    }

    fn item_label(&self) -> String {
        let id = if self.moving_item() { self.items.as_ref().unwrap().moving_item() }
                 else { self.display_item_id() };
        item_name(id).map(|n| firered_data::ItemDb::shared().display_name(n)).unwrap_or_default()
    }

    pub(super) fn item_selection_message(&self) -> String {
        if self.moving_item() || self.display_item_id() != 0 {
            format!("{} is selected.", self.item_label())
        } else { "GIVE to a POKéMON?".into() }
    }

    pub(super) fn item_popup(&self, game: &FireRedGame) -> Option<ActionPopup> {
        let mon = self.item_display.as_ref().and_then(|m| m.as_deref());
        let item = self.display_item_id();
        ActionPopup::new_items(self.cursor.area() as u8, self.moving_item(),
            self.selected(&game.party, &game.pc_boxes, game.pc_box_cursor).is_some(),
            mon.is_some_and(Mon::summary_is_egg), item != 0, is_mail(item))
    }

    fn mon_at<'a>(&self, area: Area, slot: u8, game: &'a FireRedGame) -> Option<&'a Mon> {
        match area {
            Area::Box => game.pc_boxes.get(game.pc_box_cursor)?.get_slot(usize::from(slot)),
            Area::Party => self.party_mon(&game.party, usize::from(slot)),
            _ => None,
        }
    }

    pub(super) fn load_item_at(&mut self, area: Area, slot: u8, game: &FireRedGame) {
        if area != Area::Box && area != Area::Party { return; }
        let mon = self.mon_at(area, slot, game);
        let present = mon.is_some();
        let id = item_id(mon.and_then(|m| m.held_item.as_deref()));
        self.items.as_mut().unwrap().try_load_at(area as u8, slot, id, present);
    }

    /// SetCursorPosition hides the old cell and loads the target before the
    /// first movement callback; UpdateCursorPos separately waits for sprites.
    pub(super) fn move_item_cursor(&mut self, game: &FireRedGame) {
        if self.items.is_none() { return; }
        let (area, slot) = (self.cursor.area(), self.cursor.slot());
        if area == Area::Box || area == Area::Party {
            self.items.as_mut().unwrap().try_hide_at(area as u8, slot);
        }
        let (area, slot) = self.cursor.target();
        self.load_item_at(area, slot, game);
    }

    fn set_selected_item(&mut self, game: &mut FireRedGame, id: u16) {
        let name = item_name(id).map(str::to_owned);
        let enigma = game.enigma_berry.clone().map(std::sync::Arc::new);
        match self.cursor.area() {
            Area::Box => {
                if let Some(mon) = game.pc_boxes[game.pc_box_cursor].get_slot_mut(self.cursor.slot() as usize) {
                    mon.held_item = name;
                    mon.bind_enigma_berry(enigma);
                }
            }
            Area::Party => {
                if let Some(index) = self.party_positions.iter().position(|&p| p == self.cursor.slot()) {
                    game.party[index].held_item = name;
                    game.party[index].bind_enigma_berry(enigma);
                }
            }
            _ => {}
        }
    }

    pub(super) fn item_action(&mut self, action: Action, game: &mut FireRedGame) {
        let kind = match action {
            Action::Cancel => { self.main(); return; }
            Action::TakeItem => ItemTaskKind::Take,
            Action::GiveItem => ItemTaskKind::GiveMoving,
            Action::GiveFromBag => ItemTaskKind::FromBag,
            Action::SwitchItem => ItemTaskKind::Switch,
            Action::ItemToBag => ItemTaskKind::ToBag,
            Action::ItemInfo => ItemTaskKind::ShowInfo,
            _ => return,
        };
        // Original OnSelectedMon sounds only TAKE/GIVE here; BAG/SWITCH/
        // INFO/FROM_BAG have their own sound ownership in the target task.
        if matches!(action, Action::TakeItem | Action::GiveItem) { Self::sound(game, 1); }
        self.task = Task::Item(kind, 0);
    }

    pub(super) fn item_main(&mut self, input: &InputState, repeated: u16, game: &mut FireRedGame) {
        let first = self.item_popup(game).and_then(|p| p.rows().first().copied());
        let intent = self.cursor.input(input, repeated, Context {
            quick: self.quick, item_moving: self.moving_item(),
            first_menu_text: first.map(|a| a as u8), lr_mode: game.button_mode == 1,
            ..Context::default()
        });
        match intent {
            Intent::None => {}
            Intent::Move => {
                self.move_item_cursor(game);
                if self.cursor.area() == Area::Title { self.animate_box_arrows(false); }
                Self::sound(game, 1); self.task = Task::Movement;
            }
            Intent::Select => self.task = Task::Selected(0),
            Intent::ToggleQuick => self.quick = !self.quick,
            Intent::ShowParty => { self.saved_box_slot = self.cursor.slot(); self.task = Task::ShowParty(0); }
            Intent::HideParty => self.task = Task::HideParty(0),
            Intent::B => self.task = Task::Exit(false, 0),
            Intent::CloseBox => self.task = Task::Exit(true, 0),
            Intent::BoxMenu => {
                self.animate_box_arrows(false); Self::sound(game, 1);
                self.choice = 0; self.task = Task::BoxMenu(0);
            }
            Intent::ScrollLeft | Intent::ScrollRight => {
                let dir = if intent == Intent::ScrollLeft { -1 } else { 1 };
                let target = (game.pc_box_cursor as isize + dir as isize).rem_euclid(14) as u8;
                Self::sound(game, 1);
                // TryHideItemAtCursor deliberately acts only in box area.
                if self.cursor.area() == Area::Box {
                    self.items.as_mut().unwrap().try_hide_at(0, self.cursor.slot());
                }
                self.task = Task::ItemScroll(dir, target, 0);
            }
            Intent::QuickAction(id) => {
                let action = match id { 12 => Action::TakeItem, 13 => Action::GiveItem,
                                        15 => Action::SwitchItem, _ => return };
                // Main's fast SWITCH has SELECT; popup SWITCH does not.
                if action == Action::SwitchItem { Self::sound(game, 1); }
                self.item_action(action, game);
            }
            Intent::MultiMoveStart => unreachable!("MOVE ITEMS never starts group Mon movement"),
        }
    }

    pub(super) fn item_tick(&mut self, kind: ItemTaskKind, state: u8,
                           input: &InputState, game: &mut FireRedGame) {
        let mut task = ItemTask { kind, state };
        let handoff = task.tick(input.pressed_mask(), &mut ItemHost { runtime: self, game });
        self.task = match handoff {
            Handoff::None => Task::Item(kind, task.state()),
            Handoff::Main => {
                self.item_info = None;
                self.main();
                Task::Main
            }
            Handoff::CantMail => Task::Item(ItemTaskKind::CantMail, 0),
            Handoff::ChangeScreenFromBag => Task::ItemBagChange,
        };
    }

    pub(super) fn animate_items(&mut self) {
        if let Some(items) = &mut self.items {
            let (x, y) = self.cursor.coords();
            items.animate(CursorPose { x, y, y2: self.hand_y2, priority: self.cursor.priority() }, false);
        }
    }
}

struct ItemHost<'a> { runtime: &'a mut StorageRuntime, game: &'a mut FireRedGame }

impl ItemTaskHost for ItemHost<'_> {
    fn displayed_item_is_mail(&self) -> bool { is_mail(self.runtime.display_item_id()) }
    fn add_bag_item(&mut self, source: ItemIdSource) -> bool {
        let id = match source { ItemIdSource::Displayed => self.runtime.display_item_id(),
            ItemIdSource::Moving => self.runtime.items.as_ref().unwrap().moving_item() };
        let Some(name) = item_name(id) else { return false; };
        self.game.add_bag_item(name, 1)
    }
    fn clear_bottom_window(&mut self) { self.runtime.clear(); }
    fn print_message(&mut self, message: Message) {
        let label = self.runtime.item_label();
        self.runtime.message = match message {
            Message::IsSelected2 => format!("{label} is selected."),
            Message::GiveToMon => "GIVE to a POKéMON?".into(),
            Message::PlacedInBag => "Placed item in the BAG.".into(),
            Message::BagFull => "The BAG is full.".into(),
            Message::PutInBag => "Put this item in the BAG?".into(),
            Message::ItemIsHeld => format!("{label} is now held."),
            Message::ChangedToItem => format!("Changed to {label}."),
            Message::CantStoreMail => "MAIL can't be stored!".into(),
        };
    }
    fn start_cursor_anim(&mut self, animation: CursorAnim) {
        self.runtime.cursor.set_animation(animation as u8);
        self.runtime.hand_age = 0;
    }
    fn item_from_mon_to_moving(&mut self) {
        let (area, slot) = (self.runtime.cursor.area() as u8, self.runtime.cursor.slot());
        let id = self.runtime.display_item_id();
        self.runtime.items.as_mut().unwrap().from_mon_to_moving(area, slot, id);
        self.runtime.set_selected_item(self.game, 0);
    }
    fn item_give_moving_to_mon(&mut self) {
        let id = self.runtime.items.as_ref().unwrap().moving_item();
        let sp = self.runtime.selected(&self.game.party, &self.game.pc_boxes, self.game.pc_box_cursor)
            .map_or(0, |m| self.game.native_species_id(m.species_or_egg()));
        let (area, slot) = (self.runtime.cursor.area() as u8, self.runtime.cursor.slot());
        self.runtime.items.as_mut().unwrap().give_moving_to_mon(area, slot);
        self.runtime.set_selected_item(self.game, id);
        if id != 0 && sp != 0 {
            let [i0, i1] = id.to_le_bytes();
            let [s0, s1] = sp.to_le_bytes();
            self.game.record_quest_log_event(7, &[i0, i1, s0, s1]);
        }
    }
    fn item_take_mons(&mut self) {
        let id = self.runtime.display_item_id();
        let sp = self.runtime.selected(&self.game.party, &self.game.pc_boxes, self.game.pc_box_cursor)
            .map_or(0, |m| self.game.native_species_id(m.species_or_egg()));
        let (area, slot) = (self.runtime.cursor.area() as u8, self.runtime.cursor.slot());
        self.runtime.items.as_mut().unwrap().take_mons(area, slot);
        self.runtime.set_selected_item(self.game, 0);
        if id != 0 && sp != 0 {
            let [i0, i1] = id.to_le_bytes();
            let [s0, s1] = sp.to_le_bytes();
            self.game.record_quest_log_event(8, &[i0, i1, s0, s1]);
        }
    }
    fn item_switch_mons_with_moving(&mut self) {
        let moving = self.runtime.items.as_ref().unwrap().moving_item();
        let selected = self.runtime.selected(&self.game.party, &self.game.pc_boxes, self.game.pc_box_cursor);
        let target = item_id(selected.and_then(|m| m.held_item.as_deref()));
        let sp = selected.map_or(0, |m| self.game.native_species_id(m.species_or_egg()));
        let (area, slot) = (self.runtime.cursor.area() as u8, self.runtime.cursor.slot());
        self.runtime.items.as_mut().unwrap().switch_mons_with_moving(area, slot, target);
        self.runtime.set_selected_item(self.game, moving);
        if moving != 0 && target != 0 && sp != 0 {
            let [m0, m1] = moving.to_le_bytes();
            let [t0, t1] = target.to_le_bytes();
            let [s0, s1] = sp.to_le_bytes();
            self.game.record_quest_log_event(10, &[m0, m1, t0, t1, s0, s1]);
        }
    }
    fn move_item_from_cursor_to_bag(&mut self) { self.runtime.items.as_mut().unwrap().move_from_cursor_to_bag(); }
    fn item_icon_anim_active(&self) -> bool { self.runtime.items.as_ref().unwrap().animation_active() }
    fn try_set_display_mon_data(&mut self) { self.runtime.refresh_item_display(self.game); }
    fn print_display_mon_info(&mut self) {}
    // The software renderer completes requested window copies in this
    // callback. Its controller still retains each original DMA wait state.
    fn dma_busy(&self) -> bool { false }
    fn print_item_description(&mut self) {
        self.runtime.item_info_id = if self.runtime.moving_item() {
            self.runtime.items.as_ref().unwrap().moving_item()
        } else { self.runtime.display_item_id() };
    }
    fn init_info_window(&mut self) { self.runtime.item_info = Some(ItemInfoSlide::new()); }
    fn update_info_slide_in(&mut self) -> bool { self.runtime.item_info.as_mut().unwrap().slide_in() }
    fn update_info_slide_out(&mut self) -> bool { self.runtime.item_info.as_mut().unwrap().slide_out() }
    fn play_se(&mut self, id: u16) { self.game.sfx.play(id); }
    fn show_yes_no_window(&mut self, cursor_delta: u8) {
        // CreateYesNoMenu starts at1; Menu_MoveCursorNoWrapAround applies
        // this relative delta (both original callers supply0 or1).
        self.runtime.choice = (1 + usize::from(cursor_delta)).min(1);
    }
    fn process_yes_no_no_wrap_clear(&mut self, new: u16) -> YesNoResult {
        let result = if new & 1 != 0 {
            StorageRuntime::sound(self.game, 1);
            if self.runtime.choice == 0 { YesNoResult::Yes } else { YesNoResult::No }
        } else if new & 2 != 0 { YesNoResult::Cancel }
        else {
            if new & 64 != 0 {
                if self.runtime.choice > 0 { self.runtime.choice -= 1; StorageRuntime::sound(self.game, 1); }
            } else if new & 128 != 0 && self.runtime.choice == 0 {
                self.runtime.choice = 1; StorageRuntime::sound(self.game, 1);
            }
            return YesNoResult::Waiting;
        };
        result
    }
    fn begin_normal_palette_fade(&mut self) {
        self.runtime.item_fade = Some(crate::fade::PaletteFade::begin(
            0, 0, 16, crate::fade::FadeColor::Black, self.runtime.palette_obj_first));
    }
    fn update_palette_fade(&mut self) -> bool {
        let fade = self.runtime.item_fade.as_mut().unwrap();
        fade.tick(); fade.active()
    }
}
