//! Update for double battles.

use super::*;

impl DoubleBattle {

    /// One frame of menu/resolution input. Returns false when the session
    /// is Done and the game layer should close it out.
    pub fn update_ui(&mut self, dex: &Pokedex, chart: &TypeChart, input: &InputState) -> bool {
        if self.update_required_party(dex,input) {return true;}
        if let Some(flute) = &mut self.flute_script {
            let (done, audio) = flute.update(self.text_speed, input);
            self.pending_sfx.extend(audio);
            if let Some(text) = self.messages.first_mut() { *text = flute.text().to_string(); }
            if done {
                self.flute_script = None;
                self.remove_front_message();
                self.native_action_script_end(action_finished::Terminal::FinishAction);
                self.continue_messages();
            }
            return true;
        }

        if self.update_live_strike_with_chart(dex,chart,input) {return true;}
        if self.start_front_focus_event() { return true; }
        if self.update_focus_page(input) { return true; }
        self.start_front_learn_event();
        if self.move_learn.is_some() {return true;}
        if let Some(up_box)=&mut self.level_box {
            up_box.t=up_box.t.saturating_add(1);
            if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {self.page();}
            return true;
        }
        if let Some(page)=&mut self.learn_page {
            let per=match self.text_speed {0=>8,2=>1,_=>4};
            let (done,audio)=page.update(per,input,&mut self.learn_se_left);
            self.pending_sfx.extend(audio);
            if done {
                let learned=self.learn_events.iter().any(|(p,e)|*p==0 && matches!(e,LearnEvent::Text {learned:true,..}));
                if learned {
                    if let Some(index)=self.learned_recipient.take() {
                        if let Some(slot)=self.slot_party_index.iter().position(|i|*i==index) {
                            let battler=&mut self.player[slot];
                            if battler.choiced.as_ref().is_some_and(|name|!battler.mon.moves.iter().any(|m|&m.0==name)) {
                                battler.choiced=None;
                            }
                        }
                    }
                }
                self.page();
            }
            return true;
        }
        // The four boxes only start walking in once the send-out's lines are
        // through (the ROM's StartHealthboxSlideIn runs behind them).
        if !matches!(self.phase, DPhase::Intro) {
            self.box_entry_t = self.box_entry_t.saturating_add(1);
        }
        // The action menu's bounce runs while the battler is being commanded
        // (`EndBounceEffect` fires when the action is committed, i.e. when the
        // choose phase is left) and advances one `sDelta` a frame.
        if self.bounce_t.is_some() && !matches!(self.phase, DPhase::Choose { .. }) {
            self.bounce_t = None;
        }
        if let Some(t) = &mut self.bounce_t {
            *t = t.saturating_add(1);
        }
        // The party rows behind the two actives mirror their live battlers:
        // the party screen (switches, bag items) and the session's write-back
        // both read `player_party`, and it has to show the HP the bars do.
        for slot in 0..2 {
            self.store_battler(slot);
        }
        // The target cursor's blink runs while it is up (SpriteCB_BlinkVisible
        // toggles the sprite every 8 frames).
        if self.picking_target {
            self.target_t = self.target_t.saturating_add(1);
        }
        for t in self.sendout.iter_mut() {
            if let Some(v) = t {
                *t = Some(v.saturating_add(1));
            }
        }
        // The low-HP beep follows both player bars every frame.
        self.sync_low_hp_sound();
        // The released pair's second cry, once its throw is that old
        // (`Task_PlayCryWhenReleasedFromBall`'s wait-then-cry state).
        for side in 0..2 {
            if let Some(due) = self.pending_second_cry[side] {
                if self.sendout[side].is_some_and(|f| f >= due) {
                    self.pending_second_cry[side] = None;
                    self.queue_second_cries(side);
                }
            }
        }
        // The tray's own clock, then each side's fade once its throw starts
        // (PlayerHandleIntroTrainerBallThrow / OpponentHandleIntroTrainerBallThrow
        // both run `hidepartystatussummary` for the side that is throwing).
        if let Some(tray) = &mut self.party_tray {
            tray.t = tray.t.saturating_add(1);
            for (side, sendout) in self.sendout.iter().enumerate() {
                if sendout.is_some() {
                    tray.hide(side);
                }
            }
            if tray.finished() {
                self.party_tray = None;
            }
        }
        let a = input.is_just_pressed(GbButton::A);
        let b = input.is_just_pressed(GbButton::B);
        match self.phase {
            DPhase::Intro => {
                // The send-out pages itself (INTRO_PAGE_FRAMES a page); A
                // fast-forwards the box like a single battle's intro.
                self.intro_t += 1;
                if self.intro_t >= INTRO_PAGE_FRAMES || a {
                    self.intro_t = 0;
                    if self.advance_text_page() { return true; }
                    self.intro_page += 1;
                    // Page 1 is "Go! <mon> ..." (the player's balls) and page
                    // 2 the foes' first line (theirs).
                    if self.intro_page == 1 {
                        self.sendout[0] = Some(0);
                        self.queue_sendout_cries(0);
                    } else if self.intro_page == 2 {
                        self.sendout[1] = Some(0);
                        self.queue_sendout_cries(1);
                    }
                    if self.intro_page >= self.intro_pages {
                        // The send-out's own lines leave the queue (the last
                        // one stays in the box while the four boxes walk in);
                        // entry ability pages then own their separate stage
                        // before action selection is allowed.
                        self.intro_last = self
                            .messages
                            .get(self.intro_pages.saturating_sub(1))
                            .cloned();
                        self.messages.drain(0..self.intro_pages.min(self.messages.len()));
                        self.begin_initial_entry();
                    }
                }
                true
            }
            DPhase::Entry => { self.update_initial_entry(dex,input); true }
            DPhase::Done => {
                if a || b {
                    return false;
                }
                true
            }
            DPhase::Resolve => {
                if self.tick_move_animation() { return true; }
                if a || b {
                    self.page();
                }
                true
            }
            DPhase::Choose { slot } => {
                if let Some(page)=&mut self.move_selection_page {
                    let per=crate::game::text_speed_per_char(self.text_speed) as usize;
                    let (done,audio)=page.printer.update(per,input,&mut page.se_left);
                    self.pending_sfx.extend(audio);
                    if done {
                        let page=self.move_selection_page.take().unwrap();
                        if let Some(action)=page.struggle {
                            self.pending[slot]=Some(action);self.after_action(dex,chart,slot);
                        } else {self.action_list=false;}
                    }
                    return true;
                }
                if let Some(action)=self.player[slot].forced_action().cloned() {
                    self.pending[slot]=Some(action);self.after_action(dex,chart,slot);return true;
                }
                let moves = self.player[slot].mon.moves.clone();
                // The refusal line ("No! There's no running…") lives in the box
                // until the next input, like the ROM's printed message.
                if a || b
                    || input.is_just_pressed(GbButton::Up)
                    || input.is_just_pressed(GbButton::Down)
                    || input.is_just_pressed(GbButton::Left)
                    || input.is_just_pressed(GbButton::Right)
                {
                    if self.menu_msg.is_some() && self.advance_text_page() { return true; }
                    self.text_page = 0;
                    self.menu_msg = None;
                }
                if self.picking_target {
                    // Opening the target picker ends the commanded battler's
                    // own bounce (HandleInputChooseMove hands over with
                    // `EndBounceEffect(gActiveBattler, BOUNCE_HEALTHBOX)` and
                    // `…, BOUNCE_MON`, battle_controller_player.c:315-317); the
                    // B branch below starts it again.
                    self.bounce_t = None;
                    // The D-pad walks the four-cell target ring
                    // (HandleInputChooseTarget, battle_controller_player.c:319:
                    // up/left backwards, down/right forwards), skipping the
                    // commanded battler, an absent one and one that is down.
                    let name = self.pending_move.clone().unwrap_or_default();
                    if input.is_just_pressed(GbButton::Up)
                        || input.is_just_pressed(GbButton::Left)
                    {
                        self.target_step(dex, slot, &name, -1);
                    }
                    if input.is_just_pressed(GbButton::Down)
                        || input.is_just_pressed(GbButton::Right)
                    {
                        self.target_step(dex, slot, &name, 1);
                    }
                    if a {
                        let (t_side, t_slot) = self.target_pick();
                        let selected = self.pending_move_slot.take();
                        self.picking_target = false;
                        self.pending_move = None;
                        self.cursor = 0;
                        self.action_list = true;
                        self.choose_action_from_cell(dex, chart, slot, &name, t_side, t_slot, selected);
                    }
                    if b {
                        self.picking_target = false;
                        self.pending_move = None;
                        self.pending_move_slot = None;
                        // Back to the move list: the battler's own bounce
                        // restarts (the ROM's DoBounceEffect pair in the B
                        // branch, battle_controller_player.c:351-352).
                        self.bounce_t = Some(0);
                    }
                    return true;
                }
                if let Some((item, idx, cursor)) = self.pp_move.clone() {
                    // The move chooser rides on the item's party screen: UP/
                    // DOWN walk the mon's moves, A applies the item to that
                    // move (`SetSelectedMoveForPPItem`, party_menu.c:4618-
                    // 4626) and B steps back to "Use on which POKéMON?"
                    // (`ReturnToUseOnWhichMon`, :4628-4634).
                    self.item_t = self.item_t.saturating_add(1);
                    let len = self
                        .player_party
                        .get(idx)
                        .map(|m| m.moves.len())
                        .unwrap_or(0);
                    if input.is_just_pressed(GbButton::Up) && cursor > 0 {
                        self.pp_move = Some((item.clone(), idx, cursor - 1));
                    }
                    if input.is_just_pressed(GbButton::Down) && cursor + 1 < len {
                        self.pp_move = Some((item.clone(), idx, cursor + 1));
                    }
                    if b {
                        self.pp_move = None;
                        self.bench_msg = None;
                    }
                    if a {
                        self.apply_pp_item(dex, &item, idx, cursor);
                    }
                    return true;
                }
                if let Some(item) = self.item_picking.clone() {
                    // The item's party screen: same walk as the switch
                    // picker (PARTY_LAYOUT_DOUBLE), but A hands the item to
                    // the chosen member and B returns to the bag.
                    self.item_t = self.item_t.saturating_add(1);
                    let button = self.bench_button_handler(input);
                    let (a,b) = (button == 1, button == 2);
                    if a {
                        if self.cursor == BENCH_CANCEL {
                            self.item_picking = None;
                            self.cursor = 0;
                            self.bench_msg = None;
                        } else if let Some(&idx) = self.bench_order().get(self.cursor) {
                            self.give_item_to_party(dex, &item, idx);
                        }
                    }
                    if b {
                        self.item_picking = None;
                        self.cursor = 0;
                        self.bench_msg = None;
                    }
                    return true;
                }
                if let Some(mut state) = self.bag_state.take() {
                    // The bag page's own walk (pockets, rows and the A menu,
                    // which in battle offers USE alone): the ROM's own bag
                    // menu, `CB2_BagMenuFromBattle` (item_menu.c:350-353).
                    let items = dex.items();
                    let action = state.update(input, &self.bag, items);
                    self.bag_state = Some(state);
                    match action {
                        crate::battle::BattleBagAction::Use(name) => {
                            self.use_battle_item(dex, slot, &name);
                            if name == "POKE_FLUTE" && self.used_item.as_deref() == Some(&name) {
                                self.bag_state = None;
                                self.used_item = None;
                                self.commit_item_action(dex, chart, slot, &name);
                            }
                        }
                        crate::battle::BattleBagAction::Close => {
                            // Closing the bag: an item used inside it already
                            // spent this battler's action (the ROM commits
                            // B_ACTION_USE_ITEM when the bag hands its item id
                            // back, battle_main.c:3290-3306); an untouched bag
                            // just returns to the action menu.
                            self.bag_state = None;
                            if let Some(item) = self.used_item.take() {
                                self.commit_item_action(dex, chart, slot, &item);
                            }
                        }
                        crate::battle::BattleBagAction::None => {}
                    }
                    return true;
                }
                if self.bench_picking {
                    self.bench_t = self.bench_t.saturating_add(1);
                    // The party screen's cursor (UpdatePartySelectionDouble
                    // Layout): up/down walk the screen slots in order and skip
                    // empty ones, the ends reach the CANCEL button; left/right
                    // jump between the stacked actives and the rows.
                    let button = self.bench_button_handler(input);
                    let (a,b) = (button == 1, button == 2);
                    if a {
                        if self.cursor == BENCH_CANCEL {
                            self.bench_picking = false;
                            self.cursor = 0;
                            self.bench_msg = None;
                        } else if let Some(&idx) = self.bench_order().get(self.cursor) {
                            let mon = &self.player_party[idx];
                            let name = mon.display_name().to_string();
                            if mon.hp == 0 {
                                self.bench_msg =
                                    Some(format!("{name} has no energy\nleft to battle!"));
                            } else if self.cursor < 2 {
                                self.bench_msg = Some(format!("{name} is already\nin battle!"));
                            } else if mon.is_egg {
                                self.bench_msg = Some("An EGG can't battle!".into());
                            } else if self.pending[1 - slot]
                                .as_ref()
                                .is_some_and(|p| p.is_switch && p.target == idx)
                            {
                                self.bench_msg =
                                    Some(format!("{name} has already been\nselected."));
                            } else {
                                self.bench_msg = None;
                                self.choose_switch(dex, chart, slot, idx);
                            }
                        }
                    }
                    if b {
                        self.bench_picking = false;
                        self.cursor = 0;
                        self.bench_msg = None;
                    }
                    return true;
                }
                if self.action_list {
                    // HandleInputChooseAction: START is below A/B/D-pad.
                    // SwapHpBarsWithHpText only toggles ready player boxes.
                    let directional=[GbButton::Left,GbButton::Right,GbButton::Up,GbButton::Down].iter().any(|k|input.is_just_pressed(*k));
                    if !a && !b && !directional && input.is_just_pressed(GbButton::Start) {
                        for slot in 0..2 {if self.box_slide_dx(slot*2,false)==0 {
                            self.hp_numbers_no_bars[slot]=!self.hp_numbers_no_bars[slot];
                            self.refresh_native_hp_mode(slot);
                        }}
                        return true;
                    }
                    // FIGHT / BAG / POKéMON / RUN — the ROM's 2x2 grid.
                    // HandleInputChooseAction walks it by toggling the cursor's
                    // bit 0 (the column) on LEFT/RIGHT and bit 2 (the row) on
                    // UP/DOWN (battle_controller_player.c:246-300), so the four
                    // slots are FIGHT 0, BAG 1, POKéMON 2, RUN 3. Every
                    // accepted step plays the cursor cue (M686: the single
                    // battle's menu does the same).
                    let mut stepped = false;
                    if input.is_just_pressed(GbButton::Left) && self.cursor & 1 == 1 {
                        self.cursor -= 1;
                        stepped = true;
                    }
                    if input.is_just_pressed(GbButton::Right) && self.cursor & 1 == 0 {
                        self.cursor += 1;
                        stepped = true;
                    }
                    if input.is_just_pressed(GbButton::Up) && self.cursor >= 2 {
                        self.cursor -= 2;
                        stepped = true;
                    }
                    if input.is_just_pressed(GbButton::Down) && self.cursor < 2 {
                        self.cursor += 2;
                        stepped = true;
                    }
                    if stepped || a {
                        self.pending_sfx
                            .push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
                    } else if b
                        && slot == 1
                        && !self.native_absent[0]
                        && self.player[0].mon.hp > 0
                        && self.player[0].forced_action().is_none()
                    {
                        // HandleInputChooseAction (battle_controller_player.c:286-305):
                        // B on B_POSITION_PLAYER_RIGHT emits B_ACTION_CANCEL_PARTNER
                        // unless PLAYER_LEFT already used a non-ball item in the Bag.
                        if self.pending[0].as_ref().is_some_and(|act| act.is_item) {
                            return true;
                        }
                        self.pending[0] = None;
                        self.controller_move_slots[battler_index(Side::Player, 0)] = None;
                        self.phase = DPhase::Choose { slot: 0 };
                        self.action_list = true;
                        self.cursor = 0;
                        self.bounce_t = Some(0);
                        self.pending_sfx
                            .push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
                        return true;
                    }
                    if a {
                        match self.cursor {
                            0 => {
                                if self.all_moves_unusable(dex,Side::Player,slot) {
                                    let text=format!("{} has no\nmoves left!",self.player[slot].mon.display_name());
                                    let struggle=Some(self.struggle_action(Side::Player,slot));
                                    self.move_selection_page=Some(MoveSelectionPage::new(text,struggle,self.text_speed));
                                } else if let Some((name,_))=self.player[slot].encored.clone() {
                                    self.choose_action(dex,chart,slot,&name,0);
                                } else {self.action_list = false;self.cursor = 0;}
                            }
                            // BAG: `PlayerHandleChooseItem` hands the action
                            // off to the bag menu (battle_controller_player.c:
                            // 2456-2461) — the bag page swaps the whole screen
                            // in and takes the input.
                            1 => {
                                self.bag_state = Some(crate::battle::BattleBag::new());
                                self.used_item = None;
                            }
                            2 => {
                                self.bench_picking = true;
                                self.bench_navigation = Default::default();
                                self.bench_t = 0;
                                self.cursor = 0;
                                self.open_switch_party_transition(dex, slot);
                            }
                            // RUN: refused in a trainer battle (battle_main.c:
                            // 3243 -> BattleScript_PrintCantRunFromTrainer,
                            // battle_message.c:332).
                            _ => {
                                self.menu_msg = Some(
                                    "No! There's no running\nfrom a TRAINER battle!".to_string(),
                                );
                            }
                        }
                    }
                    return true;
                }
                // Move list: the same two-bit grid cursor the single battle's
                // list has (bit 0 the column, bit 1 the row; LEFT/UP refused
                // where their bit is clear, DOWN/RIGHT count-checked against
                // the moveset, nothing wraps — `HandleInputChooseMove`,
                // battle_controller_player.c:511-564). The list is drawn by the
                // shared `draw_move_list`, whose cells are that same grid.
                let mut stepped = false;
                if input.is_just_pressed(GbButton::Left) && self.cursor & 1 == 1 {
                    self.cursor -= 1;
                    stepped = true;
                }
                if input.is_just_pressed(GbButton::Right)
                    && self.cursor & 1 == 0
                    && self.cursor + 1 < moves.len()
                {
                    self.cursor += 1;
                    stepped = true;
                }
                if input.is_just_pressed(GbButton::Up) && self.cursor >= 2 {
                    self.cursor -= 2;
                    stepped = true;
                }
                if input.is_just_pressed(GbButton::Down)
                    && self.cursor < 2
                    && self.cursor + 2 < moves.len()
                {
                    self.cursor += 2;
                    stepped = true;
                }
                if stepped || a || b {
                    self.pending_sfx
                        .push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
                }
                if b {
                    self.action_list = true;
                    self.cursor = 0;
                    return true;
                }
                if a {
                    if let Some((name, pp)) = moves.get(self.cursor) {
                        if let Some(text)=self.move_selection_refusal(dex,slot,self.cursor) {
                            if self.player[slot].tormented && self.player[slot].last_move.as_ref()==Some(name) {self.cancel_multi_turn(Side::Player,slot);}
                            self.move_selection_page=Some(MoveSelectionPage::new(text,None,self.text_speed));return true;
                        }
                        if *pp > 0 {
                            if self.needs_target(dex, slot, name) {
                                self.pending_move = Some(name.clone());
                                self.pending_move_slot = Some(self.cursor);
                                self.target_cursor = self.default_target();
                                self.target_t = 0;
                                self.picking_target = true;
                            } else {
                                let selected = self.cursor;
                                self.cursor = 0;
                                self.action_list = true;
                                self.choose_action_from_cell(dex, chart, slot, name, Side::Enemy, 0, Some(selected));
                            }
                        }
                    }
                }
                true
            }
        }
    }

    /// The entry slide is done; from here the ROM's menu screens own the
    /// message box's place.
    pub fn entry_done(&self) -> bool {
        self.opening.complete || self.box_entry_t >= BOX_ENTRY_FRAMES
    }
}
