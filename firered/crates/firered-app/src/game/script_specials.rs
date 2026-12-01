use super::*;

#[cfg(test)]
mod ereader_name_tests {
    use super::*;

    fn buffer_name(g: &mut FireRedGame) {
        let mut run = ScriptRun {
            ram: Default::default(), engine: ScriptEngine::Legacy,
            label: "SevenIsland_House_Room1_EventScript_OldWoman".into(),
            owner: None, frames: Vec::new(), last_trainer: None, text_pointer: None,
            wait: ScriptWait::None, delay: 0,
        };
        assert!(matches!(g.execute_script_statement(&mut run, "special", &["BufferEReaderTrainerName"], None, &|_| false), ScriptFlow::Continue));
    }

    #[test]
    fn name_service_matches_all_original_c_copies_without_overwriting_result_or_other_buffers() {
        use firered_data::ereader_trainer::EReaderTrainer;
        let cases = include_bytes!("../../../../assets/ereader_trainer_native/cases.bin");
        let mut g = FireRedGame::new("PalletTown").unwrap();
        g.vars.set("VAR_RESULT", 0xABCD);
        g.script_strings[1] = "SECOND".into();
        g.script_strings[2] = "THIRD".into();
        for (index, case) in cases.chunks_exact(383).enumerate() {
            // The C oracle validated the input, then called CopyName5 on
            // this saved record. Retain even bytes following an early EOS.
            let record = EReaderTrainer::from_bytes(case[189..377].try_into().unwrap());
            g.ereader_trainer = Some(record.clone());
            buffer_name(&mut g);
            assert_eq!(g.script_field_text_context().unwrap().strings[0], &case[377..383], "case {index}");
            assert_eq!(g.vars.get("VAR_RESULT"), 0xABCD);
            assert_eq!(g.script_strings[1], "SECOND");
            assert_eq!(g.script_strings[2], "THIRD");
            assert_eq!(g.ereader_trainer, Some(record));
        }
        assert_eq!(cases.len() / 383, 194);
    }

    #[test]
    fn native_name_controls_expand_verbatim_and_next_buffer_command_replaces_them() {
        use firered_data::{ereader_trainer::EReaderTrainer, field_text_native as text};
        let mut g = FireRedGame::new("PalletTown").unwrap();
        let mut record = [0; 188];
        record[4..9].copy_from_slice(&[0xFC, 1, 4, 0xBB, 0xBC]);
        g.ereader_trainer = Some(EReaderTrainer::from_bytes(record));
        buffer_name(&mut g);
        let context = g.script_field_text_context().unwrap();
        let expected = [0xFC, 1, 4, 0xBB, 0xBC, 255];
        assert_eq!(text::expand(&[0xFD, 2, 255], &context).unwrap(), expected);
        let challenge = text::line("SevenIsland_House_Room1_Text_ChallengeVisitingTrainer", &context).unwrap();
        assert!(challenge.windows(expected.len()-1).any(|part| part == &expected[..5]));
        assert!(crate::mail_message::MailMessage::admit_field_raw(&challenge, 2, 2).is_ok());
        g.run_buffer_command("buffernumberstring", &["STR_VAR_1", "7"]);
        let next = g.script_field_text_context().unwrap();
        assert_eq!(next.strings[0], text::literal_buffer("7").unwrap());
        assert_eq!(text::expand(&[0xFD, 2, 255], &next).unwrap(), next.strings[0]);
    }
}

