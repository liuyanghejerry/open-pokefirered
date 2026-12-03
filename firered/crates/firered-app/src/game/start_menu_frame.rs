use super::*;

impl FireRedGame {
    /// Run the START menu and its child requests at the field callback's menu phase.
    /// The lock flags are CB1 entry snapshots; later tasks may already have unlocked.
    /// True means the menu consumed this frame, including its closing callback.
    pub(super) fn update_start_menu_frame(
        &mut self,
        input: &InputState,
        field_actions_were_locked: bool,
        field_movement_owned_input: bool,
    ) -> bool {
        // A field script can install this owner after the callback's entry
        // dispatch. Finish the field tail, but do not feed that same input to
        // the retained StartMenu; the next callback belongs to the chooser.
        if self.native_party_choose.is_some() || self.native_move_relearner.is_some() || self.native_move_deleter.is_some() || self.field_naming.is_some() {
            return true;
        }
        // Start menu takes input while open (below battle priority) — and only
        // while no message box is up: the ROM's boxes block menu input.
        if self.battle.is_none() && self.dialogue.is_none() {
            if self.pokedex_entry.as_ref().is_some_and(|fade| !fade.active()) {
                self.begin_pokedex_screen();
                return true;
            }
            if self.trainer_card_entry.as_ref().is_some_and(|fade| !fade.active()) {
                self.begin_trainer_card();
                return true;
            }
            if self.menu.is_some() {
                let dex_got = self.has_flag("FLAG_SYS_POKEDEX_GET");
                let card_input_locked = self.pokedex_entry.is_some() || self.pokedex_return_input_locked()
                    || self.trainer_card_entry.is_some() || self.trainer_card_return_input_locked();
                let need_fly = self.menu.as_ref().is_some_and(|m| {
                    matches!(m.state, crate::battle::MenuState::TownMap | crate::battle::MenuState::Bag)
                        || m.fly_unlocked.is_empty()
                });
                let refreshed_fly = need_fly.then(|| {
                    firered_data::region_map::fly_sections()
                        .filter(|s| firered_data::region_map::fly_unlocked(s.id, |flag| self.has_flag(flag)))
                        .map(|s| s.id.to_string())
                        .collect::<Vec<String>>()
                });
                let mut party_held_buf = [false; 6];
                let party_len = self.party.len().min(6);
                for (i, m) in self.party.iter().take(6).enumerate() {
                    party_held_buf[i] = m.held_item.is_some();
                }
                let party_refs: Vec<&firered_data::pokedex::Mon> = self.party.iter().collect();
                let menu = self.menu.as_mut().unwrap();
                if let Some(unlocked_fly) = refreshed_fly {
                    menu.fly_unlocked = unlocked_fly;
                }
                let keep = if card_input_locked {
                    true
                } else { menu.update_with_catalog(
                    &self.pokedex,
                    self.pokedex.preview_dex_entries().as_deref().unwrap_or(&self.dex_entries),
                    input,
                    &self.bag,
                    &self.items,
                    &self.dex_seen,
                    &self.dex_caught,
                    dex_got,
                    self.party.len(),
                    &party_held_buf[..party_len],
                    &party_refs,
                    self.registered_item.as_deref(),
                    self.got_bike,
                    &mut self.sfx,
                ) };
                if std::mem::take(&mut menu.pokedex_requested) {
                    if matches!(self.league_lighting, Some(LeagueLighting::Running { .. })) {
                        self.league_lighting = None;
                    }
                    self.pokedex_entry = Some(crate::fade::PaletteFade::begin(
                        0, 0, 16, crate::fade::FadeColor::Black, false));
                    self.pokedex_entry_visible = (0, 0);
                }
                if std::mem::take(&mut menu.trainer_card_requested) {
                    self.trainer_card_entry = Some(crate::fade::PaletteFade::begin(
                        0, 0, 16, crate::fade::FadeColor::Black, false));
                }
                if let Some(options) = menu.take_completed_options() {
                    self.button_mode = options.button_mode;
                    self.battle_style_set = options.battle_style_set;
                    self.sfx.set_sound_stereo(options.sound_stereo);
                }
                let request = menu.request.take();
                // OPTION page values are owned by the menu while it's open.
                self.text_speed = menu.text_speed;
                self.battle_anim = menu.battle_anim;
                if self.frame_type != menu.frame_type {
                    // The frame type moves every user window at once
                    // (`LoadBgTiles`/`LoadPalette` on selection,
                    // src/option_menu.c:379), so it goes to the drawers'
                    // global as soon as the row moves.
                    self.frame_type = menu.frame_type;
                    crate::battle::set_user_frame_type(self.frame_type);
                }
                if matches!(menu.menu_entry,Some(crate::battle::MenuEntry::FadeOut(crate::battle::EntryPage::Bag))){
                    menu.menu_entry=None;
                    self.begin_native_field_bag();
                    return true;
                }
                if !keep {
                    // `CloseStartMenu` (src/start_menu.c:1003-1006).
                    self.sfx.play(firered_data::sfx::SE_SELECT);
                    let action = menu.pending.take();
                    self.menu = None;
                    if let Some(a) = action {
                        match a {
                            crate::battle::MenuAction::MailboxReturn => {
                                self.native_mailbox_party_return();
                            }
                            // `FieldCallback_Surf` / `FieldCallback_Waterfall`
                            // (M849): the party page's exit fade has landed and
                            // the field's own effect takes the frame.
                            crate::battle::MenuAction::SurfEffect => {
                                self.surf_from_party();
                            }
                            crate::battle::MenuAction::DottedHoleCutEffect => {
                                self.start_dotted_hole_cut();
                            }
                            crate::battle::MenuAction::CutGrassEffect => {
                                self.start_cut_grass();
                            }
                            crate::battle::MenuAction::WaterfallEffect => {
                                // `FieldCallback_Waterfall` (src/party_menu.c:
                                // 4112-4115) starts `FLDEFF_USE_WATERFALL` —
                                // no text at all on this path.
                                self.start_waterfall_climb();
                            }
                            crate::battle::MenuAction::SafariRetire => {
                                // StartMenuSafariZoneRetireCallback closes
                                // the menu then runs the original prompt.
                                self.start_script("SafariZone_EventScript_RetirePrompt", None);
                            }
                            crate::battle::MenuAction::Save => {
                                // `StartMenuSaveCallback` → `Task_SaveDialog`
                                // (src/start_menu.c:709-723): the stats window
                                // goes up and the game asks first. The write
                                // itself waits for the answer.
                                self.save_dialog = Some(SaveDialog {
                                    stage: SaveStage::Ask,
                                    script_result: false,
                                    timer: 0,
                                    failed: false,
                                });
                                self.pending_choice = Some(ChoiceAction::SaveConfirm);
                                self.native_enable_text_speedup(); // PrintSaveTextWithFollowupFunc
                                self.dialogue = Some(Dialogue::with_choice(
                                    "Would you like to save the game?",
                                    &["YES", "NO"],
                                ));
                            }
                            crate::battle::MenuAction::Load => {
                                match self.save_slot.read() {
                                    Some(Ok(raw)) => match SaveState::from_json(&raw) {
                                        Ok(state) => self.load_save(&state),
                                        Err(e) => {
                                            self.notice = Some(format!("Load failed: {}", e));
                                        }
                                    },
                                    Some(Err(e)) => {
                                        self.notice = Some(format!("Load failed: {}", e));
                                    }
                                    None => {
                                        self.notice = Some("No save".to_string());
                                    }
                                }
                            }
                            crate::battle::MenuAction::ReadMail(_)
                            | crate::battle::MenuAction::BagUse(_)
                            | crate::battle::MenuAction::BagUseOn(_, _)
                            | crate::battle::MenuAction::FieldMove(_, _)
                            | crate::battle::MenuAction::BagToss(_, _)
                            | crate::battle::MenuAction::BagGive(_)
                            | crate::battle::MenuAction::BagRegister(_, _)
                            | crate::battle::MenuAction::BagGive(_)
                            | crate::battle::MenuAction::PartyTakeItem(_)
                            | crate::battle::MenuAction::PartyGiveItem(_, _)
                            | crate::battle::MenuAction::PartyOpenBag(_)
                            | crate::battle::MenuAction::MoveChosen(_, _)
                            | crate::battle::MenuAction::LearnMove(_, _)
                            | crate::battle::MenuAction::SkipLearn(_)
                            | crate::battle::MenuAction::SwapMoves(_, _, _)
                            | crate::battle::MenuAction::PartyPickChosen(_, _)
                            | crate::battle::MenuAction::DeleteMovePick(_)
                            | crate::battle::MenuAction::FlyTo(_) => {}
                            crate::battle::MenuAction::MoveChoiceCancelled => {
                                // The flow that opened the chooser decides:
                                // the MOVE MANIAC goes back to its party page.
                                if self.maniac_pick.is_some() {
                                    self.menu = None;
                                    self.pending_party_pick =
                                        Some(crate::battle::PartyPick::MoveManiac);
                                    self.dialogue = Some(Dialogue::new(
                                        "Which POKéMON needs tutoring?",
                                    ));
                                }
                            }
                            crate::battle::MenuAction::PartyMove(from, to) => {
                                self.switch_field_party_mons(from, to);
                            }
                        }
                    }
                } else {
                    // In-menu one-shot actions: the result lands on the
                    // menu's message line while the page stays open.
                    let msg = match request {
                        Some(crate::battle::MenuAction::PartyMove(from, to)) => {
                            // SwitchPartyMon exchanges the complete two Mons;
                            // all other slots stay in place. This is an action
                            // on the party page, not a field exit callback.
                            self.switch_field_party_mons(from, to);
                            None
                        }
                        Some(crate::battle::MenuAction::BagUse(i)) => {
                            // IteM TYPE_PARTY_MENU opens the mon chooser; every
                            // other item acts right away (`ItemUseCB_*`).
                            let needs_target = self
                                .bag
                                .slots
                                .get(i)
                                .map(|(n, _)| {
                                    crate::battle::StartMenu::item_needs_target(&self.items, n)
                                })
                                .unwrap_or(false);
                            if needs_target {
                                if let Some(m) = self.menu.as_mut() {
                                    m.target_bag_slot = Some(i);
                                    m.party_cursor = 0;
                                    m.state = crate::battle::MenuState::Party;
                                }
                                None
                            } else {
                                Some(self.use_bag_item_on(i, 0))
                            }
                        }
                        Some(crate::battle::MenuAction::BagToss(slot, qty)) => {
                            // `Task_WaitAB_RedrawAndReturnToBag`: the stack goes
                            // and the line clears.
                            if let Some((name, _)) = self.bag.slots.get(slot).cloned() {
                                for _ in 0..qty {
                                    self.bag.take(&name);
                                }
                            }
                            Some(String::new())
                        }
                        Some(crate::battle::MenuAction::BagRegister(slot, deselect)) => {
                            // `gSaveBlock1Ptr->registeredItem`.
                            self.registered_item = if deselect {
                                None
                            } else {
                                self.bag.slots.get(slot).map(|(n, _)| n.clone())
                            };
                            Some(String::new())
                        }
                        Some(crate::battle::MenuAction::BagGive(slot)) => {
                            // `ITEMMENUACTION_GIVE` → the party page's own give.
                            let name = self.bag.slots.get(slot).map(|(n, _)| n.clone());
                            if let Some(name) = name {
                                self.begin_native_bag_give(name, slot, input);
                            }
                            None
                        }
                        Some(crate::battle::MenuAction::BagUseOn(i, mon)) => {
                            Some(self.use_bag_item_on(i, mon))
                        }
                        Some(crate::battle::MenuAction::FieldMove(name, mon)) => {
                            // A refusal lands on the page itself (the action
                            // window is gone by the time the line prints) and
                            // waits for A or B; a move that runs closes the page
                            // and owns the field.
                            let msg = self.field_move_from_party(&name, mon);
                            if let (Some(text), Some(m)) = (msg.as_ref(), self.menu.as_mut()) {
                                m.show_party_refusal(text.clone());
                            }
                            None
                        }
                        Some(crate::battle::MenuAction::PartyTakeItem(mon)) => {
                            if self.party.get(mon).and_then(|member| member.held_item.as_deref())
                                .is_some_and(|item| firered_data::mail::index_of(item).is_some()) {
                                self.begin_native_party_mail_take(mon, input);
                                None
                            } else {
                                self.begin_native_party_item_take(mon,input);
                                None
                            }
                        }
                        Some(crate::battle::MenuAction::ReadMail(mon)) => {
                            // `CursorCB_Read`'s hand-over: the party page
                            // closes and `CB2_ReadHeldMail` opens the mon's
                            // own mail (the page comes back when it closes).
                            self.read_held_mail(mon);
                            None
                        }
                        Some(crate::battle::MenuAction::MailboxReturn) => {
                            self.native_mailbox_party_return();
                            None
                        }
                        Some(crate::battle::MenuAction::PartyGiveItem(mon, slot)) => {
                            self.begin_native_party_item_give(mon, slot, false, input);
                            None
                        }
                        Some(crate::battle::MenuAction::PartyOpenBag(mon)) => {
                            self.begin_native_party_select_bag(mon, input);
                            None
                        }
                        Some(crate::battle::MenuAction::PartyPickChosen(kind, mon)) => {
                            match kind {
                                crate::battle::PartyPick::MailboxGive(slot) => {
                                    self.native_mailbox_give_chosen(slot, mon, input);
                                    None
                                }
                                crate::battle::PartyPick::SizeRecord(hera) => {
                                    self.size_record_talk(hera, mon);
                                    None
                                }
                                crate::battle::PartyPick::MoveDeleter => {
                                    self.deleter_picked(mon)
                                }
                                crate::battle::PartyPick::NameRater => self.rater_picked(mon),
                                crate::battle::PartyPick::FieldMoveSoftBoiled(user) => {
                                    self.softboiled_picked(user, mon)
                                }
                                crate::battle::PartyPick::MoveManiac => {
                                    self.maniac_picked(mon)
                                }
                                crate::battle::PartyPick::ScriptTutor(tutor) => {
                                    self.script_tutor_pick(mon, tutor)
                                }
                                crate::battle::PartyPick::RegisteredUse(name, _slot) => {
                                    if mon != usize::MAX {
                                        let msg = self.use_bag_item_on_mon(&name, mon);
                                        if !msg.is_empty() {
                                            self.notice = Some(msg);
                                        }
                                    }
                                    self.menu = None;
                                    None
                                }
                                crate::battle::PartyPick::BagGive(_name, slot) => {
                                    if mon != usize::MAX {
                                        self.begin_native_party_item_give(mon, slot, true, input);
                                    } else if let Some(menu) = &mut self.menu {
                                        menu.state=crate::battle::MenuState::Bag;
                                        menu.party_pick=None;
                                        menu.message.clear();
                                        menu.begin_owned_return(crate::battle::EntryPage::Bag);
                                    }
                                    None
                                }
                                crate::battle::PartyPick::BerryGive(name, row) => {
                                    self.resume_native_pouch_give_pick(name, row, mon, input);
                                    None
                                }
                                crate::battle::PartyPick::BerryUse(name, row) => {
                                    if mon != usize::MAX {
                                        let msg = self.use_bag_item_on_mon(&name, mon);
                                        // `CB2_ReturnToBerryPouchMenu` →
                                        // `InitBerryPouch(BERRYPOUCH_NA, NULL, 0xFF)`:
                                        // back in the pouch, on the row it was left
                                        // on, with the use's line still up (and the
                                        // bag page waiting behind it, where the
                                        // pouch's own close hands the player).
                                        self.pouch = Some(PouchMenu::reopen_with_notice(
                                            row,
                                            &self.bag,
                                            &self.items,
                                            msg,
                                        ));
                                    } else {
                                        // B in the chooser (`Task_HandleChooseMonInput`'s
                                        // cancel) lands back in the pouch the same way.
                                        self.pouch = Some(PouchMenu::reopen(
                                            row,
                                            &self.bag,
                                            &self.items,
                                        ));
                                    }
                                    // The party page folds back into the bag.
                                    if let Some(m) = self.menu.as_mut() {
                                        m.state = crate::battle::MenuState::Bag;
                                        m.party_pick = None;
                                        m.message = String::new();
                                    }
                                    None
                                }
                            }
                        }
                        Some(crate::battle::MenuAction::DeleteMovePick(slot)) => {
                            self.deleter_answered(slot)
                        }
                        Some(crate::battle::MenuAction::SwapMoves(mon, a, b)) => {
                            if let Some(m) = self.party.get_mut(mon) {
                                // SwapMonMoveSlots: the moves and their own
                                // PP-Up bonuses follow the slots.
                                crate::summary_move_details::swap_move_slots(
                                    &mut m.moves, &mut m.pp_ups, a, b);
                            }
                            None
                        }
                        Some(crate::battle::MenuAction::LearnMove(mon, slot)) => {
                            if self.pending_maniac.is_some() {
                                // The MOVE MANIAC's own select-move answer.
                                self.maniac_learn(mon, Some(slot));
                                None
                            } else {
                                let msg = self.place_pending_learn(mon, Some(slot));
                                if self.pending_learns.is_empty() {
                                    self.menu = None;
                                    if self.pending_tutor_learn {
                                        // The tutor's lesson went through
                                        // (`Task_LearnNextMoveOrClosePartyMenu`
                                        // sets `gSpecialVar_Result = TRUE`).
                                        self.pending_tutor_learn = false;
                                        self.script_overlay = None;
                                        self.vars.set("VAR_RESULT", 1);
                                        self.notice=msg.clone();
                                    }
                                }
                                msg
                            }
                        }
                        Some(crate::battle::MenuAction::SkipLearn(mon)) => {
                            if self.pending_maniac.is_some() {
                                self.maniac_learn(mon, None);
                                None
                            } else {
                                self.advance_pending_learns();
                                if self.pending_learns.is_empty() {
                                    self.menu = None;
                                    if self.pending_tutor_learn {
                                        // Backing out of the replace prompt
                                        // answers FALSE (`Task_ReplaceMoveYesNo`
                                        // → `Task_ClosePartyMenuAfterText`).
                                        self.pending_tutor_learn = false;
                                        self.script_overlay = None;
                                        self.vars.set("VAR_RESULT", 0);
                                        self.notice=None;
                                    }
                                }
                                None
                            }
                        }
                        Some(crate::battle::MenuAction::MoveChoiceCancelled) => {
                            // An Ether/PP-Up backing out returns to the bag.
                            if self.maniac_pick.is_none() {
                                if let Some(menu) = self.menu.as_mut() {
                                    menu.move_ctx = None;
                                    menu.state = crate::battle::MenuState::Bag;
                                    menu.message = String::new();
                                }
                            }
                            None
                        }
                        Some(crate::battle::MenuAction::MoveChosen(mon, slot)) => {
                            // The MOVE MANIAC's own list routes its row to
                            // the summary's select-move page instead of the
                            // Ether/PP-Up slot pick.
                            if self.maniac_pick.is_some() {
                                self.maniac_choose(mon, slot);
                                None
                            } else {
                                match self.menu.as_ref().and_then(|m| m.move_ctx.clone()) {
                                Some((item, target)) => {
                                    let mut m = self.party[target].clone();
                                    let outcome = crate::bag_use::finish_move_choice(
                                        &item,
                                        &mut m,
                                        slot,
                                        &self.pokedex,
                                    );
                                    self.party[target] = m;
                                    let msg =
                                        self.handle_apply_outcome(&item, target, outcome);
                                    // The chooser closes back into the bag page.
                                    if let Some(menu) = self.menu.as_mut() {
                                        menu.move_ctx = None;
                                        menu.move_select = None;
                                        menu.state = crate::battle::MenuState::Bag;
                                    }
                                    Some(msg)
                                }
                                    // No chooser context: nothing to route.
                                    None => Some(String::new()),
                                }
                            }
                        }
                        Some(crate::battle::MenuAction::FlyTo(id)) => {
                            // Revalidate the live visit/region gates before the original
                            // field callback owns departure, map load and arrival.
                            let dest = firered_data::region_map::sections()
                                .iter()
                                .find(|sec| menu.fly_map_from_party && sec.id == id
                                    && menu.fly_unlocked.iter().any(|allowed| allowed==id)
                                    && menu.native_fly_map.as_ref().is_none_or(|m|crate::fly_map::region_of(id)==Some(m.region)))
                                .and_then(|sec| sec.fly);
                            if let Some((map, x, y)) = dest {
                                let slot = menu.native_fly_map.as_ref().map(|m|m.party_slot).unwrap_or(menu.party_cursor);
                                self.begin_fly(slot,map,x,y);
                                return true;
                            }
                            Some(format!("Can't fly to {}!", id))
                        }
                        _ => None,
                    };
                    if let (Some(msg), Some(m)) = (msg, self.menu.as_mut()) {
                        m.set_message(msg);
                    }
                }
                return true;
            }
            if !field_actions_were_locked && !field_movement_owned_input && input.is_just_pressed(GbButton::Start) && self.dialogue.is_none() {
                self.record_quest_log_field_trigger(0x04,Self::held_direction(input),true);
                self.sfx.play(firered_data::sfx::SE_WIN_OPEN);
                self.menu = Some(self.new_start_menu());
                // FLAG_OPENED_START_MENU: PalletTown's OnTransition arms the
                // sign lady's scene off this flag (PalletTown/scripts.inc:15-19),
                // and the ROM sets it right here — the first field frame with
                // the menu open (`FlagSet(FLAG_OPENED_START_MENU)`,
                // src/field_control_avatar.c:287, M719).
                self.start_menu_opened = true;
                self.set_flag("FLAG_OPENED_START_MENU");
                return true;
            }
        }

        false
    }
}
