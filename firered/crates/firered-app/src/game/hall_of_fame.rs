use super::*;

impl FireRedGame {
    /// The packed fan-club var (`VAR_FANCLUB_FAN_COUNTER`).
    pub(super) fn fan_counter(&self) -> u16 {
        self.vars.get(firered_data::fan_club::FAN_COUNTER_VAR)
    }

    pub(super) fn set_fan_counter(&mut self, value: u16) {
        self.vars
            .set(firered_data::fan_club::FAN_COUNTER_VAR, value);
    }

    /// `VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB`.
    pub(super) fn fan_club_scene(&self) -> u16 {
        self.vars
            .get("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB")
    }

    /// Whole play hours since the save was started — the ROM's
    /// `gSaveBlock2Ptr->playTimeHours` (play_time.c counts frames into
    /// hours/minutes/seconds the same way).
    pub(super) fn play_hours(&self) -> u16 {
        (self.play_frames / (60 * 3600)) as u16
    }

    /// PlayTimeCounter_Update clamps at 999:59:59:59 instead of wrapping
    /// the saved hour counter. Called once by whichever callback owns time.
    pub(crate) fn tick_play_time(&mut self) {
        const MAX_PLAY_FRAMES: u64 = 1000 * 3600 * 60 - 1;
        self.play_frames = self.play_frames.saturating_add(1).min(MAX_PLAY_FRAMES);
    }

    /// `gSaveBlock2Ptr->playTimeMinutes` (play_time.c: the same frame counter,
    /// wrapped to the hour).
    pub(super) fn play_minutes(&self) -> u16 {
        ((self.play_frames / (60 * 60)) % 60) as u16
    }

    /// EnterHallOfFame (post_battle_event_funcs.c): heal, game-clear state,
    /// first-entry clock, a separate continue warp, and newly earned ribbons.
    /// The Hall of Fame callback owns the forced save and induction before
    /// SetWarpsToRollCredits may leave this room.
    pub(super) fn enter_hall_of_fame(&mut self) {
        // HealPlayerParty (post_battle_event_funcs.c:16).
        self.heal_party();
        // gHasHallOfFameRecords controls whether InitTeamSaveData loads
        // existing records or starts a new bank for this adventure.
        if !self.has_flag("FLAG_SYS_GAME_CLEAR") {
            self.hall_of_fame.clear();
            self.hall_of_fame_records.clear();
            self.set_flag("FLAG_SYS_GAME_CLEAR");
        }
        // `GAME_STAT_FIRST_HOF_PLAY_TIME` (:27-30): the play clock at the first
        // entry, left alone afterwards.
        if self.game_stats.get("GAME_STAT_FIRST_HOF_PLAY_TIME") == 0 {
            let hours = self.play_hours() as u32;
            let minutes = self.play_minutes() as u32;
            let seconds = ((self.play_frames / 60) % 60) as u32;
            self.game_stats.set(
                "GAME_STAT_FIRST_HOF_PLAY_TIME",
                (hours << 16) | (minutes << 8) | seconds,
            );
        }
        // This is independent of lastHealLocation, which the room's own
        // setrespawn command sets before this special.
        self.continue_game_warp = Some(Default::default());
        self.continue_game_warp_status = true;
        // Only previously unawarded, non-egg members earn a ribbon.
        let mut gave = false;
        for mon in self.party.iter_mut() {
            if mon.species.is_empty() || mon.is_egg || mon.champion_ribbon {
                continue;
            }
            mon.champion_ribbon = true;
            gave = true;
        }
        if gave {
            self.game_stats.increment("GAME_STAT_RECEIVED_RIBBONS");
            self.set_flag("FLAG_SYS_RIBBON_GET");
            // The BPRE revision-0 reference has no event-ticket handout here.
            // post_battle_event_funcs.c's ticket distribution is guarded by
            // REVISION >= 0xA, the later Switch release's separate behavior.
        }
        self.fan_club_game_clear();
        if !self.story_flags.iter().any(|f| f == "national_dex_ready") {
            self.story_flags.push("national_dex_ready".into());
        }
        let team = firered_data::hall_of_fame::HallOfFameTeam::from_party(&self.party, &self.pokedex);
        self.hall_of_fame_screen = Some(Box::new(crate::hall_of_fame::HallOfFameScreen::new(
            team,
            crate::hall_of_fame::TrainerInfo {
                name: self.player_name.clone(),
                tid: self.trainer_id,
                female: self.player_female,
                hours: self.play_hours(),
                minutes: self.play_minutes(),
            },
        )));
        self.help.disable();
    }

    /// One HandleSavingData(SAVE_HALL_OF_FAME) attempt. The native counter
    /// advances on every attempt (including a failed write and its retries),
    /// capped at 999. This does not count an ordinary menu SAVE.
    fn hall_of_fame_save_state(&mut self) -> SaveState {
        let entered = self.game_stats.get("GAME_STAT_ENTERED_HOF");
        if entered < 999 { self.game_stats.increment("GAME_STAT_ENTERED_HOF"); }
        self.to_save()
    }

    #[cfg(not(target_os = "none"))]
    pub(super) fn hall_of_fame_save_payload(&mut self) -> String {
        self.hall_of_fame_save_state().to_json()
    }

