use super::*;

impl FireRedGame {
    /// Eye-contact battle check (decomp `TryStartTrainerBattle` spirit): a
    /// sight trainer that faces the player — no wall between — challenges the
    /// player. Returns the trainer id if a battle should start.
    pub(super) fn check_sight_trainer(&mut self) -> Option<(usize, String, u32)> {
        // DoCB1_Overworld skips ProcessPlayerFieldInput, including trainer
        // detection, while field controls are locked.
        if self.field_controls_locked() || self.quest_log_playback.as_ref().is_some_and(|q| q.trainer_sight_disabled()) { return None; }
        if self.party.is_empty() {
            for npc in &mut self.npcs { npc.sight_contact = false; }
            return None; // no POKéMON: trainers don't challenge yet
        }
        let mut any_sight_candidate = false;
        for npc in &mut self.npcs {
            if npc.active
                && !npc.hidden
                && npc.sight > 0
                && npc.trainer_id.is_some()
                && npc.trainer_type == "TRAINER_TYPE_NORMAL"
            {
                any_sight_candidate = true;
            } else {
                npc.sight_contact = false;
            }
        }
        if !any_sight_candidate {
            return None;
        }
        let (px, py) = self.actor.tile();
        let positions=self.object_collision_samples();
        for i in 0..self.npcs.len() {
            let npc = &mut self.npcs[i];
            if !npc.active || npc.hidden || npc.trainer_id.is_none() {
                npc.sight_contact = false;
                continue;
            }
            if npc.trainer_type != "TRAINER_TYPE_NORMAL" || npc.sight == 0 {
                npc.sight_contact = false;
                continue;
            }
            if self
                .defeated_trainers
                .iter()
                .any(|t| Some(t.as_str()) == npc.trainer_id.as_deref())
            {
                npc.sight_contact = false;
                continue;
            }
            if self.party.iter().filter(|m| m.hp > 0 && !m.is_egg).count() < 2 {
                if let Some(script) = firered_data::object_scripts::get(&npc.script) {
                    if script.stmts.values().flatten().any(|stmt| stmt.cmd == "trainerbattle_double") {
                        continue;
                    }
                }
            }
            let (nx, ny) = positions.iter().flatten().find(|o|o.owner==ObjectSlotOwner::Npc(i))
                .map_or_else(||npc.tile(),|o|o.current);
            let (dx, dy) = match npc.facing {
                Direction::Down => (0, 1),
                Direction::Up => (0, -1),
                Direction::Left => (-1, 0),
                Direction::Right => (1, 0),
            };
            // Player must be on the ray within sight range.
            let spotted = (1..=npc.sight as i32)
                .find(|k| (nx + dx * k, ny + dy * k) == (px, py));
            let Some(k) = spotted else { npc.sight_contact=false;continue };
            // No wall between the trainer and the player.
            let clear=self.trainer_sight_path_clear(i,k as u8);
            if !clear {self.npcs[i].sight_contact=false;}
            if clear && !self.npcs[i].sight_contact {
                let tid = self.npcs[i].trainer_id.clone().unwrap();
                // The trainer walks to the tile adjacent to the player.
                return Some((i, tid, (k - 1) as u32));
            }
        }
        None
    }

    /// Level-up / move / evolution pipeline for one mon with `gained` exp;
    /// returns (last notice, queued level-up learns, evolution target owed a scene). The exp math itself
    /// is shared with the battle's own faint step
    /// (`Growth::grant_exp`, M824).
    pub(super) fn apply_exp(
        mon: &mut firered_data::Mon,
        gained: u32,
        g: &firered_data::Growth,
        dex: &Pokedex,
    ) -> (Option<String>, Vec<String>, Option<String>) {
        let r = g.grant_exp(mon, gained, dex);
        let notice = r.learned.last().map(|mv| format!("Learned {}!", mv));
        // Not evolved here: `gLeveledUpInBattle` only banks the bit, and the
        // scene plays after the battle (`TryEvolvePokemon`,
        // src/battle_main.c:3882-3903). The species stays put until the scene
        // confirms, so a B-cancel keeps the old form.
        (notice, r.asks, r.evolves_to)
    }

    pub(super) fn start_next_pending_evolution(&mut self)->bool {
        while !self.pending_evolutions.is_empty() {
            let (idx,from,to)=self.pending_evolutions.remove(0);
            if self.party.get(idx).is_some_and(|m|m.species==from) {
                self.help.disable();
                self.evolution_scene=Some(Box::new(EvolutionScene::new(idx,from,to,false,None,None)));
                return true;
            }
        }
        false
    }

