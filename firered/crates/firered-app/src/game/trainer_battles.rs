use super::*;
use firered_data::battle::party::{doubles_state, DoublesState};

impl FireRedGame {
    /// The lab's starter scene is the map's own `ON_FRAME` script now
    /// (`PalletTown_ProfessorOaksLab_ChooseStarterScene`, scripts.inc:199-230,
    /// reached through the `map_script_2 VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_
    /// OAKS_LAB, 1` row) — the hand-written walk-in that stood here is gone
    /// (M718).


    /// `setobjectxyperm` + `setobjectmovementtype`'s immediate effect: put the
    /// object on a tile *now* (the lab's Oak in the doorway) without touching
    /// its template home, so a later [`CutsceneStep::Add`] still restores the
    /// map's own tile.
    pub(super) fn place_npc(&mut self, script: &str, x: i32, y: i32, facing: Direction) {
        self.add_object(script);
        if let Some(i)=self.live_scene_object(script) {
            let n=&mut self.npcs[i];n.hidden=false;n.px=(x*MT) as f32;n.py=(y*MT) as f32;n.set_facing(facing);
            self.reposition_object_coordinates(ObjectSlotOwner::Npc(i),(x,y));
        }
    }

    /// Door fallback reads awarded badges, independently of leader defeat.
    pub(super) fn gate_refusal(&self, map_name: &str, tx: i32, ty: i32) -> Option<String> {

        // ViridianCity_EventScript_TryUnlockGym explicitly checks 02..07.
        let others = badge_flags_game::BADGES[1..7]
            .iter()
            .filter(|(_,flag)| self.has_flag(flag))
            .count();
        if map_name == "ViridianCity" && tx == 36 && ty == 10 && others < 6 {
            return Some(
                "The gym is locked!\nDefeat the other seven leaders first.".into(),
            );
        }
        // Ruin Valley braille door (DottedHole): CUT carves it open
        // (FRLG FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE).
        if map_name == "SixIsland_RuinValley" && tx == 24 && ty == 24
            && !self.has_flag("FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE")
        {
            // Walking into the locked door is silent; A runs its native
            // examination/YES-NO/braille script. No persistent HUD text.
            return Some(String::new());
        }
        // The Warehouse stays closed until its original door script sets
        // FLAG_UNLOCKED_ROCKET_WAREHOUSE. Knowing the password lets the
        // player examine/unlock it; it does not open a walking shortcut.
        if map_name == "FiveIsland_Meadow" && tx == 12 && ty == 21
            && !self.has_flag("FLAG_UNLOCKED_ROCKET_WAREHOUSE")
        {
            // The original BG event owns the password dialogue.
            return Some(String::new());
        }
        None
    }

    /// Start a trainer battle by roster id (sight contact or A-press). The
    /// display name uses "<CLASS> <NAME>" (gym leaders show their name only,
    /// e.g. "BROCK").
    /// Close the doubles session: write the actives back, then the
    /// victory/loss bookkeeping (defeat record, exp per fainted foe with
    /// the two actives as participants, prize money or whiteout).
    pub(super) fn finish_double(&mut self, mut db: impl std::borrow::BorrowMut<DoubleBattle>) {
        let db = db.borrow_mut();
        // A session paged outside the frame bridge can still have an
        // undrained script credit. Returning never calculates another prize.
        db.battle_money.apply_credit(&mut self.money);
        for _ in 0..std::mem::take(&mut db.struggle_uses) {
            self.game_stats.increment("GAME_STAT_USED_STRUGGLE");
        }
        self.battle_actions = std::mem::take(&mut db.turn_actions);
        let rematch_base = self.active_rematch_base.take();
        if let Some(trainer) = db.trainer_id.as_deref() { self.clear_rematch_states_by_trainer(trainer); }
        let rematch_callback = std::mem::take(&mut self.rematch_battle_callback);
        if rematch_callback && !matches!(db.outcome, Some(crate::battle::BattleOutcome::Lost | crate::battle::BattleOutcome::Drew)) {
            self.trainer_rematches.set(self.vars.get("VAR_LAST_TALKED") as usize, 0);
        }
        // `gBattleOutcome` for the doubles session too (M576): the trainer
        // script behind it reads `GetBattleOutcome` after the battle.
        self.battle_outcome = match db.outcome {
            Some(outcome) => outcome.code(),
            None => 0,
        };
        // `ReturnFromBattleToOverworld` (src/battle_main.c:3921-3924) leaves
        // the outcome in `gSpecialVar_Result` = VAR_RESULT for the script's
        // own switch (M579).
        self.vars.set("VAR_RESULT", self.battle_outcome as u16);
        // The whole party first — bag items reach the bench too (a potion on
        // a benched mon, a REVIVE), and each member's row already holds the
        // battle's own bookkeeping for those (spent PP included, M547) — then
        // the two actives over the top from their live battlers.
        for (i, mon) in db.player_party.iter().enumerate() {
            if i >= self.party.len() {
                break;
            }
            self.party[i].hp = mon.hp;
            self.party[i].status = mon.status.clone();
            self.party[i].held_item = mon.held_item.clone();
            crate::battle::sync_battle_pp(&mut self.party[i], &mon.moves);
            // The exp the session handed out at each faint (M825) lives on
            // these rows already; its level-ups changed the stats and the
            // moveset there, so they come across too.
            self.party[i].exp = mon.exp;
            self.party[i].level = mon.level;
            self.party[i].max_hp = mon.max_hp;
            self.party[i].attack = mon.attack;
            self.party[i].defense = mon.defense;
            self.party[i].speed = mon.speed;
            self.party[i].sp_atk = mon.sp_atk;
            self.party[i].sp_def = mon.sp_def;
            self.party[i].evs = mon.evs;
            self.party[i].friendship = mon.friendship;
            self.party[i].moves = mon.moves.clone();
            self.party[i].known_moves = mon.known_moves.clone();
        }
        for slot in 0..2 {
            let idx = db.slot_party_index[slot];
            let live = &db.player[slot];
            self.party[idx].hp = live.mon.hp;
            self.party[idx].status = if matches!(
                live.status,
                firered_data::StatusCondition::None
            ) {
                None
            } else {
                Some(live.status.clone())
            };
            self.party[idx].held_item = live.mon.held_item.clone();
            // Persistent slots retain MIMIC's original PP and SKETCH changes;
            // TRANSFORM's temporary moves never enter the party record.
            crate::battle::sync_battle_pp(&mut self.party[idx], &live.persistent_moves());
        }
        // Item consumption is visible to the outer state (the single battle
        // does the same on its way out).
        self.bag = db.bag.clone();
        let won = matches!(db.outcome, Some(crate::battle::BattleOutcome::Won));
        // Tower DOUBLE floors route into the tower settlement.
        if let Some(tid) = &db.trainer_id {
            if tid.starts_with("TOWER_") {
                if won {
                    self.settle_tower_victory(tid);
                } else if self.script_run.is_none() {
                    // Without the script the port still has to put the player
                    // back on their feet; the script's own
                    // `…_WarpToLobbyLost` heals and warps when it is running.
                    self.whiteout();
                } else {
                    // The tower's lost scene is a script, not a whiteout
                    // (`CB2_EndTrainerBattle`'s non-defeat branch): the run
                    // must go on inside it.
                    self.battle_loss_keeps_script = true;
                }
                // Both tower battle engines return through the field's
                // immediate callbacks, preserving the waiting battle script.
                if won || self.script_run.is_some() {
                    self.native_init_field_message_box();
                    self.native_field_tasks.reset();
                    let back_map = self.map.name().to_string();
                    self.run_map_script_now(&back_map, "on_resume");
                    self.run_map_script_now(&back_map, "on_return_to_field");
                }
                return;
            }
        }
        if won {
            // Normal doubles return through the same InitOverworldBgs text
            // resource boundary as single battles, before handing back field.
            self.native_init_field_message_box();
            self.native_field_tasks.reset();
            if let Some(tid) = &db.trainer_id {
                self.record_rematch_win(tid,rematch_base.as_deref());
                if !self.defeated_trainers.contains(tid) {
                    self.defeated_trainers.push(tid.clone());
                    self.blocked_gates.clear();
                }
                let p_sp = if db.player[0].alive() { db.player[0].mon.species.clone() } else { db.player[1].mon.species.clone() };
                let e_sp = if !db.enemy[1].mon.species.is_empty() && db.enemy[1].mon.species != "NONE" {
                    db.enemy[1].mon.species.clone()
                } else {
                    db.enemy[0].mon.species.clone()
                };
                self.record_quest_log_trainer_victory(tid, &e_sp, &p_sp);
            }
            // The exp landed at each faint (`Cmd_getexp`, M825): what is
            // left is the learn asks and evolution scenes.
            let (learns, evolutions) = (
                std::mem::take(&mut db.exp_learns),
                std::mem::take(&mut db.exp_evolutions),
            );
            self.take_exp_bank(learns, evolutions, true);
        } else {
            self.whiteout();
        }
    }

