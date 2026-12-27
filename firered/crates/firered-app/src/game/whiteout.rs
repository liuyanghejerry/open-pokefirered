use super::*;

mod recovery;
pub use recovery::RecoveryText;
pub(super) use recovery::Route as RecoveryRoute;

impl FireRedGame {
    /// The event script a `trainerbattle_*` macro carried — the ROM's
    /// `sTrainerABattleScriptRetAddr`. `trainerbattle_single`'s fourth argument,
    /// `trainerbattle_double`'s fifth (`asm/macros/event.inc:739-758`); the
    /// no-intro macro has none, and the macros' default `FALSE` means "no
    /// script" (`gotobeatenscript` then falls back to the after-battle
    /// address, i.e. the statement below).
    pub(super) fn trainer_event_script(cmd: &str, args: &[&str]) -> Option<String> {
        // Only the three forms that *have* the argument: the rematch and
        // early-rival macros end in a text label or a flags word instead
        // (`trainerbattle_rematch_double TRAINER, intro, lose, not_enough`),
        // and reading one of those as an event script would send the script
        // into a text block (M588).
        let idx = match cmd {
            "trainerbattle_single" => 3,
            "trainerbattle_double" => 4,
            "trainerbattle_no_intro" => return None,
            _ => return None,
        };
        let name = *args.get(idx)?;
        if name.is_empty() || name == "FALSE" || name == "TRUE" {
            return None;
        }
        Some(name.to_string())
    }

    /// The event script inside an object's own compiled script: its
    /// `trainerbattle_*` statement's fourth (or fifth) argument, looked up the
    /// way the ROM's sight path reads it (`ConfigureAndSetUpOneTrainerBattle`
    /// takes `objectEvent->trainerScript`). `None` when the object's script has
    /// no such statement (or carries no event script).
    pub(super) fn object_event_script(script_label: &str) -> Option<String> {
        let rec = firered_data::object_scripts::get(script_label)
            .or_else(|| firered_data::object_scripts::get_trigger(script_label))?;
        for body in rec.stmts.values() {
            for stmt in body {
                if let Some(label) = Self::trainer_event_script(stmt.cmd, &stmt.args) {
                    return Some(label);
                }
            }
        }
        None
    }

    /// HasAllKantoMons (pokedex.c:110): every Kanto entry caught except
    /// Mew (index 0 is the NONE dummy; 1..=150 covers the real Kanto dex).
    pub(super) fn has_all_kanto_mons(&self) -> bool {
        (1..=150u16).all(|no| {
            self.dex_caught
                .iter()
                .any(|s| self.pokedex.national_no(s) == Some(no))
        })
    }

    /// HasAllMons (pokedex.c:123): every species through the National
    /// ranges caught, excluding the event mons — Mew (151), Lugia/Ho-Oh/
    /// Celebi (249..251) and Jirachi/Deoxys (385..386). A complete
    /// NATIONAL dex upgrades the diploma's title.
    pub(super) fn has_all_mons(&self) -> bool {
        (1..=150u16)
            .chain(152..=248u16)
            .chain(252..=384u16)
            .all(|no| {
                self.dex_caught
                    .iter()
                    .any(|s| self.pokedex.national_no(s) == Some(no))
            })
    }

    /// `getmoneyreward`'s loss branch quotes `ComputeWhiteOutMoneyLoss()` and
    /// the loss pages print the player's name, so every battle carries a copy
    /// of the field's wallet, badge count and name. Neither money nor badges
    /// move during a battle, so the copy cannot go stale (M703).
    pub(super) fn stamp_battle_loss_context(&self, b: &mut crate::battle::Battle) {
        b.player_money = self.money;
        b.badge_count = self.badge_count() as u8;
        b.player_name = self.player_name.clone();
        b.player_female = self.player_female;
        b.obedience = self.obedience_context();
    }

