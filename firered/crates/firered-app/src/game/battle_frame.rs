use super::*;

impl FireRedGame {
    /// Run the active battle callback; true means it consumed this field frame.
    pub(super) fn update_battle_frame(&mut self, input: &InputState) -> bool {
        // Battle takes over input until it ends.
        let national_dex = self.national_dex_enabled();
        let speed_badge = self.has_flag("FLAG_BADGE03_GET");
        // Both the ordinary Bag callback and Safari's action selection refuse
        // a ball before consumption when the party and all PC cells are full.
        // PC storage belongs to Game, so publish its live capacity to Battle.
        let capture_storage_full = self.party.len() >= 6 && self.pc_catch_destination().is_none();
        // FreeResetData only selects the next CB1. Sample it before this
        // callback so cleanup still receives the final BattleMainCB2 tail.
        let resume_after_battle = self.battle_exit_fade.as_ref()
            .is_some_and(|exit| exit.ready_to_return);
        if let Some(b) = self.battle.as_mut() {
            b.speed_badge = speed_badge;
            b.set_capture_storage_full(capture_storage_full);
            // 对战消息框的打印机跟着 OPTION 的 TEXT SPEED 走（M898）：原作
            // `BattlePutTextOnWindow` 把 `GetTextSpeedSetting()` 交给
            // `AddTextPrinter`（src/battle_message.c），所以每一帧把场上的读数
            // 同步给这一场 —— 玩家在 OPTION 里改了速度，下一场（以及本场）的
            // 每个字都按它走。
            b.rng=self.rng.clone();
            b.national_dex_enabled = national_dex;
            b.set_text_speed(self.text_speed);
            if self.battle_exit_fade.is_none() && b.native_single_opening_startup(
                &mut self.native_field_tasks, &mut self.sfx, &self.pokedex,
                &self.dex_seen, &self.dex_caught,
            ) {
                self.rng = b.rng.clone();
                return true;
            }
            if self.battle_exit_fade.is_none() && b.single_party_frame(&self.pokedex, &self.chart, input,
                &mut self.native_field_tasks, &mut self.sfx, &self.dex_seen, &self.dex_caught, true) {
                self.rng = b.rng.clone();
                return true;
            }
            if self.battle_exit_fade.is_none() && b.single_replacement_frame(&self.pokedex, input,
                &mut self.native_field_tasks, &mut self.sfx, &self.dex_seen, &self.dex_caught) {
                for (species, personality) in b.take_single_replacement_seen() {
                    if !self.dex_seen.contains(&species) {
                        self.dex_personalities.set(&species, personality);
                        self.dex_seen.push(species);
                    }
                }
                self.rng = b.rng.clone();
                return true;
            }
            if let Some(exit) = &mut self.battle_exit_fade {
                if !exit.ready_to_return && !exit.fade.active() {
                    b.free_exit_resources();
                    exit.ready_to_return = true;
                }
                if !resume_after_battle { b.tick_exit_visuals(); }
            }
            else {
                if !b.native_sendout_main(&mut self.native_field_tasks,&mut self.sfx,
                    &self.pokedex.growth(),&self.dex_seen,&self.dex_caught) {
                    b.update_main_callback(&self.pokedex,&self.chart,input);
                }
                if b.awaiting_caught_naming() {
                    // case 2 changes CB2 during BattleMainCB1. AgbMain calls
                    // the new loader (state 0) in THIS frame, not the former
                    // battle sprite/printer/task tail.
                    let mon = b.caught.as_ref().expect("caught naming source").clone();
                    b.free_caught_naming_windows();
                    self.rng = b.rng.clone();
                    self.begin_caught_naming(&mon);
                    self.tick_caught_naming(input);
                    return true;
                }
            }
            if self.battle_exit_fade.is_none() && b.is_over() {
                // HandleEndTurn_FinishBattle runs in CB1. Begin the fade
                // before controllers and this callback's CB2 palette pass.
                let cleanup_trainer = b.trainer_id.clone();
                self.rng = b.rng.clone();
                if let Some(trainer) = cleanup_trainer { self.clear_rematch_states_by_trainer(&trainer); }
                // Rematch cleanup consumes the same RNG in CB1. Controllers
                // and the task tail must continue after those draws.
                self.battle.as_mut().unwrap().rng = self.rng.clone();
                self.battle_exit_fade = Some(BattleExitFade {
                    fade: crate::fade::FastBlackFade::begin(false),
                    ready_to_return: false,
                    party_synced: false,
                });
                self.fade_level = 0.0;
                self.sfx.fade_music(5, false);
            }
            let b = self.battle.as_mut().expect("active battle callback");
            if !resume_after_battle {
                // CB1's controllers still run after FreeResetData.
                b.native_capture_controllers(&mut self.native_field_tasks,&mut self.sfx,
                    &self.pokedex.growth(),&self.dex_seen,&self.dex_caught);
                // BattleMainCB2: sprites/OAM BEFORE the actual printer.
                b.native_sendout_sprite_tail(&mut self.native_field_tasks,&mut self.sfx,
                    &self.pokedex.growth(),&self.dex_seen,&self.dex_caught);
            }
            let opening_seen = b.take_single_opening_seen();
            let capture_seen_changed = !opening_seen.is_empty();
            for (species, personality) in opening_seen {
                if !self.dex_seen.contains(&species) {
                    self.dex_personalities.set(&species, personality);
                    self.dex_seen.push(species);
                }
            }
            if capture_seen_changed {
                Self::initialize_capture_dex(b, &self.dex_seen, &self.dex_caught);
            }
            if let Some(request) = b.take_dex_registration_request() {
                let (species, set_seen) = match request {
                    crate::battle::DexFlagRequest::CaughtOnly { species, personality } => {
                        // HandleSetPokedexFlag stores Unown/Spinda personality
                        // only when the effective caught getter is false.
                        if !self.dex_caught.contains(&species) || !self.dex_seen.contains(&species) {
                            self.dex_personalities.set(&species, personality);
                        }
                        (species, false)
                    }
                    crate::battle::DexFlagRequest::RegisterScreen { species } =>
                        (species, true),
                };
                // trysetcaught writes owned only. displaydexinfo's registration
                // call later writes seen, including the pre-National task.
                if !self.dex_caught.contains(&species) {
                    self.dex_caught.push(species.clone());
                }
                if set_seen && !self.dex_seen.contains(&species) { self.dex_seen.push(species); }
            }
            self.rng=b.rng.clone();
            let bonus = b.pay_day.take_credit();
            if bonus != 0 { self.money = self.money.saturating_add(bonus).min(999_999); }
            if b.take_capture_stat_request() {
                self.game_stats.increment("GAME_STAT_POKEMON_CAPTURES");
            }
            // The battle's own sound requests (ball choreography, move-anim
            // `playsound`s, effectiveness/faint/exp cues, BGM changes) go to
            // the game's bus with this frame — the same clock, so a cue the
            // battle fired inside this update lands on this update's frame
            // (M511).
            for req in b.take_sfx_requests() {
                self.sfx.request(req);
            }
            if !resume_after_battle {b.native_text_printer(input,self.sfx.native_se_playing());}
            for sound in b.take_native_text_audio() {
                match sound {
                    crate::mail_message::Sound::Bgm(id)=>{self.sfx.bgm(id);},
                    crate::mail_message::Sound::Se(id)=>{self.sfx.play(id);},
                    crate::mail_message::Sound::PauseMusic=>{self.sfx.pause_bgm();},
                    crate::mail_message::Sound::ResumeMusic=>{self.sfx.resume_bgm();},
                }
            }
            if !resume_after_battle {
                b.native_sendout_palette_tail();
                if let Some(exit) = &mut self.battle_exit_fade { exit.fade.tick(); }
            }
            if !resume_after_battle && b.has_native_sendout() {
                // BattleMainCB2's true tail: printer -> palette -> RunTasks.
                // No birth-list snapshot; callback writes and same-slot next
                // changes are visible to the actual shared16-slot walk.
                let mut task=self.native_field_tasks.pool.first_active();
                while task<crate::native_tasks::CAPACITY as u8 {
                    let index=usize::from(task);
                    if self.native_field_tasks.pool.slots[index].active {
                        match self.native_field_tasks.pool.slots[index].function {
                            crate::field_tasks::Function::Battle(function)=>b.native_sendout_task(task,function,
                                &mut self.native_field_tasks,&mut self.sfx,&self.pokedex.growth(),&self.dex_seen,&self.dex_caught),
                            crate::field_tasks::Function::Dummy=>{},
                            _=>unreachable!("field task survived the actual battle ResetTasks boundary"),
                        }
                    }
                    task=self.native_field_tasks.pool.slots[index].next;
                }
                b.native_sendout_record_task_tail(&self.native_field_tasks);
                // General-animation initializers can draw from the same RNG
                // after CB1, in the real CB2 task pass.
                self.rng = b.rng.clone();
            }
            if let Some((who,mon))=b.move_learning_mon() {
                if let Some(row)=self.party.get_mut(who) {*row=mon;}
                let name=b.move_learn.as_ref().unwrap().1.clone();
                self.pending_learns.push((who,name.clone()));self.battle_move_learning=true;
                self.begin_live_battle_learn_prompt();return true;
            }
            if b.caught_delivery_pending() {
                // givecaughtmon has run in the script. The game owns PC
                // storage and origin data, so place before drawing its next
                // text or starting the battle's exit fade.
                let transfer_text = if b.caught_delivery_uses_pc_message() && self.party.len() >= 6 {
                    self.caught_pc_transfer_native_message()
                } else { None };
                let mut battle = self.battle.take().expect("active catch battle");
                if let Some(text) = transfer_text { battle.set_caught_pc_transfer_message(text); }
                if let Some(mut caught) = battle.take_caught_delivery_request() {
                    self.stamp_mon_origin(&mut caught);
                    battle.caught = Some(caught.clone());
                    if self.party.len() < 6 {
                        self.party.push(caught);
                    } else {
                        battle.caught_to_pc = true;
                        self.send_caught_mon_to_pc(caught);
                    }
                }
                self.battle = Some(battle);
                return true;
            }
            // Item consumption is visible to the outer state immediately.
            self.bag = b.bag.clone();
            if b.is_over() {
                let exit=self.battle_exit_fade.as_mut().unwrap();
                if !resume_after_battle {
                    return true;
                }
                if !exit.party_synced
                    && self.battle.as_ref().is_some_and(|battle| matches!(battle.outcome,Some(crate::battle::BattleOutcome::Won))
                        && !battle.exp_evolutions.is_empty())
                {
                    // Native gPlayerParty already contains battle-earned
                    // levels/PP/stats when TryEvolvePokemon starts. Sync once.
                    let mut battle=self.battle.take().unwrap();
                    battle.finish(&mut self.party,&mut self.bag);
                    self.pending_evolutions.extend(std::mem::take(&mut battle.exp_evolutions));
                    self.pending_evolutions.sort_by_key(|(idx,_,_)|*idx);
                    self.battle_exit_fade.as_mut().unwrap().party_synced=true;
                    self.fade_level=1.0; // black between evolution callbacks
                    let learns=std::mem::take(&mut battle.exp_learns);
                    self.take_exp_bank(learns,Vec::new(),false);
                    let resume=if !self.pending_learns.is_empty() {
                        self.fade_level=0.0; // the learn summary owns its palette
                        BattleEvolutionResume::Learn
                    } else if self.start_next_pending_evolution() {BattleEvolutionResume::Wait}
                    else {BattleEvolutionResume::Return};
                    self.battle_evolution_return=Some(BattleEvolutionReturn {battle,resume});
                    return true;
                }
                let party_synced=exit.party_synced;
                self.battle_exit_fade=None;
                // Battle over: apply results, grant exp, return to overworld.
                let mut b = self.battle.take().unwrap();
                self.battle_actions = std::mem::take(&mut b.turn_actions);
                let rematch_callback = std::mem::take(&mut self.rematch_battle_callback);
                // `gBattleTypeFlags` goes with the battle it described — the
                // old man's lesson is over with it (M587).
                self.tutorial_battle = false;
                let defeated = b.trainer_id.clone();
                let trainer_name = b.trainer_name.clone();
                let trainer_last_level = b.trainer_last_level;
                // `4 * lastLevel * classMoneyMult` — computed once, by the
                // battle, so its "got ¥N" line and the money agree (M693).
                let prize = b.prize();
                // finish() hands the caught mon to the party, so read its
                // species first (wild catches skip exp entirely in Gen 3 —
                // the ball scripts never run Cmd_getexp).
                let caught_species = b.caught.as_ref().map(|c| c.species.clone());
                if let Some(caught) = b.caught.as_ref().filter(|_| !b.caught_was_delivered()) {
                    // Standalone fixture settlement only. Real capture already
                    // ran trysetcaught/displaydexinfo; do not manufacture a Seen
                    // write when an already-owned species skipped displaydex.
                    self.dex_catch_with_personality(&caught.species,caught.personality);
                }
                let is_trainer = b.trainer_id.is_some();
                // `gBattleOutcome` (battle_main.c: `gBattleOutcome = B_OUTCOME_*`
                // when the battle resolves): the scripts' `GetBattleOutcome`
                // reads it back, so a catch counts as `B_OUTCOME_CAUGHT` and a
                // flee as `B_OUTCOME_RAN`, not as a win.
                self.battle_outcome = b.outcome.map_or(0, crate::battle::BattleOutcome::code);
                if rematch_callback && !matches!(b.outcome, Some(crate::battle::BattleOutcome::Lost | crate::battle::BattleOutcome::Drew)) {
                    self.trainer_rematches.set(self.vars.get("VAR_LAST_TALKED") as usize, 0);
                }
                // `ReturnFromBattleToOverworld` (src/battle_main.c:3921-3924)
                // hands the same value to `gSpecialVar_Result` — which *is*
                // VAR_RESULT (`GetVarPointer`, src/event_data.c:185-214, reads
                // 0x800D out of `gSpecialVars`) — so a script that switches on
                // VAR_RESULT right after a battle sees the outcome (M579's
                // tower scripts do).
                self.vars.set("VAR_RESULT", self.battle_outcome as u16);
                if b.marowak_event {self.vars.set("VAR_RESULT",u16::from(self.battle_outcome!=1));}
                let before=self.party.len();
                if !party_synced {b.finish(&mut self.party,&mut self.bag);}
                // A caught mon joins the party with the same bookkeeping as
                // any other mon the game makes (CreateBoxMon): the wild mon
                // itself was built without it.
                if self.party.len() > before {
                    let mut caught = self.party.pop().expect("just grew");
                    self.stamp_mon_origin(&mut caught);
                    self.party.push(caught);
                }
                // Native GiveCaughtMon already placed ordinary scripted
                // captures. Retain settlement for standalone battle fixtures.
                if b.caught_to_pc && !b.caught_was_delivered() {
                    if let Some(mut caught) = b.caught.clone() {
                        self.stamp_mon_origin(&mut caught);
                        self.send_caught_mon_to_pc(caught);
                    }
                }
                // UpdateRoamerHPStatus + SetRoamerInactive: a roamer battle
                // syncs the beast's HP/status, relocates it, and deactivates
                // it when the WON bit is set (win/draw/player teleport) or on a catch.
                // Runs before the whiteout return —
                // even a lost fight leaves the beast wounded and moved.
                if self.roamer_battle {
                    self.roamer_battle = false;
                    if let Some(r) = &mut self.roamer {
                        r.hp = b.enemy.hp;
                        r.status = match b.enemy_status.clone() {
                            firered_data::StatusCondition::None => None,
                            other => Some(other),
                        };
                        r.move_to_other_set(&mut self.rng);
                        // Retail REVISION0 preserves the original odd-result
                        // test, including PLAYER_TELEPORTED5 (Roar/Whirlwind).
                        // battle_outcome already includes CAUGHT7 delivery.
                        let result = self.battle_outcome;
                        if result & crate::battle::BattleOutcome::Won.code() != 0
                            || result == crate::battle::BattleOutcome::Caught.code()
                        {
                            r.active = false;
                        }
                    }
                }
                // `trainerbattle_earlyrival` settles its own way (M580,
                // `CB2_EndTrainerBattle`, src/battle_setup.c:906-940): the
                // answer is the boolean "the player was beaten" in VAR_RESULT,
                // a loss heals instead of whiting out when the macro's flags
                // carry `RIVAL_BATTLE_HEAL_AFTER`, and the trainer's own flag
                // goes up only when the callback returns to the field; a
                // defeat without HEAL_AFTER returns before setting it.
                let early_rival = self
                    .early_rival_battle
                    .clone()
                    .filter(|(tid, _)| b.trainer_id.as_deref() == Some(tid.as_str()));
                if let Some((tid, flags)) = early_rival {
                    self.early_rival_battle = None;
                    let lost = matches!(b.outcome, Some(crate::battle::BattleOutcome::Lost | crate::battle::BattleOutcome::Drew));
                    self.vars.set("VAR_RESULT", u16::from(lost));
                    // FIRST_BATTLE still executes Cmd_getmoneyreward on a
                    // win. This callback returns before the ordinary trainer
                    // settlement below, so bank its prize here exactly once.
                    if b.outcome == Some(crate::battle::BattleOutcome::Won) {
                        self.money = self.money.saturating_add(prize).min(999_999);
                    }
                    // A defeat without HEAL_AFTER returns straight to whiteout;
                    // CB2_EndTrainerBattle never reaches SetBattledTrainerFlag.
                    if (!lost || flags & 1 != 0) && !self.defeated_trainers.contains(&tid) {
                        self.defeated_trainers.push(tid.clone());
                        self.blocked_gates.clear();
                    }
                    if lost {
                        if flags & 1 != 0 {
                            // RIVAL_BATTLE_HEAL_AFTER (include/constants/
                            // battle.h:72). The script goes on (`CB2_ReturnToField
                            // ContinueScriptPlayMapMusic`), so the battle wait
                            // must not tear it down.
                            self.battle_loss_keeps_script = true;
                            self.heal_party();
                        } else {
                            self.whiteout();
                            return true;
                        }
                    } else if let Some(sp) = &caught_species {
                        self.dex_catch(sp);
                        // Registration and nickname callbacks both completed
                        // over this battle before the field return.
                    } else {
                        self.take_battle_exp(&mut b, self.battle_outcome == 1);
                    }
                    // The early-rival field callback also enters
                    // ReturnToFieldLocal/InitOverworldBgs before resuming its
                    // waiting caller. The no-HEAL_AFTER whiteout returned above.
                    self.native_init_field_message_box();
                    self.native_field_tasks.reset();
                    self.rebuild_field_sprites();
                    self.seed_return_ground_effects();
                    self.camera_locked = false;
                    self.center_camera();
                    return true;
                }
                // Back to the field: `RunOnResumeMapScript` +
                // `RunOnReturnToFieldMapScript` (src/overworld.c:2122/:2154 —
                // the field callback's own resume, which is what the static
                // legendaries' `call_if_set FLAG_SYS_SPECIAL_WILD_BATTLE,
                // …TryRemove…` rows ride on) (M586).
                // A sight battle's event script (the Tower grunts' own
                // `DefeatedGrunt*` blocks): no run was waiting on the battle,
                // so a win starts the block here (M588).
                if let Some((root, entry, owner)) = self.sight_battle_end.take() {
                    if self.battle_outcome == 1 && self.script_run.is_none() {
                        self.start_script_at(&root, &entry, owner);
                    }
                }
                // CB2_EndScriptedWildBattle/CB2_EndTrainerBattle test defeat
                // before entering CB2_ReturnToField. A loss must not execute
                // this map's OnResume, return script, sprites or map music.
                let lost = matches!(b.outcome, Some(crate::battle::BattleOutcome::Lost | crate::battle::BattleOutcome::Drew));
                let visiting = b.is_ereader_trainer();
                if visiting {
                    use firered_data::ereader_trainer::Speech;
                    self.buffer_ereader_speech(match b.outcome {
                        Some(crate::battle::BattleOutcome::Drew) => None,
                        Some(crate::battle::BattleOutcome::Won) => Some(Speech::PlayerWon),
                        _ => Some(Speech::PlayerLost),
                    });
                }
                if lost && !visiting
                    && !(self.map.name().starts_with("TrainerTower_") && self.script_run.is_some())
                {
                    self.whiteout();
                    return true;
                }
                let back_map = self.map.name().to_string();
                // ReturnToFieldLocal first InitOverworldBgs, which initializes
                // text windows/printers + InitFieldMessageBox; ResumeMap then
                // ResetTasks before OnResume scripts (overworld.c1936–1944).
                self.native_init_field_message_box();
                self.native_field_tasks.reset();
                self.reset_field_sprites();
                self.run_map_script_now(&back_map, "on_resume");
                self.recreate_field_object_sprites();
                self.run_map_script_now(&back_map, "on_return_to_field");
                // Native creates the helper after the return script, so any
                // object spawned there precedes it in the sprite callback pass.
                self.init_field_camera_helper();
                self.seed_return_ground_effects();
                self.camera_locked = false;
                self.center_camera();
                // The field's music comes back with it: every battle's end
                // hands the frame to `CB2_ReturnToFieldContinueScriptPlayMap
                // Music` (src/battle_setup.c:422/:444/:922), whose first act is
                // `Overworld_PlaySpecialMapMusic` (:1014-1046) — the `savebgm`
                // slot when the field was left with one, else the map's own
                // song (M587).
                if !party_synced || self.special_map_music_id()!=self.sfx.current_bgm() {
                    self.play_special_map_music();
                }
                // A lost battle keeps the screen black (`CB2_WhiteOut` takes
                // it from here, M712); a win hands the field back with
                // `FieldCB_ContinueScriptHandleMusic`'s own `FadeInFromBlack`
                // (src/field_fadetransition.c:155-161, M715).
                if !lost || visiting {
                    self.field_fade_in = Some(0);
                    self.fade_color = (0.0, 0.0, 0.0);
                    self.fade_level = 1.0;
                }
                // A lost battle whites out: money loss + warp to the last
                // heal point (DoWhiteOut). No exp / story progress. A lost
                // *tower* battle is the script's own scene instead
                // (`TrainerTower_EventScript_WarpToLobbyLost` heals the party
                // and warps to the lobby counter), so the port leaves the
                // field alone and lets the run's `waitstate` carry on (M579).
                if visiting {
                    self.battle_loss_keeps_script = lost;
                    return true;
                }
                if lost {
                    let tower_scene = self.map.name().starts_with("TrainerTower_")
                        && self.script_run.is_some();
                    if tower_scene {
                        self.battle_loss_keeps_script = true;
                    } else {
                        #[cfg(test)]
                        eprintln!(
                            "LOST BATTLE vs {} (trainer={:?}) on {}",
                            b.enemy.species, b.trainer_id, self.map.name()
                        );
                        self.whiteout();
                    }
                    return true;
                }
                if let Some(sp) = &caught_species {
                    if !b.caught_was_delivered() { self.dex_catch(sp); }
                    // The battle already ran the registration/naming chain;
                    // no naming callback remains for the field to open.
                } else {
                    // The exp landed at each faint (`Cmd_getexp`, M824): the
                    // field takes up the learn asks and evolution scenes.
                    self.take_battle_exp(&mut b, self.battle_outcome == 1);
                }
                // Victory/catch music played inside the battle. Keep the
                // map music restored by ReturnFromBattle instead of replaying it.
                // A woken SNORLAX that was beaten or fled from heads back to
                // the mountains (EventScript_FoughtSnorlax; a capture or a
                // loss leaves the text unplayed, exactly as the script's
                // outcome switch does).
                if self.pending_snorlax_aftermath {
                    let won = matches!(b.outcome, Some(crate::battle::BattleOutcome::Won));
                    let ran = matches!(b.outcome, Some(crate::battle::BattleOutcome::Ran | crate::battle::BattleOutcome::PlayerTeleported | crate::battle::BattleOutcome::Fled));
                    if caught_species.is_none() && (won || ran) {
                        self.dialogue = Some(Dialogue::new(
                            "SNORLAX calmed down.\nIt gave a huge yawn…\\lAnd returned to the mountains.",
                        ));
                    }
                    self.pending_snorlax_aftermath = false;
                }

                // `CB2_EndSafariBattle` (src/safari_zone.c:60-77): a safari
                // battle ends on the balls, not on the outcome — no balls left
                // is the visit's own way out.
                if self.safari_active && self.bag.count("SAFARI_BALL") == 0 {
                    self.safari_out_of_balls_scene(b.safari_no_balls);
                }
                let rematch_base = self.active_rematch_base.take();
                if let Some(tid) = defeated {
                    // Trainer Tower floors settle their own prizes.
                    if tid.starts_with("TOWER_") {
                        self.settle_tower_victory(&tid);
                        return true;
                    }
                    if !self.defeated_trainers.contains(&tid) {
                        self.defeated_trainers.push(tid.clone());
                        self.blocked_gates.clear();
                    }
                    // Cinnabar Gym: beating a room's trainer opens its quiz
                    // door (decomp Defeated… → call_if_unset QUIZ_N → Complete).
                    let original_common=self.script_run.as_ref().is_some_and(|run|self.trainer_common_active(run));
                    if !original_common {self.cinnabar_door_after_battle(&tid);}
                    // Rematch bookkeeping: a stage-_N win or a rematch win
                    // counts toward the chain (vs_seeker.c rematch states).
                    self.record_rematch_win(&tid,rematch_base.as_deref());
                    // For configured original trainer macros, map story
                    // effects belong to the bytecode reached after the battle,
                    // not this generic victory callback. Keep only the actual
                    // trainer defeated bit, rematch accounting and prize here.
                    if !original_common {
                    // M1079: the Three Island bike gang's own "the last of the
                    // four sends the rest packing" block left with the
                    // STORY_TRAINERS rows it served.  The town's compiled scene
                    // does it now — `ThreeIsland_EventScript_BattleBikersScene`
                    // `removeobject`s all seven bikers (each raising its own
                    // `FLAG_HIDE_THREE_ISLAND_BIKERS`) and sets
                    // `VAR_MAP_SCENE_THREE_ISLAND` to 4, which is what the
                    // AntiBikers' own scripts and the town's OnTransition read.
                    // Cerulean robbed-yard grunt defeat: he returns the
                    // stolen TM28 (FRLG RecoveredTM28FromGrunt).
                    if tid == "TEAM_ROCKET_GRUNT_5"
                        && self.map.name() == "CeruleanCity"
                        // The compiled GruntDefeated scene owns the item,
                        // its bag-space refusal and its departure. This hook
                        // only supplies the unconverted walk-on fallback.
                        && self.script_run.is_none()
                        && !self.story_flags.iter().any(|f| f == "cerulean_tm28_returned")
                    {
                        self.story_flags.push("cerulean_tm28_returned".into());
                        self.add_bag_item("TM28", 1);
                        self.npcs
                            .retain(|n| n.script != "CeruleanCity_EventScript_Grunt");
                        self.notice = Some(format!(
                            "{} recovered TM28 from\nthe TEAM ROCKET GRUNT.",
                            self.player_name,
                        ));
                    }
                    // Cerulean rival defeat (EventScript_Rival): the
                    // post-battle brag + the FAME CHECKER gift, once.
                    if tid.starts_with("RIVAL_CERULEAN_")
                        && !self.story_flags.iter().any(|f| f == "cerulean_rival_done")
                    {
                        self.story_flags.push("cerulean_rival_done".into());
                        // The FAME CHECKER is the *script's* present when the
                        // ambush's own row ran it (M781: `giveitem
                        // ITEM_FAME_CHECKER` sits in `…_Rival` after the
                        // battle), so the hook only stands in for the port's
                        // own walk-on — the one with no script run behind it.
                        if self.script_run.is_none() {
                            self.add_bag_item("FAME_CHECKER", 1);
                            let p = self.player_name.clone();
                            let r = self.rival_name.clone();
                            self.notice = Some(format!(
                                "{R}: Hey, guess what?\nI went to BILL's and got him to\nshow me his rare POKéMON.\n...\nOh, yeah, right. I feel sorry for you.\nSo here, I'll give you a little\npresent as a favor.\n{P} received the FAME CHECKER!",
                                R = r,
                                P = p,
                            ));
                        }
                    }
                    // Oak's-lab rival defeat needs nothing here any more (M719):
                    // the battle comes from the row-8 trigger's
                    // `trainerbattle_earlyrival`, whose script goes on with
                    // `…_EndRivalBattle` itself — `special HealPlayerParty`, the
                    // "Smell you later!" box, the rival's exit movement, the
                    // `removeobject` and the `setvar …, 4` the port reads as
                    // `beat_rival_in_oaks_lab` (see `set_var`).
                    // Beating LANCE is what bumps the fan counter
                    // (`PokemonLeague_LancesRoom_EventScript_DefeatedLance`,
                    // scripts.inc:137-140: `setvar VAR_0x8004, 0` + `special
                    // Script_TryGainNewFanFromCounter`). The script runs that
                    // special itself since M1067 (the label is in the runnable
                    // set now), so this hook only stands in for a battle with
                    // no script run behind it — the battle-only dispatch path,
                    // the same guard the FAME CHECKER above uses.
                    if tid == "ELITE_FOUR_LANCE" && self.script_run.is_none() {
                        let mut counter = self.fan_counter();
                        firered_data::fan_club::try_gain_from_counter(
                            &mut counter,
                            0,
                            self.fan_club_scene(),
                            &mut self.rng,
                        );
                        self.set_fan_counter(counter);
                    }
                    // Champion victory: write the Hall of Fame record, and the
                    // National Dex becomes available at Oak's lab.
                    if tid.starts_with("CHAMPION_") && self.script_run.is_none() {
                        // The room's own scene owns the win since M1067: it
                        // runs `setflag FLAG_DEFEATED_CHAMP` (`scripts.inc:66`),
                        // OAK's walk-in and the `warp` into the Hall of Fame,
                        // whose `EnterHallOfFame` is what writes the record and
                        // rolls the credits.  This hook is only for a champion
                        // battle with **no** script behind it (the battle-only
                        // dispatch path, the same guard the FAME CHECKER above
                        // uses).
                        self.set_flag("FLAG_DEFEATED_CHAMP");
                        // The whole entry — the heal, the game-clear bit, the
                        // ribbons, the record, the fan club, the National Dex
                        // and the credits warp — is `EnterHallOfFame`'s own
                        // (`src/post_battle_event_funcs.c:12-72`), which the
                        // League's `…_EnterRoom` script calls as a `special`
                        // (M789); the battle's own path shares it.
                        self.enter_hall_of_fame();
                    }
                    // BROCK's fall puts Pewter's running-shoes aide on the
                    // street (PewterCity_Gym/scripts.inc:18 `clearflag
                    // FLAG_HIDE_PEWTER_CITY_RUNNING_SHOES_GUY`).
                    if tid == "LEADER_BROCK" {
                        self.clear_flag("FLAG_HIDE_PEWTER_CITY_RUNNING_SHOES_GUY");
                    }
                    // LT. SURGE's fall brings Vermilion's Oak AIDE out: the
                    // gym script's own `clearflag FLAG_HIDE_VERMILION_CITY_
                    // OAKS_AIDE` (VermilionCity_Gym/scripts.inc:225), so the
                    // map data decides from here.
                    if tid == "LEADER_LT_SURGE" {
                        self.clear_flag("FLAG_HIDE_VERMILION_CITY_OAKS_AIDE");
                    }
                    // Gym leaders award their TM on the first win (decomp
                    // giveitem via FLAG_GOT_TM*; Giovanni gives nothing).
                    if let Some((tm, who, lead, no_room, rom_flag)) = Self::LEADER_TMS
                        .iter()
                        .find(|(l, ..)| *l == tid)
                        .map(|(_, tm, who, lead, no_room, flag)| {
                            (*tm, *who, *lead, *no_room, *flag)
                        })
                    {
                        // The leader's own script gives the TM itself now that
                        // the executor runs its event block, so this
                        // hand-written copy stands down when that script is
                        // about to run (`battle_end_script`/`sight_battle_end`
                        // are still parked — the block runs later this frame)
                        // and on the ROM's flag, which covers the rematches
                        // and already-handed TMs (M588 — otherwise the player
                        // got two TMs).
                        let script_handles_tm =
                            self.battle_end_script.is_some() || self.sight_battle_end.is_some();
                        if !script_handles_tm && !self.has_flag(rom_flag)
                            && !self.story_flags.iter().any(|f| f == tm)
                            && self.give_item_or(tm, 1, no_room)
                        {
                            self.story_flags.push(tm.to_string());
                            // …_EventScript_GiveTM<N> runs as message boxes
                            // straight after the battle.
                            self.dialogue = Some(Dialogue::new(&format!(
                                "{lead}{P} received {tm}\nfrom {who}.",
                                P = self.player_name,
                            )));
                        }
                    }
                    // Map-scene vars the decomp's scripts move when a story
                    // battle ends: they are what re-arms (or disarms) the
                    // coord events that gate the next scene.
                    if tid.starts_with("RIVAL_ROUTE22_EARLY") {
                        self.vars.set("VAR_MAP_SCENE_ROUTE22", 2);
                    } else if tid.starts_with("RIVAL_ROUTE22_LATE") {
                        self.vars.set("VAR_MAP_SCENE_ROUTE22", 4);
                    } else if tid.starts_with("RIVAL_CERULEAN") {
                        self.vars.set("VAR_MAP_SCENE_CERULEAN_CITY_RIVAL", 1);
                        self.vars.set("VAR_MAP_SCENE_ROUTE22", 2);
                    } else if tid == "TEAM_ROCKET_GRUNT_5" {
                        self.vars.set("VAR_MAP_SCENE_CERULEAN_CITY_ROCKET", 1);
                    } else if tid == "TEAM_ROCKET_GRUNT_6" {
                        self.vars.set("VAR_MAP_SCENE_ROUTE24", 1);
                    } else if tid == "LEADER_GIOVANNI" {
                        self.vars.set("VAR_MAP_SCENE_ROUTE22", 3);
                    } else if tid == "SUPER_NERD_MIGUEL" {
                        self.vars.set("VAR_MAP_SCENE_MT_MOON_B2F", 1);
                    } else if tid.starts_with("RIVAL_OAKS_LAB") {
                        self.vars
                            .set("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", 4);
                    }
                    // Story trainers leave the map after their defeat (the
                    // rival walks away from the captain's door in FRLG).
                    let story = Self::STORY_TRAINERS
                        .iter()
                        .any(|t| t.3 == tid);
                    if story {
                        let removed: Vec<_> = self.npcs.iter().enumerate()
                            .filter(|(_, n)| n.trainer_id.as_deref() == Some(tid.as_str()))
                            .map(|(i, _)| i).collect();
                        for i in removed { self.deactivate_object(i); }
                    }
                    // Five Island Rocket Warehouse: Gideon carried the
                    // SAPPHIRE for Celio's machine (post-game step).
                    if tid == "SCIENTIST_GIDEON"
                        && !self.story_flags.iter().any(|f| f == "got_sapphire")
                    {
                        // The **compiled** `…_DefeatedGideon`
                        // (`FiveIsland_RocketWarehouse/scripts.inc:57-62`) owns
                        // the reward: `setflag FLAG_RECOVERED_SAPPHIRE` +
                        // `giveitem ITEM_SAPPHIRE`, and it runs as the battle's
                        // aftermath (M1090's G4: the port's hand-written twin
                        // handed a gem over *as well*, so the bag ended with two
                        // and CELIO's own `removeitem` left one behind).  Only
                        // the port's own marker stays here.
                        self.story_flags.push("got_sapphire".into());
                    }
                    }
                    // Silph's compiled Giovanni row owns postbattle text,
                    // fades, object removal and the city flags. Winning the
                    // fight alone must not perform those later scene steps.
                    // Prize: the battle itself named the amount when it
                    // printed "{player} got ¥N for winning!" (M693, the ROM's
                    // `getmoneyreward`); AddMoney caps the wallet separately
                    // from the full amount announced by the battle.
                    self.money = self.money.saturating_add(prize).min(999_999);
                    // (the compiled `giveitem` prints its own box — the port's
                    // field notice would be a second one: M1090's G4)
                }
            }
            return true;
        }

        false
    }
}