    /// Take up what a battle's own exp steps still owe (M824). The exp
    /// itself landed at each faint — `Cmd_getexp` runs *inside* the battle,
    /// which is why a lost fight keeps what was already earned — so what is
    /// left is: the learn asks a full moveset could not take, the evolutions
    /// the level-ups opened (`gLeveledUpInBattle` → `TryEvolvePokemon`, and
    /// only on a won battle: `gBattleOutcome != B_OUTCOME_WON` skips them,
    /// src/battle_main.c:3861-3903). CreateShedinja belongs to scene completion.
    pub(super) fn take_battle_exp(&mut self, b: &mut crate::battle::Battle, won: bool) {
        let learns = std::mem::take(&mut b.exp_learns);
        let evolutions = std::mem::take(&mut b.exp_evolutions);
        self.take_exp_bank(learns, evolutions, won);
    }

    /// The shared half of [`Self::take_battle_exp`] — the doubles session
    /// keeps the same learn/evolution queues in its struct (M825).
    pub(super) fn take_exp_bank(
        &mut self,
        learns: Vec<(usize, String)>,
        evolutions: Vec<(usize, String, String)>,
        won: bool,
    ) {
        if won {
            for (idx, from, to) in evolutions {
                if !self.pending_evolutions.iter().any(|(who, _, _)| *who == idx) {
                    self.pending_evolutions.push((idx, from, to));
                }
            }
        }
        let announce_first = self.pending_learns.is_empty();
        for (n, (who, name)) in learns.into_iter().enumerate() {
            self.pending_learns.push((who, name.clone()));
            if announce_first && n == 0 {
                self.announce_learn_ask(who, name);
            }
        }
    }

    /// The full Cmd_getexp economy (battle_script_commands.c:3113), replayed
    /// per fainted foe. **Test-only since M824/M825**: both engines now grant
    /// the exp at each faint (`Battle::grant_faint_exp`, the doubles
    /// session's own `grant_faint_exp`), so this field-side replay is what the
    /// tests drive the shared settlement through without a battle.
    /// Base `expYield*level/7`, split over
    /// the ALIVE sent-in participants; while any EXP_SHARE holder exists the
    /// participant slice halves ((base/2)/participants) and every holder
    /// additionally earns (base/2)/holders even sitting out; then a LUCKY_EGG
    /// holder's take is ×1.5, a trainer battle ×1.5, a traded mon ×1.5 —
    /// each step truncating (case 2). Fainted, level-100, non-participating
    /// non-holders earn nothing. Catching skips exp entirely in Gen 3.
    #[cfg(test)]
    pub fn grant_exp_from_foes(
        &mut self,
        foes: &[(String, u8, Vec<usize>)],
        is_trainer: bool,
    ) {
        if self.party.is_empty() {
            return;
        }
        let g = self.pokedex.growth();
        let dex = &self.pokedex;
        let mut notice = None;
        let mut pending: Vec<(usize, String)> = Vec::new();
        for (species, level, sent) in foes {
            let Some(sp) = dex.species(species) else { continue };
            // `PlaySE(SE_EXP)` while the exp bar fills
            // (src/battle_controller_player.c:1088).
            self.sfx.play(firered_data::sfx::SE_EXP);
            let base = g.exp_gain(sp.exp_yield, *level);
            let awards =
                firered_data::battle::exp_awards(&self.party, base, sent, is_trainer);
            for award in awards {
                let i = award.slot;
                let mon = &mut self.party[i];
                // MonGainEVs runs at the exp message (case 2), before the
                // level-up: this battle's EVs count toward its level-ups.
                firered_data::growth::gain_evs_with_pokerus(
                    &mut mon.evs,
                    &sp.ev_yield,
                    mon.held_item.as_deref() == Some("MACHO_BRACE"),
                    mon.pokerus,
                );
                let before_level = mon.level;
                let before_species = mon.species.clone();
                let (note, asks, evo) = Self::apply_exp(mon, award.gained, &g, dex);
                if mon.level > before_level {
                    // `fanfare MUS_LEVEL_UP` (data/battle_scripts_1.s:3114).
                    self.sfx.fanfare(firered_data::sfx::MUS_LEVEL_UP);
                }
                if let Some(n) = note {
                    notice = Some(n);
                }
                for ask in asks {
                    pending.push((i, ask));
                }
                if let Some(to) = evo {
                    // `gLeveledUpInBattle |= gBitTable[i]`: the bit is what
                    // `TryEvolvePokemon` walks after the battle, one scene per
                    // leveled-up mon, in party order.
                    if !self.pending_evolutions.iter().any(|(who, _, _)| *who == i) {
                        self.pending_evolutions.push((i, before_species, to));
                    }
                }
            }
        }
        self.notice = notice;
        // A level-up learn with four moves full asks through the summary
        // (`ShowSelectMovePokemonSummaryScreen`), one queued move at a time.
        if !pending.is_empty() {
            let (who, name) = pending[0].clone();
            self.pending_learns = pending;
            self.announce_learn_ask(who, name);
        }
    }

