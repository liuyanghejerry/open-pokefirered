use super::*;

impl FireRedGame {
    pub(super) fn start_native_script(&mut self, label: &str, owner: Option<usize>) -> bool {
        if self.script_run.is_some()
            || self.native_script_source(label).is_none()
        {
            return false;
        }
        // `ScriptContext_SetupScript` (src/script.c:347-351) clears the
        // walk-away state with every new script: both belong to one box.
        if !self.immediate_script_context {
            self.msgbox_cancelable = false;
            self.msgbox_walkaway_disabled = false;
        }
        self.reset_script_debug_progress();
        self.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Native,
            label: label.to_string(),
            owner,
            frames: vec![(label.to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        // SetupScript queues PC only. ScriptContext executes at its real main
        // call site; generic late NPC input admission is a separate CB1 gap.
        self.native_script_setup();
        true
    }
}

impl FireRedGame {
    pub(super) fn start_native_script_at(&mut self, root: &str, entry: &str, owner: Option<usize>) -> bool {
        if self.script_run.is_some() {
            return false;
        }
        let Some(script) = self.native_script_source(root)
        else {
            return false;
        };
        if !script.stmts.contains_key(entry) {
            return false;
        }
        // `ScriptContext_SetupScript`'s own reset (src/script.c:347-351).
        self.msgbox_cancelable = false;
        self.msgbox_walkaway_disabled = false;
        self.reset_script_debug_progress();
        self.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Native,
            label: root.to_string(),
            owner,
            frames: vec![(entry.to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        self.native_script_setup();
        true
    }
}

impl FireRedGame {
    pub(super) fn run_native_script_now(&mut self, label: &str) -> bool {
        // RunScriptImmediately uses sImmediateScriptContext, independently
        // of an object/coordinate script waiting on the battle callback.
        let pending = self.script_run.take();
        let walkaway = (self.msgbox_cancelable, self.msgbox_walkaway_disabled);
        let previous_context = self.immediate_script_context;
        self.immediate_script_context = true;
        let started = self.start_native_script(label, None);
        let mut diagnostic_polls=0usize;
        while self.script_run.is_some() {
            diagnostic_polls+=1;
            if diagnostic_polls>1_048_576 {
                self.native_script_fault(format!("busy RunScriptImmediately diagnostic boundary: {label}"));break;
            }
            self.tick_script_run_budget(SCRIPT_SANITY_CMDS);
        }
        self.immediate_script_context = previous_context;
        if pending.is_some() {
            assert!(self.script_run.is_none(), "immediate map callback must finish: {label}");
            self.script_run = pending;
            (self.msgbox_cancelable, self.msgbox_walkaway_disabled) = walkaway;
        }
        started
    }
}

impl FireRedGame {
    pub(super) fn tick_legacy_script_run_budget(&mut self, budget: usize) {
        if self.quest_log_field.aborted_display || (self.script_debug_paused && !self.script_debug_step) { return; }
        let Some(mut run) = self.script_run.take() else {
            return;
        };
        // ScriptContext_RunScript locks field controls for its running
        // non-immediate context, independently of message visibility.
        if !self.immediate_script_context {self.script_lock=true;}
        // Waits first: the script resumes the frame its blocker clears.
        if run.delay > 0 {
            run.delay -= 1;
            self.script_run = Some(run);
            return;
        }
        match run.wait.clone() {
            ScriptWait::TrainerApproach | ScriptWait::FieldPoison | ScriptWait::DaycareLevelMenu => { self.script_run=Some(run); return; }
            ScriptWait::None => {}
            ScriptWait::StudioInterface => {
                if self.studio_interface.is_some() { self.script_run = Some(run); return; }
                run.wait = ScriptWait::None;
            }
            ScriptWait::DeoxysSlide => {
                if self.deoxys_slide.is_some() { self.script_run = Some(run); return; }
                run.wait = ScriptWait::None;
            }
            ScriptWait::YesNoAnswer => { run.wait = ScriptWait::None; }
            ScriptWait::MultichoiceAnswer => { run.wait = ScriptWait::None; }
            ScriptWait::MapMusic => {
                if !self.sfx.map_music_stopped() {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
            }
            ScriptWait::Cry => {
                if !self.sfx.script_cry_finished() {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
            }
            ScriptWait::Warp => {
                if self.warp_anim.is_some() {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
            }
            ScriptWait::Ending => {
                self.script_run = Some(run);
                return;
            }
            ScriptWait::EggHatch => {
                if self.egg_hatch.is_some() { self.script_run = Some(run); return; }
                run.wait = ScriptWait::None;
            }
            ScriptWait::Diploma => {
                if self.diploma.is_some() { self.script_run = Some(run); return; }
                run.wait = ScriptWait::None;
            }
            ScriptWait::EasyChat => {
                if self.profile_chat.is_some() {
                    self.script_run = Some(run);
                    return;
                }
            }
            ScriptWait::Box => {
                if let Some(dialogue) = self.dialogue.as_ref() {
                    if dialogue.script_question && dialogue.script_yes_no.is_none() && dialogue.printer_done() {
                        // Native waitmessage only switches back to bytecode;
                        // yesnobox is executed on the following callback.
                        run.wait = ScriptWait::YesNoCreate;
                        self.script_run = Some(run);
                        return;
                    }
                }
                if self.dialogue.is_some() {
                    self.script_run = Some(run);
                    return;
                }
                // The press that closed the box is spent: a `waitbuttonpress`
                // the script reaches in this same frame still waits for its own
                // (the reference's waits are edge-driven).
                self.frame_button_pressed = false;
                run.wait = ScriptWait::None;
            }
            ScriptWait::YesNoCreate => {
                if let Some(dialogue) = self.dialogue.as_mut() {
                    self.vars.set("VAR_RESULT", 255); // ScriptMenu_YesNo: SCR_MENU_UNSET
                    dialogue.script_yes_no = Some(crate::script_yes_no::ScriptYesNo::new());
                }
                run.wait = ScriptWait::Box;
                self.script_run = Some(run);
                return;
            }
            // `waitmessage`: the box may be on screen — it is the *printer*
            // that has to be done (M743).
            ScriptWait::FieldPrinter => {
                if !self.native_field_message.hidden() {
                    self.script_run=Some(run);return;
                }
                run.wait=ScriptWait::None;self.script_run=Some(run);return;
            }
            ScriptWait::FieldYesNo => {
                if self.legacy_field_yes_no_pending() {
                    self.script_run=Some(run);return;
                }
                // Task80 really enabled this Legacy caller in the previous
                // task pass, so bytecode resumes now (not another native wait).
                run.wait=ScriptWait::None;
            }
            ScriptWait::FieldTextFault => {self.script_run=Some(run);return;}
            ScriptWait::Printer => {
                if self.dialogue.as_ref().is_some_and(|d| !d.printer_done()) {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
                // Original ScriptContext_RunScript native-success branch only
                // restores bytecode; it never executes the next opcode now.
                self.script_run = Some(run);
                return;
            }
            ScriptWait::Freeze { selected, .. } => {
                if self.native_freeze_finished(selected) { run.wait = ScriptWait::None; }
                // Native-success restores bytecode; fetch on the next callback.
                self.script_run = Some(run);
                return;
            }
            ScriptWait::Movement { map, local_id } => {
                if self.object_movement_pending(&map, local_id) {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
                // waitmovement installs WaitForMovementFinish as a native
                // predicate. Success restores bytecode for the NEXT call.
                self.script_run = Some(run);
                return;
            }
            ScriptWait::Button => {
                if !self.script_button_wait_ready(self.script_wait_followed_by_release(&run)) {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
                self.script_run = Some(run);
                return;
            }
            ScriptWait::Multichoice => {
                self.poll_script_multichoice(&mut run);
                self.script_run = Some(run);
                return;
            }
            ScriptWait::Shop => {
                // The mart owns the frames until the player walks out.
                if self.shop.is_some() {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
            }
            ScriptWait::Fade => {
                if self.screen_fade.is_some() {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
            }
            ScriptWait::Battle(tid) => {
                // The battle owns the frames until it resolves; a sight ritual
                // or a double battle counts as still fighting.
                if self.battle.is_some()
                    || self.battle_evolution_return.is_some()
                    || self.double_battle.is_some()
                    || self.sight_anim.is_some()
                    || self.encounter_intro.is_some()
                    || self.trainer_intro.is_some()
                    || self.pending_encounter.is_some()
                {
                    self.script_run = Some(run);
                    return;
                }
                let _ = tid;
                // A **won** trainer battle whose macro carried an event script
                // resumes *there*, not at the next statement:
                // `EventScript_DoTrainerBattle` ends with
                // `specialvar VAR_RESULT, GetTrainerBattleMode` +
                // `goto_if_eq … TRAINER_BATTLE_CONTINUE_SCRIPT*,
                // EventScript_EndTrainerBattleContinueScript`, which is
                // `gotobeatenscript` (data/scripts/trainer_battle.inc:117-127)
                // → `BattleSetup_GetTrainerPostBattleScript()` →
                // `sTrainerABattleScriptRetAddr`, the macro's own label. That
                // is where every gym leader sets the badge flag (M588).
                let end = self.battle_end_script.take().filter(|_|!self.trainer_common_active(&run));
                if matches!(self.battle_outcome, 2 | 3) && !self.battle_loss_keeps_script {
                    // A lost trainer battle whites out (`CB2_EndTrainerBattle`:
                    // `IsPlayerDefeated` -> `CB2_WhiteOut`): the player wakes
                    // at a heal point and the script that was waiting on the
                    // battle never runs its next statement. The two exceptions
                    // set `battle_loss_keeps_script`.
                    self.battle_loss_keeps_script = false;
                    self.reset_script_debug_progress();
                    self.script_run = None;
                    return;
                }
                self.battle_loss_keeps_script = false;
                if self.battle_outcome == 1 {
                    if let Some(label) = end {
                        // the run's own root, the way `step_script` resolves it
                        let has_label = if run.label == studio_scene_preview::DRAFT_LABEL {
                            self.studio_scene_draft.as_ref().is_some_and(|draft|draft.branches.contains_key(&label))
                        } else {
                            self.native_script_source(&run.label).is_some_and(|script|script.stmts.contains_key(label.as_str()))
                        };
                        if has_label {
                            // the same shape as `goto`: move this frame's
                            // cursor and let the statement loop below run it
                            if let Some(f) = run.frames.last_mut() {
                                *f = (label, 0);
                            }
                        }
                    }
                }
                run.wait = ScriptWait::None;
            }
            ScriptWait::Picbox => {
                if self.field_picture_task(field_picture_game::Kind::Mon).is_none() {
                    run.wait = ScriptWait::None;
                }
                // RunScriptCommand returns after a successful native predicate.
                self.script_run = Some(run);
                return;
            }
            ScriptWait::Cue => {
                run.wait = ScriptWait::None;
            }
            ScriptWait::FieldEffect => {
                if self.poke_heal.is_some_and(|h| h.effect_active())
                    || self.deoxys_rock_motion.is_some() || self.deoxys_rock_burst.is_some()
                    || self.photo_flash.is_some()
                {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
            }
            ScriptWait::Door => {
                // `IsDoorAnimationStopped` (src/field_door.c): the animation
                // runs its 16 frames, then the script moves on. A door the
                // script left open (`hold`, M578) keeps its last frame on
                // screen but its *animation* is over — the wait has to look at
                // the frame count, not at the task (M586: One Island's OnFrame
                // scene opens, waits, and opens the next door).
                if self
                    .scene_door
                    .as_ref()
                    .is_some_and(|d| d.frame < SCENE_DOOR_FRAMES)
                {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
            }
            ScriptWait::SsAnne => {
                // `ScriptContext_Enable` in `Task_SSAnneFinish` (src/ss_anne.c:
                // 137-138): the task's destruction is what resumes the script.
                if self.ss_anne.is_some() {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
            }
            ScriptWait::Overlay => {
                // The overlay's own exit callback is what resumes the script
                // (`ScriptContext_Enable`, M576).
                if self.script_overlay.is_some()
                    || self.menu.is_some()
                    || self.pc_menu.is_some()
                    || self.berry_rankings
                {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
            }
            ScriptWait::Shake => {
                if self.camera_shake.is_some() {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
            }
        }
        for _ in 0..budget {
            let at_breakpoint = run.frames.last().is_some_and(|(label, pc)| {
                self.script_breakpoints.iter().any(|(entry, target, index)|
                    entry == &run.label && target == label && index == pc)
            });
            if !self.script_debug_skip_breakpoint && at_breakpoint {
                self.script_debug_paused = true;
                self.script_debug_advance = None;
                break;
            }
            self.script_debug_skip_breakpoint = false;
            let single_step = self.script_debug_step;
            self.script_debug_step = false;
            self.script_execution_depth+=1;
            let result = self.step_script(&mut run);
            self.script_execution_depth-=1;
            if single_step || self.script_debug_advance.is_some_and(|(_, depth)| run.return_depth() <= depth) {
                self.script_debug_paused = true;
                self.script_debug_advance = None;
            }
            match result {
                ScriptFlow::Wait => break,
                ScriptFlow::MapWarp{locked,lock_all,callback}=>{
                    self.map_warp_continuations.push((run,locked,lock_all,callback));
                    return;
                }
                ScriptFlow::Continue => {}
                ScriptFlow::Done => {
                    self.reset_script_debug_progress();
                    self.script_run = None;
                    // The ROM keeps a lock nobody released (its scripts always
                    // pair them) — but this runner can fall off the end on a
                    // command it does not model, and the field must not stay
                    // frozen for good.
                    if !self.immediate_script_context {
                        self.script_lock = false;
                        self.script_lock_owner = None;
                        self.script_lock_all = false;
                        self.unfreeze_npcs();
                    }
                    return;
                }
            }
            if self.script_debug_paused || run.delay > 0 || run.wait != ScriptWait::None {
                break;
            }
        }
        self.script_run = Some(run);
    }
    pub(super) fn tick_native_script_run_budget(&mut self, _budget: usize) {
        if self.quest_log_field.aborted_display || (self.script_debug_paused && !self.script_debug_step) { return; }
        if !self.native_script_begin_call() {return;}
        let Some(mut run) = self.script_run.take() else {
            self.native_script_end();
            return;
        };
        // Waits first: the script resumes the frame its blocker clears.
        if run.delay > 0 {
            run.delay -= 1;
            self.script_run = Some(run);
            return;
        }
        match run.wait.clone() {
            ScriptWait::TrainerApproach | ScriptWait::FieldPoison | ScriptWait::DaycareLevelMenu => { self.script_run=Some(run); return; }
            ScriptWait::None => {}
            ScriptWait::StudioInterface => {
                if self.studio_interface.is_some() { self.script_run = Some(run); return; }
                run.wait = ScriptWait::None;
            }
            ScriptWait::DeoxysSlide => {
                if self.deoxys_slide.is_some() { self.script_run = Some(run); return; }
                run.wait = ScriptWait::None;
            }
            ScriptWait::YesNoAnswer => { run.wait = ScriptWait::None; }
            ScriptWait::MultichoiceAnswer => { run.wait = ScriptWait::None; }
            ScriptWait::MapMusic => {
                if !self.sfx.map_music_stopped() {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
            }
            ScriptWait::Cry => {
                if !self.sfx.script_cry_finished() {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
            }
            ScriptWait::Warp => {
                if self.warp_anim.is_some() {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
            }
            ScriptWait::Ending => {
                self.script_run = Some(run);
                return;
            }
            ScriptWait::EggHatch => {
                if self.egg_hatch.is_some() { self.script_run = Some(run); return; }
                run.wait = ScriptWait::None;
            }
            ScriptWait::Diploma => {
                if self.diploma.is_some() { self.script_run = Some(run); return; }
                run.wait = ScriptWait::None;
            }
            ScriptWait::EasyChat => {
                if self.profile_chat.is_some() {
                    self.script_run = Some(run);
                    return;
                }
            }
            ScriptWait::Box => {
                if let Some(dialogue) = self.dialogue.as_ref() {
                    if dialogue.script_question && dialogue.script_yes_no.is_none() && dialogue.printer_done() {
                        // Native waitmessage only switches back to bytecode;
                        // yesnobox is executed on the following callback.
                        run.wait = ScriptWait::YesNoCreate;
                        self.script_run = Some(run);
                        return;
                    }
                }
                if self.dialogue.is_some() {
                    self.script_run = Some(run);
                    return;
                }
                // The press that closed the box is spent: a `waitbuttonpress`
                // the script reaches in this same frame still waits for its own
                // (the reference's waits are edge-driven).
                self.frame_button_pressed = false;
                run.wait = ScriptWait::None;
            }
            ScriptWait::YesNoCreate => {
                if let Some(dialogue) = self.dialogue.as_mut() {
                    self.vars.set("VAR_RESULT", 255); // ScriptMenu_YesNo: SCR_MENU_UNSET
                    dialogue.script_yes_no = Some(crate::script_yes_no::ScriptYesNo::new());
                }
                run.wait = ScriptWait::Box;
                self.script_run = Some(run);
                return;
            }
            // `waitmessage`: the box may be on screen — it is the *printer*
            // that has to be done (M743).
            ScriptWait::FieldPrinter => {
                if !self.native_field_message.hidden() {
                    self.script_run=Some(run);return;
                }
                run.wait=ScriptWait::None;self.script_run=Some(run);return;
            }
            ScriptWait::FieldYesNo => {
                if self.legacy_field_yes_no_pending() {
                    self.script_run=Some(run);return;
                }
                // Task80 really enabled this Legacy caller in the previous
                // task pass, so bytecode resumes now (not another native wait).
                run.wait=ScriptWait::None;
            }
            ScriptWait::FieldTextFault => {self.script_run=Some(run);return;}
            ScriptWait::Printer => {
                if self.dialogue.as_ref().is_some_and(|d| !d.printer_done()) {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
                // Original ScriptContext_RunScript native-success branch only
                // restores bytecode; it never executes the next opcode now.
                self.script_run = Some(run);
                return;
            }
            ScriptWait::Freeze { selected, mut player_stopped, mut selected_stopped } => {
                if !player_stopped && !self.actor.is_moving() { player_stopped = true; }
                if !selected_stopped {
                    let stopped = match self.selected_object_event() {
                        Some(ObjectSlotOwner::Npc(i)) => self.npcs[i].walking_to.is_none()
                            && !(self.npcs[i].walk_in_place && self.npcs[i].cooldown > 0),
                        _ => true,
                    };
                    if stopped {
                        if let Some(ObjectSlotOwner::Npc(i)) = self.selected_object_event() { self.freeze_npc(i); }
                        selected_stopped = true;
                    }
                }
                if !player_stopped || (selected && !selected_stopped) {
                    run.wait = ScriptWait::Freeze { selected, player_stopped, selected_stopped };
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
            }
            ScriptWait::Movement { map, local_id } => {
                if self.object_movement_pending(&map, local_id) {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
            }
            ScriptWait::Button => {
                if !self.script_button_wait_ready(self.script_wait_followed_by_release(&run)) {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
                self.script_run = Some(run);
                return;
            }
            ScriptWait::Multichoice => {
                self.poll_script_multichoice(&mut run);
                self.script_run = Some(run);
                return;
            }
            ScriptWait::Shop => {
                // The mart owns the frames until the player walks out.
                if self.shop.is_some() {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
            }
            ScriptWait::Fade => {
                if self.screen_fade.is_some() {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
            }
            ScriptWait::Battle(tid) => {
                // The battle owns the frames until it resolves; a sight ritual
                // or a double battle counts as still fighting.
                if self.battle.is_some()
                    || self.battle_evolution_return.is_some()
                    || self.double_battle.is_some()
                    || self.sight_anim.is_some()
                    || self.encounter_intro.is_some()
                    || self.trainer_intro.is_some()
                    || self.pending_encounter.is_some()
                {
                    self.script_run = Some(run);
                    return;
                }
                let _ = tid;
                // A **won** trainer battle whose macro carried an event script
                // resumes *there*, not at the next statement:
                // `EventScript_DoTrainerBattle` ends with
                // `specialvar VAR_RESULT, GetTrainerBattleMode` +
                // `goto_if_eq … TRAINER_BATTLE_CONTINUE_SCRIPT*,
                // EventScript_EndTrainerBattleContinueScript`, which is
                // `gotobeatenscript` (data/scripts/trainer_battle.inc:117-127)
                // → `BattleSetup_GetTrainerPostBattleScript()` →
                // `sTrainerABattleScriptRetAddr`, the macro's own label. That
                // is where every gym leader sets the badge flag (M588).
                let end = self.battle_end_script.take();
                if matches!(self.battle_outcome, 2 | 3) && !self.battle_loss_keeps_script {
                    // A lost trainer battle whites out (`CB2_EndTrainerBattle`:
                    // `IsPlayerDefeated` -> `CB2_WhiteOut`): the player wakes
                    // at a heal point and the script that was waiting on the
                    // battle never runs its next statement. The two exceptions
                    // set `battle_loss_keeps_script`.
                    self.battle_loss_keeps_script = false;
                    self.reset_script_debug_progress();
                    self.script_run = None;
                    return;
                }
                self.battle_loss_keeps_script = false;
                if self.battle_outcome == 1 {
                    if let Some(label) = end {
                        // the run's own root, the way `step_script` resolves it
                        let has_label = if run.label == studio_scene_preview::DRAFT_LABEL {
                            self.studio_scene_draft.as_ref().is_some_and(|draft|draft.branches.contains_key(&label))
                        } else {
                            self.native_script_source(&run.label).is_some_and(|script|script.stmts.contains_key(label.as_str()))
                        };
                        if has_label {
                            // the same shape as `goto`: move this frame's
                            // cursor and let the statement loop below run it
                            if let Some(f) = run.frames.last_mut() {
                                *f = (label, 0);
                            }
                        }
                    }
                }
                run.wait = ScriptWait::None;
            }
            ScriptWait::Picbox => {
                if self.field_picture_task(field_picture_game::Kind::Mon).is_none() {
                    run.wait = ScriptWait::None;
                }
                // RunScriptCommand returns after a successful native predicate.
                self.script_run = Some(run);
                return;
            }
            ScriptWait::Cue => {
                run.wait = ScriptWait::None;
            }
            ScriptWait::FieldEffect => {
                if self.poke_heal.is_some_and(|h| h.effect_active())
                    || self.deoxys_rock_motion.is_some() || self.deoxys_rock_burst.is_some()
                    || self.photo_flash.is_some()
                {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
            }
            ScriptWait::Door => {
                // `IsDoorAnimationStopped` (src/field_door.c): the animation
                // runs its 16 frames, then the script moves on. A door the
                // script left open (`hold`, M578) keeps its last frame on
                // screen but its *animation* is over — the wait has to look at
                // the frame count, not at the task (M586: One Island's OnFrame
                // scene opens, waits, and opens the next door).
                if self
                    .scene_door
                    .as_ref()
                    .is_some_and(|d| d.frame < SCENE_DOOR_FRAMES)
                {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
            }
            ScriptWait::SsAnne => {
                // `ScriptContext_Enable` in `Task_SSAnneFinish` (src/ss_anne.c:
                // 137-138): the task's destruction is what resumes the script.
                if self.ss_anne.is_some() {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
            }
            ScriptWait::Overlay => {
                // The overlay's own exit callback is what resumes the script
                // (`ScriptContext_Enable`, M576).
                if self.script_overlay.is_some()
                    || self.menu.is_some()
                    || self.pc_menu.is_some()
                    || self.berry_rankings
                {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
            }
            ScriptWait::Shake => {
                if self.camera_shake.is_some() {
                    self.script_run = Some(run);
                    return;
                }
                run.wait = ScriptWait::None;
            }
        }
        let mut diagnostic_commands=0usize;
        loop {
            diagnostic_commands+=1;
            if diagnostic_commands>1_048_576 {
                self.native_script_fault("non-yielding script diagnostic boundary (no next-frame timeslice)".into());
                return;
            }
            let at_breakpoint = run.frames.last().is_some_and(|(label, pc)| {
                self.script_breakpoints.iter().any(|(entry, target, index)|
                    entry == &run.label && target == label && index == pc)
            });
            if !self.script_debug_skip_breakpoint && at_breakpoint {
                self.script_debug_paused = true;
                self.script_debug_advance = None;
                break;
            }
            self.script_debug_skip_breakpoint = false;
            let single_step = self.script_debug_step;
            self.script_debug_step = false;
            self.script_execution_depth+=1;
            let result = self.step_script(&mut run);
            self.script_execution_depth-=1;
            if single_step || self.script_debug_advance.is_some_and(|(_, depth)| run.return_depth() <= depth) {
                self.script_debug_paused = true;
                self.script_debug_advance = None;
            }
            match result {
                ScriptFlow::Wait => break,
                ScriptFlow::MapWarp{locked,lock_all,callback}=>{
                    self.map_warp_continuations.push((run,locked,lock_all,callback));
                    return;
                }
                ScriptFlow::Continue => {}
                ScriptFlow::Done => {
                    self.reset_script_debug_progress();
                    self.script_run = None;
                    self.native_script_end();
                    return;
                }
            }
            if self.script_debug_paused || run.delay > 0 || run.wait != ScriptWait::None {
                break;
            }
        }
        self.script_run = Some(run);
    }
}