    /// The Trainer Tower floor index a map is (`TrainerTower_1F` -> 0, the
    /// ROM's `gMapHeader.mapLayoutId - LAYOUT_TRAINER_TOWER_1F`), or `None`
    /// when the map is not one of the eight floors.
    pub(super) fn tower_floor_index(&self) -> Option<usize> {
        let digits = self
            .map
            .name()
            .strip_prefix("TrainerTower_")?
            .strip_suffix('F')?;
        digits
            .parse::<usize>()
            .ok()
            .filter(|f| (1..=firered_data::trainer_tower::FLOORS).contains(f))
            .map(|f| f - 1)
    }

    pub(crate) fn active_ereader_tower(
        &self,
    ) -> Option<&firered_data::trainer_tower::EReaderTrainerTowerSet> {
        self.ereader_trainer_tower
            .as_deref()
            .filter(|set| set.validate())
    }

    fn active_tower_floor_set(
        &self,
        mode: usize,
        floor: usize,
    ) -> Option<firered_data::trainer_tower::FloorSet> {
        if let Some(ert) = self.active_ereader_tower() {
            ert.floor_set(floor)
        } else {
            firered_data::trainer_tower::floor_set(mode, floor).cloned()
        }
    }

    fn active_tower_num_floors(&self) -> usize {
        self.active_ereader_tower()
            .map(|ert| usize::from(ert.num_floors()))
            .unwrap_or(firered_data::trainer_tower::FLOORS)
    }

    /// `ValidateOrResetCurTrainerTowerRecord` (`src/trainer_tower.c:1044-1052`).
    pub(crate) fn sync_tower_record_tag(&mut self, mode: usize) {
        let mode = mode.min(firered_data::trainer_tower::CHALLENGE_MODES - 1);
        let current_id = self.active_ereader_tower().map_or(0, |ert| ert.id());
        if self.tower_unk9[mode] != current_id {
            self.tower_unk9[mode] = current_id;
            self.tower_records.retain(|(m, _)| *m != mode);
            self.tower_prize_modes.retain(|&m| m != mode);
            if let Some(tw) = self.tower.as_mut().filter(|t| t.mode == mode) {
                tw.received_prize = false;
            }
        }
    }

    /// Attach diagnostic opponent identities after the native OnTransition
    /// has initialized templates, flags and graphics. Battle entry itself is
    /// owned by the floor's coordinate scripts, not by these markers.
    pub(super) fn bind_tower_floor_npcs(&mut self) {
        for n in &mut self.npcs {
            n.tower_opponent = None;
        }
        let Some(floor_idx) = self.tower_floor_index() else { return; };
        if floor_idx + 1 > self.active_tower_num_floors() {
            return;
        }
        let Some(tw) = &self.tower else { return; };
        let Some(set) = self.active_tower_floor_set(tw.mode, floor_idx + 1) else { return; };
        if floor_idx != tw.floors_cleared as usize
            || (floor_idx + 1) > set.floor_idx as usize
            || floor_idx + 1 != tw.floor.max(1) as usize {
            return;
        }
        for n in &mut self.npcs {
            n.tower_opponent = match (set.challenge.as_str(), n.script.as_str()) {
                ("DOUBLE", "TrainerTower_EventScript_DoublesTrainer1") => Some(0),
                ("DOUBLE", "TrainerTower_EventScript_DoublesTrainer2") => Some(1),
                ("KNOCKOUT", "TrainerTower_EventScript_KnockoutTrainer") => Some(0),
                ("KNOCKOUT", "TrainerTower_EventScript_DoublesTrainer1") => Some(1),
                ("KNOCKOUT", "TrainerTower_EventScript_SinglesTrainer") => Some(2),
                ("SINGLE", "TrainerTower_EventScript_SinglesTrainer") => Some(0),
                _ => None,
            };
        }
    }