    /// The full-moveset learn ask (`gText_PkmnNeedsToReplaceMove` →
    /// `ShowSelectMovePokemonSummaryScreen`): the mon has no room, so the
    /// incoming move waits on the queue and the summary's
    /// `PSS_MODE_SELECT_MOVE` takes the slot pick. The caller has already put
    /// the move on `pending_learns`. Shared by the battle's exp pipeline and
    /// the evolution scene's own learn step (M823).
    pub(super) fn announce_learn_ask(&mut self, who: usize, name: String) {
        let species = self
            .party
            .get(who)
            .map(|m| m.species.clone())
            .unwrap_or_default();
        self.notice = Some(format!(
            "{species} wants to learn {learn}!\nBut {species} already knows\nfour moves.",
            learn = crate::battle::move_label(&name)
        ));
        self.enter_learn_move_summary(who, name);
    }

    pub(super) fn enter_learn_move_summary(&mut self, who: usize, name: String) {
        if self.menu.is_none() {
            self.menu = Some(self.new_start_menu());
        }
        // The button that opened this ask (the battle's own exp step, or the
        // evolution scene's confirm) must not answer it: the ROM's prompt
        // waits for a fresh press (M823).
        if let Some(m) = self.menu.as_mut() {
            m.swallow_input = 1;
        }
        self.open_select_move_summary(who, name);
    }

    /// Queue a full-moveset learn and put its ask on screen (the evolution
    /// scene's own caller).
    pub(super) fn ask_learn_move(&mut self, who: usize, name: String) {
        self.pending_learns.push((who, name.clone()));
        self.announce_learn_ask(who, name);
    }

    /// The summary in `PSS_MODE_SELECT_MOVE` for a level-up learn (no bag
    /// item behind it, so the choice only swaps the slot).
    pub(super) fn open_select_move_summary(&mut self, target: usize, name: String) {
        let in_battle = self.battle_move_learning
            && (self.battle.is_some() || self.double_battle.is_some());
        if let Some(m) = self.menu.as_mut() {
            m.party_cursor=target;m.summary_hm_warning=0;m.summary_move_refresh=0;m.summary_detail_row=None;
            m.summary_in_battle = in_battle;
            m.move_ctx = None;
            m.move_select = Some(crate::battle::MoveSelect {
                target,
                name,
                item: None,
                purpose: crate::battle::MovePurpose::Learn,
            });
            m.summary_cursor_row = 0;
            m.summary_page = crate::summary::Page::MovesInfo;
            m.state = crate::battle::MenuState::Summary;
            m.begin_move_selection(false);
        }
    }

    pub(super) fn begin_live_battle_learn_prompt(&mut self) {
        let Some((who, name)) = self.pending_learns.first() else { return; };
        let mon = self.party.get(*who).map(|mon| mon.display_name()).unwrap_or("").chars().take(10).collect();
        let policy = crate::battle_text::Policy {
            text_speed: self.text_speed,
            link: self.battle.as_ref().is_some_and(|b| b.native_text_link),
            quest_log_playback: self.battle.as_ref().is_some_and(|b| b.native_text_quest_log_playback),
            ..Default::default()
        };
        let previous = self.battle.as_mut().and_then(|b| b.take_learning_text_window());
        self.native_battle_learn = Some(Box::new(crate::live_battle_learn::Prompt::new(
            mon, crate::battle::move_label(name).to_owned(), policy, previous)));
        self.menu = None;
        self.notice = None;
        self.dialogue = None;
    }

