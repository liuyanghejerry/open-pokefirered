//! Messages for single battles and field menus.

use super::*;

impl Battle {

    pub(super) fn native_text_policy(&self)->crate::battle_text::Policy {
        crate::battle_text::Policy {text_speed:self.text_speed,link:self.native_text_link,
            pokedude:self.pokedude.is_some(),quest_log_playback:self.native_text_quest_log_playback}
    }
    /// Controlled audio leaf for standalone component tests. Actual Game
    /// samples current SE players after flushing this callback's sprite SE.
    pub(crate) fn set_native_text_audio_state(&mut self,se_playing:bool) {self.native_se_playing=se_playing;}
    pub(crate) fn take_native_text_audio(&mut self)->Vec<crate::mail_message::Sound> {
        std::mem::take(&mut self.native_text_audio)
    }
    pub(crate) fn take_learning_text_window(&mut self)->Option<crate::battle_text::Message> {
        self.native_text.take()
    }
    #[cfg(test)]
    pub(crate) fn debug_native_message_raw_for_name_test(&self)->Option<Vec<u8>> {
        self.native_text.as_ref().map(|message|message.debug_original_bytes_for_name_test())
    }
    pub fn native_text_debug(&self)->Option<serde_json::Value> {
        self.native_text.as_ref().map(|text| {
            let mut value=text.projection();
            value["input_ready"]=(self.nickname_prompt_ready
                && matches!(self.phase, BattlePhase::NicknameAsk { .. })
                && self.native_nickname_command == crate::battle_text::NicknameCommand::Input).into();
            value["command_stage"]=format!("{:?}",self.native_nickname_command).into();value
        })
    }
    pub(crate) fn clear_native_text(&mut self) {
        if let Some(prev) = self.native_text.take() {
            let (pool, epoch) = prev.into_pool();
            self.native_text_epoch_seed = epoch;
            if pool.is_some() {
                self.native_text_pool = pool;
            }
        }
    }

    pub(crate) fn drop_native_text_windows(&mut self) {
        self.native_text = None;
        self.native_text_pool = None;
    }

    pub(crate) fn release_finish_buffers(&mut self) {
        self.script = Vec::new();
        self.move_anim = None;
        self.drop_native_text_windows();
    }

    pub(super) fn install_native_raw(&mut self, id: u16, raw: Vec<u8>) {
        let policy = self.native_text_policy();
        let (pool, live_replace, seed) = if let Some(prev) = self.native_text.take() {
            let (pool, epoch) = prev.into_pool();
            (pool.or_else(|| self.native_text_pool.take()), true, epoch)
        } else {
            (self.native_text_pool.take(), false, self.native_text_epoch_seed)
        };
        let next = crate::battle_text::Message::from_raw_with_pool(
            id,
            raw,
            policy,
            pool,
            live_replace,
            seed,
        );
        self.native_text_epoch_seed = next.visible_epoch();
        self.native_text = Some(next);
    }

    pub(super) fn put_native_message(&mut self,id:u16,text:String,suffix:&[u8]) {
        self.message=text.split('\n').map(str::to_owned).collect();
        let mut raw = crate::battle_text::expanded(&text);
        raw.extend_from_slice(suffix);
        raw.push(0xff);
        self.install_native_raw(id, raw);
        self.typing=true;
    }

    pub(super) fn put_native_raw_message(&mut self,id:u16,text:String,raw:Vec<u8>) {
        self.message=text.split('\n').map(str::to_owned).collect();
        self.install_native_raw(id, raw);
        self.typing=true;
    }

    /// Native paragraph breaks wait for a fresh A/B before clearing the
    /// window. The controller remains pending across the whole message.
    pub(super) fn put_native_message_pages(&mut self, id: u16, pages: &[String]) {
        let mut raw = Vec::new();
        for (i, page) in pages.iter().enumerate() {
            if i != 0 { raw.push(0xfb); }
            raw.extend(crate::battle_text::expanded(page));
        }
        raw.push(0xff);
        self.message = pages.iter().flat_map(|p| p.split('\n').map(str::to_owned)).collect();
        self.install_native_raw(id, raw);
        self.typing = true;
    }

    /// Entry scripts finish before command selection becomes available.
    pub(super) fn open_action_menu_or_abilities(&mut self) {
        if self.safari {self.begin_safari_selection();return;}
        self.begin_single_initial_effects();
    }

    /// Put the next switch-in ability box up (two rows at most). True when
    /// one was shown — the intro stays up and the next A press pages it.
    pub(super) fn show_next_intro_ability_box(&mut self) -> bool {
        if self.intro_ability_lines.is_empty() {
            return false;
        }
        let line = self.intro_ability_lines.remove(0);
        let mut rows = line.split('\n');
        let first = rows.next().unwrap_or_default().to_string();
        let second = rows.next().unwrap_or_default().to_string();
        self.message = vec![first, second];
        self.typing = true;
        self.typed_frames = 0;
        true
    }