    /// Existing battle fixtures start a run in place. Reload through the
    /// real map loader so their floor setup exercises the native script too.
    #[cfg(test)]
    pub(super) fn apply_tower_floor_npcs(&mut self) {
        let map = self.map.name().to_string();
        let (x, y) = self.actor.tile();
        self.enter_map(&map, x, y);
    }

    /// `CallTrainerTowerFunc` (`src/trainer_tower.c:441-446`): look VAR_0x8004
    /// up in `sTrainerTowerFunctions` and run it. `SetUpTrainerTowerDataStruct`
    /// / `FreeTrainerTowerDataStruct` bracket it in the ROM; here the run
    /// (`self.tower`) is that state, and the two floor sets are the port's own
    /// tables, so there is nothing to set up.
    pub(super) fn call_trainer_tower_func(&mut self, run: &mut ScriptRun) -> ScriptFlow {
        use firered_data::trainer_tower as tt;
        let func = self.vars.get("VAR_0x8004");
        let floor = self.tower_floor_index();
        match func {
            // `InitTrainerTowerFloor` (:540-555): the floor's challenge type
            // into VAR_RESULT, or 3 for "past the usable challenge types".
            tt::FUNC_INIT_FLOOR => {
                let mode = self.tower.as_ref().map(|t| t.mode);
                let num_floors = self.active_tower_num_floors();
                match (floor, mode) {
                    (Some(idx), Some(mode)) => {
                        let floor = idx + 1;
                        if floor > num_floors {
                            // `InitTrainerTowerFloor` (`src/trainer_tower.c:546-550`):
                            // past `numFloors` swaps to `LAYOUT_TRAINER_TOWER_ROOF` and sets 3.
                            if let Some(roof_id) =
                                firered_data::map_layouts::id_of("LAYOUT_TRAINER_TOWER_ROOF")
                            {
                                self.map.apply_layout(roof_id);
                            }
                            self.vars.set("VAR_RESULT", 3);
                        } else {
                            let challenge = self
                                .active_tower_floor_set(mode, floor)
                                .map(|s| {
                                    // SetCurrentMapLayout precedes graphics/template spawning.
                                    assert!(
                                        self.map.apply_trainer_tower_layout(floor, &s.challenge),
                                        "built-in tower floor layout is available"
                                    );
                                    firered_data::trainer_tower_graphics::prepare_floor_graphics(
                                        &s,
                                        &mut self.vars,
                                    );
                                    s.challenge
                                })
                                .unwrap_or_else(|| "SINGLE".into());
                            let code = match challenge.as_str() {
                                "DOUBLE" => 1,
                                "KNOCKOUT" => 2,
                                _ => 0,
                            };
                            self.vars.set("VAR_RESULT", code);
                        }
                    }
                    _ => self.vars.set("VAR_RESULT", 3),
                }
            }
            // `BufferTowerOpponentSpeech` (:626-663): the floor trainer's own
            // six-word line into gStringVar4 (`VAR_0x8005` picks which of the
            // four, `VAR_0x8006` the trainer).
            tt::FUNC_GET_SPEECH => {
                let kind = self.vars.get("VAR_0x8005");
                let trainer = self.vars.get("VAR_0x8006") as usize;
                // CURR_FLOOR follows the map even after winning or revisiting a cleared floor.
                if let (Some(index), Some(tower)) = (floor, &self.tower) {
                    let mode = tower.mode;
                    if let Some(ert) = self.active_ereader_tower().cloned() {
                        if let (Some((raw, display)), Some(set)) = (
                            ert.trainer_speech_native(index + 1, trainer, kind),
                            ert.floor_set(index + 1),
                        ) {
                            if kind != tt::TEXT_AFTER {
                                let second = self.vars.get("VAR_TEMP_3") != 0;
                                let color = firered_data::trainer_tower_graphics::speech_color(
                                    &set, trainer, second,
                                );
                                self.vars
                                    .set("VAR_PREV_TEXT_COLOR", self.vars.get("VAR_TEXT_COLOR"));
                                self.set_var("VAR_TEXT_COLOR", color);
                            }
                            if let Err(error) = self.legacy_set_buffer4_native(raw, display) {
                                self.record_legacy_text_fault(error);
                            }
                        }
                    } else {
                        let speeches = tt::floor_speeches(mode, index + 1);
                        let set = tt::floor_set(mode, index + 1);
                        if let (Some(speech), Some(set)) =
                            (speeches.and_then(|s| s.get(trainer)), set)
                        {
                            let text = match kind {
                                tt::TEXT_INTRO => &speech.before,
                                tt::TEXT_PLAYER_LOST => &speech.win,
                                tt::TEXT_PLAYER_WON => &speech.lose,
                                tt::TEXT_AFTER => &speech.after,
                                _ => return ScriptFlow::Continue,
                            };
                            if kind != tt::TEXT_AFTER {
                                let second = self.vars.get("VAR_TEMP_3") != 0;
                                let color = firered_data::trainer_tower_graphics::speech_color(
                                    set, trainer, second,
                                );
                                self.vars
                                    .set("VAR_PREV_TEXT_COLOR", self.vars.get("VAR_TEXT_COLOR"));
                                self.set_var("VAR_TEXT_COLOR", color);
                            }
                            if let Err(error) = self.legacy_set_buffer4_authored(text.clone()) {
                                self.record_legacy_text_fault(error);
                            }
                        }
                    }
                }
            }
            // `DoTrainerTowerBattle` (:733-745): the floor battle. The port
            // opens it here and the script's `waitstate` holds until it
            // resolves (`CreateTask(Task_DoTrainerTowerBattle)` +
            // `ScriptContext_Stop` in the ROM).
            tt::FUNC_DO_BATTLE => {
                let idx = self
                    .tower
                    .as_ref()
                    .and_then(|tw| {
                        let set = self.active_tower_floor_set(tw.mode, tw.floor.max(1) as usize)?;
                        Some(if set.challenge == "KNOCKOUT" {
                            self.vars.get("VAR_TEMP_1") as usize
                        } else {
                            0
                        })
                    })
                    .unwrap_or(0);
                self.start_tower_battle(idx);
                run.wait = ScriptWait::Battle(String::new());
                return ScriptFlow::Wait;
            }
            // `TrainerTowerGetChallengeType` (:752-757): `VAR_0x8005` is the
            // "already answered" guard the macro writes FALSE into.
            tt::FUNC_GET_CHALLENGE_TYPE => {
                if self.vars.get("VAR_0x8005") == 0 {
                    let code = match (floor, self.tower.as_ref().map(|t| t.mode)) {
                        (Some(idx), Some(mode)) => {
                            match self
                                .active_tower_floor_set(mode, idx + 1)
                                .as_ref()
                                .map(|s| s.challenge.as_str())
                            {
                                Some("DOUBLE") => 1,
                                Some("KNOCKOUT") => 2,
                                _ => 0,
                            }
                        }
                        _ => 0,
                    };
                    self.vars.set("VAR_RESULT", code);
                }
            }
            // `TrainerTowerAddFloorCleared` (:747-750).
            tt::FUNC_CLEARED_FLOOR => {
                if let Some(tw) = self.tower.as_mut() {
                    tw.clear_floor();
                }
            }
            // `GetFloorAlreadyCleared` (:752-761): TRUE on a floor the player
            // is only walking back through (or past custom E-Reader `numFloors`).
            tt::FUNC_GET_FLOOR_CLEARED => {
                let num_floors = self.active_tower_num_floors();
                let cleared = match (floor, self.tower.as_ref()) {
                    (Some(idx), Some(tw)) if idx + 1 <= num_floors => {
                        let set_idx = self
                            .active_tower_floor_set(tw.mode, idx + 1)
                            .map(|s| s.floor_idx)
                            .unwrap_or(0);
                        idx as u8 != tw.floors_cleared || ((idx + 1) as u8) > set_idx
                    }
                    _ => true,
                };
                self.vars.set("VAR_RESULT", u16::from(cleared));
            }
            // `StartTrainerTowerChallenge` (:770-782): `VAR_0x8005` is the
            // mode the lobby's multichoice answered with.
            tt::FUNC_START_CHALLENGE => {
                let mode = self.vars.get("VAR_0x8005") as usize;
                let mut tw = tt::TowerChallenge::start(mode);
                self.sync_tower_record_tag(tw.mode);
                tw.validated = self.active_ereader_tower().is_none();
                tw.received_prize = self.tower_prize_modes.contains(&tw.mode);
                self.tower = Some(tw);
                self.tower_timer_running = true;
                self.tower_board = false;
            }
            // `GetOwnerState` (:786-800): 0 not spoken to yet, 1 spoken to
            // without a prize, 2 with one.
            tt::FUNC_GET_OWNER_STATE => {
                self.tower_timer_running = false;
                let mut result = 0;
                if let Some(tw) = self.tower.as_mut() {
                    if tw.spoke_to_owner {
                        result += 1;
                    }
                    if tw.received_prize && tw.checked_final_time {
                        result += 1;
                    }
                    tw.spoke_to_owner = true;
                }
                self.vars.set("VAR_RESULT", result);
            }
            // `GiveChallengePrize` (:802-820): the set's own prize, once.
            tt::FUNC_GIVE_PRIZE => {
                let mode = self.tower.as_ref().map(|t| t.mode);
                let prize = if let Some(ert) = self.active_ereader_tower() {
                    ert.prize_item()
                } else {
                    mode.and_then(|m| tt::prize_item(m, 1))
                };
                let mut result = 1;
                let mut name = String::new();
                if let Some((mode, received)) = self.tower.as_ref().map(|t|(t.mode,t.received_prize)) {
                    if received || self.tower_prize_modes.contains(&mode) {
                        self.tower.as_mut().unwrap().received_prize = true;
                        result = 2;
                    } else if let Some(prize) = prize.filter(|p| self.add_bag_item(p, 1)) {
                        name = self
                            .items
                            .iter()
                            .find(|i| i.name == prize)
                            .map(|i| self.items.display_name(&i.name))
                            .unwrap_or_else(|| prize.to_string());
                        self.tower.as_mut().unwrap().received_prize = true;
                        self.tower_prize_modes.push(mode);
                        result = 0;
                    }
                }
                if !name.is_empty() {
                    self.script_strings[1] = name;
                }
                self.vars.set("VAR_RESULT", result);
            }
            // `CheckFinalTime` (:822-838): 0 a new record, 1 not, 2 already
            // checked. The record is keyed by the challenge mode
            // (`gSaveBlock1Ptr->trainerTower[i].bestTime`).
            tt::FUNC_CHECK_FINAL_TIME => {
                let Some(tw) = self.tower.as_mut() else {
                    self.vars.set("VAR_RESULT", 2);
                    return ScriptFlow::Continue;
                };
                if tw.checked_final_time {
                    self.vars.set("VAR_RESULT", 2);
                } else {
                    let mode = tw.mode;
                    let time = tw.clock_frames;
                    let best = self
                        .tower_records
                        .iter()
                        .find(|(m, _)| *m == mode)
                        .map(|&(_, t)| t);
                    if best.map(|b| time < b).unwrap_or(time < tt::MAX_TIME) {
                        self.tower_records.retain(|(m, _)| *m != mode);
                        self.tower_records.push((mode, time));
                        self.vars.set("VAR_RESULT", 0);
                    } else {
                        self.vars.set("VAR_RESULT", 1);
                    }
                    if let Some(tw) = self.tower.as_mut() {
                        tw.checked_final_time = true;
                    }
                }
            }
            // At the limit native resume clamps but neither re-arms nor
            // disables an already-bound counter. GetCurrentTime stops it.
            tt::FUNC_RESUME_TIMER => {
                if let Some(tw) = self.tower.as_mut() {
                    if !tw.spoke_to_owner {
                        if tw.clock_frames >= tt::MAX_TIME {
                            tw.clock_frames = tt::MAX_TIME;
                        } else {
                            self.tower_timer_running = true;
                        }
                    }
                }
            }
            // `TrainerTowerSetPlayerLost` (:859-862).
            tt::FUNC_SET_LOST => {
                if let Some(tw) = self.tower.as_mut() {
                    tw.has_lost = true;
                }
            }
            // `GetTrainerTowerChallengeStatus` (:864-880): the lobby reads
            // LOST(0) once after a loss, NORMAL(2) otherwise.
            tt::FUNC_GET_CHALLENGE_STATUS => {
                let mut result = 2; // CHALLENGE_STATUS_NORMAL
                if let Some(tw) = self.tower.as_mut() {
                    if tw.has_lost {
                        tw.has_lost = false;
                        result = 0; // CHALLENGE_STATUS_LOST
                    }
                }
                self.vars.set("VAR_RESULT", result);
            }
            // `GetCurrentTime` (:882-894) with `PRINT_TOWER_TIME`: minutes,
            // seconds and hundredths into gStringVar1..3.
            tt::FUNC_GET_TIME => {
                if let Some(tw) = self.tower.as_mut() {
                    if tw.clock_frames >= tt::MAX_TIME {
                        tw.clock_frames = tt::MAX_TIME;
                        self.tower_timer_running = false;
                    }
                }
                let (min, sec, centi) = self
                    .tower
                    .as_ref()
                    .map(|tw| tt::tower_time(tw.clock_frames))
                    .unwrap_or((0, 0, 0));
                self.script_strings[0] = format!("{min:>2}");
                self.script_strings[1] = format!("{sec:>2}");
                self.script_strings[2] = format!("{centi:02}");
            }
            // `ShowResultsBoard` (:896-922): the TIME BOARD window. The ROM's
            // own loop reads `gTrainerTowerChallengeTypeTexts[i - 1]` and
            // always prints `TRAINER_TOWER.bestTime`; this one prints each
            // mode's own row (see `docs/regression-m579/notes.md`).
            tt::FUNC_SHOW_RESULTS => {
                self.tower_board = true;
                run.wait = ScriptWait::Overlay;
                self.script_overlay = Some(ScriptOverlay::TowerBoard);
                return ScriptFlow::Wait;
            }
            // `CloseResultsBoard` (:924-929).
            tt::FUNC_CLOSE_RESULTS => {
                self.tower_board = false;
                self.script_overlay = None;
            }
            // `TrainerTowerGetDoublesEligiblity` (:931-934) with
            // `GetMonsStateToDoubles` (src/pokemon.c:3769-3789).
            tt::FUNC_CHECK_DOUBLES => {
                self.vars.set("VAR_RESULT", doubles_state(&self.party) as u16);
            }
            // `TrainerTowerGetNumFloors` (:937-947): FALSE for the built-in
            // set — every floor is used; TRUE when an e-Reader set's
            // `numFloors != floors[0].floorIdx`, writing `STR_VAR_1`.
            tt::FUNC_GET_NUM_FLOORS => {
                if let Some(ert) = self.active_ereader_tower() {
                    let num = ert.num_floors();
                    let first_floor_idx = ert.floor_bytes(0)[1];
                    if num != first_floor_idx {
                        self.script_strings[0] = num.to_string();
                        self.vars.set("VAR_RESULT", 1);
                    } else {
                        self.vars.set("VAR_RESULT", 0);
                    }
                } else {
                    self.vars.set("VAR_RESULT", 0);
                }
            }
            // `ShouldWarpToCounter` (:952-958): dummied, always FALSE.
            tt::FUNC_SHOULD_WARP_TO_COUNTER => self.vars.set("VAR_RESULT", 0),
            // `PlayTrainerTowerEncounterMusic` (:958-980): the floor trainer's
            // encounter theme (`sTrainerEncounterMusicLUT` +
            // `sTrainerTowerEncounterMusic`), keyed on their facility class.
            tt::FUNC_ENCOUNTER_MUSIC => {
                let idx = self.vars.get("VAR_TEMP_1") as usize;
                let music = self
                    .tower
                    .as_ref()
                    .and_then(|tw| self.active_tower_floor_set(tw.mode, tw.floor.max(1) as usize))
                    .and_then(|set| set.trainers.get(idx).map(|t| tt::encounter_music(&t.class)))
                    .unwrap_or("MUS_ENCOUNTER_BOY");
                if let Some(id) = firered_data::sfx::id_of(music) {
                    self.sfx.bgm(id);
                }
            }
            // `HasSpokenToOwner` (:982-985).
            tt::FUNC_GET_BEAT_CHALLENGE => {
                let spoken = self.tower.as_ref().map(|t| t.spoke_to_owner).unwrap_or(false);
                self.vars.set("VAR_RESULT", u16::from(spoken));
            }
            _ => {}
        }
        ScriptFlow::Continue
    }