impl FireRedGame {
    /// The `special`/`specialvar` names that only answer a value (M576):
    /// `special X` and `specialvar VAR, X` both come through here, so the two
    /// spellings cannot drift apart. `None` = a name the port does not carry
    /// (the caller stops the run rather than half-run it).
    pub(super) fn value_special(&mut self, name: &str) -> Option<u16> {
        Some(match name {
            "CheckAddCoins" => u16::from(u32::from(self.vars.get("VAR_RESULT")) + u32::from(self.vars.get("VAR_0x8006")) <= 9999),
            "UpdateLoreleiDollCollection" => {
                self.update_lorelei_dolls();
                0 // void special: plain `special` preserves VAR_RESULT
            }
            "SetEReaderTrainerGfxId" => {
                // FR/LG's SetBattleTowerTrainerGfxId ignores trainerClass and
                // unconditionally uses Youngster (battle_tower.c392).
                let youngster = firered_data::events::graphics_number("OBJ_EVENT_GFX_YOUNGSTER")
                    .expect("native Youngster object graphics");
                self.set_var("VAR_OBJ_GFX_ID_0", youngster);
                0
            }
            "BufferEReaderTrainerGreeting" => {
                self.buffer_ereader_speech(Some(firered_data::ereader_trainer::Speech::Greeting));
                0
            }
            "BufferEReaderTrainerName" => {
                let name = self.ereader_trainer.as_ref().map(|record| record.name5())
                    .unwrap_or([0, 0, 0, 0, 0, 255]);
                self.script_strings.set_native_name5(0, name);
                0
            }
            "ValidateEReaderTrainer" => {
                u16::from(!self.ereader_trainer.as_mut().is_some_and(|record| record.validate()))
            }
            "ValidateSavedWonderCard" => u16::from(self.saved_wonder_card_valid()),
            // field_specials.c:sMartMaps: only Pewter's clerk is local id3.
            "GetMartClerkObjectId" => if self.map.name() == "PewterCity_Mart" { 3 } else { 1 },
            // Both invocation forms execute these queries. Only specialvar
            // stores their returned value; the native functions do not assign
            // gSpecialVar_Result themselves.
            "StickerManGetBragFlags" => {
                let hof=self.game_stats.get("GAME_STAT_ENTERED_HOF") as u16;
                let eggs=self.game_stats.get("GAME_STAT_HATCHED_EGGS").min(u16::MAX as u32) as u16;
                let wins=self.game_stats.get("GAME_STAT_LINK_BATTLE_WINS") as u16;
                self.vars.set("VAR_0x8004",hof);self.vars.set("VAR_0x8005",eggs);self.vars.set("VAR_0x8006",wins);
                u16::from(hof!=0)|(u16::from(eggs!=0)<<1)|(u16::from(wins!=0)<<2)
            }
            "CapeBrinkGetMoveToTeachLeadPokemon" => self.cape_brink_can_teach(),
            "HasLearnedAllMovesFromCapeBrinkTutor" => self.cape_brink_stamp_learned(),
            // field_specials.c:2470: the C return must also reach specialvar.
            // Plain special does not assign gSpecialVar_Result here.
            "IsPlayerNotInTrainerTowerLobby" => u16::from(self.map.name() != "TrainerTower_Lobby"),
            // union_room.c:3606: single-player has no queued Union Room
            // name, so the EOS branch returns FALSE without changing STR1.
            "BufferUnionRoomPlayerName" => 0,
            "HasAllKantoMons" => u16::from(self.has_all_kanto_mons()),
            "HasAllMons" => u16::from(self.has_all_mons()),
            // `src/field_specials.c:153-156`: `gBattleOutcome`.
            "IsThereRoomInAnyBoxForMorePokemon" => u16::from(self.pc_boxes.iter().any(|b|b.mons.len()<firered_data::save::PC_BOX_CAPACITY)),
            "GetBattleOutcome" => self.battle_outcome as u16,
            // `GetPlayerFacingDirection` (src/field_player_avatar.c:1082-1085):
            // the player object's own facing, as `DIR_*` (down 1, up 2, left 3,
            // right 4, include/constants/global.h). The Rocket Warehouse admin
            // turns the player around on it (M588).
            "GetPlayerFacingDirection" => match self.actor.facing() {
                Direction::Down => 1,
                Direction::Up => 2,
                Direction::Left => 3,
                Direction::Right => 4,
            },
            // `src/trade_scene.c:2434-2441`: the asked-for species comes back
            // as the return value, the two names land in the string buffers
            // (`GetInGameTradeSpeciesInfo`).
            "GetInGameTradeSpeciesInfo" => {
                let id = self.vars.get("VAR_0x8004");
                match firered_data::ingame_trades::TradeDb::load().get(id) {
                    Some(t) => {
                        self.script_strings[0] = firered_data::pokedex::species_display_name(&t.requested_species).to_owned();
                        self.script_strings[1] = firered_data::pokedex::species_display_name(&t.species).to_owned();
                        self.pokedex.native_species_id(&t.requested_species).unwrap_or(0)
                    }
                    None => 0,
                }
            }
            // `src/trade_scene.c:2514-2520`: the offered mon's species
            // (`SPECIES_NONE` for an EGG).
            "GetTradeSpecies" => {
                let slot = self.vars.get("VAR_0x8005") as usize;
                match self.party.get(slot) {
                    Some(m) if m.is_egg => 0,
                    Some(m) => self.pokedex.native_species_id(m.species_data()).unwrap_or(0),
                    None => 0,
                }
            }
            // `src/script_menu.c:1291-1330`: the row (or the page's own
            // meaning for it) as a `SEAGALLOP_*` id.
            "GetSelectedSeagallopDestination" => firered_data::seagallop::selected_destination(
                self.vars.get("VAR_0x8005") as u8,
                self.vars.get("VAR_0x8004"),
                self.vars.get("VAR_RESULT"),
            ),
            // `src/seagallop.c:454-491`: which HI-SPEED number the departure
            // line names.
            "GetSeagallopNumber" => firered_data::seagallop::ferry_number(
                self.vars.get("VAR_0x8004"),
                self.vars.get("VAR_0x8006"),
            ) as u16,
            // `GetPokedexCount` (src/prof_pc.c:23-35): seen into `VAR_0x8005`,
            // caught into `VAR_0x8006`; the return value is the national-dex
            // answer. `VAR_0x8004` picks Kanto (1-151) or national (1-386).
            "GetPokedexCount" => {
                let national = self.vars.get("VAR_0x8004") != 0;
                let limit = if national { 386 } else { 151 };
                let dex = firered_data::pokedex_screen::DexFlags::from_names(&self.dex_seen, &self.dex_caught);
                let seen = dex.count(limit, false);
                let caught = dex.count(limit, true);
                self.vars.set("VAR_0x8005", seen);
                self.vars.set("VAR_0x8006", caught);
                u16::from(
                    self.national_dex_enabled(),
                )
            }
            // `CountPartyNonEggMons` (src/pokemon_storage_system_menu.c:141-153).
            "CountPartyNonEggMons" => self.party.iter().filter(|m| !m.is_egg).count() as u16,
            // `DoesPlayerPartyContainSpecies` (src/field_specials.c:1767-1777):
            // `VAR_0x8004` is a species-or-egg id.
            "DoesPlayerPartyContainSpecies" => {
                let want = self.vars.get("VAR_0x8004");
                u16::from(self.party.iter().any(|m| {
                    self.pokedex.native_species_id(m.species_or_egg()) == Some(want)
                }))
            }
            // field_specials.c: PlayerPartyContainsSpeciesWithPlayerID uses
            // SPECIES_OR_EGG and the full OT id, not the visible 16-bit id.
            "PlayerPartyContainsSpeciesWithPlayerID" => {
                let want = self.vars.get("VAR_0x8004");
                u16::from(self.party.iter().any(|m| {
                    let species = if m.is_egg {
                        self.pokedex.species_names().len() as u16
                    } else {
                        self.pokedex.national_no(&m.species).unwrap_or(0)
                    };
                    species == want && m.ot_id == self.trainer_id
                }))
            }
            // `CalculatePlayerPartyCount` (src/pokemon.c:3743-3752).
            "CalculatePlayerPartyCount" => self.party.len() as u16,
            "IsBadEggInParty" => u16::from(self.party.iter().any(|mon| mon.is_bad_egg)),
            "HasEnoughMonsForDoubleBattle" => firered_data::battle::party::doubles_state(&self.party) as u16,
            "DoesPartyHaveEnigmaBerry" => {
                let held = self.party.iter().any(|mon| {
                    !matches!(mon.species_or_egg(), "EGG" | "NONE" | "")
                        && mon.held_item.as_deref() == Some("ENIGMA_BERRY")
                });
                if held {
                    self.script_strings[0] = self
                        .enigma_berry
                        .as_ref()
                        .filter(|e| e.is_valid() && !e.name.is_empty())
                        .map(|e| e.name.clone())
                        .unwrap_or_else(|| "ENIGMA".into());
                }
                u16::from(held)
            }
            // field_specials.c:432: scan all 14 boxes, not just the current one.
            "IsThereRoomInAnyBoxForMorePokemon" => u16::from(self.pc_boxes.iter()
                .any(|b| b.mons.len() < firered_data::save::PC_BOX_CAPACITY)),
            // ── M768: the Route 5 day care's own specials
            // (data/scripts/day_care.inc) ──
            // `CountPartyNonEggMons` (src/pokemon.c): the deposit asks for one
            // mon to spare, so the gate counts everything but the eggs.
            "CountPartyNonEggMons" => self.party.iter().filter(|m| !m.is_egg).count() as u16,
            // `CountPartyAliveNonEggMons_IgnoreVar0x8004Slot`
            // (src/pokemon_storage_system_menu.c:171-174 →
            // `CountPartyAliveNonEggMonsExcept(gSpecialVar_0x8004)`): the
            // "what will you battle with?" guard — the mon being handed over
            // does not count towards the party's survivors.
            "CountPartyAliveNonEggMons_IgnoreVar0x8004Slot" => {
                let skip = self.vars.get("VAR_0x8004") as usize;
                self.party
                    .iter()
                    .enumerate()
                    .filter(|(i, m)| *i != skip && !m.is_egg && m.hp > 0)
                    .count() as u16
            }
            // `IsThereMonInRoute5Daycare` (src/daycare.c:1575-1581): the
            // counter's own "is a mon boarded?" read.
            "IsThereMonInRoute5Daycare" => u16::from(self.daycare.is_some()),
            // `GetSelectedMonNicknameAndSpecies` (src/daycare.c:1216-1220):
            // the cry cue before the hand-over — the chosen slot's nickname
            // into `gStringVar1`, and the *species id* is the answer
            // (`playmoncry VAR_0x8005` plays it).
            "GetSelectedMonNicknameAndSpecies" => {
                let slot = self.vars.get("VAR_0x8004") as usize;
                let mon = self.party.get(slot).cloned();
                self.script_strings[0] =
                    mon.as_ref().map(|m| m.display_name().to_string()).unwrap_or_default();
                mon.as_ref()
                    .and_then(|m| self.pokedex.native_species_id(m.species_data()))
                    .unwrap_or(0)
            }
            // `PutMonInRoute5Daycare` (src/daycare.c:1563-1567 →
            // `StorePokemonInDaycare`, :425-447): the mon leaves the party
            // for the slot and its steps reset. Mail is stored separately,
            // releasing its party-bank record before the boxed mon is saved.
            "PutMonInRoute5Daycare" => {
                let slot = self.vars.get("VAR_0x8004") as usize;
                if slot < self.party.len() {
                    self.daycare = Some(match self.store_daycare_party_mon(slot) {
                        Ok(boarded) => boarded,
                        Err(error) => return self.daycare_service_failure(error),
                    });
                }
                0
            }
            // `GetNumLevelsGainedForRoute5DaycareMon` (src/daycare.c:1583-1586
            // → `GetNumLevelsGainedForDaycareMon`, :570-576): the level count
            // is the answer and the two strings the lines read come with it
            // (`gStringVar1` nickname, `gStringVar2` the count).
            "GetNumLevelsGainedForRoute5DaycareMon" => {
                let (levels, nick) = match self.daycare.clone() {
                    Some(slot) => (self.daycare_levels_gained(&slot), slot.mon.display_name().to_string()),
                    None => (0, String::new()),
                };
                self.script_strings[0] = nick;
                self.script_strings[1] = levels.to_string();
                levels as u16
            }
            // `GetCostToWithdrawRoute5DaycareMon` (src/daycare.c:1569-1573 →
            // `GetDaycareCostForSelectedMon`, :578-587): `100 + 100 * levels`
            // into `gSpecialVar_0x8005`, with the same two strings.
            "GetCostToWithdrawRoute5DaycareMon" => {
                let (cost, nick) = match self.daycare.clone() {
                    Some(slot) => (
                        slot.cost(&self.pokedex),
                        slot.mon.display_name().to_string(),
                    ),
                    None => (100, String::new()),
                };
                self.vars.set("VAR_0x8005", cost as u16);
                self.script_strings[0] = nick;
                self.script_strings[1] = cost.to_string();
                0
            }
            // `IsEnoughForCostInVar0x8005` (src/money.c:63-66).
            "IsEnoughForCostInVar0x8005" => {
                u16::from(self.money >= self.vars.get("VAR_0x8005") as u32)
            }
            // `SubtractMoneyFromVar0x8005` (src/money.c:68-71).
            "SubtractMoneyFromVar0x8005" => {
                let cost = self.vars.get("VAR_0x8005") as u32;
                self.money = self.money.saturating_sub(cost);
                0
            }
            // `TakePokemonFromRoute5Daycare` (src/daycare.c:1588-1591 →
            // `TakeSelectedPokemonFromDaycare`, :508-536): the steps become
            // exp, the mon lands in the party and its *species* is the answer
            // (the scripts feed it to `playmoncry`). The fee is the script's
            // own business: after checking the quote, it takes the mon first
            // and subtracts money with the following special.
            "TakePokemonFromRoute5Daycare" => match self.daycare.clone() {
                Some(slot) => {
                    let species = self.pokedex.native_species_id(slot.mon.species_data()).unwrap_or(0);
                    let mon = match self.withdraw_daycare_mon(&slot) {
                        Ok(mon) => mon,
                        Err(error) => return self.daycare_service_failure(error),
                    };
                    self.daycare = None;
                    self.script_strings[0] = mon.display_name().to_string();
                    self.party.push(mon);
                    species
                }
                // Nothing boarded: the script never asks, and the answer
                // nobody reads is SPECIES_NONE.
                None => 0,
            },
            // ── M769: the Four Island counter's own batch (`day_care`'s other
            // half: the two-slot deposit/withdraw, the egg the man hands over,
            // and the compatibility chatter) ──
            // `GetDaycareMonNicknames` (src/daycare.c:1215 → `_GetDaycareMonNicknames`,
            // :1197-1214): `gStringVar1`/`gStringVar2` are the two boarded
            // mons' nicknames and `gStringVar3` the first one's OT name — the
            // pair the ladies' lines ({STR_VAR_1}/{STR_VAR_2}) print.
            "GetDaycareMonNicknames" => {
                self.script_strings[0] = self
                    .daycare_four_island
                    .as_ref()
                    .map(|s| s.mon.display_name().to_string())
                    .unwrap_or_default();
                self.script_strings[1] = self
                    .daycare2
                    .as_ref()
                    .map(|s| s.mon.display_name().to_string())
                    .unwrap_or_default();
                self.script_strings[2] = self
                    .daycare_four_island
                    .as_ref()
                    .map(|s| s.mon.ot_name.clone())
                    .unwrap_or_default();
                0
            }
            // `GetDaycareState` (src/daycare.c:1227-1242): the waiting egg
            // first, then the slot count + 1 (`DAYCARE_ONE_MON` 2,
            // `DAYCARE_TWO_MONS` 3), else `DAYCARE_NO_MONS` (0).
            "GetDaycareState" => {
                if self.daycare_has_pending_egg() {
                    1
                } else {
                    let mons = u16::from(self.daycare_four_island.is_some())
                        + u16::from(self.daycare2.is_some());
                    if mons > 0 {
                        mons + 1
                    } else {
                        0
                    }
                }
            }
            // The original field script owns FLAG_PENDING_DAYCARE_EGG.
            // Both specials reset the native marker and shared step counter.
            "GiveEggFromDaycare" => {
                self.give_daycare_egg();
                0
            }
            "RejectEggFromDayCare" => {
                self.daycare_egg = None;
                self.daycare_breeding.remove_egg();
                0
            }
            // `SetDaycareCompatibilityString` (src/daycare.c:1338-1355): the
            // score bucket picks one of `sCompatibilityMessages` (:126-132)
            // into `gStringVar4`, which `ShowFieldMessageStringVar4` then
            // shows — the "The two seem to get along very well." chatter the
            // man recites about a boarded pair.
            "SetDaycareCompatibilityString" => {
                let score = match (self.daycare_four_island.as_ref(), self.daycare2.as_ref()) {
                    (Some(a), Some(b)) => {
                        firered_data::daycare::compatibility(&a.mon, &b.mon, &self.pokedex)
                    }
                    _ => firered_data::daycare::PARENTS_INCOMPATIBLE,
                };
                let label = match score {
                    firered_data::daycare::PARENTS_INCOMPATIBLE => "gDaycareText_PlayOther",
                    firered_data::daycare::PARENTS_LOW_COMPATIBILITY => {
                        "gDaycareText_DontLikeOther"
                    }
                    firered_data::daycare::PARENTS_MED_COMPATIBILITY => "gDaycareText_GetAlong",
                    _ => "gDaycareText_GetAlongVeryWell",
                };
                if let Err(error)=self.legacy_set_buffer4_original(label) {self.record_legacy_text_fault(error);}
                0
            }
            // `ShowFieldMessageStringVar4` (src/field_specials.c:120-123):
            // `ShowFieldMessage(gStringVar4)` — the box the script's own
            // `waitmessage` + `waitbuttonpress` pair then waits on.
            "ShowFieldMessageStringVar4" => {
                // ShowFieldMessage checks busy BEFORE expansion/admission.
                // An ignored request must not fault on unused buffer bytes.
                if self.native_field_message.hidden() {
                    let source=self.legacy_field_text_source_buffer4();
                    match source.and_then(|raw|self.show_script_field_message(raw,false,
                        ScriptEngine::Legacy,Some("gStringVar4".into()))) {
                        Ok(_)=>{},Err(error)=>self.record_legacy_text_fault(error),
                    }
                }
                0
            }
            // `GetNumLevelsGainedFromDaycare` (src/daycare.c:606-613): the
            // slot `VAR_0x8004` names, with the same two strings
            // `GetNumLevelsGainedForDaycareMon` (:570-576) fills.
            "GetNumLevelsGainedFromDaycare" => {
                let slot = self.daycare_slot(self.vars.get("VAR_0x8004"));
                let (levels, nick) = match slot {
                    Some(slot) => (
                        self.daycare_levels_gained(&slot),
                        slot.mon.display_name().to_string(),
                    ),
                    None => (0, String::new()),
                };
                self.script_strings[0] = nick;
                self.script_strings[1] = levels.to_string();
                levels as u16
            }
            // `GetDaycareCost` (src/daycare.c:594-597 → `GetDaycareCostForMon`,
            // :589-592): the same `100 + 100 * levels` the Route 5 counter
            // charges, for the slot `VAR_0x8004` names.
            "GetDaycareCost" => {
                let slot = self.daycare_slot(self.vars.get("VAR_0x8004"));
                let (cost, nick) = match slot {
                    Some(slot) => (
                        slot.cost(&self.pokedex),
                        slot.mon.display_name().to_string(),
                    ),
                    None => (100, String::new()),
                };
                self.vars.set("VAR_0x8005", cost as u16);
                self.script_strings[0] = nick;
                self.script_strings[1] = cost.to_string();
                0
            }
            // `StoreSelectedPokemonInDaycare` (src/daycare.c:455-459 →
            // `StorePokemonInEmptyDaycareSlot`, :450-454): the picked mon goes
            // into the first empty slot (`Daycare_FindEmptySpot`).
            "StoreSelectedPokemonInDaycare" => {
                let slot = self.vars.get("VAR_0x8004") as usize;
                if slot < self.party.len() && (self.daycare_four_island.is_none() || self.daycare2.is_none()) {
                    let entry = match self.store_daycare_party_mon(slot) {
                        Ok(boarded) => boarded,
                        Err(error) => return self.daycare_service_failure(error),
                    };
                    if self.daycare_four_island.is_none() {
                        self.daycare_four_island = Some(entry);
                    } else {
                        self.daycare2 = Some(entry);
                    }
                }
                0
            }
            // `TakePokemonFromDaycare` (src/daycare.c:546-549 →
            // `TakeSelectedPokemonMonFromDaycareShiftSlots`, :538-544): the
            // `VAR_0x8004` slot comes back, and taking slot 0 with slot 1
            // still boarded shifts the second one down (`ShiftDaycareSlots`,
            // :461-470). The answer is the species, like the Route 5 pair.
            "TakePokemonFromDaycare" => {
                let want = self.vars.get("VAR_0x8004");
                let taken = self.daycare_slot(want);
                match taken {
                    Some(slot) => {
                        let species = self.pokedex.native_species_id(slot.mon.species_data()).unwrap_or(0);
                        let mon = match self.withdraw_daycare_mon(&slot) {
                            Ok(mon) => mon,
                            Err(error) => return self.daycare_service_failure(error),
                        };
                        self.script_strings[0] = mon.display_name().to_string();
                        self.party.push(mon);
                        // Shift the complete second record, including its
                        // independently held letter and step count.
                        if want == 0 {
                            self.daycare_four_island = self.daycare2.take();
                        } else {
                            self.daycare2 = None;
                        }
                        species
                    }
                    None => 0,
                }
            }
            // ── M770: the NAME RATER's own three (data/maps/LavenderTown_House2/
            // scripts.inc) ──
            // `IsMonOTIDNotPlayers` (src/field_specials.c:1677-1683): the OT id
            // of `VAR_0x8004`'s mon against the player's — a *traded* mon
            // cannot be renamed.
            "IsMonOTIDNotPlayers" => {
                let slot = self.vars.get("VAR_0x8004") as usize;
                let foreign = self
                    .party
                    .get(slot)
                    .map(|m| m.ot_id != self.trainer_id)
                    .unwrap_or(true);
                u16::from(foreign)
            }
            // `IsMonOTNameNotPlayers` (:529-537): the same question by name,
            // with the OT name left in `gStringVar1`.
            "IsMonOTNameNotPlayers" => {
                let slot = self.vars.get("VAR_0x8004") as usize;
                let ot = self
                    .party
                    .get(slot)
                    .map(|m| m.ot_name.clone())
                    .unwrap_or_default();
                self.script_strings[0] = ot.clone();
                u16::from(ot != self.player_name)
            }
            // `NameRaterWasNicknameChanged` (:1619-1627): `gStringVar3` holds
            // the name the naming screen opened with, so a difference *is* the
            // change; the current nickname is `gStringVar1` either way.
            "NameRaterWasNicknameChanged" => {
                let slot = self.vars.get("VAR_0x8004") as usize;
                let old = self.script_strings[2].clone();
                let now = self
                    .party
                    .get(slot)
                    .map(|m| m.display_name().to_string())
                    .unwrap_or_default();
                self.script_strings[0] = now.clone();
                u16::from(now != old)
            }
            // ── M774: the size recorders' own batch (src/pokemon_size_record.c)
            // ──
            // `CompareMagikarpSize` / `CompareHeracrossSize` (:186-191,
            // :167-172): the mon `gSpecialVar_Result` names — the script's own
            // `copyvar VAR_RESULT, VAR_0x8004` after `ChoosePartyMon` — against
            // the record var, answered in the scripts' own numbering
            // (`CompareMonSize`, :104-144): 0 = the slot is out of range,
            // 1 = wrong species or an egg, 2 = smaller, 3 = a new record
            // (which also writes the record back), 4 = a tie.
            "CompareMagikarpSize" | "CompareHeracrossSize" => {
                let keeper = if name == "CompareHeracrossSize" {
                    firered_data::size_record::HERACROSS_KEEPER
                } else {
                    firered_data::size_record::MAGIKARP_KEEPER
                };
                let slot = self.vars.get("VAR_RESULT") as usize;
                let Some(member) = self.party.get(slot).cloned() else {
                    // `CompareMonSize`'s own `slot >= PARTY_SIZE` arm.
                    return Some(0);
                };
                let record = self.vars.get(keeper.record_var);
                let (verdict, stored, new_text, old_text) =
                    firered_data::size_record::compare(keeper, &member, record);
                if verdict == firered_data::size_record::Verdict::NewRecord {
                    self.vars.set(keeper.record_var, stored);
                }
                // `CompareMonSize`'s own two prints (:127-128): `gStringVar3`
                // is the *old* size and `gStringVar2` the new one — the boxes
                // behind it read both (`…_WhoaXInchesTakeThis` prints
                // `{STR_VAR_2}`, the tie and "smaller" lines print either).
                self.script_strings[1] = new_text;
                self.script_strings[2] = old_text;
                match verdict {
                    firered_data::size_record::Verdict::WrongMon => 1,
                    firered_data::size_record::Verdict::Smaller => 2,
                    firered_data::size_record::Verdict::NewRecord => 3,
                    firered_data::size_record::Verdict::Tie => 4,
                }
            }
            // `GetMagikarpSizeRecordInfo` / `GetHeracrossSizeRecordInfo`
            // (:179-184, :160-165 → `GetMonSizeRecordInfo`, :147-153):
            // `gStringVar1` = the species' own name and `gStringVar3` = the
            // record's size text, which is what the greeting reads.
            "GetMagikarpSizeRecordInfo" | "GetHeracrossSizeRecordInfo" => {
                let keeper = if name == "GetHeracrossSizeRecordInfo" {
                    firered_data::size_record::HERACROSS_KEEPER
                } else {
                    firered_data::size_record::MAGIKARP_KEEPER
                };
                let record = self.vars.get(keeper.record_var);
                self.script_strings[0] = keeper.species.to_string();
                self.script_strings[2] =
                    firered_data::size_record::record_size_text(keeper, record);
                0
            }
            // ── M771: the MOVE DELETER's own batch (data/maps/FuchsiaCity_House3/
            // scripts.inc) ──
            // `GetNumMovesSelectedMonHas` (src/party_menu_specials.c:51-59):
            // how many real moves `VAR_0x8004`'s mon knows — the "only one
            // move" refusal reads it.
            "GetNumMovesSelectedMonHas" => {
                let slot = self.vars.get("VAR_0x8004") as usize;
                self.party.get(slot).map(|m| m.moves.len() as u16).unwrap_or(0)
            }
            // `IsSelectedMonEgg` (:102-108).
            "IsSelectedMonEgg" => {
                let slot = self.vars.get("VAR_0x8004") as usize;
                u16::from(self.party.get(slot).is_some_and(|m| m.is_egg))
            }
            // `BufferMoveDeleterNicknameAndMove` (:61-68): `gStringVar1` = the
            // nickname, `gStringVar2` = the move sitting in `VAR_0x8005`'s
            // slot — the two the confirmation line prints.
            "BufferMoveDeleterNicknameAndMove" => {
                let slot = self.vars.get("VAR_0x8004") as usize;
                let move_slot = self.vars.get("VAR_0x8005") as usize;
                let (nick, mv) = match self.party.get(slot) {
                    Some(m) => (
                        m.display_name().to_string(),
                        // The confirmation line prints the ROM's own name
                        // (`gMoveNames`), so a two-word move keeps its space —
                        // the font has no `_` glyph (M858).
                        m.moves
                            .get(move_slot)
                            .map(|(n, _)| crate::battle::move_label(n).to_string())
                            .unwrap_or_default(),
                    ),
                    None => (String::new(), String::new()),
                };
                self.script_strings[0] = nick;
                self.script_strings[1] = mv;
                0
            }
            // `MoveDeleterForgetMove` (:92-100): `SetMonMoveSlot(MOVE_NONE)` +
            // `RemoveMonPPBonus` on `VAR_0x8005`'s slot, then `ShiftMoveSlot`
            // pulls the later ones down. The port's `moves` is a `Vec`, so the
            // removal *is* the shift; the forgotten name stays in
            // `known_moves` for the MOVE MANIAC to relearn.
            "MoveDeleterForgetMove" => {
                let slot = self.vars.get("VAR_0x8004") as usize;
                let move_slot = self.vars.get("VAR_0x8005") as usize;
                if let Some(m) = self.party.get_mut(slot) {
                    if move_slot < m.moves.len() {
                        let (name, _) = m.remove_move_slot(move_slot).expect("checked move slot");
                        if !m.known_moves.iter().any(|k| k == &name) {
                            m.known_moves.push(name);
                        }
                    }
                }
                0
            }
            // `IsNationalPokedexEnabled` (src/event_data.c:107-115): the
            // "upgraded" magic pair plus the flag.
            "IsNationalPokedexEnabled" => u16::from(
                self.national_dex_enabled(),
            ),
            // The original OnTransition calls this only in scene 2, before
            // its member checks and before ObjectEvents are spawned.
            "Script_TryLoseFansFromPlayTime" => {
                let mut counter = self.fan_counter();
                let timer = firered_data::fan_club::try_lose_from_play_time(
                    &mut counter,
                    self.play_hours(),
                    self.vars.get(firered_data::fan_club::LOSE_FAN_TIMER_VAR),
                    &mut self.rng,
                );
                self.set_fan_counter(counter);
                self.vars.set(firered_data::fan_club::LOSE_FAN_TIMER_VAR, timer);
                0 // void special; a plain special preserves VAR_RESULT
            }
            // `Script_IsFanClubMemberFanOfPlayer` (trainer_fan_club.c:213-221):
            // the member's bit in the fan-club flags.
            "Script_IsFanClubMemberFanOfPlayer" => {
                let member = self.vars.get("VAR_0x8004") as usize;
                let counter = self.vars.get(firered_data::fan_club::FAN_COUNTER_VAR);
                u16::from(
                    member < firered_data::fan_club::NUM_MEMBERS
                        && firered_data::fan_club::is_fan(counter, member),
                )
            }
            // `EnterHallOfFame` (src/post_battle_event_funcs.c:12-72): the
            // League's own `…_EnterRoom` row (data/maps/PokemonLeague_HallOfFame/
            // scripts.inc:30-40) calls it after the record effect.
            "EnterHallOfFame" => {
                self.enter_hall_of_fame();
                0
            }
            // `Script_UpdateTrainerFanClubGameClear` (trainer_fan_club.c:59-72):
            // The first clear grants members 1-3, records the current play
            // hour and enables the first-meeting scene. Later clears leave
            // the existing fans, timer and scene untouched.
            "Script_UpdateTrainerFanClubGameClear" => {
                self.fan_club_game_clear();
                0
            }
            // `Script_TryGainNewFanFromCounter` (trainer_fan_club.c:344-347):
            // the counter only fills while the club's scene var reads 2 (the
            // player met the first fans), and it hands out a fan at 20. The
            // one league script that calls it is LANCE's
            // (`PokemonLeague_LancesRoom_EventScript_DefeatedLance`'s
            // `setvar VAR_0x8004, 0` + `special`), which is why the four
            // leaders' talk dispatch needs the special to exist at all — a
            // script with an unimplemented `special` is held out of the
            // runnable set wholesale, and LANCE's `setflag FLAG_DEFEATED_LANCE`
            // + `OpenDoorLance` live behind the very same label (M1067).
            "Script_TryGainNewFanFromCounter" => {
                let index = self.vars.get("VAR_0x8004") as usize;
                let scene = self.fan_club_scene();
                let mut counter = self.fan_counter();
                let value = firered_data::fan_club::try_gain_from_counter(
                    &mut counter,
                    index,
                    scene,
                    &mut self.rng,
                );
                self.set_fan_counter(counter);
                value as u16
            }
            // `Script_GetNumFansOfPlayerInTrainerFanClub` (trainer_fan_club.c:
            // 175-187): how many member bits are set.
            "Script_GetNumFansOfPlayerInTrainerFanClub" => {
                let counter = self.vars.get(firered_data::fan_club::FAN_COUNTER_VAR);
                firered_data::fan_club::num_fans(counter) as u16
            }
            // `ShouldShowBoxWasFullMessage` (field_specials.c:1985-1995): TRUE
            // only once — and only when the mon did not land in the box the
            // player is looking at.
            "ShouldShowBoxWasFullMessage" => {
                let current = self.pc_box_cursor as u16;
                let target = self.vars.get("VAR_PC_BOX_TO_SEND_MON");
                let shown = self.has_flag("FLAG_SHOWN_BOX_WAS_FULL_MESSAGE");
                let show = !shown && current != target;
                if show {
                    self.set_flag("FLAG_SHOWN_BOX_WAS_FULL_MESSAGE");
                }
                u16::from(show)
            }
            // `GetPCBoxToSendMon` (field_specials.c:1980-1983): the box
            // `SendMonToPC` snapshotted into `sPCBoxToSendMon` before updating
            // `VAR_PC_BOX_TO_SEND_MON` to the new destination box.
            "GetPCBoxToSendMon" => u16::from(self.field_pc.box_to_send_mon),
            "GetLeadMonFriendship" => {
                let friendship = self
                    .party
                    .get(self.native_lead_mon_index())
                    .map(|m| m.friendship)
                    .unwrap_or(0);
                match friendship {
                    255 => 6,
                    200..=254 => 5,
                    150..=199 => 4,
                    100..=149 => 3,
                    50..=99 => 2,
                    1..=49 => 1,
                    _ => 0,
                }
            }
            // `src/seagallop.c:496-504`: the Vermilion pier's own test.
            "IsPlayerLeftOfVermilionSailor" => {
                let (x, _) = self.actor.tile();
                u16::from(self.map.name() == "VermilionCity" && x < 24)
            }
            // ── M1079: the wireless minigames' own four ──
            // The port has no wireless link, so each answers the branch the ROM
            // itself takes when no adapter is plugged in — and the whole tree
            // is behind this first one.
            //
            // `IsWirelessAdapterConnected` (src/link.c:243-261) probes the RFU
            // and answers FALSE when the ID does not come back: the attendant's
            // own first question, whose FALSE arm is
            // `CableClub_EventScript_AdapterNotConnectedMinigame`
            // ("You need a Wireless Adapter…").
            "IsWirelessAdapterConnected" => 0,
            // `IsDodrioInParty` (src/dodrio_berry_picking.c:2911-2926): a plain
            // party test — DODRIO or not.
            "IsDodrioInParty" => {
                u16::from(self.party.iter().any(|m| m.species == "DODRIO" && !m.is_egg))
            }
            // `IsPokemonJumpSpeciesInParty` (src/pokemon_jump.c:2687-2705) walks
            // `sPokeJumpMons` (:766-830) — sixty-odd species the port does not
            // carry. It sits behind the adapter gate above, so the answer is
            // the script's own no-eligible-POKéMON arm; the roster is recorded
            // as a leftover in the notes.
            "IsPokemonJumpSpeciesInParty" => 0,
            // `ChooseMonForWirelessMinigame` (src/party_menu.c:5818-5821) opens
            // the party page for the minigame and leaves the slot in
            // `gSpecialVar_0x8004` — `PARTY_SIZE` (6) on a cancel, which is what
            // the script reads back (`goto_if_ge VAR_0x8004, PARTY_SIZE,
            // …AbortMinigame`). With no page to open, the answer is that cancel.
            "ChooseMonForWirelessMinigame" => {
                self.vars.set("VAR_0x8004", 6);
                0
            }
            // `TryBecomeLinkLeader` (src/union_room.c:382-394) and
            // `TryJoinLinkGroup` (:1126-1136) start the RFU link-up task and
            // hand `LINKUP_ONGOING` (0) back to the script's `waitstate`. The
            // task is what answers later; with no wireless link it can only
            // fail, and the port answers that failure (`LINKUP_FAILED` = 5,
            // include/constants/cable_club.h:22) — the branch that ends the
            // attempt.
            "TryBecomeLinkLeader" | "TryJoinLinkGroup" => 5,
            _ => return None,
        })
    }

