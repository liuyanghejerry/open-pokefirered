//! Storage task/CB2 ownership across Summary and box naming. The normal
//! reopen path is shared with the already source-qualified PCBOX Bag caller.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Screen { Summary, Naming }

impl StorageRuntime {
    pub(crate) fn source_palette_active(&self) -> bool {
        self.option == 3 || self.item_fade.is_some()
            || matches!(self.task, Task::ScreenChange(_) | Task::ScreenReturn
                | Task::Reopen(..) | Task::Reshow(..))
    }

    /// UpdateBoxToSendMons belongs to confirmed CRT completion, not screen
    /// callbacks. The menu owner invokes this before its field reload starts.
    pub(crate) fn commit_pc_exit(&self, game: &mut FireRedGame) {
        if self.entry_box.is_some_and(|entry| usize::from(entry) != game.pc_box_cursor) {
            game.set_flag_value("FLAG_SHOWN_BOX_WAS_FULL_MESSAGE", false);
            game.vars.set("VAR_PC_BOX_TO_SEND_MON", game.pc_box_cursor as u16);
        }
    }

    pub(super) fn roundtrip_fade(&mut self, screen: Screen, state: u8, game: &FireRedGame) {
        if state == 0 {
            if screen == Screen::Summary {
                self.owner_name = game.player_name.clone();
                self.owner_id = game.trainer_id;
            }
            // The sole carried Mon remains in held through SaveMovingMon;
            // the screen cache is never another persisted owner.
            self.roundtrip_slot = None;
            self.item_fade = Some(crate::fade::PaletteFade::begin(
                0, 0, 16, crate::fade::FadeColor::Black, self.palette_obj_first));
            self.task = match (screen, self.option) {
                (Screen::Summary, _) => Task::Summary(1),
                (Screen::Naming, 3) => Task::ItemNameFade(1),
                (Screen::Naming, _) => Task::Name(1),
            };
        } else {
            let fade = self.item_fade.as_mut().expect("screen fade state0 initializes owner");
            fade.tick();
            if !fade.active() {
                self.palette_obj_first = fade.next_is_bg() == false;
                self.task = if screen == Screen::Naming && self.option == 3 {
                    Task::ItemNameChange
                } else { Task::ScreenChange(screen) };
            }
        }
    }

    fn free_roundtrip_graphics(&mut self) {
        if self.option == 3 { self.free_item_graphics(); }
        else { self.graphics = None; self.clear(); }
        self.chooser = None;
        self.wallpaper = None;
        self.box_scroll = None;
        self.group = None;
        self.group_display = None;
        self.deposit_display = None;
        self.release_display = None;
        self.release = None;
        self.release_snapshot = None;
        self.release_last_affine = None;
        self.shift_motion = None;
        self.party_compaction = None;
    }

    pub(super) fn change_pc_screen(&mut self, screen: Screen, game: &FireRedGame) {
        self.free_roundtrip_graphics();
        match screen {
            Screen::Naming => {
                self.naming = Some(Box::new(naming_screen::NamingScreen::new_box(
                    &game.pc_boxes[game.pc_box_cursor].name)));
                self.task = Task::Name(2);
            }
            Screen::Summary => {
                self.summary = crate::storage_summary::PcSummary::new(
                    self.cursor.area(), self.cursor.slot(), self.held.as_ref(),
                    &game.party, &game.pc_boxes, game.pc_box_cursor,
                    game.text_speed, game.battle_anim).map(Box::new);
                self.task = if self.summary.is_some() { Task::Summary(18) } else { Task::ScreenReturn };
            }
        }
    }

    pub(super) fn tick_pc_naming(&mut self, input: &InputState, game: &mut FireRedGame) {
        let naming = self.naming.as_mut().unwrap();
        let result = naming.tick(input, &mut game.sfx);
        if let Some(name) = result.commit { game.pc_boxes[game.pc_box_cursor].name = name; }
        if result.returned {
            self.naming = None;
            self.task = Task::ScreenReturn;
        } else {
            // Retain the old debug-ready marker only when real input is ready.
            self.task = Task::Name(if naming.input_ready() { 18 } else { 2 });
        }
    }