    /// Start the marked floor battle: `BuildEnemyParty`'s own pick
    /// (`src/trainer_tower.c:1000-1040` — two mons on a SINGLE floor, one a
    /// trainer on DOUBLE, one for the trainer fought on KNOCKOUT), at the
    /// player's highest level (`GetPartyMaxLevel`), flagged TOWER_* so
    /// victory routes to the tower.
    pub(super) fn start_tower_battle(&mut self, trainer_idx: usize) {
        self.trainer_party_ot_pending=false;
        self.rematch_battle_callback = false;
        let Some(tw) = self.tower.clone() else { return };
        let Some(set) = self.active_tower_floor_set(tw.mode, tw.floor as usize) else {
            return;
        };
        let Some(trainer) = set.trainers.get(trainer_idx).or_else(|| set.trainers.first()) else {
            return;
        };
        let is_double = set.challenge == "DOUBLE";
        if is_double && doubles_state(&self.party) != DoublesState::TwoUsable {
            return;
        }
        // SetUpTrainerTowerBattleStruct binds the counter even before the
        // battle opens; it is independent of the owner flag.
        self.tower_timer_running = true;
        let level = firered_data::trainer_tower::party_max_level(&self.party);
        // The battle uses `TRAINER_TOWER.floorsCleared` for the mon pick
        // (`BuildEnemyParty`'s own `floorIdx`), not the map's floor index.
        let pick_floor = (tw.floors_cleared as usize + 1).min(firered_data::trainer_tower::FLOORS);
        let custom_ert = self.active_ereader_tower().cloned();
        let mons = if let Some(ref ert) = custom_ert {
            let map_name = self.map.name();
            let context = firered_data::battle_tower_mon::Context {
                player_name: &self.player_name,
                player_female: self.player_female,
                language: 2,
                game_version: firered_data::summary_egg::VERSION_FIRE_RED,
                map_section: firered_data::quest_log::native_map_section(map_name)
                    .unwrap_or(0) as u8,
                map_name: firered_data::region_map::native_section_name(map_name)
                    .unwrap_or(map_name),
            };
            ert.build_enemy_party(
                tw.floor as usize,
                pick_floor,
                trainer_idx,
                level,
                &self.pokedex,
                &self.items,
                &context,
            )
        } else {
            firered_data::trainer_tower::enemy_party(
                tw.mode,
                pick_floor,
                trainer_idx,
                level,
                &self.pokedex,
            )
        };
        if mons.is_empty() {
            return;
        }
        let custom_speeches = custom_ert
            .as_ref()
            .and_then(|ert| ert.floor_speeches(tw.floor as usize));
        let seed = self.rng.state();
        let marker = format!("TOWER_{}_{}_{}", tw.mode, tw.floor, trainer.name);
        // DOUBLE floors fight in the doubles engine (M319): the two picked
        // mons are the opponents' actives, the settle path is shared.
        if is_double {
            let appearance = firered_data::trainer_tower::trainer_appearance(&trainer.class)
                .or_else(|| firered_data::trainer_tower::trainer_appearance("YOUNGSTER"))
                .expect("Trainer Tower facility identity");
            let display = format!("{} {}", appearance.class_display, trainer.name);
            let mut db = DoubleBattle::new_trainer_shared_with_weather(
                &self.pokedex,
                &self.party,
                &marker,
                &display,
                0,
                mons,
                &mut self.rng,
                self.map.instance_battle_weather(self.field_weather),
            );
            db.grants_exp = false;
            db.trick_allowed = false;
            db.trainer_pic = Some(appearance.picture.clone());
            if let Some(ref sp) = custom_speeches {
                let text = format!("{}\\p{}", sp[0].lose, sp[1].lose);
                if !text.trim().is_empty() {
                    db.trainer_defeat_text = Some(text);
                }
            }
            // Trainer Tower suppresses all Gym Badge stat & speed boosts, matching Single mode.
            db.badges = Default::default();
            db.speed_badge = false;
            // Trainer Tower rides BATTLE_TERRAIN_LINK (battle_bg.c:26).
            db.terrain = firered_data::BattleTerrain::Link.id();
            db.configure_opening_terrain(self.battle_intro_terrain(None).0, 8);
            db.bag = self.bag.clone();
            db.player_name = self.player_name.clone();
            db.player_trainer_id = self.trainer_id;
            db.player_female = self.player_female;
            db.obedience = self.obedience_context();
            db.badge_count = self.badge_count() as u8;
            db.player_money = self.money;
            db.set_enigma_berry(self.enigma_berry.clone());
            db.turn_actions = std::mem::take(&mut self.battle_actions);
            self.double_battle = Some(Box::new(db));
            return;
        }
        let appearance = firered_data::trainer_tower::trainer_appearance(&trainer.class)
            .or_else(|| firered_data::trainer_tower::trainer_appearance("YOUNGSTER"))
            .expect("Trainer Tower facility identity");
        let mut b = crate::battle::Battle::new_trainer(
            &self.pokedex,
            self.party.clone(),
            mons,
            format!("{} {}", appearance.class_display, trainer.name),
            seed,
        );
        b.set_enigma_berry(self.enigma_berry.clone());
        b.trainer_id = Some(marker);
        b.trainer_pic = Some(appearance.picture.clone());
        b.trainer_name_only = trainer.name.clone();
        if let Some(ref sp) = custom_speeches {
            let idx = trainer_idx.min(2);
            if !sp[idx].lose.is_empty() {
                b.trainer_defeat_text = Some(sp[idx].lose.clone());
            }
            if !sp[idx].win.is_empty() {
                b.trainer_win_text = Some(sp[idx].win.clone());
            }
        }
        // Tower battles use the player's ordinary bag. Battle return copies
        // this inventory back, including items spent during the challenge.
        b.bag = self.bag.clone();
        b.battle_style_set = self.battle_style_set;
        b.anim_on = self.battle_anim;
        // Cmd_getexp rejects BATTLE_TYPE_TRAINER_TOWER before EXP or EVs.
        b.grants_exp = false;
        b.trick_allowed = false;
        // BATTLE_TYPE_TRAINER_TOWER rides BATTLE_TERRAIN_LINK even inside a
        // building (battle_bg.c:26 reads the battle type before the map).
        b.terrain = firered_data::BattleTerrain::Link.id();
        self.stamp_battle_loss_context(&mut b);
        b.set_map_weather(self.map.instance_battle_weather(self.field_weather));
        b.rng = self.rng.clone();
        b.connect_native_trainer_opening(
            self.battle_intro_terrain(None).0, 8,
            crate::battle_sendout::NativeFlags(8 | (1 << 19)), // TRAINER | TRAINER_TOWER
        );
        b.turn_actions = std::mem::take(&mut self.battle_actions);
        self.battle = Some(Box::new(b));
    }