    pub(super) fn write_hall_of_fame_save(&mut self) -> Result<(), String> {
        let state = self.hall_of_fame_save_state();
        #[cfg(test)]
        if matches!(self.save_slot, crate::storage::SaveSlot::Platform) {
            self.hof_test_saves.push(state.to_json());
            return self.hof_test_save_outcomes.pop_front().unwrap_or(Ok(()));
        }
        #[cfg(all(feature = "debug-server", not(target_arch = "wasm32")))]
        if let (crate::storage::SaveSlot::Platform, Some(path)) = (&self.save_slot, self.debug_harness.save_path.as_deref()) {
            return crate::storage::write_save_at(path, &state.to_json());
        }
        self.save_slot.write_state(&state)
    }

    pub(super) fn tick_hall_of_fame_screen(&mut self, input: &InputState) {
        use crate::hall_of_fame::{Action, AudioCue};
        let Some(mut screen) = self.hall_of_fame_screen.take() else { return; };
        screen.set_play_time(self.play_hours(), self.play_minutes());
        let action = screen.tick(input, &mut self.rng);
        match action {
            Some(Action::PrepareSave) => {
                // Task_Hof_InitTeamSaveData: finish Quest Log and append
                // one physical team before the first write, never on retry.
                self.cut_quest_log_recording();
                self.quest_log.sort_for_save();
                firered_data::hall_of_fame::append_record(&mut self.hall_of_fame,
                    &mut self.hall_of_fame_records, screen.team().clone());
            }
            Some(Action::Save) => {
                screen.save_completed(self.write_hall_of_fame_save());
            }
            Some(Action::RetrySave { max_attempts }) => {
                // Host backends provide atomic writes rather than Flash
                // sectors. Retry the same payload owner, bounded by the
                // original backup-check loop; never report a failed write
                // as successful or append the team again.
                let mut result = Err("save retry failed".to_string());
                for _ in 0..max_attempts {
                    result = self.write_hall_of_fame_save();
                    if result.is_ok() { break; }
                }
                screen.save_completed(result);
            }
            Some(Action::Credits) => {
                self.set_warps_to_roll_credits();
            }
            None => {}
        }
        for cue in screen.take_audio() {
            match cue {
                AudioCue::StartBgm(song) => { self.sfx.bgm(song); }
                AudioCue::PlaySe(song) => { self.sfx.play(song); }
                AudioCue::Cry(species) => { self.sfx.cry(&species, firered_data::cries::CryMode::Normal, 0); }
                AudioCue::FadeBgm(speed) => { self.sfx.fade_music(speed, false); }
                AudioCue::BgmVolume(volume) => { self.sfx.set_bgm_volume(volume); }
            }
        }
        if !matches!(action, Some(Action::Credits)) {
            self.hall_of_fame_screen = Some(screen);
        }
    }

    pub(super) fn set_warps_to_roll_credits(&mut self) {
        // `SetWarpsToRollCredits` (src/hall_of_fame.c:699-707): scene var 1, no
        // map-name popup, the music stays put across the load, and the player is
        // warped to the League door at (11,6) — the ending scene there rolls the
        // credits (`…_EventScript_Credits`,
        // IndigoPlateau_Exterior/scripts.inc:24-84).
        self.vars.set("VAR_MAP_SCENE_INDIGO_PLATEAU_EXTERIOR", 1);
        if !self
            .story_flags
            .iter()
            .any(|f| f == "FLAG_DONT_SHOW_MAP_NAME_POPUP")
        {
            self.story_flags
                .push("FLAG_DONT_SHOW_MAP_NAME_POPUP".into());
        }
        self.keep_music_on_map_load = true;
        // Original DoWarp -> CB2_LoadMap -> FieldCB_DefaultWarpExit. The
        // arrival door's held down-step finishes before OnFrame may run.
        self.sfx.play(firered_data::sfx::SE_EXIT);
        self.script_lock = true;
        self.warp_anim = Some(WarpAnim {
            kind: WarpKind::Fade, stage: 0, frame: 0,
            door: self.actor.tile(),
            dest: ("IndigoPlateau_Exterior".into(), 11, 6),
            dest_warp_id: -1, offset: (0, 0), forest: None, weather_fade: None,
        });
    }

    /// (data/scripts/hall_of_fame.inc:4) the moment the player enters the
    /// Hall of Fame: the first three fans, the four late members onto the map,
    /// and the club's own scene var.
    pub(super) fn fan_club_game_clear(&mut self) {
        let mut counter = self.fan_counter();
        if !firered_data::fan_club::update_game_clear(&mut counter) {
            return;
        }
        self.set_fan_counter(counter);
        self.vars.set(
            firered_data::fan_club::LOSE_FAN_TIMER_VAR,
            self.play_hours(),
        );
        // The four late members' own object flags are *cleared* here
        // (trainer_fan_club.c:66-69) — the map data then puts them on the
        // street without any spawn-side special case.
        for flag in Self::FAN_CLUB_HIDE_FLAGS {
            self.clear_flag(flag);
        }
        // The whole post-game gossip crowd arrives with the Hall of Fame
        // (`data/scripts/hall_of_fame.inc:2` clears the one flag they share).
        self.clear_flag("FLAG_HIDE_POSTGAME_GOSSIPERS");
        self.vars
            .set("VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB", 1);
    }

}