    /// Whiteout money loss (overworld.c ComputeWhiteOutMoneyLoss):
    /// highest party level × 4 × badge-tier multiplier, capped at the bag.
    /// The formula itself lives with the battle code: the loss pages quote
    /// the same number (`firered_data::battle::whiteout_money_loss`).
    pub(super) fn whiteout_money_loss(&self) -> u32 {
        let top = if self.party.is_empty() {
            0
        } else {
            self.party
                .iter()
                .filter(|m| !m.is_egg)
                .map(|m| m.level)
                .max()
                .unwrap_or(1)
        };
        firered_data::battle::whiteout_money_loss(top, self.badge_count() as u8, self.money)
    }

    /// `CB2_WhiteOut` (src/overworld.c:1545-1568): the screen sits black and
    /// the field is locked for 120 frames, and only then does `DoWhiteOut`
    /// run. The battle that ended owns the fade-out, so the port enters here
    /// with the screen already going dark.
    pub(super) fn whiteout(&mut self) {
        if self.whiteout_blackout.is_some() {
            return;
        }
        self.whiteout_blackout = Some(CB2_WHITEOUT_FRAMES);
        self.script_lock = true;
    }

    /// `DoWhiteOut`: lose money, heal the party, and warp back to the last
    /// heal point (home or the last used Pokémon Center). Safari state ends —
    /// `Overworld_ResetStateAfterWhitingOut` (src/overworld.c:328-340) clears
    /// `FLAG_SYS_SAFARI_MODE` *and* puts
    /// `VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE` back to 0, so a
    /// fainted player cannot leave the house's OnFrame reading "still on a
    /// visit" (M1054; the flag was already cleared here, the var is new).
    pub(super) fn do_whiteout(&mut self) {
        self.native_move_relearner=None;
        self.native_move_deleter=None;
        self.field_naming=None;
        self.caught_naming=None;
        self.field_callback_continuation=None;
        self.map_warp_continuations.clear();
        self.whiteout_recovery_fade = None;
        // `DoWhiteOut`'s own first act (src/overworld.c:251-252):
        // `RunScriptImmediately(EventScript_ResetEliteFourEnd)` — the four
        // League rooms' entry scenes are one-shot, each armed by the *next*
        // value of `VAR_MAP_SCENE_POKEMON_LEAGUE` (`..._OnFrame`'s
        // `map_script_2` rows), and the entry platform the player lands on is
        // collision=1.  Losing anywhere in the League therefore has to put the
        // ladder back to the head (the flags, the champion's trainer flags and
        // the scene var) or walking back in would strand the party on the
        // closed entry.  The label lives inside the Hall of Fame room's
        // on-frame root; it never waits, so `start_script_at` runs it out.
        self.start_script_at("PokemonLeague_HallOfFame_OnFrame",
                             "EventScript_ResetEliteFour", None);
        let loss = self.whiteout_money_loss();
        self.money -= loss;
        self.heal_party();
        self.safari_active = false;
        self.vars
            .set("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE", 0);
        self.battle = None;
        self.rematch_battle_callback = false;
        self.flash_active = false; // Overworld_ResetStateAfterWhitingOut
        self.clear_flag("FLAG_SYS_QL_DEPARTED");
        self.vars.set("VAR_QL_ENTRANCE", 0);
        self.cut_quest_log_recording();
        let (map, x, y, authored_recovery, route) = if self.vars.get("VAR_MAP_SCENE_TRAINER_TOWER") == 1 {
            // `SetWhiteoutRespawnWarpAndHealerNpc` (src/heal_location.c:66-76):
            // an overworld whiteout while a Trainer Tower challenge is active
            // always wakes in front of the Tower Lobby nurse at (4, 11) and
            // clears `VAR_MAP_SCENE_TRAINER_TOWER` unless `spokeToOwner` is set.
            if !self.tower.as_ref().is_some_and(|tw| tw.spoke_to_owner) {
                self.vars.set("VAR_MAP_SCENE_TRAINER_TOWER", 0);
            }
            self.last_talked_object = Some("LOCALID_TOWER_NURSE".into());
            ("TrainerTower_Lobby".to_string(), 4, 11, false, RecoveryRoute::Center)
        } else {
            let row = self.last_heal_id.as_ref()
                .and_then(|id| firered_data::heal_locations::table().get(id))
                .or_else(|| self.last_heal_warp.row());
            let (map, x, y) = row.and_then(|r| Some((r.center.clone()?, r.respawn?.0, r.respawn?.1)))
                .or_else(|| self.last_heal.clone())
                .unwrap_or_else(|| ("PalletTown_PlayersHouse_1F".into(), 4, 6));
            // `SetWhiteoutRespawnWarpAndHealerNpc` (src/heal_location.c:80-120):
            // the wake-up tile is the centre's own fixed coordinate, and the
            // healer there becomes `gSpecialVar_LastTalked` — the wake-up scene
            // talks to them (their local id names the object).
            // Native whiteout chooses the interior by raw map identity, ignoring
            // lastHealLocation's x/y. The legacy fallback is only for invalid maps;
            // the original ROM's unchecked index there is outside this valid-row path.
            let row = row.or_else(|| firered_data::heal_locations::table()
                .values().find(|l| l.center.as_deref() == Some(map.as_str())));
            let (x, y) = if map == "TrainerTower_Lobby" {
                self.vars.set("VAR_MAP_SCENE_TRAINER_TOWER", 0);
                (4, 11)
            } else {
                row.and_then(|l| l.respawn).unwrap_or((x, y))
            };
            self.last_talked_object = if map == "TrainerTower_Lobby" {
                Some("LOCALID_TOWER_NURSE".into())
            } else {
                row.and_then(|l| l.healer.clone())
            };
            let authored_recovery = row.is_some_and(|l| l.recovery_script.is_some());
            let home = &firered_data::heal_locations::table()["PALLET_TOWN"];
            // Original Task state0 compares ALL location fields, not the loaded
            // interior's name. Preserve that selection across the map callbacks.
            let home_recovery = self.last_heal_warp.map() == Some(home.map.as_str())
                && self.last_heal_warp.warp_id() == -1
                && self.last_heal_warp.coords() == (home.x as i16, home.y as i16);
            let route = if authored_recovery { RecoveryRoute::Authored }
                else if home_recovery { RecoveryRoute::Home } else { RecoveryRoute::Center };
            (map, x, y, authored_recovery, route)
        };
        self.whiteouts += 1;
        // CB2_WhiteOut sets an explicit north-facing initial avatar before
        // loading the heal map (SetInitialPlayerAvatarStateWithDirection).
        self.enter_map_at_warp_with_initial_direction(&map, x, y, -1, Some(Direction::Up));
        // `Task_RushInjuredPokemonToCenter` prints its recovery message on
        // arrival (src/field_screen_effect.c:402-426): the Pokémon Center
        // wording, or the at-home one when the heal point is the player's own
        // bed (src/strings.c:961-962). The money is named by the battle's own
        // pages now, not here. The ROM follows the message with the nurse's
        // heal scene (`EventScript_AfterWhiteOutHeal`, data/scripts/
        // white_out.inc:1-12) — the port still heals silently behind it
        // (docs/regression-m703).
        let text = if authored_recovery {
            format!("{} returned to safety with the exhausted POKéMON.", self.player_name)
        } else if route == RecoveryRoute::Home {
            format!(
                "{} scurried back home, protecting\nthe exhausted and fainted POKéMON from\nfurther harm‥",
                self.player_name
            )
        } else {
            format!(
                "{} scurried to a POKéMON CENTER,\nprotecting the exhausted and fainted\nPOKéMON from further harm‥",
                self.player_name
            )
        };
        self.notice = None;
        // `FieldCB_RushInjuredPokemonToCenter` locks the field for the whole
        // task (src/field_screen_effect.c:458): the message is part of the
        // wake-up, not something to walk away from.
        self.script_lock = true;
        let raw = if route == RecoveryRoute::Authored {
            let mut raw = firered_data::field_text_native::literal(&text)
                .expect("authored recovery literal");
            raw.pop();
            raw.extend([0xfb, 0xff]);
            raw
        } else {
            let ctx = firered_data::field_text_native::Context {
                player: firered_data::field_text_native::literal(&self.player_name).expect("player name"),
                rival: vec![255], strings: std::array::from_fn(|_| vec![255]), female: self.player_female,
            };
            firered_data::field_text_native::line(if route == RecoveryRoute::Home {
                "gText_PlayerScurriedBackHome"
            } else { "gText_PlayerScurriedToCenter" }, &ctx).expect("original whiteout source")
        };
        self.whiteout_text = Some(Box::new(RecoveryText::new(route, text, raw)));
    }