    /// A tower floor battle resolved. The floor count and the prize belong to
    /// the scripts (`ttower_clearedfloor` on a win, `ttower_giveprize` at the
    /// owner), so all the port does here is keep the run's own bookkeeping —
    /// the ROM's `ReturnFromBattleToOverworld` hands the outcome to VAR_RESULT,
    /// which is what the script's `switch` reads after `waitstate`.
    pub(super) fn settle_tower_victory(&mut self, _tid: &str) {
        self.vars.set("VAR_RESULT", self.battle_outcome as u16);
    }

    /// The name the battle text prints for a trainer: `{class} {name}`
    /// (battle_message.c:388/2048) — the class string from `gTrainerClassNames`
    /// plus the row's `.trainerName`, except for the rival classes and the
    /// champion, whose text carries the *save's* rival name
    /// (`GetExpandedPlaceholder(PLACEHOLDER_ID_RIVAL)`, battle_message.c:2074).
    /// The row's own name still seeds the party personality hash
    /// (`CreateNPCTrainerParty`).
    /// `{B_TRAINER1_NAME}` (battle_message.c:2050-2085): the row's own
    /// `.trainerName`, except for the rival classes and the champion, whose
    /// text carries the *save's* rival name (`GetExpandedPlaceholder(
    /// PLACEHOLDER_ID_RIVAL)`).
    pub(super) fn trainer_name_only(&self, t: &firered_data::trainers::TrainerData) -> String {
        if firered_data::trainers::class_uses_rival_name(&t.class) {
            if self.rival_name.is_empty() {
                "BLUE".to_string()
            } else {
                self.rival_name.clone()
            }
        } else {
            t.name.clone()
        }
    }

