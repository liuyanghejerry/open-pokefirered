use super::*;

impl FireRedGame {
    pub(super) fn execute_script_statement(&mut self, run:&mut ScriptRun, command:&str, arguments:&[&str], _native_stmt:Option<&firered_data::object_scripts::Stmt>, has_label:&dyn Fn(&str)->bool)->ScriptFlow {
        let has_label=|label:&str|has_label(label)||trainer_common_game::statements(label).is_some();
        if run.engine==ScriptEngine::Legacy {
            if let Some(flow)=self.trainer_common_command(run,command,arguments){return flow;}
        }
        struct Command<'a>{cmd:&'a str,args:&'a [&'a str]}
        let stmt=Command{cmd:command,args:arguments};
        let arg = |i: usize| stmt.args.get(i).copied().unwrap_or("");
        // Original QL_AvoidDisplay owners keep their field script suspended
        // until task80 fades and destroys the aborted menu display.
        let avoidable=match stmt.cmd {
            "multichoice"=> !arg(3).replace(" ","").contains("<<1") && self.token_value(arg(3))&2==0,
            "multichoicedefault"=>!arg(4).replace(" ","").contains("<<1") && self.token_value(arg(4))&2==0,
            "multichoicegrid"|"yesnobox"|"showcoinsbox"=>true,
            "showmoneybox"=>self.token_value(arg(2))==0,
            "special"=>matches!(arg(0),"DrawElevatorCurrentFloorWindow"|"ListMenu"|
                "DisplayBerryPowderVendorMenu"),
            _=>false,
        };
        if avoidable && self.quest_log_avoid_display() {return ScriptFlow::Wait;}
        // Conditional macros: the target label is the last argument.
        let taken = |game: &mut FireRedGame, cmd: &str| -> bool {
            let a = arg(0);
            let b = arg(1);
            match cmd {
                "goto_if_eq" | "call_if_eq" => game.var_value(a) == game.token_value(b),
                "goto_if_ne" | "call_if_ne" => game.var_value(a) != game.token_value(b),
                "goto_if_set" | "call_if_set" => game.has_flag(a),
                "goto_if_unset" | "call_if_unset" => !game.has_flag(a),
                "goto_if_ge" | "call_if_ge" => game.var_value(a) >= game.token_value(b),
                "goto_if_le" | "call_if_le" => game.var_value(a) <= game.token_value(b),
                // `goto_if_lt` / `goto_if_gt` (asm/macros/event.inc:1669-1687,
                // the `trycompare` family's operators 0 and 2) — M577.
                "goto_if_lt" | "call_if_lt" => game.var_value(a) < game.token_value(b),
                "goto_if_gt" | "call_if_gt" => game.var_value(a) > game.token_value(b),
                // `goto_if_defeated TRAINER, DEST` (asm/macros/event.inc:1745-
                // 1752) is `checktrainerflag` + `goto_if TRUE` — i.e. the
                // trainer's own `FLAG_DEFEATED_*` (M578).
                "goto_if_defeated" | "call_if_defeated" => {
                    game.has_flag(&format!("FLAG_DEFEATED_{}", a.trim_start_matches("TRAINER_")))
                }
                "goto_if_not_defeated" | "call_if_not_defeated" => {
                    !game.has_flag(&format!("FLAG_DEFEATED_{}", a.trim_start_matches("TRAINER_")))
                }
                // `goto_if_questlog DEST` (asm/macros/event.inc:1837-1842) is
                // `special GetQuestLogState` + `compare VAR_RESULT, 2` +
                // `goto_if_eq` — it jumps only while a Quest Log *playback* is
                // running (`QL_PLAYBACK_STATE_RUNNING`, the `gQuestLogState`
                // src/quest_log.c:291-294 hands back). Recording is state1;
                // Continue's recap field owner supplies state2; ordinary
                // play and recording do not take this branch.
                "goto_if_questlog" => {
                    let state = game.quest_log_state();
                    game.vars.set("VAR_RESULT", u16::from(state));
                    state == 2
                }
                _ => false,
            }
        };
        if command == "waitstate"
            && (self.take_cable_linkup_wait(run.engine)
                || self.take_link_handshake_wait(run.engine))
        {
            run.wait = ScriptWait::CableLinkup;
            if run.engine == ScriptEngine::Native { self.native_script_stop(); }
            return ScriptFlow::Wait;
        }
        if command == "waitstate" && self.field_pc.take_wait(run.engine) {
            run.wait = ScriptWait::PcService;
            if run.engine == ScriptEngine::Native { self.native_script_stop(); }
            return ScriptFlow::Wait;
        }
        if command == "waitstate" && self.script_list_menu.take_wait(run.engine) {
            run.wait = ScriptWait::ListMenu;
            if run.engine == ScriptEngine::Native { self.native_script_stop(); }
            return ScriptFlow::Wait;
        }
        if command == "waitstate" && self.multichoice_special_wait.take(run.engine) {
            run.wait = ScriptWait::Multichoice;
            if run.engine == ScriptEngine::Native { self.native_script_stop(); }
            return ScriptFlow::Wait;
        }
        if command == "waitstate" && self.field_shake.take_wait(run.engine) {
            run.wait = ScriptWait::Shake;
            if run.engine == ScriptEngine::Native { self.native_script_stop(); }
            return ScriptFlow::Wait;
        }
        if command == "waitstate" && self.ss_anne.take_wait(run.engine) {
            run.wait = ScriptWait::SsAnne;
            if run.engine == ScriptEngine::Native { self.native_script_stop(); }
            return ScriptFlow::Wait;
        }
        if command == "waitstate" && self.deoxys_triangle.take_wait(run.engine) {
            run.wait = ScriptWait::DeoxysTriangle;
            if run.engine == ScriptEngine::Native { self.native_script_stop(); }
            return ScriptFlow::Wait;
        }
        if run.engine==ScriptEngine::Native {
            if let Some(flow)=self.native_field_message_command(run,command,arguments) {return flow;}
            if let Some(flow)=self.native_script_command(run,command,arguments) {return flow;}
        }else if let Some(flow)=self.legacy_field_message_command(run,command,arguments) {return flow;}
        match stmt.cmd {
            "trywondercardscript" => return self.enter_saved_wonder_card(run),
            // ScrCmd_lock*/release* freeze/unfreeze object events. The
            // primary ScriptContext owns the separate player-control lock;
            // a native-predicate wait remains enabled, a stopped UI does not.
            "lock" | "lockall" => {
                self.begin_object_freeze(run, stmt.cmd == "lock");
                return ScriptFlow::Wait;
            }
            "release" | "releaseall" => {
                if stmt.cmd == "release" {
                    if let Some(owner) = self.selected_object_event() { self.clear_finished_held_owner(owner); }
                }
                self.clear_finished_held_owner(ObjectSlotOwner::Player);
                self.release_script_movements();
                self.unfreeze_npcs();
                if run.engine==ScriptEngine::Legacy {
                    // ScrCmd_release* unfreezes objects, not player controls.
                    // Only ScriptContext shutdown or a real unlock callback
                    // releases that independent control lock.
                    self.script_lock_owner = None;
                    self.script_lock_all = false;
                }
                self.dialogue = None;
            }
            "faceplayer" => self.face_selected_object(opposite(self.actor.facing())),
            "msgbox" | "message" | "messageautoscroll" => {
                if stmt.cmd == "msgbox" {
                    // msgbox is loadword0 + callstd, not a window-removal wait.
                    // Keep this run's engine/printer and execute the same
                    // original Std_* body used by native scripts, including
                    // its lock/faceplayer, waitmessage, confirmation and suffix.
                    run.text_pointer = Some(arg(0).to_string());
                    let Some(standard) = field_message_game::msgbox_standard_label(arg(1)) else {
                        self.note_script_gap(&format!("unconnected legacy callstd {}", arg(1)));
                        return ScriptFlow::Done;
                    };
                    return match run.call_compiled(standard.into()) {
                        Ok(()) => ScriptFlow::Continue,
                        Err(error) => { self.note_script_gap(&error); ScriptFlow::Done }
                    };
                }
                // Both script engines already routed real message opcodes to
                // their one shared raw field owner above. No Dialogue fallback.
                unreachable!("message opcode escaped its selected field owner");
            }
            "waitmessage"|"yesnobox"|"closemessage"=>
                unreachable!("field opcode escaped its selected shared owner"),
            // `ScrCmd_textcolor` (src/scrcmd.c:1257-1262) writes the id into
            // `VAR_TEXT_COLOR`; `ContextNpcGetTextColor`
            // (src/field_specials.c:1548-1570) returns it before it looks at
            // the speaker's own sprite, so the boxes this script prints from
            // here on print in it (`AddTextPrinterDiffStyle`,
            // new_menu_helpers.c:422-437). The port used to drop the command,
            // which is the whole of the starter scene's blue text (M859). The
            // corpus only ever names MALE / FEMALE / NEUTRAL — no
            // `NPC_TEXT_COLOR_DEFAULT` — so `None` here only has to mean
            // "keep what the interaction already decided".
            "textcolor" => {
                // ScrCmd_textcolor preserves the prior byte for the original
                // EventScript_RestorePrevTextColor's copyvar.
                self.vars.set("VAR_PREV_TEXT_COLOR", self.vars.get("VAR_TEXT_COLOR"));
                self.set_var("VAR_TEXT_COLOR", self.token_value(arg(0)));
            }
            // `MsgSetSignpost` / `MsgSetNotSignpost` (src/script.c:280-288):
            // from here on the box is drawn with the signpost plaque — the
            // sign lady's own scene shows the TRAINER TIPS sign mid-script
            // (`PalletTown_EventScript_SignLadyShowSign`, :428-442).
            "signmsg" => self.msg_signpost = true,
            "normalmsg" => self.msg_signpost = false,
            "waitstate" => {
                if self.game_corner_window.active() {
                    run.wait = ScriptWait::GameCornerRecords;
                    return ScriptFlow::Wait;
                }
                if self.daycare_level_menu.active() {
                    run.wait = ScriptWait::DaycareLevelMenu;
                    return ScriptFlow::Wait;
                }
                if self.egg_hatch.is_some() {
                    run.wait = ScriptWait::EggHatch;
                    return ScriptFlow::Wait;
                }
                if self.native_field_tasks.pool.slots.iter().any(|t| t.active
                    && t.function == crate::field_tasks::Function::FieldPoisonWhiteOut)
                {
                    run.wait = ScriptWait::FieldPoison;
                    return ScriptFlow::Wait;
                }
                // The legacy host follows the pending effect/scene's exit
                // callback. Only an explicit waitstate waits for ShakeScreen;
                // the special itself returns inline (field_specials.c).
                if self.hall_of_fame_screen.is_some() || self.credits.is_some() || self.authored_credits.is_some() {
                    run.wait = ScriptWait::Ending;
                    return ScriptFlow::Wait;
                }
                if self.diploma.is_some() {
                    run.wait = ScriptWait::Diploma;
                    return ScriptFlow::Wait;
                }
                if self.script_overlay.is_some() {
                    run.wait = ScriptWait::Overlay;
                    return ScriptFlow::Wait;
                }
            }
            // The cue waits hold the script until the *sound* is over, not
            // for a fixed number of frames (M585): `waitse` is `IsSEPlaying`
            // (src/scrcmd.c:889-901), `waitfanfare` `IsFanfareTaskInactive`
            // (:909-918), `waitmoncry` `IsCryFinished` (:2097-2101). Cry waits
            // poll the ducking task; SE/fanfare retain their cue deadlines.
            "waitmoncry" => {
                // SetupNativeScript always yields; the predicate is polled
                // on subsequent frames, so a newer cry can extend the wait.
                run.wait = ScriptWait::Cry;
                return ScriptFlow::Wait;
            }
            "waitse" | "waitfanfare" => {
                let ends = match stmt.cmd {
                    "waitse" => self.sfx.se_busy_until(),
                    "waitfanfare" => self.sfx.fanfare_busy_until(),
                    _ => self.sfx.fanfare_busy_until(),
                };
                if let Some(end) = ends {
                    run.delay = end.saturating_sub(self.sfx.frame());
                    if run.delay > 0 {
                        return ScriptFlow::Wait;
                    }
                }
            }
            "end" => return ScriptFlow::Done,
            "return" => return run.script_return(),
            "call" => {
                // A target the compiled table does not carry would be a silent
                // skip — the extractor marks such scripts unrunnable (M566),
                // and the runtime refuses to half-run one that slips through.
                if !has_label(arg(0)) {
                    return ScriptFlow::Done;
                }
                if let Err(error)=run.call_compiled(arg(0).into()) {self.native_script_fault(error);return ScriptFlow::Done;}
            }
            "goto" => {
                if !has_label(arg(0)) {
                    return ScriptFlow::Done;
                }
                if let Some(f) = run.frames.last_mut() {
                    *f = (arg(0).to_string(), 0);
                }
            }
            cmd if cmd.starts_with("goto_if_") || cmd.starts_with("call_if_") => {
                let branch_taken = taken(self, cmd);
                if self.script_debugger.trace.is_some() {
                    self.script_debugger.trace_branch = Some(branch_taken);
                }
                if branch_taken {
                    let target = arg(stmt.args.len().saturating_sub(1)).to_string();
                    if !has_label(target.as_str()) {
                        return ScriptFlow::Done;
                    }
                    if cmd.starts_with("call_") {
                        if let Err(error)=run.call_compiled(target) {self.native_script_fault(error);return ScriptFlow::Done;}
                    } else if let Some(f) = run.frames.last_mut() {
                        *f = (target, 0);
                    }
                }
            }
            "setvar" => {
                let v = self.token_value(arg(1));
                self.set_var(arg(0), v);
            }
            "addvar" => {
                let v = self.var_value(arg(0)).wrapping_add(self.token_value(arg(1)));
                self.set_var(arg(0), v);
            }
            "subvar" => {
                let v = self.var_value(arg(0)).wrapping_sub(self.token_value(arg(1)));
                self.set_var(arg(0), v);
            }
            "copyvar" => {
                let v = self.var_value(arg(1));
                self.set_var(arg(0), v);
            }
            "setorcopyvar" => {
                // VarGet accepts an immediate value as well as a variable reference.
                let v = self.token_value(arg(1));
                self.set_var(arg(0), v);
            }
            "setflag" => self.set_flag(arg(0)),
            "clearflag" => self.clear_flag(arg(0)),
            "checkflag" => {
                let v = if self.has_flag(arg(0)) { 1 } else { 0 };
                self.vars.set("VAR_RESULT", v);
            }
            // `ScrCmd_settrainerflag` (src/scrcmd.c:1919-1925) →
            // `SetTrainerFlag(TRAINER_FLAGS_START + trainer)` — the trainer's
            // own "was fought" flag, which is the port's `defeated_trainers`
            // list (the same state `has_flag("FLAG_DEFEATED_*")` reads). The
            // gyms' own `set_gym_trainers` chain
            // (`data/scripts/set_gym_trainers.inc`) is what sets the leader's
            // followers the moment the badge lands (M588).
            "settrainerflag" => {
                let tid = arg(0).trim_start_matches("TRAINER_").to_string();
                if !self.defeated_trainers.contains(&tid) {
                    self.defeated_trainers.push(tid);
                    self.blocked_gates.clear();
                }
            }
            "cleartrainerflag" => {
                // `ScrCmd_cleartrainerflag` (src/scrcmd.c:1927-1933) →
                // `ClearTrainerFlag` (src/battle_setup.c:886-894): the defeated
                // bit goes back to 0, which is what the League's rematch reset
                // does (`EventScript_ResetEliteFour`'s
                // `cleartrainerflag TRAINER_CHAMPION_*`, M789).
                let tid = arg(0).trim_start_matches("TRAINER_").to_string();
                let before = self.defeated_trainers.len();
                self.defeated_trainers.retain(|t| *t != tid);
                if self.defeated_trainers.len() != before {
                    self.blocked_gates.clear();
                }
            }
            "checkplayergender" => {
                // `ScrCmd_checkplayergender`: VAR_RESULT = the save's
                // playerGender — MALE 0, FEMALE 1 (include/constants/global.h),
                // which is the pair the scripts compare against next.
                self.vars.set("VAR_RESULT", u16::from(self.player_female));
            }
            // `addobject` / `removeobject` (M567): the object-visibility pair
            // the ROM's scenes are built out of. Removing also sets the
            // object's own flag, which is why `removeobject` is a permanent
            // goodbye and not just a scene beat.
            "addobject" => {
                let handle = self.script_handle(arg(0), run.owner);
                self.add_object(&handle);
            }
            "removeobject" => {
                // `VAR_LAST_TALKED` is how the HM scripts name the object they
                // were run from (`EventScript_CutTreeDown`).
                let handle = self.script_handle(arg(0), run.owner);
                self.remove_object(&handle);
            }
            // `ScrCmd_hideobjectat` (src/scrcmd.c:1112-1120):
            // `SetObjectInvisibility(localId, mapNum, mapGroup, TRUE)` — the
            // object *disappears* without its flag going up, so the next load
            // brings it back (unlike `removeobject`). The five uses are all in
            // the Cable Club's link-room entries (`data/scripts/cable_club.inc`:
            // 306, 404, 792, 1069, 1249), where the player object steps through
            // the door and out of sight; the local id is `LOCALID_PLAYER`, so
            // M1079 wires the object half of the command and records why the
            // player half has nothing to hide here (see the notes).
            "hideobjectat" => self.hide_object_at(arg(0), arg(1)),
            // `ScrCmd_erasebox` (src/scrcmd.c:1494-1503): its body is
            // `// Menu_EraseWindowRect(left, top, right, bottom);` — the call
            // is commented out in the ROM, so the command is a no-op there and
            // here. Its own uses are the link club's minigame windows.
            "erasebox" => {}
            "applymovement" => {
                if run.label == studio_scene_preview::DRAFT_LABEL {
                    let who = self.script_object_arg(arg(0), run.owner);
                    let local_id=match who {
                        ScriptObject::Player=>255,
                        ScriptObject::Camera(_)=>127,
                        ScriptObject::Npc(i)=>self.npcs[i].local_id_num,
                        _=>self.local_id_number(arg(0)).unwrap_or(0),
                    };
                    if let Some(seq)=self.movement_sequence(arg(1)) {
                        let task=match who {
                            ScriptObject::Player=>Some(MovementTask::new(None,seq)),
                            ScriptObject::Npc(i)=>Some(MovementTask::new(Some(i),seq)),
                            ScriptObject::Camera(i)=>{let mut task=MovementTask::camera(seq);task.camera_event=Some(i);Some(task)},
                            _=>None,
                        };
                        if let Some(task)=task {self.queue_script_movement(task);}
                    } else {self.note_script_gap(arg(1));}
                    // Authored sequences use the same Task50 channels that
                    // waitmovement observes, including the zero-id last target.
                    self.last_movement_local_id=local_id;
                    self.native_script.moving_id=local_id;
                    return ScriptFlow::Continue;
                }
                let local_id=self.local_id_number(&self.script_handle(arg(0),run.owner)).unwrap_or(0);
                let map=self.map.name().to_string();
                let slot=self.movement_object_owner(&map,local_id).and_then(|o|self.object_slot_for(o));
                if let Err(error)=self.native_start_movement_label(slot,&map,arg(1)) {self.note_script_gap(&error);}
                self.last_movement_local_id=local_id; // full halfword even failed lookup
                self.native_script.moving_id=local_id;
            }
            "waitmovement" => {
                let local_id = self.local_id_number(&self.script_handle(arg(0), run.owner)).unwrap_or(0);
                if local_id != 0 { self.last_movement_local_id = local_id; }
                run.wait = ScriptWait::Movement { map: self.map.name().to_string(), local_id: self.last_movement_local_id };
                // SetupNativeScript yields even if the target is already done.
                return ScriptFlow::Wait;
            }
            // ── M574: string buffers, waits, counters, shops, field effects ──
            cmd if cmd.starts_with("buffer") => self.run_buffer_command(cmd, &stmt.args),
            "waitbuttonpress" => {
                // A/B require a fresh edge. Terminal release continuations
                // also accept the original held direction/shortcut channels.
                self.reset_script_button_wait();
                run.wait = ScriptWait::Button;
                return ScriptFlow::Wait;
            }
            "incrementgamestat" => self.game_stats.increment(arg(0)),
            "getgamestat" => {
                let v = self.game_stats.get(arg(1)).min(u16::MAX as u32) as u16;
                self.vars.set(arg(0), v);
            }
            "showinterface" => {
                let menu=self.studio.scene_draft.as_ref().and_then(|d|d.interfaces.get(arg(0))).cloned()
                    .or_else(||crate::studio_ui::InterfaceState::new(arg(0)));
                let Some(mut menu)=menu else{return ScriptFlow::Done;};
                menu.resolve_conditions(|id|self.has_flag(id),|id|self.vars.get(id));
                self.studio.interface=Some(menu);self.vars.set("VAR_RESULT",u16::MAX);
                run.wait=ScriptWait::StudioInterface;return ScriptFlow::Wait;
            }
            "multichoice" => {
                if self.script_multichoice_task_active(false) { return ScriptFlow::Continue; }
                // `ScrCmd_multichoice` (src/scrcmd.c): left, top, a
                // `MULTICHOICE_*` id and the ignore-B flag; the menu owns the
                // field until the player answers (`ScriptMenu_Multichoice`).
                let left: i32 = arg(0).parse().unwrap_or(0);
                let top: i32 = arg(1).parse().unwrap_or(0);
                let items = self.multichoice_items(arg(2));
                if items.is_empty() {
                    return ScriptFlow::Done; // nothing to show: do not half-run
                }
                let ignore_b = Self::ignore_b_press(arg(3));
                // `ScriptMenu_Multichoice` clears the answer before it draws.
                self.vars.set("VAR_RESULT", firered_data::multichoice::SCR_MENU_UNSET);
                self.multichoice = Some(ScriptMultichoice::new(&items, left, top, ignore_b));
                if self.pointer_controls_enabled() && arg(2) == "MULTICHOICE_YES_NO"
                    && run.frames.iter().any(|(label, _)| label == "EventScript_PkmnCenterNurse") {
                    let menu = self.multichoice.as_mut().unwrap();
                    menu.nurse_heal_id = Some(next_ui_pointer_id());
                    menu.set_cursor(1); // NO / Cancel is the initial choice.
                }
                self.create_script_multichoice_task(run, arg(2), false);
                return ScriptFlow::Wait;
            }
            "multichoicegrid" => {
                if self.script_multichoice_task_active(true) { return ScriptFlow::Continue; }
                // `ScrCmd_multichoicegrid` (src/scrcmd.c:1475-1490): like
                // `multichoice` with one more byte — how many items share a row
                // (`ScriptMenu_MultichoiceGrid`, src/script_menu.c:915-942). Its
                // cursor walks the grid with the edges clamped, and B still
                // cancels unless the ignore-B bit is set.
                let left: i32 = arg(0).parse().unwrap_or(0);
                let top: i32 = arg(1).parse().unwrap_or(0);
                let items = self.multichoice_items(arg(2));
                let per_row: usize = arg(3).parse().unwrap_or(1);
                if items.is_empty() || per_row == 0 {
                    return ScriptFlow::Done; // nothing to show: do not half-run
                }
                let ignore_b = Self::ignore_b_press(arg(4));
                self.vars.set("VAR_RESULT", firered_data::multichoice::SCR_MENU_UNSET);
                self.multichoice =
                    Some(ScriptMultichoice::new_grid(&items, left, top, ignore_b, per_row));
                self.create_script_multichoice_task(run, arg(2), true);
                return ScriptFlow::Wait;
            }
            "multichoicedefault" => {
                if self.script_multichoice_task_active(false) { return ScriptFlow::Continue; }
                // `ScrCmd_multichoicedefault` (src/scrcmd.c:1445-1462): the
                // same window as `multichoice` with one more byte — the row
                // the cursor starts on (`ScriptMenu_MultichoiceWithDefault`,
                // src/script_menu.c:704-711). The elevators' floor lists are
                // its main users.
                let left: i32 = arg(0).parse().unwrap_or(0);
                let top: i32 = arg(1).parse().unwrap_or(0);
                let items = self.multichoice_items(arg(2));
                if items.is_empty() {
                    return ScriptFlow::Done; // nothing to show: do not half-run
                }
                let default: u8 = arg(3).parse().unwrap_or(0);
                let ignore_b = Self::ignore_b_press(arg(4));
                self.vars.set("VAR_RESULT", firered_data::multichoice::SCR_MENU_UNSET);
                let mut menu = ScriptMultichoice::new(&items, left, top, ignore_b);
                menu.set_cursor(default);
                self.multichoice = Some(menu);
                self.create_script_multichoice_task(run, arg(2), false);
                return ScriptFlow::Wait;
            }
            "pokemart" => {
                // `ScrCmd_pokemart`: the macro's argument names the item list
                // (`…_Items::` + `.2byte ITEM_*`, the converter's own table).
                // An unknown or empty list must not half-open a shop.
                let label = arg(0).to_string();
                let stock = self.events.marts.get(&label).cloned().unwrap_or_default();
                if stock.is_empty() {
                    return ScriptFlow::Done;
                }
                self.open_shop(stock, Some(run.engine));
                run.wait = ScriptWait::Shop;
                if run.engine == ScriptEngine::Native { self.native_script_stop(); }
                return ScriptFlow::Wait;
            }
            "checkpartymove" => {
                // `ScrCmd_checkpartymove` (src/scrcmd.c): VAR_RESULT is the
                // party slot that knows the move, or PARTY_SIZE when nobody
                // does; only a found non-egg writes native VAR_0x8004.
                let mv = arg(0).trim_start_matches("MOVE_").to_string();
                let slot = self
                    .party
                    .iter()
                    .position(|m| !m.is_egg && m.moves.iter().any(|(n, _)| *n == mv));
                self.vars.set("VAR_RESULT", slot.map(|s| s as u16).unwrap_or(6));
                if let Some(mon) = slot.and_then(|s| self.party.get(s)) {
                    let species = self.pokedex.native_species_id(mon.species_data()).unwrap_or(0);
                    self.vars.set("VAR_0x8004", species);
                }
            }
            "setfieldeffectargument" => {
                let slot: u16 = arg(0).parse().unwrap_or(0);
                let value = self.token_value(arg(1));
                self.field_effect_args.insert(slot, value);
            }
            "dofieldeffect" => {
                // `FieldEffectStart`: the port runs the field moves it has
                // (CUT / ROCK SMASH / STRENGTH / SURF / WATERFALL / DIVE /
                // FLASH go through the same code the button paths use); an
                // effect it does not implement stops the run cleanly rather
                // than half-playing one.
                let effect = arg(0).to_string();
                if !self.run_field_effect(&effect) {
                    return ScriptFlow::Done;
                }
            }
            "waitfieldeffect" => {
                // `ScrCmd_waitfieldeffect` (src/scrcmd.c): the field effect's
                // task is over — for the heal that is the fanfare's own end
                // (`PokeballGlowEffect_WaitForSound`), and for the Hall of
                // Fame's record the same wait without a fanfare to hold it.
                if self.deoxys_shatter.is_some() || self.poke_heal.is_some_and(|h| h.effect_active())
                    || self.deoxys_rock_burst.is_some()
                    || self.photo_flash.is_some()
                {
                    run.wait = ScriptWait::FieldEffect;
                    return ScriptFlow::Wait;
                }
            }
            "copyobjectxytoperm" => {
                // OverrideTemplateCoordsForObjectEvent copies currentCoords to
                // the saved template. It never changes live initialCoords.
                if let ScriptObject::Npc(i) = self.script_object_arg(arg(0), run.owner) {
                    if !self.npcs[i].hidden {
                        let tile = self.npcs[i].tile();
                        if let Some(local) = self.npcs[i].local_id.clone() {
                            self.record_template_write(&local, ObjectTemplateWrite::Position(tile.0,tile.1));
                        }
                    }
                }
            }
            "delay" => {
                run.delay = arg(0).parse().unwrap_or(0);
                if run.delay > 0 {
                    return ScriptFlow::Wait;
                }
            }
            "delayvar" => {
                run.delay = self.var_value(arg(0)) as u32;
                if run.delay > 0 {
                    return ScriptFlow::Wait;
                }
            }
            "playse" => {
                if let Some(id) = self.sfx.sound_id(arg(0)) {
                    self.sfx.play(id);
                }
            }
            "playfanfare" => {
                let id = firered_data::sfx::id_of(arg(0))
                    .or_else(|| firered_data::sfx::id_of("MUS_OBTAIN_ITEM"));
                if let Some(id) = id {
                    self.sfx.fanfare(id);
                }
            }
            "playbgm" => {
                if let Some(id) = self.sfx.music_id(arg(0)) {
                    if matches!(arg(1),"TRUE"|"1") {self.saved_bgm=Some(id);}
                    self.sfx.play_new_map_music(id);
                }
            }
            "playmoncry" => {
                // `playmoncry SPECIES, CRY_MODE`: the port's bus takes the
                // species' name and the mode (`cries::cry` is the table). The
                // species may also arrive as a number or a var — the Route 5
                // day care's lines play the cry of `VAR_0x8005`, which
                // `GetSelectedMonNicknameAndSpecies` answered with a species id
                // (M768) — so the token goes through `species_token`.
                let species = self.species_token(arg(0));
                if self.pokedex.cry_clip(&species).is_some() {
                    let mode = firered_data::cries::CryMode::from_script_constant(arg(1))
                        .unwrap_or_else(|| firered_data::cries::CryMode::from_id(self.token_value(arg(1)) as u8));
                    self.sfx.script_cry(&species, mode);
                }
            }
            "special" => return self.execute_special_command(run, arguments),
            "specialvar" => return self.execute_special_var_command(run, arguments),
            "giveitem" => {
                // `giveitem item, amount` is `setorcopyvar VAR_0x8000, item` +
                // `setorcopyvar VAR_0x8001, amount` + `callstd STD_OBTAIN_ITEM`
                // (asm/macros/event.inc:1787-1791), and the extractor pulls the
                // std script's own closure into this table (M745): the item
                // goes in through `additem`, and the fanfare, "Obtained the X!"
                // and "put the X in the … pocket" boxes are the corpus' own
                // rows. The call rides the run's frame stack.
                let item = self.item_token(arg(0));
                let amount: u16 = if arg(1).is_empty() { 1 } else { self.token_value(arg(1)).max(1) };
                if !item.is_empty() && !self.push_std_script(run, "Std_ObtainItem") {
                    return ScriptFlow::Done;
                }
                self.vars.set("VAR_0x8000", item_id_of(&self.items, &item));
                self.vars.set("VAR_0x8001", amount);
            }
            "giveitem_msg" => {
                // additem followed by msgreceiveditem's original standard
                // script, in the same ScriptContext (event.inc:1819-1822).
                let item = self.item_token(arg(1));
                let amount = if arg(2).is_empty() { 1 } else { self.token_value(arg(2)) };
                if !self.start_received_item_macro(run, arg(0), &item, amount, arg(3)) {
                    return ScriptFlow::Done;
                }
                let added = self.add_bag_item(&item, amount);
                if added {
                    self.record_obtained_story_item_quest_log(&item);
                }
                self.vars.set("VAR_RESULT", u16::from(added));
            }
            "checkitemtype" => {
                // `ScrCmd_checkitemtype` (src/scrcmd.c:500-506):
                // `gSpecialVar_Result = GetPocketByItemId(VarGet(item))` — the
                // *pocket id* `EventScript_BufferPocketNameTryFanfare`'s `switch`
                // compares (`POCKET_ITEMS` 1 … `POCKET_BERRY_POUCH` 5,
                // include/constants/global.h:50-54).
                let item = self.item_token(arg(0));
                let pocket = self.items
                    .get(&item)
                    .and_then(|d| d.pocket.clone())
                    .unwrap_or_else(|| "ITEMS".to_string());
                let id = match pocket.as_str() {
                    "KEY_ITEMS" => 2,
                    "POKE_BALLS" => 3,
                    "TM_CASE" => 4,
                    "BERRY_POUCH" => 5,
                    _ => 1,
                };
                self.vars.set("VAR_RESULT", id);
            }
            "finditem" => {
                // `finditem item, amount` = the same two `setorcopyvar`s +
                // `callstd STD_FIND_ITEM` (asm/macros/event.inc:1795-1799).
                // `Std_FindItem` (data/scripts/obtain_item.inc:104-120) is what
                // runs: `checkitemspace`, the pocket's own name, the fanfare,
                // "found one X!", the put-away box — or, with no room, "Too
                // bad! The BAG is full…" and `VAR_RESULT` false, which is what
                // leaves the ball on the ground (M745).
                let item = self.item_token(arg(0));
                let amount: u16 = if arg(1).is_empty() { 1 } else { self.token_value(arg(1)).max(1) };
                if !item.is_empty() && !self.push_std_script(run, "Std_FindItem") {
                    return ScriptFlow::Done;
                }
                self.vars.set("VAR_0x8000", item_id_of(&self.items, &item));
                self.vars.set("VAR_0x8001", amount);
            }
            "checkitemspace" => {
                // `ScrCmd_checkitemspace` (src/scrcmd.c:482-489):
                // `gSpecialVar_Result = CheckBagHasSpace(VarGet(item),
                // (u8)VarGet(quantity))`, and the macro's `quantity` defaults to
                // 1 (asm/macros/event.inc:538-542). Both arguments are read
                // through `VarGet`, so a literal `ITEM_*` passes through and a
                // `VAR_*` is dereferenced — `item_token` does both.
                let item = self.item_token(arg(0));
                let qty: u16 = if arg(1).is_empty() { 1 } else { self.token_value(arg(1)).max(1) };
                self.vars.set("VAR_RESULT", u16::from(self.bag.can_add_with_items(&self.items, &item, qty)));
            }
            // ── M577: the command long tail ──
            "givemon" => self.run_givemon(&stmt.args),
            "giveegg" => self.run_giveegg(arg(0)),
            "getpartysize" => {
                // `ScrCmd_getpartysize` (src/scrcmd.c:877-881).
                self.vars.set("VAR_RESULT", self.party.len() as u16);
            }
            "additem" => {
                // `ScrCmd_additem` (:463-471): `AddBagItem`, which is what the
                // port's bag already models.
                let item = self.item_token(arg(0));
                // The macro's `quantity` defaults to 1 when the script omits
                // it (asm/macros/event.inc:522-534).
                let qty: u16 = if arg(1).is_empty() { 1 } else { self.token_value(arg(1)).max(1) };
                let added = self.add_bag_item(&item, qty);
                if added {
                    self.record_obtained_story_item_quest_log(&item);
                }
                self.vars.set("VAR_RESULT", u16::from(added));
            }
            "removeitem" => {
                // `ScrCmd_removeitem` (:473-481) → `RemoveBagItem`
                // (src/item.c:264-300): one stack must hold the whole amount.
                let item = self.item_token(arg(0));
                let qty: u16 = if arg(1).is_empty() { 1 } else { self.token_value(arg(1)) };
                let removed = self.bag.count(&item) >= qty && qty > 0 && {
                    for _ in 0..qty {
                        self.bag.take(&item);
                    }
                    true
                };
                self.vars.set("VAR_RESULT", u16::from(removed));
            }
            "setmonmove" => {
                // `ScrCmd_setmonmove` (:1767-1774) → `ScriptSetMonMoveSlot`
                // (src/script_pokemon_util.c:148-160).
                let party_index = self.token_value(arg(0)) as usize;
                let slot = self.token_value(arg(1)) as usize;
                let mv = self.move_token(arg(2));
                let idx = if party_index >= self.party.len() {
                    self.party.len().saturating_sub(1)
                } else {
                    party_index
                };
                if let Some(m) = self.party.get_mut(idx) {
                    if slot < 4 {
                        let pp = self.pokedex.move_(&mv).map(|d| d.pp).unwrap_or(0);
                        while m.moves.len() <= slot {
                            m.moves.push((String::new(), 0));
                        }
                        m.moves[slot] = (mv.clone(), pp);
                        if !m.known_moves.iter().any(|k| *k == mv) {
                            m.known_moves.push(mv);
                        }
                    }
                }
            }
            "setmetatile" => {
                // `ScrCmd_setmetatile` (:2103-2115): the id replaces the
                // block's metatile field, the elevation survives
                // (`MapGridSetMetatileIdAt`, src/fieldmap.c:401-409), and
                // `isImpassable` sets both collision bits.
                let x = self.token_value(arg(0)) as i32;
                let y = self.token_value(arg(1)) as i32;
                let id = self.token_value(arg(2)) & 0x3FF;
                let impassable = self.token_value(arg(3)) != 0;
                let old = self.map.block_at(x, y);
                let block = id | (old & 0xF000) | if impassable { 0xC00 } else { 0 };
                self.map.set_block(x, y, block);
            }
            "checkcoins" => {
                // `ScrCmd_checkcoins` (:2197-2202): the purse lands in the
                // named var.
                let coins = self.coins.min(u16::MAX as u32) as u16;
                self.vars.set(arg(0), coins);
            }
            "addcoins" => {
                // `ScrCmd_addcoins` (:2204-2213) → `AddCoins` (src/coins.c:
                // 21-39). Note the answer is inverted: FALSE means it worked.
                let n = self.token_value(arg(0)) as u32;
                let worked = if self.coins >= 9999 {
                    false
                } else {
                    self.coins = (self.coins + n).min(9999);
                    true
                };
                self.vars.set("VAR_RESULT", u16::from(!worked));
            }
            "removecoins" => {
                // `ScrCmd_removecoins` (:2215-2224) → `RemoveCoins`
                // (src/coins.c:41-49), same inverted answer.
                let n = self.token_value(arg(0)) as u32;
                let worked = self.coins >= n;
                if worked {
                    self.coins -= n;
                }
                self.vars.set("VAR_RESULT", u16::from(!worked));
            }
            "showmonpic" => {
                // `ScrCmd_showmonpic` (:1520-1529) → `ScriptMenu_ShowPokemonPic`
                // (src/script_menu.c:1065-1080): an 8x8-tile window at (x, y)
                // with the mon's 64x64 pic over it. ScrCmd_showmonpic then
                // calls PlayCry_Script, even if the picture service rejects
                // an already-open picture; the service itself is silent.
                let species = self.species_token(arg(0));
                let x = self.token_value(arg(1)) as u8;
                let y = self.token_value(arg(2)) as u8;
                self.show_field_mon_picture(species.clone(), x, y);
                if self.pokedex.cry_clip(&species).is_some() {
                    self.sfx.script_cry(&species, firered_data::cries::CryMode::Normal);
                }
            }
            "hidemonpic" => {
                if self.hide_field_picture(field_picture_game::Kind::Mon) {
                    run.wait = ScriptWait::Picbox;
                    return ScriptFlow::Wait;
                }
            }
            "getplayerxy" => {
                // `ScrCmd_getplayerxy` (asm/macros/event.inc:509-512): the
                // player's zero-indexed tile into the two named vars.
                // OnTransition runs before player objects are spawned;
                // native getplayerxy reads the already-updated save position.
                let (x, y) = self.transition_player_coords.unwrap_or_else(|| self.actor.tile());
                self.vars.set(arg(0), x as u16);
                self.vars.set(arg(1), y as u16);
            }
            "fadenewbgm" => {
                // `ScrCmd_fadenewbgm` (src/scrcmd.c:947-954) →
                // `Overworld_ChangeMusicTo` (src/overworld.c:1096-1101): if the
                // song actually changes, it fades out (speed 8) and the new one
                // starts — the same path the map loads' own music uses. The
                // command does not block.
                let id = self.sfx.music_id(arg(0)).unwrap_or(0);
                if self.sfx.current_bgm() != Some(id) {
                    self.sfx.fade_out_and_play_new_map_music(id,8);
                }
            }
            "fadedefaultbgm" => {
                // `ScrCmd_fadedefaultbgm` (src/scrcmd.c:939-945):
                // `Overworld_ChangeMusicToDefault` (src/overworld.c:1089-1094)
                // — back to the *map's* own song (`GetCurrLocationDefaultMusic`
                // reads the location's header, not the save's music slot). The
                // saved slot is what a battle or a scene returns the field to,
                // see `play_special_map_music` (M587).
                if let Some(id)=firered_data::sfx::id_of(GameMap::music(self.map.name())) {
                    if self.sfx.current_bgm()!=Some(id) {self.sfx.fade_out_and_play_new_map_music(id,8);}
                }
            }
            // ── M578: the third batch ──
            "checkitem" => {
                // `ScrCmd_checkitem` (:491-498) → `CheckBagHasItem`; the
                // macro's quantity defaults to 1.
                let item = self.item_token(arg(0));
                let qty: u16 = if arg(1).is_empty() { 1 } else { self.token_value(arg(1)) };
                self.vars.set("VAR_RESULT", u16::from(self.bag.count(&item) >= qty));
            }
            "msgreceiveditem" => {
                let item = self.item_token(arg(1));
                let amount = if arg(2).is_empty() { 1 } else { self.token_value(arg(2)) };
                if !self.start_received_item_macro(run, arg(0), &item, amount, arg(3)) {
                    return ScriptFlow::Done;
                }
            }
            "putitemaway" => {
                // Original macro loads item/amount and calls Std_PutItemAway:
                // plural item, real pocket name, and the put-away msgbox.
                let item = self.item_token(arg(0));
                let amount = if arg(1).is_empty() { 1 } else { self.token_value(arg(1)) };
                if !self.push_std_script(run, "Std_PutItemAway") {
                    self.note_script_gap("Std_PutItemAway");
                    return ScriptFlow::Done;
                }
                self.vars.set("VAR_0x8000", item_id_of(&self.items, &item));
                self.vars.set("VAR_0x8001", amount);
            }
            "addmoney" => {
                // `ScrCmd_addmoney` (:1798-1806); the second byte is the
                // ROM's "ignore" flag (0 = do it).
                let amount = self.script_money_amount(arg(0));
                if self.token_value(arg(1)) == 0 {
                    self.money = self.money.saturating_add(amount).min(999_999);
                }
            }
            "removemoney" => {
                // `ScrCmd_removemoney` (:1808-1816) → `RemoveMoney`.
                let amount = self.script_money_amount(arg(0));
                if self.token_value(arg(1)) == 0 {
                    self.money = self.money.saturating_sub(amount);
                }
            }
            "checkmoney" => {
                // `ScrCmd_checkmoney` (:1818-1826) → `IsEnoughMoney`.
                let amount = self.script_money_amount(arg(0));
                if self.token_value(arg(1)) == 0 {
                    self.vars.set("VAR_RESULT", u16::from(self.money >= amount));
                }
            }
            "showmoneybox" => {
                // `ScrCmd_showmoneybox` (:1828-1837) → `DrawMoneyBox`: the
                // 8x3-tile window at (x + 1, y + 1).
                let x = self.token_value(arg(0)) as i32;
                let y = self.token_value(arg(1)) as i32;
                if arg(2).parse::<u16>().unwrap_or(0) == 0 {
                    self.money_box = Some((x, y));
                }
            }
            "hidemoneybox" => self.money_box = None,
            "updatemoneybox" => {
                // `ScrCmd_updatemoneybox` (:1848-1857) → the amount inside the
                // box is refreshed; the port draws the live purse every frame,
                // so this is the no-op half of the pair.
            }
            "showcoinsbox" => {
                // `ScrCmd_showcoinsbox` (:1859-1867) → `ShowCoinsWindow`.
                let x = self.token_value(arg(0)) as i32;
                let y = self.token_value(arg(1)) as i32;
                self.coins_box = Some((x, y));
            }
            "hidecoinsbox" => self.coins_box = None,
            "updatecoinsbox" => {
                // `ScrCmd_updatecoinsbox` (:1878-1885) → `PrintCoinsString`;
                // the port's box shows the live count (see `updatemoneybox`).
            }
            "setstepcallback" => {
                self.ice_step = (arg(0) == "STEP_CB_ICE" || self.token_value(arg(0)) == 4)
                    .then(IceStepTask::default);
            }
            "warphole" => {
                if run.label == studio_scene_preview::DRAFT_LABEL {
                    return self.studio_script_warp(run, &stmt.args, true);
                }
                // ScrCmd_warphole carries the current destination coordinates,
                // not a ladder's warp-id coordinates. Its caller already ran
                // the hide, SE_FALL and delays, so only arrival remains here.
                let (x, y) = self.actor.tile();
                let dest = GameMap::name_of_map_id(arg(0))
                    .map(|name| (name.to_string(), x, y));
                let Some(dest) = dest else { return ScriptFlow::Done };
                self.enter_map(&dest.0, dest.1, dest.2);
                self.start_fall_arrival();
                self.warp_anim = Some(WarpAnim {
                    kind: WarpKind::Fall, stage: 2, frame: 0, door: (x, y),
                    dest, dest_warp_id: -1, offset: (0, 0), forest: None, weather_fade: None,
                });
                run.wait = ScriptWait::Warp;
                return ScriptFlow::Wait;
            }
            "setwarp" => {
                // ScrCmd_setwarp -> SetWarpDestination: signed-byte ID/coords
                // and preserved warp padding, without a map load or movement.
                let Some(map) = GameMap::name_of_map_id(arg(0)) else { return ScriptFlow::Done };
                let (id, x, y) = match stmt.args.len() {
                    1 => (-1, -1, -1),
                    2 => (self.token_value(arg(1)) as u8 as i8, -1, -1),
                    3 => (-1, self.token_value(arg(1)) as u8 as i8 as i32, self.token_value(arg(2)) as u8 as i8 as i32),
                    _ => (self.token_value(arg(1)) as u8 as i8,
                          self.token_value(arg(2)) as u8 as i8 as i32, self.token_value(arg(3)) as u8 as i8 as i32),
                };
                let padding = self.warp_destination.0[3];
                self.warp_destination = Self::native_warp_data(map, x, y, id);
                self.warp_destination.0[3] = padding;
            }
            "warp" | "warpsilent" | "warpspinenter" => {
                if run.label == studio_scene_preview::DRAFT_LABEL {
                    return self.studio_script_warp(run, &stmt.args, false);
                }
                if let Some((map,x,y,id))=self.resolve_script_warp(&stmt.args) {
                    self.enter_map_at_warp(&map,x,y,id);
                } else {return ScriptFlow::Done;}
            }
            "opendoor" | "closedoor" => {
                // `ScrCmd_opendoor`/`_closedoor` (:2119-2140): the door's own
                // animation (`FieldAnimateDoorOpen`/`Close`, src/field_door.c:
                // 457-477) + its SE. The port's `SceneDoor` runs the same
                // 16-frame animation; the script's door stays at its final
                // frame until the other command (the ROM leaves the door's
                // metatile set the same way).
                let x = self.token_value(arg(0)) as i32;
                let y = self.token_value(arg(1)) as i32;
                let opening = stmt.cmd == "opendoor";
                if opening { self.play_door_sound(x, y); }
                self.scene_door = Some(SceneDoor { x, y, opening, frame: 0, hold: true });
            }
            "waitdooranim" => {
                // `ScrCmd_waitdooranim` (:2150-2154): hold until the
                // animation task ends (`IsDoorAnimationStopped`).
                if self.scene_door.is_some() {
                    run.wait = ScriptWait::Door;
                    return ScriptFlow::Wait;
                }
            }
            "setobjectxy" => {
                // TryMoveObjectEventToMapCoords affects an active object only,
                // with s16 coordinates; it does not change the saved template.
                let x = self.token_value(arg(1)) as i16 as i32;
                let y = self.token_value(arg(2)) as i16 as i32;
                match self.script_object_arg(arg(0), run.owner) {
                    ScriptObject::Player => {
                        self.clear_held_owner(ObjectSlotOwner::Player);
                        self.end_shadow(ObjectSlotOwner::Player);
                        for task in &mut self.movements {
                            if task.target.is_none() && !task.camera { task.clear_held_action(); }
                        }
                        self.player_script_dir = None;
                        self.player_script_run = false;
                        self.player_in_place = None;
                        let facing = self.actor.facing();
                        self.actor.place(x, y, facing);
                        self.reposition_object_coordinates(ObjectSlotOwner::Player,(x,y));
                        self.center_camera();
                    }
                    ScriptObject::Npc(i) if self.npcs[i].active => {
                        self.clear_held_owner(ObjectSlotOwner::Npc(i));
                        self.end_shadow(ObjectSlotOwner::Npc(i));
                        for task in &mut self.movements {
                            if task.target == Some(i) && !task.camera { task.clear_held_action(); }
                        }
                        // ResetObjectEventFldEffData clears singleMovementActive
                        // and sprite data[1/2], so the old AI step cannot land.
                        self.npcs[i].walking_to = None;
                        self.npcs[i].walk_in_place = false;
                        self.npcs[i].script_step = false;
                        self.npcs[i].cooldown = 0;
                        self.npcs[i].px = (x * MT) as f32;
                        self.npcs[i].py = (y * MT) as f32;
                        self.reposition_object_coordinates(ObjectSlotOwner::Npc(i),(x,y));
                    }
                    ScriptObject::Camera(i) => {
                        self.clear_held_owner(ObjectSlotOwner::Camera(i));
                        self.end_shadow(ObjectSlotOwner::Camera(i));
                        for task in &mut self.movements {
                            if task.camera && task.camera_event == Some(i) { task.clear_held_action(); }
                        }
                        self.camera_events[i].current = (x, y);
                        self.reposition_object_coordinates(ObjectSlotOwner::Camera(i),(x,y));
                        self.set_camera_event_position(i, ((x * MT) as f32, (y * MT) as f32));
                        self.center_camera();
                    }
                    _ => {}
                }
            }
            "setobjectxyperm" => {
                // `ScrCmd_setobjectxyperm` (:1084-1093) →
                // `SetObjEventTemplateCoords`: the object's template coords.
                // The spawn that follows this load's `OnTransition` reads the
                // new tile (M587). Active object coordinates are untouched.
                let (x, y) = (self.token_value(arg(1)) as i16 as i32, self.token_value(arg(2)) as i16 as i32);
                if let Some(local) = self.template_target(arg(0), run.owner) {
                    self.record_template_write(&local, ObjectTemplateWrite::Position(x, y));
                } else if let Some(local) = self.native_template_local_id(arg(0), run.owner) {
                    self.write_native_object_template(local, &ObjectTemplateWrite::Position(x, y));
                }
            }
            // SetSavedWeather queues a saved code; DoCurrentWeather starts
            // its task. Positive gamma transitions now reach field palettes.
            // Particle effects and their finish callbacks remain separate.
            "setweather" => {
                let code=self.token_value(arg(0)) as u8;
                self.saved_weather = Some(if code<=14 {code} else {0});
            }
            "resetweather" => {
                self.saved_weather=Some(self.map.instance_weather());
            }
            "doweather" => {
                self.field_weather = self.saved_weather.unwrap_or_else(||
                    self.map.instance_weather());
                self.weather_gamma.request(self.field_weather);
            }
            // `ScrCmd_turnobject` (src/scrcmd.c:1153-1160) →
            // `ObjectEventTurnByLocalIdAndMap`: the object faces `DIR_*`.
            "turnobject" => {
                let d = match self.token_value(arg(1)) {
                    1 => Direction::Down,
                    2 => Direction::Up,
                    3 => Direction::Left,
                    4 => Direction::Right,
                    _ => Direction::Down,
                };
                match self.script_object_arg(arg(0), run.owner) {
                    ScriptObject::Npc(i) => self.npcs[i].set_facing(d),
                    // `LOCALID_PLAYER` is `gPlayerAvatar`'s own object event;
                    // the harbor and Resort Gorgeous `OnWarp`s turn the player
                    // this way.
                    ScriptObject::Player => self.set_player_facing(d),
                    _ => {}
                }
            }
            // `ScrCmd_setobjectmovementtype` (:1162-1169) →
            // `SetObjEventTemplateMovementType`: the object's movement type.
            // Existing live ObjectEvents are untouched; the next spawn
            // reads the saved template's new movement type.
            "setobjectsubpriority" | "resetobjectsubpriority" => {
                let map = GameMap::name_of_map_id(arg(1)).unwrap_or(arg(1));
                if let Some(local) = self.local_id_number(arg(0)) {
                    if let Some(owner) = self.movement_object_owner(map,local) {
                        let fixed = stmt.cmd == "setobjectsubpriority";
                        let sub = fixed.then(|| (self.token_value(arg(2)) as u8).wrapping_add(83));
                        self.set_object_fixed_priority(owner,fixed,sub);
                        if !fixed {
                            if let Some(slot) = self.object_slot_for(owner) {self.object_priority_ground_pending[slot]=true;}
                        }
                    }
                }
            }
            "setobjectmovementtype" => {
                let want = arg(1).to_string();
                if let Some(local) = self.template_target(arg(0), run.owner) {
                    self.record_template_write(&local, ObjectTemplateWrite::Movement(want));
                } else if let Some(local) = self.native_template_local_id(arg(0), run.owner) {
                    self.write_native_object_template(local, &ObjectTemplateWrite::Movement(want));
                }
            }
            // `ScrCmd_savebgm` (:933-937) → `Overworld_SetSavedMusic`
            // (src/overworld.c:1048-1051): the song the *field* comes back to
            // (`play_special_map_music`), which is what the ferry scenes save.
            // A map load clears it (`Overworld_ClearSavedMusic`, :1053-1056,
            // called from the loaders at :769/:806) (M587).
            "savebgm" => {
                self.saved_bgm = self.sfx.music_id(arg(0));
            }
            // `ScrCmd_fadeoutbgm` (src/scrcmd.c:956-968): the BGM fades to
            // silence and the command *blocks* until the player pauses
            // (`IsBGMPausedOrStopped`, src/sound.c:293-300). The fade is
            // `FadeOutBGMTemporarily(4 * speed)` (:288-291, 4 when the
            // argument is 0) and the 64-unit volume walks down 4 a step, one
            // step every `4 * speed` frames (src/m4a.c:207-217, FadeOutBody
            // :694-748) — 16 steps, so the script waits `64 * speed` frames.
            "fadeoutbgm" => {
                let speed = arg(0).parse::<u32>().unwrap_or(0).max(1);
                self.sfx.fade_music((4 * speed) as u8, false);
                run.delay = 64 * speed;
                return ScriptFlow::Wait;
            }
            // `ScrCmd_fadeinbgm` (:970-981): the same 16 steps back up, and
            // *not* blocking (the ROM sets no native script here).
            "fadeinbgm" => {
                let speed = arg(0).parse::<u32>().unwrap_or(0).max(1);
                self.sfx.fade_music((4 * speed) as u8, true);
            }
            // `ScrCmd_setworldmapflag` (src/scrcmd.c:597-603): the region map
            // marks the map as entered (`MapPreview_SetFlag`). The port's
            // region map *is* the flag table (`FLAG_WORLD_MAP_*` are in
            // `assets/flags.json`), so the flag is the whole state (M587).
            "setworldmapflag" => {
                if firered_data::quest_log::records_arrival_flag(arg(0)) {
                    self.quest_log_arrival_pending = !self.has_flag(arg(0));
                }
                self.set_flag(arg(0));
            }
            // `ScrCmd_setrespawn` (:2074-2080) → `SetLastHealLocationWarp`
            // (src/overworld.c:632-637): the id picks a row of the ROM's heal
            // table (`src/data/heal_locations.h`, `assets/heal_locations.json`)
            // and the port's whiteout point becomes that row's *centre* — a
            // whiteout warps into the Pokémon Center, not onto the town tile
            // (`SetWhiteoutRespawnWarpAndHealerNpc`, src/heal_location.c:80-120,
            // including its four per-centre tiles) (M587).
            "setrespawn" => {
                if let Some(row) = firered_data::heal_locations::table()
                    .get(arg(0).trim_start_matches("HEAL_LOCATION_")) {
                    self.last_heal_warp.set_location(row);
                    self.last_heal_id = Some(arg(0).trim_start_matches("HEAL_LOCATION_").to_string());
                    if let Some((map, x, y)) = self.heal_location_spawn(arg(0)) {
                        self.last_heal = Some((map, x, y));
                    }
                }
            }
            // `ScrCmd_setescapewarp` (src/scrcmd.c:855-865) —
            // `SetEscapeWarp(mapGroup, mapNum, warpId, x, y)` →
            // `gSaveBlock1Ptr->escapeWarp` (src/overworld.c:651-654): where DIG
            // / ESCAPE ROPE / TELEPORT put the player back, and where the region
            // map's own "you are here" marker sits. The port has carried that
            // field since M580 (`escape_warp`); before M1079 the only writer
            // was `UpdateEscapeWarp`'s outdoor→indoor record
            // (src/overworld.c:642-648, `warp_record` below). The macro's own
            // three-vs-four argument shapes (`formatwarp`,
            // asm/macros/event.inc:405-424) both end in an x/y pair, so the
            // last two tokens are the destination tile either way — Berry
            // Forest uses the three-argument one (`MAP_THREE_ISLAND_BOND_BRIDGE,
            // 12, 6`), the Pattern Bush the four-argument one (`…, 255, 64,
            // 10`, i.e. `WARP_ID_NONE` + coords) (M1079).
            "setescapewarp" => {
                if let Some(map) = firered_data::maps::GameMap::name_of_map_id(arg(0)) {
                    let (id,x,y)=match stmt.args.len() {
                        1=>(-1,-1,-1),
                        2=>(self.token_value(arg(1)) as i8,-1,-1),
                        3=>(-1,self.token_value(arg(1)) as i16 as i32,self.token_value(arg(2)) as i16 as i32),
                        _=>(self.token_value(arg(1)) as i8,self.token_value(arg(2)) as i16 as i32,self.token_value(arg(3)) as i16 as i32),
                    };
                    self.set_escape_warp(map,id,x,y);
                }
            }
            // `ScrCmd_setmaplayoutindex` (src/scrcmd.c:711-717) →
            // `SetCurrentMapLayout(index)`: the map swaps to another layout
            // (the DUG_OUT tunnel, the calm-water Seafoam floors, the open-door
            // Seven Island room). The port keeps one layout per map and carries
            // the *difference* of each swapped-to layout, so the command applies
            // that diff (see `apply_map_layout_index`); the swaps the port has
            // no data for are named in the notes.
            "setmaplayoutindex" => self.apply_map_layout_index(arg(0)),
            // ScrCmd_braillemessage prints immediately and does not stop
            // the script; its following waitbuttonpress owns the input wait.
            "braillemessage" => {
                let Some(text) = firered_data::text_lines::braille(arg(0)) else {
                    return ScriptFlow::Done;
                };
                self.braille_window = Some(text.strip_suffix('$').unwrap_or(text).to_string());
                self.dialogue = Some(Dialogue::braille(
                    text.strip_suffix('$').unwrap_or(text),
                ));
            }
            // `ScrCmd_getbraillestringwidth` (:1570-1578): the slab's width
            // into VAR_0x8004 (the caller uses it to place the cursor).
            "getbraillestringwidth" => {
                let w = firered_data::text_lines::braille(arg(0))
                    .map(|t| {
                        let slab = t.strip_suffix('$').unwrap_or(t);
                        firered_data::font::BrailleFont::width(slab) as i32
                    })
                    .unwrap_or(0);
                self.vars.set("VAR_0x8004", w.max(0) as u16);
            }
            // `ScrCmd_playslotmachine` (:1980-1987): the minigame takes the
            // screen (`CB2_RunSlotMachine`) and the script stops until the
            // field callback resumes it — the port's `self.slots` *is* that
            // session (M525), so the run waits on it like a `waitstate`.
            "playslotmachine" => {
                let idx = self.token_value(arg(0)) as u8;
                self.begin_slot_machine(idx);
                run.wait = ScriptWait::Overlay;
                return ScriptFlow::Wait;
            }
            // `ScrCmd_setdynamicwarp` (:819-829): the destination a
            // `MAP_DYNAMIC` warp goes to (the elevators' floor pick).
            "setdynamicwarp" => {
                if let Some((map,x,y,id))=self.resolve_script_warp(&stmt.args) {
                    self.dynamic_warp_dest=Some((map,x,y));
                    self.dynamic_warp_dest_id=Some(id);
                }
            }
            // `trainerbattle_earlyrival TRAINER, FLAGS, DEFEAT, VICTORY`
            // (asm/macros/event.inc:777-779 → TRAINER_BATTLE_EARLY_RIVAL,
            // src/battle_setup.c:822-824): no intro speech, and the outcome
            // lands in VAR_RESULT as TRUE when the player was beaten
            // (`CB2_EndTrainerBattle`, :906-940) with the rival's own lines.
            "trainerbattle_earlyrival" => {
                let tid = arg(0).trim_start_matches("TRAINER_").to_string();
                if self.defeated_trainers.contains(&tid) {
                    return ScriptFlow::Continue;
                }
                let flags = self.token_value(arg(1));
                // `trainerbattle TRAINER_BATTLE_EARLY_RIVAL, …, pointer1,
                // pointer2` (asm/macros/event.inc:731-733): pointer1 is the
                // rival's *defeat* speech (printed when the player wins) and
                // pointer2 the *victory* speech — only this battle mode loads
                // it (`sEarlyRivalBattleParams`, src/battle_setup.c:155-166).
                self.pending_defeat_text =
                    firered_data::text_lines::line(arg(2)).map(|t| self.expand_text(t));
                self.pending_victory_text =
                    firered_data::text_lines::line(arg(3)).map(|t| self.expand_text(t));
                self.early_rival_battle = Some((tid.clone(), flags));
                self.start_trainer_battle(&tid);
                run.last_trainer = Some(Self::base_trainer_id(&tid));
                run.wait = ScriptWait::Battle(tid);
                return ScriptFlow::Wait;
            }
            "random" => {
                // ScrCmd_random reads one VarGet halfword, not a lower/upper
                // interval. The retail unsigned remainder helper returns zero
                // for a zero divisor, after Random has still run once.
                let token = arg(0);
                let max = if firered_data::vars::Vars::shared().num(token).is_some() {
                    self.vars.get(token)
                } else if let Some(hex) = token.strip_prefix("0x").or_else(|| token.strip_prefix("0X")) {
                    u16::from_str_radix(hex,16).unwrap_or(0)
                } else { self.token_value(token) };
                let value = self.rng.next(u32::from(max).max(1)) as u16;
                self.vars.set("VAR_RESULT", value);
            }
            "seteventmon" => {
                let species = self.species_token(arg(0));
                let level = self.token_value(arg(1));
                let item = self.item_token(arg(2));
                self.vars.set("VAR_0x8004", self.pokedex.native_species_id(&species).unwrap_or(0));
                self.vars.set("VAR_0x8005", level);
                self.vars.set("VAR_0x8006", item_id_of(&self.items, &item));
                self.create_enemy_event_mon();
            }
            "setwildbattle" => {
                // ScrCmd_setwildbattle creates the enemy immediately, before
                // dowildbattle. Scripted encounters use CreateMon's untargeted
                // Random32 PID, not GenerateWildMon's nature rejection loop.
                let species = self.species_token(arg(0));
                if self.pokedex.species(&species).is_none() {
                    self.note_script_gap("setwildbattle: species has no imported statistics");
                    return ScriptFlow::Continue;
                }
                let level = self.token_value(arg(1)) as u8;
                let item = self.item_token(arg(2));
                let mon = self.create_scripted_mon(&species, level,
                    (!item.is_empty() && item != "NONE").then_some(item));
                self.scripted_wild = Some((species, level));
                self.prepared_enemy_mon = Some(mon);
            }
            "dowildbattle" => {
                // `ScrCmd_dowildbattle` (src/scrcmd.c:1945-1950):
                // `StartScriptedWildBattle()` then `ScriptContext_Stop()` — the
                // battle runs on its own and the field re-enables the script
                // when it is over, so the run waits the same way it does for a
                // `trainerbattle*` (the statement after it runs next).
                let Some((species, level)) = self.scripted_wild.clone() else {
                    return ScriptFlow::Done;
                };
                self.queue_field_wild_battle((species, level), true);
                run.wait = ScriptWait::Battle(String::new());
                return ScriptFlow::Wait;
            }
            "trainerbattle_single" | "trainerbattle_double" | "trainerbattle_no_intro" => {
                let tid = arg(0).trim_start_matches("TRAINER_").to_string();
                // `EventScript_TryDoNormalTrainerBattle` (data/scripts/
                // trainer_battle.inc:8-20): `Script_HasTrainerBeenFought` TRUE
                // takes `EventScript_NoTrainerBattle` = `gotopostbattlescript`,
                // i.e. the script **skips the battle** and runs on from the
                // statement after it.
                if self.defeated_trainers.contains(&tid) {
                    run.last_trainer = Some(Self::base_trainer_id(&tid));
                    return ScriptFlow::Continue;
                }
                if stmt.cmd == "trainerbattle_double"
                    && firered_data::battle::party::doubles_state(&self.party) != firered_data::battle::party::DoublesState::TwoUsable
                {
                    if let Some(text) = firered_data::text_lines::line(arg(3)) {
                        self.dialogue = Some(Dialogue::with_names(text, &self.player_name, &self.rival_name));
                    }
                    return ScriptFlow::Done;
                }
                let intro = arg(1).to_string();
                // The macro's own `lose_text` (asm/macros/event.inc:739-758):
                // `trainerbattle_single/double TRAINER, intro, lose, …`,
                // `trainerbattle_no_intro TRAINER, lose`. The battle prints it
                // when it is won (M693).
                let lose = if stmt.cmd == "trainerbattle_no_intro" {
                    arg(1).to_string()
                } else {
                    arg(2).to_string()
                };
                // The ROM expands the placeholders when it *prints* (src/text.c
                // StringExpandPlaceholders); the port expands at hand-off, so
                // the battle's pages read "BLUE: …" rather than "{RIVAL}: …".
                let lose_text=self.studio.scene_draft.as_ref().and_then(|draft|draft.texts.get(&lose)).map(String::as_str).or_else(||firered_data::text_lines::line(&lose));
                self.pending_defeat_text = lose_text.map(|t|self.expand_text(t));
                let intro_text=self.studio.scene_draft.as_ref().and_then(|draft|draft.texts.get(&intro)).map(String::as_str).or_else(||firered_data::text_lines::line(&intro));
                if let Some(text) = intro_text.filter(|_|stmt.cmd!="trainerbattle_no_intro") {
                    let p = self.player_name.clone();
                    let r = self.rival_name.clone();
                    self.dialogue = Some(Dialogue::with_names(text, &p, &r));
                }
                self.start_trainer_battle(&tid);
                // `sTrainerABattleScriptRetAddr` (src/battle_setup.c:125):
                // `InitTrainerBattleVariables` resets it on every trainerbattle
                // (:717-722), so a plain macro's battle clears it.
                self.battle_end_script =
                    Self::trainer_event_script(stmt.cmd, &stmt.args);
                run.last_trainer = Some(Self::base_trainer_id(&tid));
                run.wait = ScriptWait::Battle(tid);
                return ScriptFlow::Wait;
            }
            // `trainerbattle_rematch` / `_double` are the same `trainerbattle`
            // with `TRAINER_BATTLE_REMATCH` (asm/macros/event.inc:761-775;
            // src/battle_setup.c:816-822 swaps the opponent for the next
            // stage). The scripts reach them through
            // `specialvar VAR_RESULT, ShouldTryRematchBattle` +
            // `goto_if_eq VAR_RESULT, TRUE, …Rematch` (data/scripts/
            // trainers.inc:2329-2340 and 200-odd siblings).
            "trainerbattle_rematch" | "trainerbattle_rematch_double" => {
                let tid = arg(0).trim_start_matches("TRAINER_").to_string();
                let base = Self::base_trainer_id(&tid);
                // `EventScript_TryDoRematchBattle` (data/scripts/
                // trainer_battle.inc): `IsTrainerReadyForRematch` FALSE takes
                // `EventScript_NoRematchBattle`, which is
                // `gotopostbattlescript` — **no battle at all**. The port has no
                // post-battle-script hook, so the run simply ends there.
                if !self.trainer_ready_for_rematch(&tid, self.rematch_local_id(run.owner)) {
                    // `EventScript_NoRematchBattle` = `gotopostbattlescript`:
                    // skip the battle and run on (the script's own post-battle
                    // line follows).
                    run.last_trainer = Some(base);
                    return ScriptFlow::Continue;
                }
                if stmt.cmd.ends_with("_double") {
                    // `HasEnoughMonsForDoubleBattle` → FALSE takes
                    // `EventScript_NotEnoughMonsForDoubleRematchBattle`, whose
                    // text is the macro's fourth argument.
                    if firered_data::battle::party::doubles_state(&self.party) != firered_data::battle::party::DoublesState::TwoUsable {
                        // `EventScript_NotEnoughMonsForDoubleRematchBattle`
                        // shows the macro's fourth argument and stops.
                        if let Some(text) = self.studio.scene_draft.as_ref().and_then(|d|d.texts.get(arg(3))).map(String::as_str).or_else(||firered_data::text_lines::line(arg(3))) {
                            let p = self.player_name.clone();
                            let r = self.rival_name.clone();
                            self.dialogue = Some(Dialogue::with_names(text, &p, &r));
                            run.wait = ScriptWait::Box;
                            return ScriptFlow::Wait;
                        }
                        return ScriptFlow::Done;
                    }
                }
                if let Some(text) = self.studio.scene_draft.as_ref().and_then(|d|d.texts.get(arg(1))).map(String::as_str).or_else(||firered_data::text_lines::line(arg(1))) {
                    let p = self.player_name.clone();
                    let r = self.rival_name.clone();
                    self.dialogue = Some(Dialogue::with_names(text, &p, &r));
                }
                let lose=self.studio.scene_draft.as_ref().and_then(|d|d.texts.get(arg(2))).map(String::as_str).or_else(||firered_data::text_lines::line(arg(2)));
                self.pending_defeat_text=lose.map(|t|self.expand_text(t));
                self.battle_end_script=None;
                let stage = self.native_rematch_opponent(&tid).unwrap_or_else(|| tid.clone());
                self.start_trainer_battle(&stage);
                self.active_rematch_base = Some(base.clone());
                self.rematch_battle_callback = self.battle.is_some() || self.double_battle.is_some();
                run.last_trainer = Some(base);
                run.wait = ScriptWait::Battle(stage);
                return ScriptFlow::Wait;
            }
            // `ScrCmd_fadescreen` / `fadescreenspeed` (src/scrcmd.c:626-641) →
            // `FadeScreen` (src/field_weather.c:691-757): the whole palette
            // blends to or from black/white, and the script is held until the
            // blend lands (`SetupNativeScript(ctx, IsPaletteNotActive)`).
            "fadescreen" | "fadeout" => {
                self.start_screen_fade(arg(0), 0);
                if self.screen_fade.is_some() {
                    run.wait = ScriptWait::Fade;
                    return ScriptFlow::Wait;
                }
            }
            "fadescreenspeed" => {
                let speed: u8 = arg(1).parse().unwrap_or(0);
                self.start_screen_fade(arg(0), speed);
                if self.screen_fade.is_some() {
                    run.wait = ScriptWait::Fade;
                    return ScriptFlow::Wait;
                }
            }
            _ => return ScriptFlow::Done,
        }
        ScriptFlow::Continue
    }

    /// A `VAR_*`'s current value (`0` for an unset var).
    pub(super) fn var_value(&self, name: &str) -> u16 {
        self.vars.get(name)
    }

    /// A macro argument as a number: decimal, or the `TRUE`/`FALSE` tokens the
    /// scripts compare against.
    /// An `ITEM_*` token (or a var / number holding the item's id) as the
    /// bag's own key (M577).
    /// Put a std script's own label on the run's frame stack — what `callstd`
    /// does in the ROM (M745). Authored programs resolve native standard
    /// helpers from runnable compiled closures, without duplicating them.
    pub(super) fn push_std_script(&mut self, run: &mut ScriptRun, label: &str) -> bool {
        if run.label==studio_scene_preview::DRAFT_LABEL {
            let target=format!("{}{label}",studio_scene_preview::ITEM_STD_PREFIX);
            if self.studio.scene_draft.as_ref().is_some_and(|draft|draft.branches.contains_key(&target)) {run.frames.push((target,0));return true;}
            return false;
        }
        let Some(script) = self.native_script_source(&run.label)
        else {
            return false;
        };
        let scoped = run.frames.last().and_then(|(current, _)| current.split_once("::"))
            .map(|(scope, _)| format!("{scope}::{label}"));
        let target = scoped.as_deref().unwrap_or(label);
        let target = if script.stmts.contains_key(target) {target}
            else if firered_data::object_scripts::is_authored(&run.label) && firered_data::object_scripts::statements(&run.label,label).is_some() {label}
            else {return false;};
        run.call_compiled(target.to_string()).is_ok()
    }

    /// msgreceiveditem loads localData[0], item/amount/fanfare variables,
    /// then callstd STD_RECEIVED_ITEM. Its text, waits, 50-frame delay,
    /// put-away box and color restoration belong to that original script.
    pub(super) fn start_received_item_macro(&mut self, run: &mut ScriptRun, text: &str,
                                 item: &str, amount: u16, fanfare: &str) -> bool {
        if !self.push_std_script(run, "Std_ReceivedItem") {
            self.note_script_gap("Std_ReceivedItem");
            return false;
        }
        run.text_pointer = Some(text.to_string());
        self.vars.set("VAR_0x8000", item_id_of(&self.items, item));
        self.vars.set("VAR_0x8001", amount);
        self.vars.set("VAR_0x8002", if fanfare.is_empty() {
            firered_data::sfx::MUS_LEVEL_UP
        } else {
            firered_data::sfx::id_of(fanfare).unwrap_or_else(|| self.token_value(fanfare))
        });
        true
    }

    pub(super) fn item_token(&self, token: &str) -> String {
        if let Some(name) = token.strip_prefix("ITEM_") {
            return name.to_string();
        }
        let id = self.token_value(token) as usize;
        self.items
            .iter()
            .nth(id)
            .map(|d| d.name.clone())
            .unwrap_or_default()
    }

    /// A `MOVE_*` token (or a var / number holding the move's id) as the
    /// move's own name.
    pub(super) fn move_token(&self, token: &str) -> String {
        if let Some(name) = token.strip_prefix("MOVE_") {
            return name.to_string();
        }
        let id = self.token_value(token) as u32;
        self.pokedex.move_by_id(id).map(|m| m.name.clone()).unwrap_or_default()
    }

    /// A `SPECIES_*` token (or a var / number holding the species' id) as the
    /// species' own name.
    pub(super) fn species_token(&self, token: &str) -> String {
        if let Some(name) = token.strip_prefix("SPECIES_") {
            return name.to_string();
        }
        let id = self.token_value(token);
        self.pokedex.native_species_name(id).unwrap_or_default().to_string()
    }

}