    /// RunTasks observes the preceding fade result; starting a script here
    /// only installs its context, leaving execution to the next ScriptContext.
    pub(super) fn tick_whiteout_recovery(&mut self, input: &InputState) {
        if self.whiteout_recovery_fade.is_some() && self.screen_fade.is_none() {
            let route = self.whiteout_recovery_fade.take().unwrap();
            self.start_whiteout_heal_scene(route);
        }
        let Some(mut text) = self.whiteout_text.take() else { return; };
        let progress = text.tick(input, self.native_text_flags(), self.quest_log_state() == 2,
            self.sfx.native_se_playing());
        for sound in text.take_sounds() {
            match sound {
                crate::mail_message::Sound::Se(id) => { self.sfx.play(id); }
                crate::mail_message::Sound::Bgm(id) => { self.sfx.bgm(id); }
                crate::mail_message::Sound::PauseMusic => { self.sfx.pause_bgm(); }
                crate::mail_message::Sound::ResumeMusic => { self.sfx.resume_bgm(); }
            }
        }
        match progress {
            Ok(recovery::Progress::Registered) => self.native_disable_text_speedup(),
            Ok(recovery::Progress::TurnNorth) => self.actor.set_facing(Direction::Up),
            Ok(recovery::Progress::Fade) => {
                self.start_screen_fade("FADE_FROM_BLACK", 0);
                self.whiteout_recovery_fade = Some(text.route);
                return;
            }
            Ok(recovery::Progress::Continue) => {}
            Err(error) => self.script_field_runtime_fault(format!("whiteout printer: {error:?}")),
        }
        self.whiteout_text = Some(text);
    }