    pub(super) fn trainer_display(&self, t: &firered_data::trainers::TrainerData) -> String {
        let name = self.trainer_name_only(t);
        // `{PKMN}` is the charmap's `PK`+`MN` ligature pair (charmap.txt:51);
        // this port's text engine takes plain characters.
        let class = t.class_display.replace("{PKMN}", "PKMN");
        if class.is_empty() {
            name
        } else {
            format!("{class} {name}")
        }
    }

    pub(super) fn rematch_table(&self)->firered_data::rematches::RematchTable {
        self.studio.scene_draft.as_ref().map(|d|d.rematches.clone()).unwrap_or_else(firered_data::rematches::RematchTable::load)
    }

    pub(super) fn trainer_db(&self)->firered_data::TrainerDb {
        match &self.studio.scene_draft {
            Some(draft)=>firered_data::TrainerDb::with_overrides(draft.trainers.clone()),
            None=>firered_data::TrainerDb::load(),
        }
    }

    #[inline(never)]
    pub(super) fn start_trainer_battle(&mut self, trainer_id: &str) {
        self.rematch_battle_callback = false;
        // Pre-starter guard: with no POKéMON the player can't battle anyone.
        // The stashed speech texts go with the battle that never started —
        // they belong to *this* macro, not to the next one.
        if self.party.is_empty() {
            self.pending_defeat_text = None;
            self.pending_victory_text = None;
            return;
        }
        let db = self.trainer_db();
        let mons = db.build_party(&self.pokedex, trainer_id);
        if mons.is_empty() {
            return; // not in the roster — stay a plain NPC
        }
        // Field admission precedes battle music/records. SetBattlePartyIds
        // later chooses the first eligible physical slots without reordering.
        let is_double = db.get(trainer_id).is_some_and(|t|t.double_battle);
        if is_double && (doubles_state(&self.party) != DoublesState::TwoUsable
            || firered_data::battle::party::initial_double(&mons, false).iter().any(Option::is_none)) {
            self.pending_defeat_text = None;
            self.pending_victory_text = None;
            return;
        }
        self.wild_encounter.reset();
        self.trainer_party_ot_pending = true;
        // `PlayBattleBGM` → `GetBattleBGM`'s trainer branch
        // (src/pokemon.c:5850-5878): the champion gets his own theme, gym
        // leaders and the Elite Four the leader theme, everyone else the
        // trainer theme.
        let class = db.get(trainer_id).map(|t| t.class.clone()).unwrap_or_default();
        self.sfx.bgm(if class.contains("CHAMPION") {
            firered_data::sfx::MUS_VS_CHAMPION
        } else if class.contains("LEADER") || class.contains("ELITE_FOUR") {
            firered_data::sfx::MUS_VS_GYM_LEADER
        } else {
            firered_data::sfx::MUS_VS_TRAINER
        });
        self.record_trainer_battle_start();
        // `AdjustFriendshipOnBattleStart` (`src/battle_util.c:3025-3036`):
        // Gym Leaders, Elite Four, and Champion grant `FRIENDSHIP_EVENT_LEAGUE_BATTLE`
        // (+3 / +2 / +1 + Soothe Bell / Luxury Ball / met-section) to all party mons.
        if class.contains("LEADER") || class.contains("ELITE_FOUR") || class.contains("CHAMPION") {
            for idx in 0..self.party.len().min(6) {
                self.adjust_friendship(idx, super::story_data::FriendshipEvent::LeagueBattle);
            }
        }
        // `CreateBattleStartTask(GetTrainerBattleTransition(), 0)`
        // (src/battle_setup.c:296): the field keeps the frame while the same
        // `Task_Intro` blinks every transition plays and the trainer row's own
        // body run (M728). The row's pick is the level rule — the first
        // `minPartyCount` mons' levels, 2 for a double battle and 1 otherwise,
        // summed on both sides (`GetSumOfEnemyPartyLevel` / `GetSumOfPlayerPartyLevel`,
        // :542-600) — over the map's transition type; the Elite Four's and the
        // Champion's own scenes (`B_TRANSITION_LORELEI` … `BLUE`) are the port's
        // recorded gap (`Transition::Mugshot`).
        let transition = if class.contains("ELITE_FOUR") || class.contains("CHAMPION") {
            firered_data::battle_transition::Transition::Mugshot
        } else {
            let (px, py) = self.actor.tile();
            let kind = firered_data::battle_transition::kind_for_map(
                self.map.instance_map_type(),
                self.flash_active as u8,
                firered_data::battle_bg::is_surfable(self.map.behavior_at(px, py)),
            );
            let n = if is_double { 2 } else { 1 };
            let enemy_level: u8 = mons.iter().take(n).map(|m| m.level).sum();
            let player_level = u32::from(firered_data::battle::party::player_level_sum(&self.party, n as u8));
            firered_data::battle_transition::trainer_transition(kind, enemy_level, player_level)
        };
        self.begin_trainer_transition(transition);
        #[cfg(target_os = "none")]
        {
            if self.events.connections.is_empty() {
                self.registry.prune_except(&[]);
            }
            if self.native_field_message.idle_and_unmapped() {
                let _ = self.native_retire_inactive_field_message_window();
            }
        }
        if is_double {
            self.install_double_trainer_battle(&db, trainer_id, mons);
        } else {
            self.install_single_trainer_battle(&db, trainer_id, mons);
        }
    }