    pub(super) fn prompt(&mut self) {
        self.clear_native_text();
        self.enemy_display = None; self.hp_timeline_active = false; self.legacy_strike_hp_target = None;
        // Planning may leave intermediate series HP visible until replay
        // finishes. The next command menu must show the completed turn.
        self.hp_show = [None, None]; self.strike_hp_target = [None, None];
        if let Some(owner)=&mut self.pokedude {owner.last_message=self.message.clone();}
        self.message = if self.old_man { vec!["What will the".into(), "old man do?".into()] }
            else { vec!["What will".into(), format!("{} do?", self.player.display_name())] };
    }

    /// Hand a freshly built step list to the battle's own script runner.
    pub(super) fn play_steps(&mut self, steps: Vec<Step>) {
        self.script = steps;
        self.script_pos = 0;
        self.phase = BattlePhase::Resolving { t: 0 };
        self.apply_step_text();
    }

    /// Frames a character of this battle's message box costs — the OPTION's
    /// own reading (`sTextSpeedFrameDelays`, SLOW 8 / MID 4 / FAST 1).
    pub fn per_char(&self) -> u32 {
        crate::game::text_speed_per_char(self.text_speed)
    }

    /// The field's OPTION reading, handed to the battle's printer — the ROM's
    /// `BattlePutTextOnWindow` calls `GetTextSpeedSetting()` per message, so
    /// this is a plain copy of the game's setting.
    pub fn set_text_speed(&mut self, text_speed: u8) {
        self.text_speed = text_speed;
    }

    /// How many characters the current message has revealed (the text
    /// printer's progress; `usize::MAX` when the message is not typed).
    /// The beat is `RenderText`'s own (`crate::game::glyphs_revealed`): one
    /// character every `per_char` frames, and the line break's extra
    /// `per_char - 1` — the ROM's `CHAR_NEWLINE` spends one turn of the
    /// printer's counter (docs/regression-m898).
    pub(super) fn typed_revealed(&self) -> usize {
        if let Some(page) = &self.learn_page { return page.revealed(); }
        if !self.typing {
            return usize::MAX;
        }
        crate::game::glyphs_revealed(&self.message, self.typed_frames, self.per_char())
    }

    /// Frames the whole message takes to print (the last character's beat).
    pub(super) fn typed_cost(&self) -> u32 {
        crate::game::glyphs_total_frames(&self.message, self.per_char())
    }

    /// Total characters across the message's lines.
    pub(super) fn typed_total(&self) -> usize {
        self.message.iter().map(|l| l.chars().count()).sum()
    }

    /// Whether the current line has finished printing
    /// (`RunTextPrinters_CheckPrinter0Active` going false) — the gate the
    /// ROM's `pause` and `waitmessage` sit behind.
    pub(super) fn message_typed(&self) -> bool {
        if let Some(page) = &self.move_selection_page { return page.printer.typed(); }
        if let Some(page) = &self.learn_page { return page.typed(); }
        !self.typing || self.typed_frames >= self.typed_cost()
    }

    /// Hand the box a line the way `BattlePutTextOnWindow` does (M1014): the
    /// printer starts on this frame, so the line's *first* character is drawn
    /// with the frame the window's own graphic is written — the ROM's own
    /// frames have "CHARMANDER used\nSCRATCH!"'s "C" on the frame the box
    /// appears and its "H" four frames later (docs/regression-m1014 §1.2).
    /// `typed_frames` therefore starts one beat (`per_char`) in.
    pub(super) fn show_box(&mut self, lines: Vec<String>) {
        self.message = lines;
        self.typing = true;
        self.typed_frames = self.per_char();
    }