    pub(super) fn tick_live_battle_learn(&mut self, input: &InputState) {
        if self.menu.is_none() {
            let palette_active = self.battle.as_ref().map_or_else(
                || self.double_battle.as_ref().is_some_and(|b| b.learning_summary_palette_active()),
                |b| b.learning_summary_palette_active());
            let Some(prompt) = self.native_battle_learn.as_mut() else { return; };
            let effects = prompt.cb1(input, palette_active);
            for _ in 0..effects.selections { self.sfx.play(firered_data::sfx::SE_SELECT); }
            match effects.request {
                Some(crate::live_battle_learn::Request::BeginSummaryFade) => {
                    if let Some(b) = self.battle.as_mut() { b.begin_learning_summary_fade(); }
                    else if let Some(b) = self.double_battle.as_mut() { b.begin_learning_summary_fade(); }
                }
                Some(crate::live_battle_learn::Request::Summary) => {
                    self.native_battle_learn.as_mut().unwrap().release_window_for_summary();
                    if let Some((who, name)) = self.pending_learns.first().cloned() {
                        self.announce_learn_ask(who, name);
                    }
                }
                Some(crate::live_battle_learn::Request::Stop) => self.commit_live_battle_learn(None),
                Some(crate::live_battle_learn::Request::Fanfare) => { self.sfx.fanfare(firered_data::sfx::MUS_LEVEL_UP); }
                Some(crate::live_battle_learn::Request::UpdateChoice) => {
                    if let Some(b) = self.battle.as_mut() { b.update_learning_choice_lock(); }
                    else if let Some(b) = self.double_battle.as_mut() { b.update_learning_choice_lock(); }
                }
                Some(crate::live_battle_learn::Request::Complete) => self.complete_live_battle_learn(),
                None => {}
            }
            return;
        }
        let party:Vec<_>=self.party.iter().collect();
        let held:Vec<_>=self.party.iter().map(|m|m.held_item.is_some()).collect();
        let Some(menu)=self.menu.as_mut() else {return;};
        let previous_answer=menu.summary_selection_latched_answer();
        menu.update(input,&self.bag,&self.items,&self.dex_seen,&self.dex_caught,
            self.story_flags.iter().any(|f|f=="got_pokedex"),self.party.len(),
            &held,&party,self.registered_item.as_deref(),self.got_bike,&mut self.sfx);
        if let Some(answer)=menu.summary_selection_latched_answer().filter(|v|Some(*v)!=previous_answer){self.vars.set("VAR_0x8005",answer as u16);}
        let answer=match menu.request.take() {
            Some(crate::battle::MenuAction::LearnMove(who,slot))=>Some((who,Some(slot))),
            Some(crate::battle::MenuAction::SkipLearn(who))=>Some((who,None)),_=>None,
        };
        let Some((who,slot))=answer else {return;};
        if self.begin_native_battle_summary_return(who,slot){return;}
        self.apply_live_battle_summary_answer(who,slot);
    }

    pub(super) fn apply_live_battle_summary_answer(&mut self, who: usize, slot: Option<usize>) {
        self.menu = None;
        self.notice = None;
        let prompt = self.native_battle_learn.as_mut().expect("live learning Summary owner");
        if slot.is_none() {
            prompt.summary_cancelled();
            return;
        }
        if slot.is_some_and(|i| self.party.get(who).and_then(|m| m.moves.get(i))
            .is_some_and(|m| crate::bag_use::is_hm_move_name(&m.0))) {
            prompt.summary_rejected_hm();
            return;
        }
        self.commit_live_battle_learn(slot);
    }

    fn commit_live_battle_learn(&mut self,slot:Option<usize>) {
        let old=if let Some(b)=self.battle.as_mut() {b.commit_live_move_learning(slot,&self.pokedex)}
            else if let Some(b)=self.double_battle.as_mut() {b.commit_live_move_learning(slot,&self.pokedex)} else {None};
        let Some(old)=old else {return;};
        if let Some(slot)=slot {
            if let Some((target,name))=self.pending_learns.first().cloned() {self.write_learn_move(target,&name,slot);}
        }
        self.native_battle_learn.as_mut().expect("live learning result owner")
            .begin_result(old.map(|name|crate::battle::move_label(&name).to_owned()));
    }

    fn complete_live_battle_learn(&mut self) {
        if let Some(b)=self.battle.as_mut() {
            b.rng=self.rng.clone();b.resume_live_move_learning();self.rng=b.rng.clone();
        } else if let Some(b)=self.double_battle.as_mut() {
            b.rng=self.rng.clone();b.resume_live_move_learning(&self.pokedex);self.rng=b.rng.clone();
        }
        if !self.pending_learns.is_empty() {self.pending_learns.remove(0);}
        self.menu=None;self.notice=None;self.battle_move_learning=false;self.native_battle_learn=None;self.dialogue=None;
        if let Some(b)=self.battle.as_mut() {for req in b.take_sfx_requests() {self.sfx.request(req);}}
        if let Some(b)=self.double_battle.as_mut() {for req in b.take_sfx_requests() {self.sfx.request(req);}}
    }