    #[inline(never)]
    fn install_double_trainer_battle(
        &mut self,
        db: &firered_data::TrainerDb,
        trainer_id: &str,
        mons: Vec<Mon>,
    ) {
        let display = db
            .get(trainer_id)
            .map(|t| self.trainer_display(t))
            .unwrap_or_else(|| trainer_id.to_string());
        let money_mult = db.get(trainer_id).map(|t| t.money_mult).unwrap_or(0);
        let trainer_class = db.get(trainer_id).map(|t| t.class.clone()).unwrap_or_default();
        let trainer_pic = db.get(trainer_id).and_then(|t| t.pic.clone());
        let mut d = DoubleBattle::new_trainer_shared_with_weather_boxed(
            &self.pokedex,
            &self.party,
            trainer_id,
            &display,
            money_mult,
            mons,
            &mut self.rng,
            self.map.instance_battle_weather(self.field_weather),
        );
        if let Some(draft) = &self.studio.scene_draft {
            d.studio_moves = draft
                .moves
                .iter()
                .map(|m| (m.record.name.clone(), (m.record.clone(), m.animation_source.clone())))
                .collect();
            d.studio_animations = draft.animations.clone();
            if let Some(trainer) = draft.trainers.iter().find(|t| t.id == trainer_id) {
                d.trainer_items = crate::battle::TrainerItems::from_list(&trainer.items);
            }
        }
        d.badges = self.badge_boosts();
        d.speed_badge = self.has_flag("FLAG_BADGE03_GET");
        d.terrain = self.battle_terrain(Some(trainer_class.as_str())).id();
        let (animation, entry) = self.battle_intro_terrain(Some(trainer_class.as_str()));
        d.configure_opening_terrain(animation, entry);
        d.trainer_pic = trainer_pic;
        d.bag = self.bag.clone();
        d.player_name = self.player_name.clone();
        d.player_trainer_id = self.trainer_id;
        d.player_female = self.player_female;
        d.obedience = self.obedience_context();
        d.badge_count = self.badge_count() as u8;
        d.player_money = self.money;
        d.trainer_defeat_text = self.pending_defeat_text.take();
        d.set_enigma_berry(self.enigma_berry.clone());
        d.turn_actions = std::mem::take(&mut self.battle_actions);
        self.double_battle = Some(d);
    }