    /// Whether the resolving beat may hand the script on this frame (M1014).
    ///
    /// The ROM's beats are the script's own, not a fixed hold: a step's line
    /// blocks the battler's controller until the printer is through
    /// (`OpponentHandlePrintString` ends at `CompleteOnInactiveTextPrinter`,
    /// src/battle_controller_opponent.c:1329-1345), and the `waitmessage
    /// B_WAIT_TIME_LONG` that follows counts 64 frames from there
    /// (`Cmd_waitmessage`, src/battle_script_commands.c:2041-2058). A press
    /// while the printer is running is the ROM's `canABSpeedUpPrint`: it
    /// finishes the line on the spot, and the beat's own count then runs out
    /// from there. [`Battle::step_beat`] carries that length for the step.
    pub(super) fn resolving_beat_done(&mut self, t: u32, pass_beat: bool, input: &InputState) -> bool {
        if let Some(text)=&self.native_text {
            if !text.complete() {return false;}
            if matches!(self.script.get(self.script_pos),Some(Step::NativePcText(_) | Step::PrintAndWait {..} | Step::TrainerPrize(_))) {
                // Cmd_waitmessage only runs with exec flags clear. Its first
                // granted CB increments0->1, not0->0; fresh AB cannot bypass it.
                let counter=self.native_message_wait.as_mut().expect("registered waitmessage printer");
                *counter=counter.wrapping_add(1);
                if *counter>=B_WAIT_TIME_LONG as u16 {*counter=0;return true;}
                return false;
            }
            return true;
        }
        let per = self.per_char() as usize;
        if let Some(page) = &mut self.learn_page {
            let (done, audio) = page.update(per, input, &mut self.learn_se_left);
            self.pending_sfx.extend(audio);
            return done;
        }
        if pass_beat {
            return true;
        }
        if !self.message_typed() {
            if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                // The printer is finished on the spot; the script's own count
                // then runs from *here* (`Cmd_waitmessage` is reached the
                // frame the controller's printer goes inactive).
                self.typed_frames = self.typed_cost();
                self.step_beat = t + B_WAIT_TIME_LONG;
            }
            return false;
        }
        t >= self.step_beat
    }

    /// Whether the bar that just landed belongs to the **foe's** healthbox —
    /// the beat the first battle's `gText_InflictingDamageIsKey` hangs off
    /// (`CompleteOnHealthbarDone`, src/battle_controller_opponent.c:298-311,
    /// is the opponent controller's own healthbar completion).
    pub(super) fn foe_bar_landed(&self) -> bool {
        self.strike_bar_enemy == Some(true)
    }

    /// Whether the message box sits on a press-wait — the printer has run out
    /// of characters and the next A pages it away (text.c
    /// `TextPrinterWaitWithDownArrow`, reached from `EXT_CTRL_CODE_PAUSE_UNTIL_PRESS`).
    pub(super) fn message_waits_for_a(&self) -> bool {
        if self.pokedude.is_some() {return false;}
        if self.single_future_attack.as_ref().is_some_and(|p|matches!(p.phase,7|12)) {return self.message_typed();}
        if self.single_multi_hit.is_some() || self.single_present.is_some() || self.single_move_heal.is_some() || self.single_future_attack.is_some() || self.single_endturn_heal.is_some() || self.single_endturn_weather.is_some() || self.single_shed_skin.is_some() || self.single_residual.is_some() || self.single_faint.is_some() || self.single_destiny_bond.is_some() || self.single_move_controller.is_some() || self.single_substitute_cost.is_some() {return false;}
        if let Some(page) = &self.move_selection_page { return page.printer.waiting(); }
        if let Some(page) = &self.learn_page { return page.waiting(); }
        if matches!(self.script.get(self.script_pos),Some(Step::NativePcText(_))) {
            return self.caught_pc_page_waits_for_input();
        }

        // The send-out's own frames belong to the battle script, not to a
        // press-wait: the ROM's "Go! <mon>!" box carries no cursor while the
        // trainer throws and the mon materialises (docs/regression-m420's
        // frames).
        if self.sendout_pending || self.sendout_t.is_some_and(|t| t < SEND_OUT_LEN) {
            return false;
        }
        // A strike's own frames likewise belong to the battle script: the
        // ROM's "X used MOVE!" box carries no cursor while the move's
        // animation plays (M583's battle_move_anim frame), it shows up with
        // whatever message waits for a press afterwards.
        if self.move_anim.is_some() {
            return false;
        }
        self.message_up()
            && (!self.typing || self.typed_revealed() >= self.typed_total())
            && matches!(
                self.phase,
                BattlePhase::Intro | BattlePhase::Resolving { .. }
            )
    }

    /// The waiting cursor's vertical bob: the ROM redraws the arrow every
    /// frame and walks `sDownArrowYCoords` (0, 16, 32, 16) — one pixel down,
    /// two up — so a full cycle is four phases. Its first phase holds nine
    /// frames (measured off the ROM's intro, docs/regression-m419); the clock
    /// runs from the frame the printer finished the line.
    pub(super) fn arrow_dy(&self) -> i32 {
        if let Some(page) = &self.learn_page { return page.arrow_dy(); }
        // The printer's own wait starts a few frames after the last glyph
        // (its delay), and the ROM's phase clock starts with it: eight frames
        // (measured).
        let done = self.typed_cost() + 8;
        let t = self.typed_frames.saturating_sub(done);
        [0, -1, 0, 1][((t / 9) % 4) as usize]
    }
}
