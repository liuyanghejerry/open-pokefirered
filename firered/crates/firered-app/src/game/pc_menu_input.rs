//! PC menu input and task progression.
use super::*;

impl PcMenu {
    /// Returns false when the player closes the terminal.
    pub(super) fn update(&mut self, input: &InputState, game: &mut FireRedGame) -> bool {
        if game.hall_of_fame_pc.is_some() || game.hall_of_fame_pc_pending { return true; }
        if self.kind == PcKind::Bedroom && self.page == 0 && self.msgs.is_empty()
            && game.native_mailbox.is_none() {
            game.begin_native_player_pc(self.nested);
            return true;
        }
        if self.hof_return_wait && (input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B)) {
            game.sfx.play(firered_data::sfx::SE_SELECT);
            game.vars.set("VAR_RESULT", if input.is_just_pressed(GbButton::A) { self.cursor as u16 } else { 127 });
            game.hall_of_fame_pc_resume_choice = Some(if input.is_just_pressed(GbButton::A) { self.cursor as u16 } else { u16::MAX });
            return true;
        }
        self.frame = self.frame.wrapping_add(1);
        // The storage page runs the ROM's own per-frame clock `CB2_PokeStorage`
        // keeps (`ScrollBackground` + `AnimateSprites`): it starts the moment
        // the page's palettes swap in (`Page1` below), which is where the ROM
        // initializes the storage screen (M886).
        if self.page == 1 {
            if self.storage.as_ref().is_some_and(|s| s.resets_item_bg_coords()) {
                self.storage_frame = 0;
            }
        }
        if self.page == 1 && self.storage.as_ref().is_none_or(|s| s.owns_storage_callback()) {
            self.storage_frame = self.storage_frame.wrapping_add(1);
        }
        // The turn-on owns the screen until it lands: the ROM's storage tasks
        // take no input while they are loading (`Task_InitPokeStorage`'s
        // states through `Task_PCScreenEffect_TurnOn`).
        if let Some(enter) = self.enter {
            if self.page == 1 {
                if let Some(storage) = &mut self.storage {storage.animate_loading();}
            }
            self.enter = match enter {
                PcEnter::FadeOut(n) => {
                    if n + 1 >= PC_FADE_OUT_FRAMES {
                        Some(PcEnter::Load(0))
                    } else {
                        Some(PcEnter::FadeOut(n + 1))
                    }
                }
                PcEnter::Load(n) => {
                    if n + 1 >= PC_LOAD_FRAMES {
                        // The storage screen takes over here: its palettes swap
                        // under the sweep's first (black) frame — and the
                        // screen's own clock starts with them (M886).
                        self.page = 1;
                        self.storage_frame = 0;
                        // Task_InitPokeStorage state3 calls InitStartingPosData
                        // on a fresh entry. Summary/name reopening reuses the
                        // current runtime and never takes this loader route.
                        game.pc_deposit_box = 0;
                        self.storage = (self.box_option < 4).then(|| {
                            let mut storage = crate::storage_core::StorageRuntime::new(
                                self.box_option as u8, game.party.len());
                            storage.initialize_box_graphics(game.pc_box_cursor, &game.pc_boxes);
                            storage.initialize_items(game);
                            Box::new(storage)
                        });
                        Some(PcEnter::Crt(0))
                    } else {
                        Some(PcEnter::Load(n + 1))
                    }
                }
                PcEnter::Crt(k) => {
                    if k + 1 >= PC_CRT_FRAMES {
                        None
                    } else {
                        Some(PcEnter::Crt(k + 1))
                    }
                }
            };
            return true;
        }
        // The turn-off owns the screen the same way.
        if let Some(exit) = self.exit {
            self.exit = match exit {
                PcExit::TurnOffV(n) => {
                    if n + 1 >= PC_TURN_OFF_V_FRAMES {
                        Some(PcExit::TurnOffH(0))
                    } else {
                        Some(PcExit::TurnOffV(n + 1))
                    }
                }
                PcExit::TurnOffH(n) => {
                    if n + 1 >= PC_TURN_OFF_H_FRAMES {
                        if let Some(storage) = self.storage.as_deref() {
                            storage.commit_pc_exit(game);
                        }
                        Some(PcExit::Load(0))
                    } else {
                        Some(PcExit::TurnOffH(n + 1))
                    }
                }
                PcExit::Load(n) => {
                    if n + 1 >= PC_EXIT_LOAD_FRAMES {
                        // `FieldTask_ReturnToPcMenu`: back to the root menu,
                        // its cursor still on the entry that was left
                        // (`sPreviousBoxOption`, M890 — the bedroom menu's
                        // stand-in has no such row to come back to and keeps
                        // opening on its first).
                        self.page = 0;
                        self.storage = None;
                        self.cursor = if self.kind == PcKind::Field {
                            self.box_option
                        } else {
                            0
                        };
                        Some(PcExit::Fade(0))
                    } else {
                        Some(PcExit::Load(n + 1))
                    }
                }
                PcExit::Fade(n) => {
                    if n + 1 >= PC_EXIT_FADE_FRAMES {
                        None
                    } else {
                        Some(PcExit::Fade(n + 1))
                    }
                }
            };
            return true;
        }
        // `Task_OnBPressed`: the YES/NO comes before anything moves.
        if let Some(row) = self.leaving {
            if input.is_just_pressed(GbButton::Up) || input.is_just_pressed(GbButton::Down) {
                self.leaving = Some(1 - row);
                game.sfx.play(firered_data::sfx::SE_SELECT);
            }
            if input.is_just_pressed(GbButton::B) || input.is_just_pressed(GbButton::A) {
                let leave = if input.is_just_pressed(GbButton::B) { false } else { row == 1 };
                self.leaving = None;
                if leave {
                    // `SE_PC_OFF` and the CRT turn-off
                    // (pokemon_storage_system_tasks.c:1965).
                    game.sfx.play(firered_data::sfx::SE_PC_OFF);
                    self.exit = Some(PcExit::TurnOffV(0));
                }
            }
            return true;
        }
        match self.page {
            0 if self.kind == PcKind::Field && !self.msgs.is_empty() => {
                // `Std_MsgboxDefault`'s `waitbuttonpress` →
                // `WaitForAorBPress` (src/scrcmd.c:1313-1318): **A or B** ends
                // the page, and the script's next beat runs — which is what
                // `msg_after` holds.
                if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                    self.msgs.remove(0);
                    if self.msgs.is_empty() {
                        self.run_msg_after();
                    }
                }
            }
            0 if self.kind == PcKind::Field && self.selecting => {
                // `CreatePCMenuWindow`'s own input: `CreateMCMenuInputHandlerTask`
                // (src/script_menu.c:787-843) over `Menu_ProcessInput`, whose
                // **wrap-around is the row count** (`tWrapAround = count > 3`),
                // A hands the row back in `VAR_RESULT` and B is
                // `SCR_MENU_CANCEL` — which `EventScript_ChoosePCMenu` sends to
                // the same `EventScript_TurnOffPC` the LOG OFF row does.
                let rows = pc_selector_rows(game);
                let wrap = rows.len() > 3;
                if input.is_just_pressed(GbButton::Up) && (wrap || self.cursor > 0) {
                    self.cursor = if self.cursor == 0 {
                        rows.len() - 1
                    } else {
                        self.cursor - 1
                    };
                    game.sfx.play(firered_data::sfx::SE_SELECT);
                }
                if input.is_just_pressed(GbButton::Down) && (wrap || self.cursor + 1 < rows.len()) {
                    self.cursor = if self.cursor + 1 >= rows.len() {
                        0
                    } else {
                        self.cursor + 1
                    };
                    game.sfx.play(firered_data::sfx::SE_SELECT);
                }
                if input.is_just_pressed(GbButton::B) {
                    game.sfx.play(firered_data::sfx::SE_SELECT);
                    return false;
                }
                if input.is_just_pressed(GbButton::A) {
                    // `EventScript_ChoosePCMenu`'s switch, row for row: 0 is
                    // `EventScript_AccessPokemonStorage` (the storage system's
                    // root menu), 1 `EventScript_AccessPlayersPC` (the player
                    // PC's own menu — the port's M883 stand-in), 2 PROF.
                    // OAK's PC and 3 the HALL OF FAME, and the last row is
                    // `EventScript_TurnOffPC`.
                    if self.cursor + 1 == rows.len() {
                        game.sfx.play(firered_data::sfx::SE_SELECT);
                        return false;
                    }
                    // Both paths open with `playse SE_PC_LOGIN`
                    // (data/scripts/pc.inc:34, :50) and then a `msgbox` each —
                    // M891 put those pages back: the storage one is
                    // `Text_AccessedSomeoneSPC` / `Text_AccessedBillsPC`
                    // followed by `Text_OpenedPkmnStorage`, the player PC one
                    // `Text_AccessedPlayersPC`; only after the last
                    // `waitbuttonpress` does the matching `special` run.
                    match self.cursor {
                        0 => {
                            game.sfx.play(firered_data::sfx::SE_PC_LOGIN);
                            self.msgs.push(if game.has_flag("FLAG_SYS_NOT_SOMEONES_PC") {
                                "Accessed BILL's PC.".to_string()
                            } else {
                                "Accessed Someone's PC.".to_string()
                            });
                            self.msgs
                                .push("POKéMON Storage System opened.".to_string());
                            self.msg_after = PcAfter::StorageMenu;
                        }
                        1 => {
                            game.sfx.play(firered_data::sfx::SE_PC_LOGIN);
                            self.msgs.push(format!("Accessed {}'s PC.", game.player_name));
                            self.msg_after = PcAfter::PlayerPc;
                        }
                        3 if game.has_flag("FLAG_SYS_GAME_CLEAR") => {
                            game.sfx.play(firered_data::sfx::SE_SELECT);
                            game.vars.set("VAR_RESULT", 3);
                            // RunScriptContext precedes RunTasks: this menu's
                            // reply resumes AccessHallOfFame next callback.
                            game.hall_of_fame_pc_pending = true;
                        }
                        // PROF. OAK's PC remains a separate content task.
                        _ => {}
                    }
                }
            }
            0 if self.kind == PcKind::Field => {
                // `Task_PCMainMenu`'s `STATE_HANDLE_INPUT`
                // (pokemon_storage_system_menu.c:280-300): the two directions
                // **wrap** (`--tNextOption < 0` → `OPTIONS_COUNT - 1`,
                // `++tNextOption > OPTIONS_COUNT - 1` → 0), each move reprints
                // the message box with the new row's description, and the keys
                // are `JOY_NEW` — a plain press, no key repeat.
                if input.is_just_pressed(GbButton::Up) {
                    self.cursor = if self.cursor == 0 {
                        PC_MAIN_MENU.len() - 1
                    } else {
                        self.cursor - 1
                    };
                    game.sfx.play(firered_data::sfx::SE_SELECT);
                }
                if input.is_just_pressed(GbButton::Down) {
                    self.cursor = if self.cursor + 1 >= PC_MAIN_MENU.len() {
                        0
                    } else {
                        self.cursor + 1
                    };
                    game.sfx.play(firered_data::sfx::SE_SELECT);
                }
                if input.is_just_pressed(GbButton::B) {
                    // MENU_B_PRESSED: the storage system's own task ends and
                    // `EventScript_AccessPokemonStorage` runs on — which sends
                    // the script back to `EventScript_PCMainMenu`, i.e. the
                    // selector, not the field (M890).
                    game.sfx.play(firered_data::sfx::SE_SELECT);
                    self.selecting = true;
                    self.cursor = 0;
                }
                if input.is_just_pressed(GbButton::A) {
                    // `OPTION_EXIT` (SEE YA!) leaves the storage system too —
                    // and therefore also lands back on the selector.
                    if self.cursor == PC_MAIN_MENU.len() - 1 {
                        game.sfx.play(firered_data::sfx::SE_SELECT);
                        self.selecting = true;
                        self.cursor = 0;
                    } else {
                        // Every other row opens the storage screen.  The ROM
                        // has a screen of its own for each
                        // (`EnterPokeStorage(option)`: the withdraw view, the
                        // deposit view with the party column, the move view);
                        // this port's box page is M346's mixed stand-in, so all
                        // three land on it — the same page the POKéMON STORAGE
                        // row opened before M889.
                        self.enter = Some(PcEnter::FadeOut(0));
                        game.sfx.play(firered_data::sfx::SE_PC_LOGIN);
                        // `ResetForPokeStorage` pokes the global itself
                        // (`gKeyRepeatStartDelay = 20`,
                        // pokemon_storage_system_tasks.c:469) and never
                        // restores it — so the boxes repeat at 20 frames
                        // for the rest of the session, exactly like the
                        // naming screen's 16.
                        set_key_repeat_start_delay(20);
                        // `CB2_ExitPokeStorage` records this row
                        // (`sPreviousBoxOption = GetCurrentBoxOption()`) for
                        // `FieldTask_ReturnToPcMenu` to hand back.
                        self.box_option = self.cursor;
                        self.cursor = 0;
                    }
                }
            }
            0 => {
                // BedroomPC and PlayerPC share the original three actions.
                if !self.msgs.is_empty() {
                    if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                        self.msgs.remove(0);
                    }
                    return true;
                }
                if joy_rept(GbButton::Up) && self.cursor > 0 {
                    self.cursor -= 1;
                    game.sfx.play(firered_data::sfx::SE_SELECT);
                }
                if joy_rept(GbButton::Down) && self.cursor < 2 {
                    self.cursor += 1;
                    game.sfx.play(firered_data::sfx::SE_SELECT);
                }
                if input.is_just_pressed(GbButton::B)
                    || (input.is_just_pressed(GbButton::A) && self.cursor == 2) {
                    game.sfx.play(firered_data::sfx::SE_SELECT);
                    return self.back_to_selector();
                }
                if input.is_just_pressed(GbButton::A) {
                    game.sfx.play(firered_data::sfx::SE_SELECT);
                    match self.cursor {
                        0 => { self.page = 2; self.cursor = 0; }
                        // Stored mailbox messages are not modeled yet. The
                        // empty mailbox follows Task_PlayerPcMailbox.
                        1 => self.msgs.push("There's no MAIL here.".into()),
                        _ => {}
                    }
                }
            }
            1 => {
                if let Some(storage) = &mut self.storage {
                    let repeated = repeated_keys();
                    if storage.tick(input, repeated, game) {
                        self.exit = Some(PcExit::TurnOffV(0));
                    }
                    return true;
                }
                let party_len = game.party.len();
                // The naming keyboard is modal while open (M349).
                if self.renaming.is_some() {
                    let confirmed =
                        self.renaming.as_mut().unwrap().update_with_sound(input,&mut game.sfx).is_some();
                    if confirmed {
                        let entry = self.renaming.as_ref().unwrap();
                        let typed = entry.confirmed_name(&game.pc_boxes[game.pc_box_cursor].name);
                        if entry.name.chars().any(|ch| ch != ' ') {
                            game.pc_boxes[game.pc_box_cursor].name = typed.clone();
                            self.message = format!("The box was named {typed}!");
                        }
                        self.renaming = None;
                    }
                    return true;
                }
                // START toggles the summary panel (decomp INFO); RELEASE
                // lives inside it — gone for good, the dex record stays.
                if input.is_just_pressed(GbButton::Start) {
                    self.summary = !self.summary;
                }
                if self.summary {
                    if input.is_just_pressed(GbButton::B) {
                        self.summary = false;
                    }
                    if input.is_just_pressed(GbButton::Select)
                        && self.cursor >= party_len
                        && game.pc_boxes[game.pc_box_cursor].get_slot(self.cursor - party_len).is_some()
                    {
                        let idx = self.cursor - party_len;
                        let species = game.pc_boxes[game.pc_box_cursor].get_slot(idx).unwrap()
                            .display_name()
                            .to_string();
                        game.pc_boxes[game.pc_box_cursor].remove_slot(idx);
                        self.message =
                            format!("{species} was released!\nBye-bye, {species}!");
                        self.summary = false;
                    }
                    return true;
                }
                // SELECT opens the free-text naming keyboard (M349),
                // pre-filled with the current box name.
        if input.is_just_pressed(GbButton::Select) {
                    self.renaming = Some(NameEntry::new_box(
                        &game.pc_boxes[game.pc_box_cursor].name,
                    ));
                }
                // Grid navigation (M347): the party rows form a 2x3 block,
                // box slots a 6x5 grid; Left/Right on the grid's outer
                // edges switch boxes (decomp ChooseBoxMenu edge moves).
                if joy_rept(GbButton::Up) || joy_rept(GbButton::Down) {
                    let down = joy_rept(GbButton::Down);
                    if self.cursor < party_len {
                        if down && self.cursor + 2 < party_len {
                            self.cursor += 2;
                        } else if !down && self.cursor >= 2 {
                            self.cursor -= 2;
                        }
                    } else {
                        let idx = self.cursor - party_len;
                        if down && idx / 6 < 4 {
                            self.cursor += 6;
                        } else if !down && idx >= 6 {
                            self.cursor -= 6;
                        }
                    }
                }
                if joy_rept(GbButton::Left) || joy_rept(GbButton::Right) {
                    let right = joy_rept(GbButton::Right);
                    if self.cursor < party_len {
                        if right && self.cursor % 2 == 0 && self.cursor + 1 < party_len {
                            self.cursor += 1;
                        } else if !right && self.cursor % 2 == 1 {
                            self.cursor -= 1;
                        }
                    } else {
                        let col = (self.cursor - party_len) % 6;
                        if right {
                            if col < 5 {
                                self.cursor += 1;
                            } else {
                                game.pc_box_cursor =
                                    (game.pc_box_cursor + 1) % game.pc_boxes.len();
                            }
                        } else if col > 0 {
                            self.cursor -= 1;
                        } else {
                            game.pc_box_cursor = (game.pc_box_cursor + game.pc_boxes.len() - 1)
                                % game.pc_boxes.len();
                        }
                    }
                }
                if input.is_just_pressed(GbButton::B) {
                    // `Task_OnBPressed` asks first — YES keeps the boxes up,
                    // NO runs the turn-off (M654).
                    self.leaving = Some(0);
                    game.sfx.play(firered_data::sfx::SE_SELECT);
                }
                if input.is_just_pressed(GbButton::A) {
                    if self.cursor < party_len {
                        if game.party.len() <= 1 {
                            self.message = "You can't box your last POKéMON!".into();
                        } else if game.pc_boxes[game.pc_box_cursor].mons.len()
                            >= firered_data::save::PC_BOX_CAPACITY
                        {
                            self.message = format!(
                                "{} is full!",
                                game.pc_boxes[game.pc_box_cursor].name
                            );
                        } else {
                            let mon = game.party.remove(self.cursor);
                            self.message = format!("Deposited {}!", mon.display_name());
                            let slot = game.pc_boxes[game.pc_box_cursor].first_free_slot().unwrap();
                            game.pc_boxes[game.pc_box_cursor].insert_slot(slot, mon).unwrap();
                        }
                    } else {
                        let idx = self.cursor - party_len;
                        if game.pc_boxes[game.pc_box_cursor].get_slot(idx).is_some() {
                            if game.party.len() >= 6 {
                                self.message = "Your party is full!".into();
                            } else {
                                let mon = game.pc_boxes[game.pc_box_cursor].remove_slot(idx).unwrap();
                                self.message = format!("Withdrawn {}!", mon.display_name());
                                game.party.push(mon);
                            }
                        } else if game.party.len() <= 1 {
                            self.message = "You can't box your last POKéMON!".into();
                        } else {
                            // Empty slot: the box storage is compact, so
                            // the mon takes the next free spot.
                            let mon = game.party.remove(0);
                            self.message = format!("Deposited {}!", mon.display_name());
                            let slot = game.pc_boxes[game.pc_box_cursor].first_free_slot().unwrap();
                            game.pc_boxes[game.pc_box_cursor].insert_slot(slot, mon).unwrap();
                        }
                    }
                    self.clamp_cursor(
                        party_len + firered_data::save::PC_BOX_CAPACITY,
                    );
                }
            }
            2 => {
                // The ROM's ITEM STORAGE submenu (`sMenuActions_ItemPc`):
                // WITHDRAW ITEM / DEPOSIT ITEM, each with its own one-line
                // description (`Task_PlayerPcItemStorage`).
                if joy_rept(GbButton::Up) && self.cursor > 0 {
                    self.cursor -= 1;
                }
                if joy_rept(GbButton::Down) && self.cursor < 2 {
                    self.cursor += 1;
                }
                if input.is_just_pressed(GbButton::B)
                    || (input.is_just_pressed(GbButton::A) && self.cursor == 2) {
                    self.page = 0;
                    self.cursor = 0;
                } else if input.is_just_pressed(GbButton::A) {
                    if self.cursor == 0 && game.pc_items.slots.is_empty() {
                        // `Task_PlayerPcWithdrawItem` (`src/player_pc.c:352-368`):
                        // `CountItemsInPC() == 0` stays on the submenu and prints
                        // `gText_ThereAreNoItems` without opening `ItemPc_Init`.
                        self.message = "There are no items.".into();
                    } else {
                        self.page = if self.cursor == 0 { 3 } else { 4 };
                        self.cursor = 0;
                        self.message.clear();
                    }
                }
            }
            3 | 4 => {
                // The item screens: page 3 withdraws from the PC (and hands the
                // item to a party member), page 4 stores bag items in the PC.
                let from_pc = self.page == 3;
                // The quantity prompt rides over the list
                // (`AdjustQuantityAccordingToDPadInput`: up/down ±1 with
                // wrap-around, right +10, left -10).
                if let Some((name, max, qty)) = self.quantity.clone() {
                    let dir = if input.is_just_pressed(GbButton::Up) {
                        Some(Direction::Up)
                    } else if input.is_just_pressed(GbButton::Down) {
                        Some(Direction::Down)
                    } else if input.is_just_pressed(GbButton::Right) {
                        Some(Direction::Right)
                    } else if input.is_just_pressed(GbButton::Left) {
                        Some(Direction::Left)
                    } else {
                        None
                    };
                    if let Some(d) = dir {
                        self.quantity = Some((name, max, crate::battle::adjust_quantity(qty, max, d)));
                    } else if input.is_just_pressed(GbButton::B) {
                        self.quantity = None;
                    } else if input.is_just_pressed(GbButton::A) {
                        // Move `qty` of the stack across.
                        for _ in 0..qty {
                            if from_pc {
                                if !game.add_bag_item(&name, 1) {
                                    self.message = "There is no more\nroom in the BAG.".into();
                                    self.quantity = None;
                                    return true;
                                }
                                game.pc_items.take(&name);
                            } else {
                                if !game.pc_items.add(&name, 1) {
                                    self.message = "There's no room to\nstore items.".into();
                                    self.quantity = None;
                                    return true;
                                }
                                game.bag.take(&name);
                            }
                        }
                        let item_id = item_id_of(&game.items, &name);
                        if item_id != 0 {
                            game.record_quest_log_event(if from_pc { 29 } else { 28 }, &item_id.to_le_bytes());
                        }
                        let shown = firered_data::ItemDb::shared().display_name(&name);
                        self.message = if from_pc {
                            format!("Withdrawn {shown}!")
                        } else {
                            format!("Stored {shown} in the PC.")
                        };
                        self.quantity = None;
                    }
                    return true;
                }
                let rows = if from_pc {
                    game.pc_items.slots.clone()
                } else {
                    game.bag.slots.clone()
                };
                if self.submenu.is_some() {
                    // The WITHDRAW / GIVE / CANCEL submenu (`sItemPcSubmenu
                    // Options`) rides over the list.
                    let pick = self.cursor;
                    if input.is_just_pressed(GbButton::Up) {
                        self.submenu = Some((self.submenu.unwrap() + 2) % 3);
                    }
                    if input.is_just_pressed(GbButton::Down) {
                        self.submenu = Some((self.submenu.unwrap() + 1) % 3);
                    }
                    if input.is_just_pressed(GbButton::B) {
                        self.submenu = None;
                    }
                    if input.is_just_pressed(GbButton::A) {
                        match self.submenu.unwrap() {
                            0 => {
                                // WITHDRAW: a single item moves at once, a
                                // bigger stack asks "Withdraw how many
                                // {ITEM}(s)?" first (`ItemPc_WithdrawMultiple
                                // InitWindow`).
                                if let Some((name, count)) = rows.get(pick).cloned() {
                                    if count <= 1 {
                                        // `AddBagItem` FALSE ->
                                        // gText_NoMoreRoomInBag (src/item_pc.c:
                                        // 903-912, src/strings.c:382).
                                        if !game.add_bag_item(&name, 1) {
                                            self.message = "There is no more\nroom in the BAG.".into();
                                            return true;
                                        }
                                        game.pc_items.take(&name);
                                        let item_id = item_id_of(&game.items, &name);
                                        if item_id != 0 {
                                            game.record_quest_log_event(29, &item_id.to_le_bytes());
                                        }
                                        let shown = firered_data::ItemDb::shared()
                                            .display_name(&name);
                                        self.message = format!("Withdrawn {shown}!");
                                    } else {
                                        self.quantity = Some((name, count as u16, 1));
                                    }
                                }
                                self.submenu = None;
                            }
                            1 => {
                                // GIVE: the item goes to a party member (the
                                // engine's own party page then carries it);
                                // an empty party is refused (`Task_ItemPcGive`).
                                if game.party.is_empty() {
                                    self.message = "There is no\nPOKéMON.".into();
                                } else if let Some((name, _)) = rows.get(pick).cloned() {
                                    self.give_item = Some(name);
                                    self.page = 5;
                                    self.cursor = 0;
                                }
                                self.submenu = None;
                            }
                            _ => self.submenu = None,
                        }
                    }
                    return true;
                }
                // The SELECT move mode (`Task_ItemPcMoveItemModeRun`): the
                // cursor walks the list with the swap line under it, A drops
                // the item at the new slot and B puts it back.
                if let Some(from) = self.move_mode {
                    if input.is_just_pressed(GbButton::Up) && self.cursor > 0 {
                        self.cursor -= 1;
                    }
                    if input.is_just_pressed(GbButton::Down) && self.cursor < rows.len() {
                        self.cursor += 1;
                    }
                    if input.is_just_pressed(GbButton::A)
                        || input.is_just_pressed(GbButton::Select)
                    {
                        // `ItemPc_InsertItemIntoNewSlot`: dropping the item on
                        // its own slot (or the one below) just puts it back.
                        let to = self.cursor;
                        self.move_mode = None;
                        if to != from && to + 1 != from {
                            if from_pc {
                                Self::move_slot(&mut game.pc_items, from, to);
                            } else {
                                Self::move_slot(&mut game.bag, from, to);
                            }
                        }
                        self.message.clear();
                    } else if input.is_just_pressed(GbButton::B) {
                        // `ItemPc_MoveItemModeCancel`.
                        self.move_mode = None;
                        self.message.clear();
                    }
                    return true;
                }
                if input.is_just_pressed(GbButton::Up) && self.cursor > 0 {
                    self.cursor -= 1;
                    self.message.clear();
                }
                // …down to the trailing CANCEL row (`Task_ItemPcMain`'s
                // `case -2`).
                if input.is_just_pressed(GbButton::Down) && self.cursor < rows.len() {
                    self.cursor += 1;
                    self.message.clear();
                }
                // SELECT on a real row picks it up (`if (scroll + row !=
                // nItems)` — the CANCEL row has nothing to move).
                if input.is_just_pressed(GbButton::Select) && self.cursor < rows.len() {
                    self.move_mode = Some(self.cursor);
                    self.message.clear();
                }
                if input.is_just_pressed(GbButton::B) {
                    self.page = 2;
                    self.cursor = if from_pc { 0 } else { 1 };
                }
                if input.is_just_pressed(GbButton::A) {
                    if self.cursor == rows.len() {
                        // `case -2: ItemPc_SetInitializedFlag(FALSE)` — the
                        // item screen shuts down, back to the PC's own page.
                        self.page = 2;
                        self.cursor = if from_pc { 0 } else { 1 };
                    } else if from_pc {
                        if !rows.is_empty() {
                            self.submenu = Some(0);
                        }
                    } else if let Some((name, count)) = rows.get(self.cursor).cloned() {
                        let item_id = item_id_of(&game.items, &name);
                        let shown = firered_data::ItemDb::shared().display_name(&name);
                        if (121..=132).contains(&item_id) {
                            self.message = "MAIL can't be stored!".into();
                            return true;
                        }
                        if game.items.get(&name).is_some_and(|it| it.importance != 0) {
                            self.message = format!("The {shown}\ncan't be stored!");
                            return true;
                        }
                        // "Deposit how many {ITEM}(s)?" — single items move
                        // straight away.
                        if count <= 1 {
                            // `AddPCItem` FALSE -> gText_NoRoomToStoreItems
                            // (src/item_menu.c:2004-2019, the string at
                            // src/strings.c:184).
                            if !game.pc_items.add(&name, 1) {
                                self.message = "There's no room to\nstore items.".into();
                            } else {
                                game.bag.take(&name);
                                let item_id = item_id_of(&game.items, &name);
                                if item_id != 0 {
                                    game.record_quest_log_event(28, &item_id.to_le_bytes());
                                }
                                let shown = firered_data::ItemDb::shared().display_name(&name);
                                self.message = format!("Stored {shown} in the PC.");
                            }
                        } else {
                            self.quantity = Some((name, count as u16, 1));
                        }
                    }
                }
            }
            5 => {
                // GIVE's party page: A hands the held item to the cursor's
                // member (`Task_ItemPcGive` → the party menu).
                let party_len = game.party.len();
                if input.is_just_pressed(GbButton::B) {
                    self.page = 3;
                    self.give_item = None;
                    self.cursor = 0;
                }
                if input.is_just_pressed(GbButton::Up) && self.cursor > 0 {
                    self.cursor -= 1;
                }
                if input.is_just_pressed(GbButton::Down) && self.cursor + 1 < party_len {
                    self.cursor += 1;
                }
                if input.is_just_pressed(GbButton::A) {
                    if let Some(name) = self.give_item.clone() {
                        let slot = self.cursor.min(party_len - 1);
                        let old_item = game.party[slot].held_item.take();
                        if let Some(old) = &old_item {
                            game.add_bag_item(old, 1);
                        }
                        let new_id = item_id_of(&game.items, &name);
                        let sp_id = game.pokedex.native_species_id(game.party[slot].species_or_egg()).unwrap_or(0);
                        if new_id != 0 && sp_id != 0 {
                            let [n0, n1] = new_id.to_le_bytes();
                            let [s0, s1] = sp_id.to_le_bytes();
                            if let Some(old) = &old_item {
                                let [o0, o1] = item_id_of(&game.items, old).to_le_bytes();
                                game.record_quest_log_event(10, &[n0, n1, o0, o1, s0, s1]);
                            } else {
                                game.record_quest_log_event(7, &[n0, n1, s0, s1]);
                            }
                        }
                        game.party[slot].held_item = Some(name.clone());
                        game.pc_items.take(&name);
                        let shown = firered_data::ItemDb::shared().display_name(&name);
                        self.message = format!("Gave {shown} to {}.", game.party[slot].display_name());
                        self.give_item = None;
                        self.page = 3;
                        self.cursor = 0;
                    }
                }
            }
            _ => {}
        }
        true
    }

}