    /// Keep the compatibility view derived from the original saved words.
    pub(super) fn sync_fame_pick_state(&mut self) {
        self.fame_pick_state = firered_data::fame_checker::PEOPLE.iter().enumerate()
            .filter_map(|(person, (key, _))| {
                let state = self.fame_checker_bank.pick(person);
                (state != 0).then(|| (key.to_string(), state))
            }).collect();
    }

    /// Original SetFlavorTextFlagFromSpecialVars, including VAR_0x8005.
    pub(super) fn grant_fame_flavor(&mut self, person: usize, page: u16) {
        if person >= 16 || page >= 6 { return; }
        let key = firered_data::fame_checker::PEOPLE[person].0;
        let flag = format!("fame_{key}_{page}");
        if !self.story_flags.contains(&flag) { self.story_flags.push(flag); }
        let mut parameter = page;
        self.fame_checker_bank.grant(person, &mut parameter);
        self.vars.set("VAR_0x8005", parameter);
        self.sync_fame_pick_state();
    }

    /// UpdatePickStateFromSpecialVar8005 preserves NO_DRAW and colored pages.
    pub(super) fn update_fame_pick_state(&mut self) {
        self.fame_checker_bank.update_pick(
            self.vars.get("VAR_0x8004") as usize, self.vars.get("VAR_0x8005"));
        self.sync_fame_pick_state();
    }