    pub(super) fn tick_pc_summary(&mut self, input: &InputState, game: &mut FireRedGame) {
        let summary = self.summary.as_mut().unwrap();
        if !summary.tick(input, &mut game.party, &mut game.pc_boxes,
                         self.held.as_mut(), &mut game.sfx) {
            self.roundtrip_slot = Some(summary.returned_slot());
            self.summary = None;
            self.task = Task::ScreenReturn;
        }
    }

    pub(super) fn tick_roundtrip_return(&mut self, game: &mut FireRedGame) {
        if self.task == Task::ScreenReturn {
            // CB2_ReturnToPokeStorage allocates/schedules; Init state0 belongs
            // to the following complete CB2_PokeStorage callback.
            self.task = if self.option == 3 { Task::ItemReopen(0,0) } else { Task::Reopen(0,0) };
            return;
        }
        self.tick_shared_reopen(game);
    }

    pub(super) fn tick_shared_reopen(&mut self, game: &mut FireRedGame) {
        let item_variant = matches!(self.task, Task::ItemReopen(..) | Task::ItemReshow(..));
        let reopen = |s,b| if item_variant { Task::ItemReopen(s,b) } else { Task::Reopen(s,b) };
        let reshow = |s| if item_variant { Task::ItemReshow(s) } else { Task::Reshow(s) };
        match self.task {
            Task::ItemReopen(state, box_state) | Task::Reopen(state, box_state) => {
                match state {
                    0 => {
                        crate::game::set_key_repeat_start_delay(20);
                        if let Some(slot) = self.roundtrip_slot.take() {
                            self.cursor.restore_position(self.cursor.area(), slot, self.held.is_some());
                        }
                        // GiveChosenBagItem writes before RemoveBagItem and
                        // deliberately ignores its boolean return.
                        if self.option == 3 && self.item_chosen_bag != 0 {
                            self.commit_chosen_pc_bag_item(game);
                        }
                        self.item_fade = None;
                        self.palette_obj_first = false;
                        self.hand_y2 = 0;
                        self.hand_age = 0;
                        self.hand_started = false;
                        self.previous_animation = 0;
                        self.display_mosaic = 0;
                    }
                    4 => {
                        let (area,slot) = (self.cursor.area(),self.cursor.slot());
                        self.cursor.restore_on_reopen(area,slot,self.held.is_some());
                        self.held_priority = if area == Area::Box { 2 } else { 1 };
                        self.hand_age = 0;
                        self.hand_started = false;
                        self.previous_animation = self.cursor.animation();
                        self.party_steps = if self.party_steps == 0 { 0 } else { 20 };
                        self.update_party_colors();
                        if self.option == 3 { self.refresh_item_display(game); }
                    }
                    9 => {
                        // The original priority2 Task_InitBox's five service
                        // states execute before priority3's wait predicate.
                        if box_state == 3 { self.initialize_box_graphics(game.pc_box_cursor,&game.pc_boxes); }
                        if box_state < 4 {
                            self.task = reopen(9,box_state+1);
                            self.animate_loading();
                            if let Some(graphics) = &mut self.graphics { graphics.animate(); }
                            return;
                        }
                        if self.option == 3 {
                            self.items = Some(Box::new(ItemIcons::new(true)));
                            self.initialize_items(game);
                            if self.item_saved_hand != 0 {
                                self.items.as_mut().unwrap().init_in_cursor(self.item_saved_hand);
                                self.cursor.set_animation(3);
                                self.hand_age=0;
                                self.previous_animation=3;
                            }
                        }
                    }
                    10 => {
                        // BlendPalettes at this point is direct black and
                        // inactive; the separate Reshow task begins the fade.
                        self.item_fade=None;
                        self.task=reshow(0);
                        self.animate_loading();
                        return;
                    }
                    _ => {}
                }
                self.task=reopen(state+1,0);
            }
            Task::ItemReshow(0) | Task::Reshow(0) => {
                self.item_fade=Some(crate::fade::PaletteFade::begin(
                    -1,16,0,crate::fade::FadeColor::Black,false));
                self.task=reshow(1);
            }
            Task::ItemReshow(_) | Task::Reshow(_) => {
                let fade=self.item_fade.as_mut().unwrap();
                fade.tick();
                if !fade.active() { self.main(); }
            }
            _ => unreachable!(),
        }
        if !matches!(self.task,Task::ItemReopen(1..=4,_) | Task::Reopen(1..=4,_)) {
            self.animate_loading();
        }
        if let Some(graphics)=&mut self.graphics { graphics.animate(); }
    }
}