    /// A level-up learn placed its move in `slot` (or was skipped): swap it
    /// in, drop the queue's head and open the next one, if any.
    pub(super) fn place_pending_learn(&mut self,_mon:usize,slot:Option<usize>)->Option<String> {
        let message=if let (Some(slot),Some((who,name)))=(slot,self.pending_learns.first().cloned()) {
            // Battle's return check uses IsHMMove2 (eight HMs). Summary and
            // party-menu lessons use IsMoveHm (seven), so DIVE reaches here.
            if !self.pending_tutor_learn && self.party.get(who).and_then(|m|m.moves.get(slot))
                .is_some_and(|m|crate::bag_use::is_hm_move_name(&m.0)) {
                self.menu=None;self.notice=None;
                let mut warning=Dialogue::new("HM moves can't be\\nforgotten now.");
                warning.box_age=FIELD_BOX_DRAW_FRAMES;
                self.dialogue=Some(warning);
                self.battle_learn_hm_retry=true;
                return None;
            }
            self.write_learn_move(who,&name,slot)
        } else {None};
        self.advance_pending_learns();message
    }

    pub(super) fn write_learn_move(&mut self,who:usize,name:&str,slot:usize)->Option<String> {
        let pp=self.pokedex.move_(name).map(|m|m.pp).unwrap_or(0);
        let mon=self.party.get_mut(who)?;
        if slot>=mon.moves.len() {return None;}
        let old=mon.moves[slot].0.clone();
        if !mon.known_moves.contains(&old) {mon.known_moves.push(old);}
        mon.moves[slot]=(name.into(),pp);mon.pp_ups[slot]=0;
        Some(format!("{} learned {}!",mon.display_name(),crate::battle::move_label(name)))
    }

    /// Drop the head of the learn queue; if another move is waiting, the
    /// summary opens again for it (the ROM walks the queue the same way).
    pub(super) fn advance_pending_learns(&mut self) {
        if !self.pending_learns.is_empty() {
            self.pending_learns.remove(0);
        }
        if let Some((who, name)) = self.pending_learns.first().cloned() {
            self.open_select_move_summary(who, name);
        }
    }
















}

#[derive(Clone,Copy,PartialEq,Eq)]
pub(super) enum SelectionTerminal { Printing, Prompt, Eos, Controller, ScriptEnd, ScriptReturn }

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ScriptMessageTerminal { Printing, Controller, Wait, Ready }

/// Battle learn strings share the control-code printer, with their own
/// page-confirmation and script wait instead of the field's window callbacks.
pub(crate) struct BattleLearnPage {
    pub(super) dialogue: Dialogue,
    pub(super) acknowledged: bool,
    pub(super) wait: u32,
    pub(super) post_wait: bool,
    pub(super) arrow_frames: u32,
    pub(super) delay_counter: u32,
    pub(super) newline_pending: u32,
    pub(super) sped_up: bool,
    pub(super) selection_terminal: Option<SelectionTerminal>,
    pub(super) script_message_terminal: Option<ScriptMessageTerminal>,
    pub(super) selection_arrow_visible: bool,
    pub(super) selection_cleared_visible: bool,
}

impl BattleLearnPage {
    pub(crate) fn new(text: &str, post_wait: bool, per: usize) -> Self {
        let mut dialogue = Dialogue::new(text);
        dialogue.apply_controls();
        let mut page=Self {dialogue,acknowledged:false,wait:0,post_wait,arrow_frames:0,
            delay_counter:0,newline_pending:0,sped_up:false,
            selection_terminal:None,script_message_terminal:None,selection_arrow_visible:false,selection_cleared_visible:false};
        // BattlePutTextOnWindow starts the printer on the registration frame.
        if page.dialogue.pause==0 {page.tick_printer(per,&InputState::new());}
        page
    }
    /// Expanded selection text without its trailing \p; the terminal token
    /// and selection-controller return are modeled separately below.
    pub(crate) fn new_selection(text: &str, per: usize) -> Self {
        let mut page=Self::new(text,false,per);
        page.selection_terminal=Some(SelectionTerminal::Printing);
        page
    }