    #[inline(never)]
    fn install_single_trainer_battle(
        &mut self,
        db: &firered_data::TrainerDb,
        trainer_id: &str,
        mons: Vec<Mon>,
    ) {
        #[cfg(target_os = "none")]
        {
            self.registry.prune_except(&[]);
            if self.native_field_message.idle_and_unmapped() {
                let _ = self.native_retire_inactive_field_message_window();
            }
            self.dialogue = None;
        }
        let ai_flags = db.get(trainer_id).map(|t| t.ai_flags).unwrap_or(1);
        let trainer_items: Vec<String> =
            db.get(trainer_id).map(|t| t.items.clone()).unwrap_or_default();
        let display = db
            .get(trainer_id)
            .map(|t| self.trainer_display(t))
            .unwrap_or_else(|| trainer_id.to_string());
        let mut b = crate::battle::Battle::new_trainer_boxed(
            &self.pokedex,
            self.party.clone(),
            mons,
            display,
            self.rng.state(),
        );
        b.set_enigma_berry(self.enigma_berry.clone());
        if let Some(draft)=&self.studio.scene_draft{b.studio_animations=draft.animations.clone();b.studio_moves=draft.moves.iter().map(|m|(m.record.name.clone(),(m.record.clone(),m.animation_source.clone()))).collect();}
        b.trainer_id = Some(trainer_id.to_string());
        b.ai_flags = ai_flags;
        b.badges = self.badge_boosts();
        b.trainer_name_only = db
            .get(trainer_id)
            .map(|t| self.trainer_name_only(t))
            .unwrap_or_else(|| trainer_id.to_string());
        b.terrain = self
            .battle_terrain(db.get(trainer_id).map(|t| t.class.as_str()))
            .id();
        b.trainer_pic = db.get(trainer_id).and_then(|t| t.pic.clone());
        b.trainer_money_mult = db.get(trainer_id).map(|t| t.money_mult as u32).unwrap_or(0);
        b.trainer_defeat_text = self.pending_defeat_text.take();
        b.trainer_win_text = self.pending_victory_text.take();
        b.player_name = self.player_name.clone();
        b.player_female = self.player_female;
        b.obedience = self.obedience_context();
        b.player_money = self.money;
        b.badge_count = self.badge_count() as u8;
        if let Some((_, flags)) = self.early_rival_battle.as_ref().filter(|(tid, _)| tid == trainer_id) {
            b.configure_early_rival(*flags);
        }
        b.trainer_items = crate::battle::TrainerItems::from_list(&trainer_items);
        b.bag = self.bag.clone();
        b.anim_on = self.battle_anim;
        b.battle_style_set = self.battle_style_set;
        b.set_map_weather(self.map.instance_battle_weather(self.field_weather));
        b.rng = self.rng.clone();
        let (animation, entry) = self.battle_intro_terrain(db.get(trainer_id).map(|t| t.class.as_str()));
        if !b.connect_native_trainer_opening(animation, entry, crate::battle_sendout::NativeFlags(8)) {
            self.dex_see_with_personality(&b.enemy.species, b.enemy.personality);
        }
        b.turn_actions = std::mem::take(&mut self.battle_actions);
        self.battle = Some(b);
    }

}

/// Trainer sight ritual (trainer_see.c sTrainerSeeFuncList, M273): the
/// "!" pops over the trainer, then the trainer walks up to the player and
/// faces them, then the battle starts.
pub(super) struct SightAnim {
    pub(super) npc: usize,
    pub(super) tid: String,
    pub(super) phase: u8,  // 0 exclam, 1 approach, 2 face
    pub(super) frame: u32,
    pub(super) remaining: u32, // legacy authored approach only
    pub(super) task: Option<u8>, // retail phase/distance live in Task80 data
    pub(super) camera: Option<usize>,
}

/// The sight ritual's "!" is the ROM's own emote icon
/// (`FieldEffectStart(FLDEFF_EXCLAMATION_MARK_ICON)`, src/trainer_see.c:298-299)
/// and `TrainerSeeFunc_WaitExclMark` (`:307-310`) holds until the *field
/// effect* is gone — the 4/4/52 animation's full 60 frames
/// (`firered_data::emotes::Emote::LIFETIME`), not M273's old 32-frame stand-in.
/// Phase 0 shows `self.npc_emote`, which runs that clock.
pub(super) const SIGHT_EXCL_FRAMES: u32 = firered_data::emotes::Emote::LIFETIME;