    /// `ScriptContext_SetupScript`'s last step in
    /// `Task_RushInjuredPokemonToCenter` (src/field_screen_effect.c:436-448):
    /// the centre's healer takes the party — "First, you should restore your
    /// POKéMON to full health.", the heal animation, then the after-Brock line
    /// (or "you should buy some POTIONS") and a bow. At home it is MOM's own
    /// scene instead (`EventScript_AfterWhiteOutMomHeal`, data/scripts/
    /// white_out.inc:22-32): she turns to the player, greets them, runs the
    /// heal (fanfare + `HealPlayerParty`) and explains HP/POTIONS. The run's
    /// owner is the healer, so `applymovement VAR_LAST_TALKED` reaches them
    /// (M706/M708).
    pub(super) fn start_whiteout_heal_scene(&mut self, route: RecoveryRoute) {
        if let Some(script) = self.last_heal_id.as_ref()
            .and_then(|id| firered_data::heal_locations::table().get(id))
            .and_then(|row| row.recovery_script.clone())
        {
            let owner = self.last_talked_object.as_deref().and_then(|id| self.scene_object(id));
            if script.is_empty() || !self.start_script(&script, owner) {
                self.script_lock = false;
            }
            return;
        }

        let label = if route == RecoveryRoute::Home {
            "EventScript_AfterWhiteOutMomHeal"
        } else {
            "EventScript_AfterWhiteOutHeal"
        };
        let owner = self
            .last_talked_object
            .as_deref()
            .and_then(|l| self.scene_object(l));
        let previous = self.cb1_script_setup_only;
        self.cb1_script_setup_only = true;
        self.start_script_at(label, label, owner);
        self.cb1_script_setup_only = previous;
    }

}