    /// What the running script's overlay is, for tests (and the debug dump):
    /// "party", "list_menu", "seagallop", "ferry", "trade", "naming",
    /// "tower_board", "slots", "show_mon", "daycare_level" or "surf".
    pub fn script_overlay_kind(&self) -> Option<&'static str> {
        if let Some(board) = self.game_corner_window.kind() { return Some(board.name()); }
        if self.daycare_level_menu.active() { return Some("daycare_level"); }
        if self.script_list_menu.input_active(&self.native_field_tasks) { return Some("list_menu"); }
        if self.multichoice.as_ref().is_some_and(|m| m.seagallop_page.is_some()) { return Some("seagallop"); }
        match &self.script_overlay {
            Some(ScriptOverlay::PartyPick) => Some("party"),
            Some(ScriptOverlay::StudioFerry { .. }) => Some("studio_ferry"),
            Some(ScriptOverlay::Ferry { .. }) => Some("ferry"),
            Some(ScriptOverlay::TradeEntry(_) | ScriptOverlay::Trade(_) | ScriptOverlay::TradeReturn(_)) => Some("trade"),
            Some(ScriptOverlay::FieldNaming) => Some("naming"),
            Some(ScriptOverlay::CaughtNaming) => Some("naming"),
            Some(ScriptOverlay::TowerBoard) => Some("tower_board"),
            Some(ScriptOverlay::TowerRecords(_)) => Some("tower_records"),
            Some(ScriptOverlay::Slots) => Some("slots"),
            Some(ScriptOverlay::ShowMon) => Some("show_mon"),
            Some(ScriptOverlay::SweetScent) => Some("sweet_scent"),
            Some(ScriptOverlay::Surf) => Some("surf"),
            Some(ScriptOverlay::Waterfall) => Some("waterfall"),
            Some(ScriptOverlay::DeleterSummary) => Some("deleter_summary"),
            None => None,
        }
    }

    /// `Std_PutItemAway`'s two buffers (M578): `{STR_VAR_2}` is the item's
    /// plural name (`bufferitemnameplural`) and `{STR_VAR_3}` the pocket it
    /// goes into (`bufferstdstring`, the `STDSTRING_*_POCKET` rows).
    pub(super) fn fill_put_away_buffers(&mut self, item: &str, qty: u16) {
        let db = &self.items;
        // `Std_PutItemAway` is `bufferitemnameplural STR_VAR_2, …` — the ROM's
        // own pluralisation, not a count-prefixed one (M745).
        self.script_strings[1] = item_name_plural(&self.items, item, qty);
        let pocket = db
            .get(item)
            .and_then(|d| d.pocket.clone())
            .unwrap_or_else(|| "ITEMS".to_string());
        let std_name = format!("STDSTRING_{pocket}_POCKET");
        let pocket_name = firered_data::std_strings::id_of(&std_name)
            .and_then(firered_data::std_strings::get)
            .unwrap_or("BAG")
            .to_string();
        self.script_strings[2] = pocket_name;
    }

    pub(super) fn caught_pc_transfer_message(&mut self) -> Option<String> {
        self.caught_pc_transfer_native_message().map(|message|message.text)
    }

    pub(super) fn caught_pc_transfer_native_message(&mut self)->Option<crate::battle_text::PcTransferText> {
        let nickname=self.battle.as_ref()?.caught.as_ref()?.display_name().to_string();
        self.caught_pc_transfer_native_named(nickname)
    }

    pub(super) fn caught_pc_transfer_native_named(&mut self, nickname: String) -> Option<crate::battle_text::PcTransferText> {
        let destination = self.pending_catch_box
            .filter(|b| *b < self.pc_boxes.len())
            .or_else(|| self.pc_catch_destination().map(|(b, _)| b))?;
        let previous = self.vars.get("VAR_PC_BOX_TO_SEND_MON") as usize;
        self.field_pc.box_to_send_mon = previous as u8;
        let old_box = self.pc_boxes.get(previous).map(|b| b.name.clone()).unwrap_or_default();
        if previous != destination { self.clear_flag("FLAG_SHOWN_BOX_WAS_FULL_MESSAGE"); }
        self.vars.set("VAR_PC_BOX_TO_SEND_MON", destination as u16);
        let full = self.pc_box_cursor != destination
            && self.flags.get("FLAG_SHOWN_BOX_WAS_FULL_MESSAGE") != Some(true);
        if full { self.set_flag("FLAG_SHOWN_BOX_WAS_FULL_MESSAGE"); }
        let box_name = self.pc_boxes[destination].name.clone();
        self.script_strings[0] = box_name.clone();
        self.script_strings[1] = nickname.clone();
        if full { self.script_strings[2] = old_box.clone(); }
        let bills_pc=self.flags.get("FLAG_SYS_NOT_SOMEONES_PC")==Some(true);
        Some(crate::battle_text::pc_transfer_text(&box_name,&nickname,&old_box,bills_pc,full))
    }

    /// The nickname the naming screen was opened on (M577).
    pub(super) fn name_target_nickname(&self, target: NameTarget) -> Option<String> {
        match target {
            NameTarget::Party(slot) => self.party.get(slot).map(|m| m.display_name().to_string()),
            NameTarget::Boxed(box_id, pos) => self
                .pc_boxes
                .get(box_id)
                .and_then(|b| b.get_slot(pos))
                .map(|m| m.display_name().to_string()),
        }
    }

    /// `SetMonData(MON_DATA_NICKNAME, gStringVar2)` / `SetBoxMonNickAt`
    /// (`src/field_specials.c:1626-1666`).
    pub(super) fn set_name_target_nickname(&mut self, target: NameTarget, name: String) {
        match target {
            NameTarget::Party(slot) => {
                if let Some(m) = self.party.get_mut(slot) {
                    m.nickname = name;
                }
            }
            NameTarget::Boxed(box_id, pos) => {
                if let Some(m) = self.pc_boxes.get_mut(box_id).and_then(|b| b.get_slot_mut(pos)) {
                    m.nickname = name;
                }
            }
        }
    }

    // Exported warp macros use either (map, x, y) or (map, warp_id, x, y).
    // 255 means explicit coordinates; a real warp index selects its event tile.
    pub(super) fn script_warp_destination(&self, args: &[&str]) -> Option<(String, i32, i32)> {
        if !matches!(args.len(), 3 | 4) { return None; }
        let map = GameMap::name_of_map_id(args[0])?;
        let (x, y) = if args.len() == 4 && self.token_value(args[1]) != 255 {
            let destination = self.registry.get(map);
            MapEvents::parse(destination.events_json()).ok()?.warp_tile(self.token_value(args[1]) as usize)?
        } else {
            (self.token_value(args[args.len() - 2]) as i32,
             self.token_value(args[args.len() - 1]) as i32)
        };
        Some((map.to_string(), x, y))
    }

    /// Drive one synthetic statement through the real dispatch (M578): the
    /// run stands on `EventScript_ReleaseEnd` (a shared label whose next
    /// statements are `release`/`end`, so nothing else happens), and the stub
    /// replaces its first statement.
    #[cfg(test)]
    pub(super) fn run_stmt_stub(&mut self, cmd: &'static str, args: Vec<&'static str>) {
        self.stub_stmt =
            Some(firered_data::object_scripts::Stmt { cmd, args });
        let macro_root="FuchsiaCity_WardensHouse_EventScript_Warden";
        let item_message=matches!(cmd,"giveitem_msg"|"msgreceiveditem");
        let root=if item_message {macro_root}else{"BirthIsland_Harbor_EventScript_Sailor"};
        let frame=if item_message {(root.to_string(),firered_data::object_scripts::get(root).unwrap().stmts[root].len()-1)}else{("EventScript_ReleaseEnd".to_string(),0)};
        self.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: root.to_string(),
            owner: None,
            frames: vec![frame],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        let mut input = InputState::new();
        for _ in 0..4 {
            input.begin_frame();
            self.update(&input);
        }
        self.script_run = None;
    }

    /// The rows the destination list would print, for tests.
    #[cfg(test)]
    pub(super) fn seagallop_rows_for_test(&self, page: u8) -> Vec<String> {
        self.seagallop_rows(page)
    }

    /// `UpdatePickStateFromSpecialVar8005`, for tests.
    #[cfg(test)]
    pub(super) fn run_fame_pick_for_test(&mut self) {
        self.update_fame_pick_state();
    }

}