    /// Plain EOS message followed by Cmd_waitmessage. Completion is the
    /// next script instruction after the controller and fixed frame wait;
    /// A/B may accelerate glyphs, but never acknowledge or shorten the wait.
    pub(crate) fn new_script_wait(text: &str, frames: u32, per: usize) -> Self {
        let mut page = Self::new(text, false, per);
        page.wait = frames.max(1);
        page.script_message_terminal = Some(if text.is_empty() {
            ScriptMessageTerminal::Controller // EOS read on registration.
        } else {
            ScriptMessageTerminal::Printing
        });
        page
    }

    // true means a ready HANDLE_CHAR callback reads the terminal token.
    pub(super) fn tick_printer(&mut self, per: usize, input: &InputState) -> bool {
        let d=&mut self.dialogue;
        // PAUSE, WAIT_SE and scroll callbacks do not read the speed-up pad.
        if d.pause>0 || d.se_wait>0 || d.scroll_running || d.scroll_wait().is_some()
            || d.wait_press || d.scroll_settle>0 || d.turn_pending {
            d.tick(1);return false;
        }
        let speed=per.max(1) as u32-1;
        let held=input.is_held(GbButton::A) || input.is_held(GbButton::B);
        let pressed=input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B);
        // RenderText HANDLE_CHAR: the NEW press clears a nonzero counter and
        // returns without printing; HELD only accelerates after that latch.
        loop {
            if held && self.sped_up {self.delay_counter=0;}
            if self.delay_counter>0 && speed>0 {
                self.delay_counter-=1;
                if pressed {self.sped_up=true;self.delay_counter=0;}
                return false;
            }
            self.delay_counter=speed;
            if self.newline_pending>0 {
                self.newline_pending-=1;
                continue; // CHAR_NEWLINE returns RENDER_REPEAT in this frame.
            }
            break;
        }
        // Dialogue still owns control codes and page content; this wrapper
        // owns native glyph/newline timing instead of changing textSpeed to 0.
        if d.printer_done() {return true;}
        let before=d.revealed;
        d.frame_acc=0;d.break_wait=0;
        d.tick(1);
        if d.revealed>before {self.newline_pending=d.current().newline_breaks_after(d.revealed);}
        false
    }
    pub(crate) fn lines(&self) -> Vec<String> { self.dialogue.current().lines.clone() }
    pub(crate) fn revealed(&self) -> usize { self.dialogue.revealed }
    pub(crate) fn typed(&self) -> bool {
        if let Some(state) = self.script_message_terminal { return state != ScriptMessageTerminal::Printing; }
        self.selection_terminal.map_or_else(||self.dialogue.printer_done(),|state|state!=SelectionTerminal::Printing)
    }
    /// A waitmessage command advances on its last increment. The page's
    /// following return callback belongs to its caller, not to that wait.
    pub(crate) fn script_wait_finished(&self)->bool {
        self.script_message_terminal==Some(ScriptMessageTerminal::Ready)
    }
    pub(super) fn script_paragraph_waiting(&self) -> bool {
        self.script_message_terminal == Some(ScriptMessageTerminal::Printing)
            && self.dialogue.finished_page() && self.dialogue.page + 1 < self.dialogue.pages.len()
            && !self.dialogue.turn_pending && self.dialogue.pause == 0 && self.dialogue.se_wait == 0
            && !self.dialogue.scroll_running && self.dialogue.scroll_wait().is_none()
            && !self.dialogue.wait_press
    }
    pub(super) fn scroll_prompt(&self)->bool {
        (self.script_message_terminal.is_none() || self.script_message_terminal==Some(ScriptMessageTerminal::Printing))
            && !self.dialogue.scroll_running && self.dialogue.scroll_wait().is_some()
    }
    pub(crate) fn scroll_view(&self)->(usize,i32,bool) {
        (self.dialogue.top_line(),self.dialogue.scroll_px,self.dialogue.scroll_running || self.dialogue.scroll_start)
    }
    pub(crate) fn visible_lines(&self)->Vec<String> {
        self.lines().into_iter().skip(self.dialogue.top_line()).take(2).collect()
    }
    pub(crate) fn waiting(&self) -> bool {
        if self.script_message_terminal.is_some() { return self.script_paragraph_waiting() || self.scroll_prompt(); }
        self.scroll_prompt() || self.selection_terminal.map_or_else(||self.typed() && !self.acknowledged,|state|state==SelectionTerminal::Prompt)
    }
    /// A native text printer prompts between paragraphs/scroll rows, but EOS
    /// ends its ownership without creating a confirmation arrow.
    pub(crate) fn native_prompt_waiting(&self)->bool {
        self.scroll_prompt() || (self.dialogue.finished_page()
            && self.dialogue.page+1<self.dialogue.pages.len()
            && !self.dialogue.turn_pending && self.dialogue.pause==0 && self.dialogue.se_wait==0
            && !self.dialogue.scroll_running && self.dialogue.scroll_settle==0
            && !self.dialogue.wait_press)
    }
    pub(crate) fn arrow_dy(&self) -> i32 {
        let frames=if self.selection_terminal.is_some() {self.arrow_frames.saturating_sub(1)} else {self.arrow_frames};
        [0,-1,0,1][(frames / 9 % 4) as usize]
    }
    pub(crate) fn native_arrow_frame(&self)->usize {
        ((self.arrow_frames.saturating_sub(1)/9)%4) as usize
    }
    pub(crate) fn draw_message(&self, fb: &mut FrameBuffer) {
        use firered_data::battle_bg::{textbox_color,TEXTBOX_INK,TEXTBOX_INK_SHADOW};
        #[cfg(target_os = "none")]
        {
            let frame = firered_data::battle_bg::textbox_frame_packed();
            for py in 112..SCREEN_H as usize {
                for px in 0..SCREEN_W as usize {
                    let c_px = frame.rgba_at(py * SCREEN_W as usize + px);
                    if c_px[3] != 0 {
                        fb.set_pixel(px as u32, py as u32, Rgba::new(c_px[0], c_px[1], c_px[2], 255));
                    }
                }
            }
        }
        #[cfg(not(target_os = "none"))]
        crate::battle::blit_rgba(fb,firered_data::battle_bg::textbox_frame(),SCREEN_W as i32,SCREEN_H as i32,0,0);
        if self.selection_cleared_visible {return;}
        let ink=textbox_color(TEXTBOX_INK);let shadow=textbox_color(TEXTBOX_INK_SHADOW);
        let lines=self.lines();let top=self.dialogue.top_line();let scroll=self.dialogue.scroll_px;
        let mut budget=self.revealed().saturating_sub(lines.iter().take(top).map(|s|s.chars().count()).sum::<usize>());
        let mut clipped=if scroll>0 {Some(FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(0,0,0,0)))} else {None};
        let target=clipped.as_mut().unwrap_or(&mut *fb);
        for (row,line) in lines.iter().skip(top).take(if scroll>0 {3} else {2}).enumerate() {
            let shown:String=line.chars().take(budget).collect();
            crate::battle::draw_text_shadow_ls(target,10,122+row as i32*16-scroll,&shown,
                Rgba::rgb(ink[0],ink[1],ink[2]),Rgba::rgb(shadow[0],shadow[1],shadow[2]),0);
            budget=budget.saturating_sub(line.chars().count());
        }
        if let Some(clipped)=clipped {
            // Window scroll crops glyphs rather than painting over the frame.
            for y in 120..152 {for x in 8..232 {
                if let Some(color)=clipped.get_pixel(x,y).filter(|c|c.a!=0) {fb.set_pixel(x,y,color);}
            }}
        }
        if if self.selection_terminal.is_some() {self.selection_arrow_visible} else {self.waiting()} {
            let row=lines.len().saturating_sub(top+1).min(1);
            crate::battle::draw_battle_wait_arrow(fb,lines.get(top+row).map(String::as_str).unwrap_or(""),row,self.arrow_dy());
        }
    }
    pub(super) fn update_selection(&mut self, per: usize, input: &InputState, audio: &mut Vec<crate::sfx::SfxRequest>) -> bool {
        match self.selection_terminal.unwrap() {
            SelectionTerminal::Printing => {
                if self.tick_printer(per,input) {
                    // CHAR_PROMPT_CLEAR enters CLEAR; the first arrow/wait
                    // callback belongs to the following display frame.
                    self.selection_terminal=Some(SelectionTerminal::Prompt);
                    self.arrow_frames=0;
                }
            }
            SelectionTerminal::Prompt => {
                let arrow_copy_queued=self.arrow_frames%9==0;
                self.selection_arrow_visible=true;self.arrow_frames+=1;
                if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                    audio.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
                    // CLEAR itself queues no copy. An arrow redraw on this
                    // callback already queued DMA from the same live buffer,
                    // so VBlank copies its cleared pixels in that case.
                    self.selection_cleared_visible=arrow_copy_queued;
                    self.selection_terminal=Some(SelectionTerminal::Eos);
                }
            }
            SelectionTerminal::Eos => {
                if self.tick_printer(per,input) {self.selection_terminal=Some(SelectionTerminal::Controller);}
            }
            SelectionTerminal::Controller => self.selection_terminal=Some(SelectionTerminal::ScriptEnd),
            SelectionTerminal::ScriptEnd => self.selection_terminal=Some(SelectionTerminal::ScriptReturn),
            SelectionTerminal::ScriptReturn => return true,
        }
        false
    }

    pub(super) fn update_script_wait(&mut self, per: usize, input: &InputState) -> bool {
        match self.script_message_terminal.unwrap() {
            ScriptMessageTerminal::Printing => {
                if self.tick_printer(per, input) {
                    self.script_message_terminal = Some(ScriptMessageTerminal::Controller);
                }
            }
            ScriptMessageTerminal::Controller => self.script_message_terminal = Some(ScriptMessageTerminal::Wait),
            ScriptMessageTerminal::Wait => {
                self.wait = self.wait.saturating_sub(1);
                if self.wait == 0 { self.script_message_terminal = Some(ScriptMessageTerminal::Ready); }
            }
            ScriptMessageTerminal::Ready => return true,
        }
        false
    }

    pub(super) fn drain_audio(&mut self, se_left: &mut u32, audio: &mut Vec<crate::sfx::SfxRequest>) {
        for code in self.dialogue.take_audio() {
            match code {
                Control::PlaySe(id) => {
                    audio.push(crate::sfx::SfxRequest::se(id));
                    *se_left=firered_data::sfx::lookup(id).map(|s|s.frames).unwrap_or(0);
                }
                Control::WaitSe => self.dialogue.se_wait=*se_left,
                _ => {}
            }
        }
    }
    pub(crate) fn update(&mut self, per: usize, input: &InputState, se_left: &mut u32)
        -> (bool, Vec<crate::sfx::SfxRequest>) {
        self.update_with_line_height(per,input,se_left,16)
    }

    /// Native FONT_MALE windows use fourteen glyph pixels plus one line gap.
    /// Ordinary battle windows retain their existing sixteen-pixel scroll.
    pub(crate) fn update_with_line_height(&mut self, per:usize,input:&InputState,
        se_left:&mut u32,line_height:u8)->(bool,Vec<crate::sfx::SfxRequest>) {
        *se_left = se_left.saturating_sub(1);
        let mut audio = Vec::new();
        if self.dialogue.scroll_start || self.dialogue.scroll_running {
            let speed=if per>=8 {1} else if per>=4 {2} else {4};
            // FONT_NORMAL height14 + B_WIN_MSG lineSpacing2 =16.
            self.dialogue.tick_scroll_height(speed,i32::from(line_height));
            return (false,audio);
        }
        if self.scroll_prompt() {
            self.arrow_frames+=1;
            if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                audio.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
                self.dialogue.advance();
                self.arrow_frames=0;
            }
            return (false,audio);
        }
        if self.script_message_terminal.is_some() {
            // CHAR_PROMPT_CLEAR parks inside the printer, before EOS and the
            // battle controller's waitmessage. It needs its own fresh press.
            if self.script_paragraph_waiting() {
                self.arrow_frames += 1;
                if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                    audio.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
                    self.dialogue.advance();
                    self.delay_counter = 0;
                    self.arrow_frames=0;
                }
                return (false, audio);
            }
            let done = self.update_script_wait(per, input);
            self.drain_audio(se_left, &mut audio);
            return (done, audio);
        }
        if self.selection_terminal.is_some() {
            let done=self.update_selection(per,input,&mut audio);
            self.drain_audio(se_left,&mut audio);
            return (done,audio);
        }
        if self.native_prompt_waiting() {
            // CHAR_PROMPT_CLEAR is an intermediate printer state, before
            // the final EOS/confirmation handled by this page's caller.
            self.arrow_frames+=1;
            if input.is_just_pressed(GbButton::A)||input.is_just_pressed(GbButton::B) {
                audio.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
                self.dialogue.advance();self.delay_counter=0;self.arrow_frames=0;
            }
            return (false,audio);
        }
        if self.acknowledged {
            self.wait = self.wait.saturating_sub(1);
            return (self.wait == 0, audio);
        }
        if self.typed() {
            self.arrow_frames += 1;
            if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                audio.push(crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT));
                self.acknowledged = true;
                self.wait = if self.post_wait { 64 } else { 0 };
                return (self.wait == 0, audio);
            }
        } else {
            // The press that prints the final glyph cannot confirm the page.
            self.tick_printer(per,input);
        }
        self.drain_audio(se_left,&mut audio);
        (false, audio)
    }
}
