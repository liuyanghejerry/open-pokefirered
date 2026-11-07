use super::*;

impl FireRedGame {
    /// Every `setvar`/`copyvar` write, plus the port's own mirrors of the vars
    /// its hand-written code still reads as story flags.
    ///
    /// `VAR_STARTER_MON` (0 Bulbasaur / 1 Squirtle / 2 Charmander,
    /// include/constants/vars.h:98) is what `do`/`GetStarterSpecies`
    /// (`src/field_specials.c:1534`) answers the roamer's species with, and
    /// `…_ChoseStarter`'s `copyvar VAR_STARTER_MON, VAR_TEMP_1`
    /// (data/maps/PalletTown_ProfessorOaksLab/scripts.inc:1123) is the one
    /// write — the port's roamer and rival-party code asks for `starter_<X>`
    /// (M719).
    pub(super) fn set_var(&mut self, name: &str, value: u16) {
        self.vars.set(name, value);
        if name == "VAR_LAST_TALKED" { self.last_talked_object = Some(value.to_string()); }
        if let Some(slot)=name.strip_prefix("VAR_OBJ_GFX_ID_") {
            if let Some(graphics)=firered_data::events::graphics_name(value) {
                if !self.sprites.iter().any(|(n,_)|n==&graphics) {
                    let sheet=self.studio_npc_assets.as_ref().map_or_else(||SpriteSheet::npc(&graphics),|a|a.npc(&graphics)).unwrap_or_else(SpriteSheet::blank);
                    self.sprites.push((graphics.clone(),sheet));
                }
                let source=format!("OBJ_EVENT_GFX_VAR_{slot}");
                for npc in &mut self.npcs {
                    if self.events.objects.iter().any(|o|o.graphics_id==source&&o.local_id==npc.local_id) {npc.sprite_name=graphics.clone();}
                }
            }
        }
        if name == "VAR_TEXT_COLOR" {
            self.text_color = if value == 255 { None } else { Some(match value {
                0 => firered_data::SpeakerColor::Male,
                1 => firered_data::SpeakerColor::Female,
                _ => firered_data::SpeakerColor::Neutral,
            }) };
            self.speaker_color = self.text_color.unwrap_or_else(|| {
                match self.selected_object_event() {
                    Some(ObjectSlotOwner::Npc(i)) => firered_data::npc_text_color(&self.npcs[i].sprite_name),
                    _ => firered_data::SpeakerColor::Neutral,
                }
            });
        }
        // The lab's map var at 4 is the ROM's "the rival has been beaten"
        // (`…_EndRivalBattle`'s own `setvar … , 4`,
        // data/maps/PalletTown_ProfessorOaksLab/scripts.inc:335) — the port's
        // Mom and Oak code spells that state `beat_rival_in_oaks_lab` (M719).
        if name == "VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB"
            && value >= 4
            && !self
                .story_flags
                .iter()
                .any(|f| f == "beat_rival_in_oaks_lab")
        {
            self.story_flags.push("beat_rival_in_oaks_lab".into());
        }
        // The tutorial's own marker: the old man's lesson ends with
        // `setvar VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN, 2` (its
        // `…_ThatWasEducationalTakeThis` row), and the port's spelling is what
        // the woman by the road (`story_text`) and the old man's own lines
        // ask for.
        if name == "VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN"
            && value >= 2
            && !self
                .story_flags
                .iter()
                .any(|f| f == "old_man_tutorial_done")
        {
            self.story_flags.push("old_man_tutorial_done".into());
        }
        // Nugget Bridge's rocket is a one-shot: `…_BattleRocket` pushes
        // VAR_MAP_SCENE_ROUTE24 to 1 right after the fight
        // (Route24/scripts.inc:59), and the port's own marker rides it.
        if name == "VAR_MAP_SCENE_ROUTE24"
            && value >= 1
            && !self.story_flags.iter().any(|f| f == "route24_nugget")
        {
            self.story_flags.push("route24_nugget".into());
        }
        if name != "VAR_STARTER_MON" {
            return;
        }
        let Some(species) = starter_species_by_id(value) else {
            return;
        };
        // Persist the actual gift separately from the native choice slot.
        // Rival/roamer branching keeps that slot even when Studio changes the gift.
        if self.map.name() == "PalletTown_ProfessorOaksLab" {
            if let Some(partner) = self.party.first() {
                let flag = format!("initial_partner_{}", partner.species);
                if !self.story_flags.iter().any(|f| f.starts_with("initial_partner_")) {
                    self.story_flags.push(flag);
                }
            }
        }
        for flag in [
            format!("starter_{species}"),
            format!("rival_starter_{}", rival_counter_pick(species)),
        ] {
            if !self.story_flags.iter().any(|f| *f == flag) {
                self.story_flags.push(flag);
            }
        }
    }

    pub(super) fn initial_partner_species(&self) -> &str {
        self.story_flags.iter().find_map(|flag| flag.strip_prefix("initial_partner_"))
            .unwrap_or_else(|| starter_species_by_id(self.vars.get("VAR_STARTER_MON")).unwrap_or("BULBASAUR"))
    }

    /// `special DaisyMassageServices` (src/field_specials.c:2075-2079):
    /// `AdjustFriendship(party[VAR_0x8004], FRIENDSHIP_EVENT_MASSAGE)` — +3 in
    /// every tier (`sFriendshipEventDeltas`, src/pokemon.c:1626) — and the
    /// 500-step cooldown restarts (`RunMassageCooldownStepCounter`, :2067).
    pub(super) fn daisy_massage_services(&mut self) {
        let slot = self.vars.get("VAR_0x8004") as usize;
        self.adjust_friendship(slot, FriendshipEvent::Massage);
        self.vars.set("VAR_MASSAGE_COOLDOWN_STEP_COUNTER", 0);
    }

    /// UpdateHappinessStepCounter uses the save-block var, not an unsaved
    /// avatar clock. Every 128 steps each valid party slot draws independently.
    pub(super) fn update_happiness_step_counter(&mut self) {
        let next = self.vars.get("VAR_HAPPINESS_STEP_COUNTER").wrapping_add(1) % 128;
        self.vars.set("VAR_HAPPINESS_STEP_COUNTER", next);
        if next == 0 {
            for i in 0..self.party.len().min(6) {
                self.adjust_friendship(i, FriendshipEvent::Walking);
            }
        }
    }

    /// `AdjustFriendship` (src/pokemon.c:5440-5505): the event's delta by
    /// friendship tier (0-99 / 100-199 / 200-255, `sFriendshipEventDeltas`
    /// :1618-1630), then SOOTHE BELL ×1.5 (floor), LUXURY BALL +1,
    /// and same met-region +1, in that order. Original numeric ball and
    /// met-location fields are authoritative; old saves without a location
    /// ID retain the readable-region fallback.
    pub(super) fn adjust_friendship(&mut self, mon: usize, event: FriendshipEvent) {
        let section = firered_data::region_map::native_section_name(self.map.name())
            .map(str::to_string);
        let section_id = firered_data::quest_log::native_map_section(self.map.name())
            .and_then(|id| u8::try_from(id).ok());
        let Some(member) = self.party.get_mut(mon) else {
            return;
        };
        if member.is_egg || member.is_bad_egg || member.species.is_empty()
            || member.species == "NONE"
        {
            return;
        }
        if event == FriendshipEvent::Walking && self.rng.next(2) != 0 {
            return;
        }
        let level = if member.friendship >= 200 {
            2
        } else if member.friendship >= 100 {
            1
        } else {
            0
        };
        let mut delta = event.delta(level);
        if delta > 0 && member.held_item.as_deref().map(|name| firered_data::ItemDb::shared().behavior_name(name)) == Some("SOOTHE_BELL") {
            delta = 150 * delta / 100;
        }
        let mut friendship = member.friendship as i32 + delta;
        if delta > 0 {
            if member.pokeball == 11 { // ITEM_LUXURY_BALL, constants/items.h
                friendship += 1;
            }
            let same_section = member.met_location.map_or_else(
                || section.as_deref() == Some(member.met_place.as_str()),
                |met| Some(met) == section_id,
            );
            if same_section {
                friendship += 1;
            }
        }
        member.friendship = friendship.clamp(0, 255) as u8;
    }

    /// Currency commands read a word-sized immediate, not a script halfword.
    /// Retain the port's variable-operand extension without narrowing literals.
    pub(super) fn script_money_amount(&self, token: &str) -> u32 {
        if let Some(hex)=token.strip_prefix("0x").or_else(||token.strip_prefix("0X")) {
            u32::from_str_radix(hex,16).unwrap_or(0)
        } else {
            token.parse::<u32>().unwrap_or_else(|_|self.token_value(token) as u32)
        }
    }

    pub(super) fn token_value(&self, token: &str) -> u16 {
        // Flag constants are numeric operands too: Silph's door scripts
        // setvar VAR_0x8004, FLAG_SILPH_* before SetHiddenItemFlag.
        // Resolve the ID, never the flag's current boolean value.
        if token.starts_with("FLAG_") {
            if let Some(id) = self.flags.num(token) { return id; }
        }
        // ITEM_* operands are halfword item IDs, including setvar before
        // giveitem VAR_0x8008. Imported native slots retain their ROM indices.
        if let Some(name) = token.strip_prefix("ITEM_") {
            return self.items.iter().position(|item| item.name == name)
                .map_or(0, |slot| slot as u16);
        }
        for (prefix, group) in [("MAP_GROUP(", true), ("MAP_NUM(", false)] {
            if let Some(name) = token.strip_prefix(prefix).and_then(|s| s.strip_suffix(')')) {
                return firered_data::maps::script_map_number(name.trim())
                    .map(|(g, n)| if group { g } else { n }).unwrap_or(0);
            }
        }
        // Song constants also appear in comparisons, not only playfanfare.
        // Std_ReceivedItem compares its caller's fanfare variable against them.
        if token.starts_with("MUS_") || token.starts_with("SE_") {
            if let Some(id) = firered_data::sfx::id_of(token) { return id; }
        }
        if token.starts_with("OBJ_EVENT_GFX_") {
            if let Some(id) = firered_data::object_graphics::ObjectGraphics::shared().num(token) {
                return u16::from(id);
            }
        }
        if let Some(mode) = firered_data::cries::CryMode::from_script_constant(token) { return u16::from(mode.id()); }
        match token {
            "TRAINER_BATTLE_SINGLE"=>0,"TRAINER_BATTLE_CONTINUE_SCRIPT_NO_MUSIC"=>1,
            "TRAINER_BATTLE_CONTINUE_SCRIPT"=>2,"TRAINER_BATTLE_SINGLE_NO_INTRO_TEXT"=>3,
            "TRAINER_BATTLE_DOUBLE"=>4,"TRAINER_BATTLE_REMATCH"=>5,
            "TRAINER_BATTLE_CONTINUE_SCRIPT_DOUBLE"=>6,"TRAINER_BATTLE_REMATCH_DOUBLE"=>7,
            "TRAINER_BATTLE_CONTINUE_SCRIPT_DOUBLE_NO_MUSIC"=>8,"TRAINER_BATTLE_EARLY_RIVAL"=>9,
            "EASY_CHAT_TYPE_QUESTIONNAIRE" => 14,
            // The decomp's constants the scripts compare against
            // (`include/constants/global.h` — the DIR_* pair, MALE/FEMALE,
            // which is what `checkplayergender` leaves in VAR_RESULT, the
            // TRUE/FALSE pair and the YES/NO the choice boxes leave there).
            "NPC_TEXT_COLOR_MALE" => 0,
            "NPC_TEXT_COLOR_FEMALE" => 1,
            "NPC_TEXT_COLOR_MON" => 2,
            "NPC_TEXT_COLOR_NEUTRAL" => 3,
            "NPC_TEXT_COLOR_DEFAULT" => 255,
            "MON_ICON_TINT_NORMAL" => 0,
            "MON_ICON_TINT_BLACK" => 1,
            "MON_ICON_TINT_PINK" => 2,
            "MON_ICON_TINT_SEPIA" => 3,
            "TRUE" | "YES" | "FEMALE" => 1,
            "FALSE" | "NO" | "MALE" => 0,
            // `multichoice`'s cancel answer (`SCR_MENU_CANCEL`,
            // include/constants/menu.h:4) — the nurses' `switch` compares it.
            "SCR_MENU_CANCEL" => firered_data::multichoice::SCR_MENU_CANCEL,
            "LISTMENU_SILPHCO_FLOORS" => firered_data::list_menu::LISTMENU_SILPHCO_FLOORS,
            "LISTMENU_BADGES" => firered_data::list_menu::LISTMENU_BADGES,
            "LISTMENU_BERRY_POWDER" => firered_data::list_menu::LISTMENU_BERRY_POWDER,
            "WARP_ID_NONE" => 255,
            // The bag's five pockets (include/constants/global.h:50-54):
            // `checkitemtype` answers with one of these and the item std
            // scripts' `switch` compares against them (M745).
            "POCKET_ITEMS" => 1,
            "POCKET_KEY_ITEMS" => 2,
            "POCKET_POKE_BALLS" => 3,
            "POCKET_TM_CASE" => 4,
            "POCKET_BERRY_POUCH" => 5,
            "MON_ICON_TINT_NORMAL" => 0,
            "MON_ICON_TINT_BLACK" => 1,
            "MON_ICON_TINT_PINK" => 2,
            "MON_ICON_TINT_SEPIA" => 3,
            "SCR_MENU_UNSET" => firered_data::multichoice::SCR_MENU_UNSET,
            // `checkpartymove` writes either a party slot or `PARTY_SIZE`, and
            // the scripts compare against both (`data/scripts/field_moves.inc:8`).
            "PARTY_SIZE" => 6,
            // `DAYCARE_*` (include/constants/daycare.h:10-14, :26-27): what
            // `GetDaycareState` answers and what the level menu's own rows
            // report — the counters' scripts switch on all of them (M769).
            "DAYCARE_NO_MONS" => 0,
            "DAYCARE_EGG_WAITING" => 1,
            "DAYCARE_ONE_MON" => 2,
            "DAYCARE_TWO_MONS" => 3,
            "DAYCARE_LEVEL_MENU_EXIT" => 5,
            "DAYCARE_EXITED_LEVEL_MENU" => 2,
            // `MAX_MON_MOVES` (include/constants/pokemon.h): the move deleter's
            // own "backed out of the summary" answer (`SelectMoveDeleterMove`
            // writes it, M771) — and the four-move slots the scripts count.
            "MAX_MON_MOVES" => 4,
            // `FANCLUB_MEMBER1..8` (include/constants/trainer_fan_club.h:4-11)
            // and the member count the fan club scripts compare against (M577).
            "FANCLUB_MEMBER1" => 0,
            "FANCLUB_MEMBER2" => 1,
            "FANCLUB_MEMBER3" => 2,
            "FANCLUB_MEMBER4" => 3,
            "FANCLUB_MEMBER5" => 4,
            "FANCLUB_MEMBER6" => 5,
            "FANCLUB_MEMBER7" => 6,
            "FANCLUB_MEMBER8" => 7,
            "NUM_TRAINER_FAN_CLUB_MEMBERS" => 8,
            // Script species operands always use original native SPECIES_*
            // constants, independent of the imported vector or National order.
            "SPECIES_EGG" => 412,
            _ if token.starts_with("SPECIES_") => self
                .pokedex
                .native_species_id(token.trim_start_matches("SPECIES_"))
                .unwrap_or(0),
            "DIR_SOUTH" => 1,
            "DIR_NORTH" => 2,
            "DIR_WEST" => 3,
            "DIR_EAST" => 4,
            // `gBattleOutcome`'s answers (`include/constants/battle.h:76-86`):
            // `GetBattleOutcome` writes one of these and the scripts switch on
            // it (`PowerPlant/scripts.inc:49-53` and friends, M576).
            "B_OUTCOME_WON" => 1,
            "B_OUTCOME_LOST" => 2,
            "B_OUTCOME_DREW" => 3,
            "B_OUTCOME_RAN" => 4,
            "B_OUTCOME_PLAYER_TELEPORTED" => 5,
            "B_OUTCOME_MON_FLED" => 6,
            "B_OUTCOME_CAUGHT" => 7,
            "B_OUTCOME_NO_SAFARI_BALLS" => 8,
            "B_OUTCOME_FORFEITED" => 9,
            "B_OUTCOME_MON_TELEPORTED" => 10,
            // `CHALLENGE_TYPE_*` and `CHALLENGE_STATUS_*`
            // (include/constants/trainer_tower.h:4-14) — the tower's scripts
            // switch on both (M579).
            // `NEWS_REWARD_*` (include/constants/mystery_gift.h:47-53): the
            // Wonder News man's own switch — the port's world has no Mystery
            // Gift, so `WonderNews_GetRewardInfo` always answers NONE (M725).
            "NEWS_REWARD_NONE" => 0,
            "NEWS_REWARD_RECV_SMALL" => 1,
            "NEWS_REWARD_RECV_BIG" => 2,
            "NEWS_REWARD_WAITING" => 3,
            "NEWS_REWARD_SENT_SMALL" => 4,
            "NEWS_REWARD_SENT_BIG" => 5,
            "NEWS_REWARD_AT_MAX" => 6,
            "CHALLENGE_TYPE_SINGLE" => 0,
            "CHALLENGE_TYPE_DOUBLE" => 1,
            "CHALLENGE_TYPE_KNOCKOUT" => 2,
            "CHALLENGE_TYPE_MIXED" => 3,
            "CHALLENGE_STATUS_LOST" => 0,
            "CHALLENGE_STATUS_UNK" => 1,
            "CHALLENGE_STATUS_NORMAL" => 2,
            // `TRAINER_TOWER_TEXT_*` (:58-61): the `ttower_getspeech` kinds.
            "TRAINER_TOWER_TEXT_INTRO" => 2,
            "TRAINER_TOWER_TEXT_PLAYER_LOST" => 3,
            "TRAINER_TOWER_TEXT_PLAYER_WON" => 4,
            "TRAINER_TOWER_TEXT_AFTER" => 5,
            // `PLAYER_HAS_*` (include/constants/pokemon.h:197-199): what
            // `GetMonsStateToDoubles` answers with (`ttower_checkdoubles`).
            "PLAYER_HAS_TWO_USABLE_MONS" => 0,
            "PLAYER_HAS_ONE_MON" => 1,
            "PLAYER_HAS_ONE_USABLE_MON" => 2,
            // `WEATHER_*` (include/constants/weather.h:4-21): `setweather`'s
            // own codes (M587).
            "WEATHER_NONE" => 0,
            "WEATHER_SUNNY_CLOUDS" => 1,
            "WEATHER_SUNNY" => 2,
            "WEATHER_RAIN" => 3,
            "WEATHER_SNOW" => 4,
            "WEATHER_RAIN_THUNDERSTORM" => 5,
            "WEATHER_FOG_HORIZONTAL" => 6,
            "WEATHER_VOLCANIC_ASH" => 7,
            "WEATHER_SANDSTORM" => 8,
            "WEATHER_FOG_DIAGONAL" => 9,
            "WEATHER_UNDERWATER" => 10,
            "WEATHER_SHADE" => 11,
            "WEATHER_DROUGHT" => 12,
            // `RIVAL_BATTLE_HEAL_AFTER` / `_TUTORIAL`
            // (include/constants/battle.h:72-73): the `trainerbattle_earlyrival`
            // flags word (M580).
            "RIVAL_BATTLE_HEAL_AFTER" => 1,
            "RIVAL_BATTLE_TUTORIAL" => 3,
            // `SEAGALLOP_*` (`include/constants/seagallop.h:4-16`): the
            // harbor scripts' own ids (M576).
            "SEAGALLOP_VERMILION_CITY" => firered_data::seagallop::dest::VERMILION_CITY,
            "SEAGALLOP_ONE_ISLAND" => firered_data::seagallop::dest::ONE_ISLAND,
            "SEAGALLOP_TWO_ISLAND" => firered_data::seagallop::dest::TWO_ISLAND,
            "SEAGALLOP_THREE_ISLAND" => firered_data::seagallop::dest::THREE_ISLAND,
            "SEAGALLOP_FOUR_ISLAND" => firered_data::seagallop::dest::FOUR_ISLAND,
            "SEAGALLOP_FIVE_ISLAND" => firered_data::seagallop::dest::FIVE_ISLAND,
            "SEAGALLOP_SIX_ISLAND" => firered_data::seagallop::dest::SIX_ISLAND,
            "SEAGALLOP_SEVEN_ISLAND" => firered_data::seagallop::dest::SEVEN_ISLAND,
            "SEAGALLOP_CINNABAR_ISLAND" => firered_data::seagallop::dest::CINNABAR_ISLAND,
            "SEAGALLOP_NAVEL_ROCK" => firered_data::seagallop::dest::NAVEL_ROCK,
            "SEAGALLOP_BIRTH_ISLAND" => firered_data::seagallop::dest::BIRTH_ISLAND,
            "SEAGALLOP_MORE" => firered_data::seagallop::dest::MORE,
            // `INGAME_TRADE_*` (`include/constants/trade.h:13-21`) and
            // `MOVETUTOR_*` (`include/constants/party_menu.h:16-34`, the
            // regular 15 only — the three starter tutors are the macro
            // `MOVETUTOR_FRENZY_PLANT` family, which no script sets here).
            "INGAME_TRADE_MR_MIME" => 0,
            "INGAME_TRADE_JYNX" => 1,
            "INGAME_TRADE_NIDORAN" => 2,
            "INGAME_TRADE_FARFETCHD" => 3,
            "INGAME_TRADE_NIDORINOA" => 4,
            "INGAME_TRADE_LICKITUNG" => 5,
            "INGAME_TRADE_ELECTRODE" => 6,
            "INGAME_TRADE_TANGELA" => 7,
            "INGAME_TRADE_SEEL" => 8,
            "MOVETUTOR_MEGA_PUNCH" => 0,
            "MOVETUTOR_SWORDS_DANCE" => 1,
            "MOVETUTOR_MEGA_KICK" => 2,
            "MOVETUTOR_BODY_SLAM" => 3,
            "MOVETUTOR_DOUBLE_EDGE" => 4,
            "MOVETUTOR_COUNTER" => 5,
            "MOVETUTOR_SEISMIC_TOSS" => 6,
            "MOVETUTOR_MIMIC" => 7,
            "MOVETUTOR_METRONOME" => 8,
            "MOVETUTOR_SOFT_BOILED" => 9,
            "MOVETUTOR_DREAM_EATER" => 10,
            "MOVETUTOR_THUNDER_WAVE" => 11,
            "MOVETUTOR_EXPLOSION" => 12,
            "MOVETUTOR_ROCK_SLIDE" => 13,
            "MOVETUTOR_SUBSTITUTE" => 14,
            // `VAR_CABLE_CLUB_STATE`'s answers (`USING_*`,
            // include/constants/cable_club.h:5-13) and the link-up results
            // (`LINKUP_*`, :17-26). They matter because the *unmodelled* name
            // used to fall back to `vars.get(name)` = 0, and
            // `map_script_2 VAR_CABLE_CLUB_STATE, USING_MINIGAME, …` — the row
            // every Pokémon Center 2F and the Joyful Game Corner carries for
            // the minigame's exit (`CableClub_OnFrame`) — then matched a state
            // of 0 and ran the exit scene on every visit (M1079 walked into it
            // when `CableClub_OnFrame` became runnable). With the constants in
            // place the row reads the state the ROM means, and the link club's
            // own `goto_if_eq VAR_RESULT, LINKUP_*` comparisons answer their
            // real values too.
            "USING_SINGLE_BATTLE" => 1,
            "USING_DOUBLE_BATTLE" => 2,
            "USING_TRADE_CENTER" => 3,
            "USING_RECORD_CORNER" => 4,
            "USING_MULTI_BATTLE" => 5,
            "USING_UNION_ROOM" => 6,
            "USING_BERRY_CRUSH" => 7,
            "USING_MINIGAME" => 8,
            "USING_BATTLE_TOWER" => 9,
            "LINKUP_ONGOING" => 0,
            "LINKUP_SUCCESS" => 1,
            "LINKUP_SOMEONE_NOT_READY" => 2,
            "LINKUP_DIFF_SELECTIONS" => 3,
            "LINKUP_WRONG_NUM_PLAYERS" => 4,
            "LINKUP_FAILED" => 5,
            "LINKUP_CONNECTION_ERROR" => 6,
            "LINKUP_PLAYER_NOT_READY" => 7,
            "LINKUP_RETRY_ROLE_ASSIGN" => 8,
            "LINKUP_PARTNER_NOT_READY" => 9,
            // `setvar VAR_TEMP_4, LOCALID_CHARMANDER_BALL` (M719): a local id
            // is its number wherever a var holds one.
            _ if token.starts_with("LOCALID_") => {
                self.local_id_number(token).unwrap_or(0)
            }
            // A `VAR_*` or a number; anything else reads as the var's value
            // (0 when the port does not model it).
            other if other.starts_with("0x") || other.starts_with("0X") => u16::from_str_radix(&other[2..],16).unwrap_or(0),
            other => other.parse::<u16>()
                .or_else(|_| other.parse::<i16>().map(|n| n as u16))
                .unwrap_or_else(|_| self.vars.get(other)),
        }
    }

    /// Historical readable names for the two native current-stop bits.
    pub(super) fn seafoam_current_marker(flag: &str) -> Option<&'static str> {
        match flag {
            "FLAG_STOPPED_SEAFOAM_B3F_CURRENT" => Some("seafoam_b3f_current_stopped"),
            "FLAG_STOPPED_SEAFOAM_B4F_CURRENT" => Some("seafoam_b4f_current_stopped"),
            _ => None,
        }
    }

    /// Whether a decomp `FLAG_*` is set. Since M567 the numeric layer
    /// ([`FireRedGame::flags`], the port's `gSaveBlock1Ptr->flags`) is what
    /// answers for every name the header carries; the port's older spellings of
    /// the *same* state are folded in rather than kept as a second system:
    ///
    /// * the name verbatim in `story_flags` (`FLAG_SYS_B_DASH`, …) — set: that
    ///   is how the port wrote flags before the numeric layer existed, and
    ///   [`FireRedGame::set_flag`] still mirrors the name there for the debug
    ///   dump and for the hand-written code that greps `story_flags`;
    /// * the old `hidden:FLAG_*` marker — the same flag; the marker existed
    ///   only because `spawn_npcs` had no store to ask;
    /// * `FLAG_DEFEATED_<TRAINER>` → `defeated_trainers` (`LEADER_BROCK`, …);
    /// * `FLAG_<X>` → the port's lowercase flag `<x>` (`FLAG_GOT_BICYCLE` →
    ///   `got_bicycle`), which is how most of the story state is spelled here.
    pub(crate) fn national_dex_enabled(&self) -> bool {
        national_dex_enabled(self.national_dex_magic, &self.story_flags, &self.flags, &self.vars)
    }

    pub(super) fn has_flag(&self, flag: &str) -> bool {

        if flag == "FLAG_FOUGHT_LUGIA" && self.story_flags.iter().any(|f|f=="lugia_fought") { return true; }
        // Old eight-touch event used a single completion marker for both
        // victory and capture. Preserve its one-time completion on upgrade.
        if flag == "FLAG_FOUGHT_DEOXYS" && self.story_flags.iter().any(|f|f=="deoxys_fought") { return true; }
        if self.quest_log_state() == 2 {
            if let Some(value) = self.flags.get(flag) { return value; }
        }
        // Older saves used this spelling before the clerk ran its script.
        if flag == "FLAG_GOT_POTION_ON_ROUTE_1"
            && self.story_flags.iter().any(|f| f == "got_potion_on_route1") { return true; }
        if Self::seafoam_current_marker(flag)
            .is_some_and(|marker| self.story_flags.iter().any(|f| f == marker))
        {
            return true;
        }
        if let Some(inner) = flag.strip_prefix("hidden:") {
            return self.has_flag(inner);
        }
        if self.story_flags.iter().any(|f| f == flag) {
            return true;
        }
        if self.story_flags.iter().any(|f| *f == format!("hidden:{flag}")) {
            // The old marker spelling: it *means* "this flag is set".
            return true;
        }
        if self.flags.get(flag) == Some(true) {
            return true;
        }
        if let Some(tid) = flag.strip_prefix("FLAG_DEFEATED_") {
            // `FLAG_DEFEATED_BROCK` -> the port's `LEADER_BROCK` /
            // `ELITE_FOUR_LORELEI` / `CHAMPION_BLUE` ids.
            if self.defeated_trainers.iter().any(|t| {
                t == tid || t.strip_suffix(tid).is_some_and(|p| p.ends_with('_'))
            }) {
                return true;
            }
        }
        if let Some(rest) = flag.strip_prefix("FLAG_") {
            let lower = rest.to_lowercase();
            if self.story_flags.iter().any(|f| *f == lower) {
                return true;
            }
        }
        false
    }

    /// `FlagSet` (`src/event_data.c:216-224`): the numeric layer when the flag
    /// header knows the name, plus the name verbatim in `story_flags` — one
    /// state with a readable mirror, not two flags. A legacy `hidden:` marker
    /// for the same flag is dropped (it *is* that flag, spelled the old way).
    pub(super) fn set_flag(&mut self, flag: &str) {
        // Only the corresponding floor's original OnTransition script sets
        // this bit. Keep its old readable mirror for existing diagnostics.
        if let Some(marker) = Self::seafoam_current_marker(flag) {
            if !self.story_flags.iter().any(|f| f == marker) {
                self.story_flags.push(marker.into());
            }
        }
        self.flags.set(flag);
        self.story_flags.retain(|f| f != &format!("hidden:{flag}"));
        if !self.story_flags.iter().any(|f| f == flag) {
            self.story_flags.push(flag.to_string());
        }
        // The one flag the field keeps its own copy of: `FLAG_SYS_B_DASH` is
        // what the dash's own checks read in the ROM, so anything that sets it
        // — the aide's corpus script (M751) or the port's own scene — grants
        // the shoes in the port too.
        if flag == "FLAG_SYS_B_DASH" {
            self.running_shoes = true;
        }
        // …and the museum's own: `FLAG_GOT_OLD_AMBER` is set by the
        // scientist's script (M752), and the port's town-side markers read the
        // story-flag spelling of it.
        if flag == "FLAG_GOT_OLD_AMBER"
            && !self.story_flags.iter().any(|f| f == "got_old_amber")
        {
            self.story_flags.push("got_old_amber".into());
        }
        // The bike shop's own (M777): the clerk's corpus script sets
        // `FLAG_GOT_BICYCLE` as it hands the MACH BIKE over, and the port's
        // field code reads its `got_bike` copy (the B button mount, the
        // Cycling Road gates), so the two move together.
        if flag == "FLAG_GOT_BICYCLE" {
            self.got_bike = true;
            if !self.story_flags.iter().any(|f| f == "got_bicycle") {
                self.story_flags.push("got_bicycle".into());
            }
        }
        // …and the tea lady's: `FLAG_GOT_TEA` is what Saffron's gate guards
        // ask for, and the port's own hand-written branch reads `got_tea`.
        if flag == "FLAG_GOT_TEA" && !self.story_flags.iter().any(|f| f == "got_tea") {
            self.story_flags.push("got_tea".into());
        }
        // The two gift-givers of M778: MR. FUJI's POKé FLUTE is the sleeping
        // SNORLAX's key and MR. PSYCHIC's TM29 rides the port's `got_tm29`
        // spelling.
        if flag == "FLAG_GOT_POKE_FLUTE"
            && !self.story_flags.iter().any(|f| f == "poke_flute")
        {
            self.story_flags.push("poke_flute".into());
        }
        if flag == "FLAG_GOT_TM29_FROM_MR_PSYCHIC"
            && !self.story_flags.iter().any(|f| f == "got_tm29")
        {
            self.story_flags.push("got_tm29".into());
        }
        // The Sea Cottage's pair (M754): BILL's own script sets both in its
        // `BillGiveSSTicket` row, and the port's spellings are what the
        // cottage's PC scene and Cerulean's little boy ask for
        // (`got_ss_ticket` also gates the favorite-mon list row in
        // `story_text`).
        if flag == "FLAG_HELPED_BILL_IN_SEA_COTTAGE"
            && !self.story_flags.iter().any(|f| f == "helped_bill")
        {
            self.story_flags.push("helped_bill".into());
        }
        if flag == "FLAG_GOT_SS_TICKET"
            && !self.story_flags.iter().any(|f| f == "got_ss_ticket")
        {
            self.story_flags.push("got_ss_ticket".into());
        }
        // The gym's own lock flag: the cans' scripts set
        // `FLAG_FOUND_BOTH_VERMILION_GYM_SWITCHES` (M760), and
        // `vermilion_solved` reads the port's spelling alongside it.
        // The rod givers and the size recorders (M774/M775): the corpus
        // scripts set their own flag names (`FLAG_GOT_OLD_ROD`,
        // `FLAG_GOT_GOOD_ROD`, `FLAG_GOT_SUPER_ROD`,
        // `FLAG_GOT_RECORD_SETTING_MAGIKARP`,
        // `FLAG_GOT_NEST_BALL_FROM_WATER_PATH_HOUSE_1`) while the port's
        // hand-written paths and the wall charts read the lowercase spellings
        // — the two have to move together.
        for (upper, lower) in [
            ("FLAG_SYS_POKEDEX_GET", "got_pokedex"),
            ("FLAG_SYS_POKEMON_GET", "starter_chosen"),
            ("FLAG_GOT_POTION_ON_ROUTE_1", "got_potion_on_route1"),
            ("FLAG_GOT_OLD_ROD", "rod_old"),
            ("FLAG_GOT_GOOD_ROD", "rod_good"),
            ("FLAG_GOT_SUPER_ROD", "rod_super"),
            ("FLAG_GOT_BIKE_VOUCHER", "got_bike_voucher"),
            ("FLAG_GOT_RECORD_SETTING_MAGIKARP", "got_record_setting_magikarp"),
            (
                "FLAG_GOT_NEST_BALL_FROM_WATER_PATH_HOUSE_1",
                "got_nest_ball_from_water_path_house_1",
            ),
            // M1074: the Sapphire hand-over is Celio's compiled scene now, so
            // it is the ROM's `FLAG_SYS_CAN_LINK_WITH_RS` that moves — the
            // port's own readers of the event (Two Island's third shop tier,
            // the Indigo Plateau door guard) still ask for the lowercase
            // spelling.
            ("FLAG_SYS_CAN_LINK_WITH_RS", "sapphire_given"),
        ] {
            if flag == upper && !self.story_flags.iter().any(|f| f == lower) {
                self.story_flags.push(lower.into());
            }
        }
        if flag == "FLAG_FOUND_BOTH_VERMILION_GYM_SWITCHES"
            && !self
                .story_flags
                .iter()
                .any(|f| f == VERMILION_SOLVED_FLAG)
        {
            self.story_flags.push(VERMILION_SOLVED_FLAG.into());
        }
    }

    /// The debug channel's flag write (`{"cmd":"set_flag","name":…}`): the same
    /// pair the scripts use, so a harness can drive object visibility.
    pub fn set_flag_value(&mut self, flag: &str, value: bool) {
        if value {
            self.set_flag(flag);
        } else {
            self.clear_flag(flag);
        }
    }

    /// Whether the Vermilion Gym's two locks are open — the port's own marker
    /// or the ROM flag the trash-can scripts write (M580).
    pub(super) fn vermilion_solved(&self) -> bool {
        self.story_flags.iter().any(|f| f == VERMILION_SOLVED_FLAG)
            || self.has_flag(VERMILION_ROM_SOLVED_FLAG)
    }

    /// `FlagClear` (`src/event_data.c:226-234`): both views of the same flag.
    pub(super) fn clear_flag(&mut self, flag: &str) {
        if let Some(marker) = Self::seafoam_current_marker(flag) {
            self.story_flags.retain(|f| f != marker);
        }
        self.flags.clear(flag);
        let alias=match flag { "FLAG_GOT_POTION_ON_ROUTE_1"=>Some("got_potion_on_route1"), "FLAG_SYS_POKEDEX_GET"=>Some("got_pokedex"), "FLAG_SYS_POKEMON_GET"=>Some("starter_chosen"), _=>None };
        if let Some(alias)=alias { self.story_flags.retain(|f|f!=alias); }
        let marker = format!("hidden:{flag}");
        self.story_flags.retain(|f| f != flag && *f != marker);
        // `FlagClear` on a `FLAG_DEFEATED_<TRAINER>` is the same bit
        // `ClearTrainerFlag` writes (`TRAINER_FLAGS_START + id`,
        // src/battle_setup.c:886-894): the League's reset clears both
        // spellings, so the port's own record of the win has to follow
        // (M789).
        if let Some(tid) = flag.strip_prefix("FLAG_DEFEATED_") {
            let before = self.defeated_trainers.len();
            self.defeated_trainers.retain(|t| {
                !(t == tid || t.strip_suffix(tid).is_some_and(|p| p.ends_with('_')))
            });
            if self.defeated_trainers.len() != before {
                self.blocked_gates.clear();
            }
        }
    }

    /// A `multichoice` list's rows: the argument is a `MULTICHOICE_*`
    /// constant (`MULTICHOICE_YES_NO`), or a plain id.
    pub(super) fn multichoice_items(&self, token: &str) -> Vec<String> {
        let items = match firered_data::multichoice::id_of(token) {
            Some(id) => firered_data::multichoice::items_of_id(id),
            None => match token.parse::<usize>() {
                Ok(id) => firered_data::multichoice::items_of_id(id),
                Err(_) => &[],
            },
        };
        items.iter().map(|t| t.to_string()).collect()
    }

    /// `multichoice`'s fourth argument: the macro writes `TRUE`/`FALSE`, the
    /// quest-log flag adds `| (TRUE << 1)` (only the low bit is the
    /// ignore-B flag, `DrawVerticalMultichoiceMenu`, src/script_menu.c:724-726).
    pub(super) fn ignore_b_press(token: &str) -> bool {
        token
            .split('|')
            .next()
            .map(|t| t.trim() == "TRUE" || t.trim() == "1")
            .unwrap_or(false)
    }

    /// The script string buffer a `buffer*` command names: `STR_VAR_1` is
    /// `gStringVar1` (slot 0), and anything else passes through as a number
    /// (`stringvar`, asm/macros/event.inc:1024-1036).
    pub(super) fn string_slot(token: &str) -> Option<usize> {
        match token {
            "STR_VAR_1" => Some(0),
            "STR_VAR_2" => Some(1),
            "STR_VAR_3" => Some(2),
            other => other.parse::<usize>().ok().filter(|i| *i < 3),
        }
    }

    /// An item/move name token as its imported table id. Species use the
    /// native constant mapping in species_token instead; variables and plain
    /// numeric operands read as themselves.
    pub(super) fn table_id(&self, token: &str, prefix: &str, table: &[String]) -> Option<u16> {
        if let Some(name) = token.strip_prefix(prefix) {
            let want = name.replace('_', " ");
            return table.iter().position(|n| n.replace('_', " ") == want).map(|i| i as u16);
        }
        Some(self.token_value(token))
    }

    /// The decomp's text expansions: the two names plus the script string
    /// buffers (M574). `src/text.c`'s printer walks the same set — `{STR_VAR_1}`
    /// is `gStringVar1`, which the `buffer*` commands filled.
    pub(super) fn expand_text(&self, text: &str) -> String {
        let mut out = text
            .replace("{PLAYER}", &self.player_name)
            .replace("{RIVAL}", &self.rival_name);
        for (slot, value) in self.script_strings.iter().enumerate() {
            let token = format!("{{STR_VAR_{}}}", slot + 1);
            if out.contains(&token) {
                out = out.replace(&token, value);
            }
        }
        out
    }

    /// The `buffer*` family (src/scrcmd.c:1588-1704): fill `gStringVar<n>` from
    /// the table the command names.
    pub(super) fn run_buffer_command(&mut self, cmd: &str, args: &[&str]) {
        let Some(slot) = args.first().and_then(|a| Self::string_slot(a)) else {
            return;
        };
        let value = match cmd {
            "bufferspeciesname" => args.get(1)
                .map(|token| firered_data::pokedex::species_display_name(&self.species_token(token)).to_string()).unwrap_or_default(),
            "bufferleadmonspeciesname" => {
                self.party.get(self.native_lead_mon_index()).map(|m| firered_data::pokedex::species_display_name(m.species_data()).to_string()).unwrap_or_default()
            }
            "bufferpartymonnick" => {
                let idx = args.get(1).map(|t| self.token_value(t) as usize).unwrap_or(0);
                self.party
                    .get(idx)
                    .map(|m| m.display_name().to_string())
                    .unwrap_or_default()
            }
            "bufferitemname" => {
                let names: Vec<String> = self.items.iter().map(|i| i.name.clone()).collect();
                args.get(1)
                    .and_then(|token| self.table_id(token, "ITEM_", &names))
                    .and_then(|id| self.items.iter().nth(id as usize))
                    .map(|i| self.items.display_name(&i.name))
                    .unwrap_or_default()
            }
            // `ScrCmd_bufferitemnameplural` (src/scrcmd.c:1637-1658): the item's
            // name, and — only for the two items whose English names pluralise —
            // an "S" on a POKé BALL stack of two or more and "IES" in place of a
            // berry name's last letter. The *count* is not printed at all.
            "bufferitemnameplural" => {
                let name = self.item_token(args.get(1).copied().unwrap_or(""));
                let qty = args.get(2).map(|t| self.token_value(t)).unwrap_or(1);
                item_name_plural(&self.items, &name, qty)
            }
            "buffermovename" => {
                let names: Vec<String> =
                    self.pokedex.all_moves().map(|m| m.name.clone()).collect();
                args.get(1)
                    .and_then(|token| self.table_id(token, "MOVE_", &names))
                    .and_then(|id| names.get(id as usize).cloned())
                    // `ScrCmd_buffermovename` puts the move's *own* name into
                    // the string var — every script line that prints one
                    // through `{STR_VAR_n}` reads it from here.
                    .map(|n| crate::battle::move_label(&n).to_string())
                    .unwrap_or_default()
            }
            "bufferboxname" => {
                let idx = args.get(1).map(|t| self.token_value(t) as usize).unwrap_or(0);
                self.pc_boxes.get(idx).map(|b| b.name.clone()).unwrap_or_default()
            }
            "bufferstdstring" => {
                // `ScrCmd_bufferstdstring`: the index picks a `gStdStringPtrs`
                // entry (`STDSTRING_*`, assets/std_strings.json).
                let idx = args
                    .get(1)
                    .and_then(|t| firered_data::std_strings::id_of(t))
                    .unwrap_or(0);
                firered_data::std_strings::get(idx).unwrap_or_default().to_string()
            }
            "buffernumberstring" => {
                // `ConvertIntToDecimalStringN(..., STR_CONV_MODE_LEFT_ALIGN,
                // CountDigits(v))`: plain decimal, no padding.
                let v = args.get(1).map(|t| self.token_value(t)).unwrap_or(0);
                v.to_string()
            }
            // `bufferstdstring` above is the one with the table lookup; the
            // pocket ids `checkitemtype` answers live in `POCKET_*`
            // (include/constants/global.h:50-54) and are resolved by
            // `token_value`.
            _ => return,
        };
        self.script_strings[slot] = value;
    }

    /// CreateMon with an untargeted PID and player OT, shared by scripted
    /// wild encounters and event creation. Both build before battle setup.
    pub(super) fn create_scripted_mon(&mut self, species: &str, level: u8, item: Option<String>) -> firered_data::Mon {
        // CreateBoxMon: Random32 personality, then two packed 15-bit IV draws.
        let low = self.rng.next(0x1_0000);
        let personality = low | (self.rng.next(0x1_0000) << 16);
        let a = self.rng.next(0x1_0000);
        let b = self.rng.next(0x1_0000);
        let ivs = [(a & 31) as u8, ((a >> 5) & 31) as u8, ((a >> 10) & 31) as u8,
            (b & 31) as u8, ((b >> 5) & 31) as u8, ((b >> 10) & 31) as u8];
        let growth = self.pokedex.growth();
        let moves = growth.initial_moveset_at_level(species, level);
        let mut mon = firered_data::Mon::new_with_ivs(&self.pokedex, species, level, &moves, ivs);
        mon.apply_personality(personality, &self.pokedex);
        self.stamp_mon_origin(&mut mon);
        mon.shiny = mon.shiny_value() < 8;
        mon.held_item = item;
        mon
    }

    /// Original CreateMaleMon: each attempt draws OT ID before PID, then
    /// CreateMon with fixed PID/preset OT draws exactly two packed IV words.
    pub(super) fn create_old_man_tutorial_mon(&mut self) -> firered_data::Mon {
        let (ot_id, personality) = loop {
            let low = self.rng.next(0x1_0000);
            let ot_id = low | (self.rng.next(0x1_0000) << 16);
            let low = self.rng.next(0x1_0000);
            let personality = low | (self.rng.next(0x1_0000) << 16);
            if firered_data::pokedex::gender_of("WEEDLE", personality) == firered_data::pokedex::Gender::Male {
                break (ot_id, personality);
            }
        };
        let a = self.rng.next(0x1_0000); let b = self.rng.next(0x1_0000);
        let ivs = [(a & 31) as u8, ((a >> 5) & 31) as u8, ((a >> 10) & 31) as u8,
            (b & 31) as u8, ((b >> 5) & 31) as u8, ((b >> 10) & 31) as u8];
        let growth = self.pokedex.growth();
        let moves = growth.initial_moveset_at_level("WEEDLE", 5);
        let mut mon = firered_data::Mon::new_with_ivs(&self.pokedex, "WEEDLE", 5, &moves, ivs);
        mon.apply_personality(personality, &self.pokedex); mon.ot_id = ot_id;
        mon.shiny = mon.shiny_value() < 8;
        mon
    }

    pub(super) fn create_enemy_event_mon(&mut self) {
        let species = self.species_token("VAR_0x8004");
        if self.pokedex.species(&species).is_none() { return; }
        let level = self.vars.get("VAR_0x8005") as u8;
        let item = firered_data::items::ItemDb::shared().iter()
            .nth(self.vars.get("VAR_0x8006") as usize)
            .filter(|item| item.name != "NONE").map(|item| item.name.clone());
        let mut mon = self.create_scripted_mon(&species, level, item);
        mon.modern_fateful_encounter = true;
        self.scripted_wild = Some((species, level));
        self.prepared_enemy_mon = Some(mon);
    }

    pub(super) fn deoxys_triangle_interaction(&mut self) {
        use firered_data::deoxys::{COORDS, STEP_CAPS};
        if self.has_flag("FLAG_SYS_DEOXYS_AWAKENED") {
            self.vars.set("VAR_RESULT", 3);
            return;
        }
        let stage = self.vars.get("VAR_DEOXYS_INTERACTION_NUM") as usize;
        let steps = self.vars.get("VAR_DEOXYS_INTERACTION_STEP_COUNTER");
        self.vars.set("VAR_DEOXYS_INTERACTION_STEP_COUNTER", 0);
        let next = if stage > 10 || (stage > 0 && steps > STEP_CAPS[stage - 1]) {
            self.vars.set("VAR_RESULT", 0);
            0
        } else if stage == 10 {
            self.set_flag("FLAG_SYS_DEOXYS_AWAKENED");
            self.vars.set("VAR_RESULT", 2);
            return;
        } else {
            self.vars.set("VAR_RESULT", 1);
            stage + 1
        };
        self.vars.set("VAR_DEOXYS_INTERACTION_NUM", next as u16);
        let (x, y) = COORDS[next];
        if let Some(npc) = self.npcs.iter().position(|n| n.script == "BirthIsland_Exterior_EventScript_Triangle" && !n.hidden) {
            let n = &mut self.npcs[npc];
            let pos = (n.px as i32 * 16, n.py as i32 * 16);
            let target = (x * MT, y * MT);
            let left = if next == 0 { 60 } else { 5 };
            if let Some(slot)=self.object_slots.iter().position(|o|*o==Some(ObjectSlotOwner::Npc(npc))) {
                self.object_coordinates[slot].set_port_pair((x,y),firered_data::object_coordinates::ObjectCoordinates::port(self.object_coordinates[slot].current));
            }
            self.deoxys_rock_motion = Some(DeoxysRockMotion { npc, pos, target, left,
                delta: ((target.0 * 16 - pos.0) / left as i32, (target.1 * 16 - pos.1) / left as i32) });
            self.record_template_write("LOCALID_BIRTH_ISLAND_EXTERIOR_ROCK", ObjectTemplateWrite::Position(x, y));
            if let Some(id) = firered_data::sfx::id_of(if next == 0 { "SE_M_CONFUSE_RAY" } else { "SE_DEOXYS_MOVE" }) { self.sfx.play(id); }
        }
    }

    pub(super) fn tick_deoxys_rock(&mut self) {
        if let Some(mut m) = self.deoxys_rock_motion.take() {
            if let Some(n) = self.npcs.get_mut(m.npc) {
                if m.left == 0 {
                    n.px = m.target.0 as f32;
                    n.py = m.target.1 as f32;
                    if let Some(slot)=self.object_slots.iter().position(|o|*o==Some(ObjectSlotOwner::Npc(m.npc))) {
                        self.object_coordinates[slot].still();self.object_ground[slot].request_finish(false);
                    }
                } else {
                    m.left -= 1;
                    m.pos.0 += m.delta.0;
                    m.pos.1 += m.delta.1;
                    n.px = (m.pos.0 >> 4) as f32;
                    n.py = (m.pos.1 >> 4) as f32;
                    self.deoxys_rock_motion = Some(m);
                }
            }
        }
        if let Some(mut b) = self.deoxys_rock_burst.take() {
            b.frame += 1;
            if b.frame == 1 { if let Some(id) = firered_data::sfx::id_of("SE_THUNDER2") { self.sfx.play(id); } }
            if b.frame == 122 {
                self.set_object_invisible(ObjectSlotOwner::Npc(b.npc),true);
                if let Some(id) = firered_data::sfx::id_of("SE_THUNDER") { self.sfx.play(id); }
            }
            if b.frame >= 207 {
                self.remove_object("BirthIsland_Exterior_EventScript_Triangle");
            } else {
                self.deoxys_rock_burst = Some(b);
            }
        }
    }

}

/// What the script tick should do after a statement.
pub(super) enum ScriptFlow {
    MapWarp {locked:bool,lock_all:bool,callback:bool},
    Continue,
    Wait,
    Done,
}

/// The object an `applymovement` handle names.
pub(super) enum ScriptObject<'a> {
    Player,
    Npc(usize),
    /// `LOCALID_CAMERA`: the active camera event on the current map.
    /// Connected-map events retain their original map identity.
    Camera(usize),
    None,
    #[allow(dead_code)]
    Other(&'a str),
}

/// A running object script (M565): the compiled statements from
/// `firered_data::object_scripts`, a stack of `(label, statement)` frames —
/// `call` pushes, `return` pops, `end` stops the whole thing — and what the
/// script is waiting on. Interpreter ownership is explicit: Legacy retains
/// its existing waits; Native runs original while/native-predicate boundaries.
pub struct ScriptRun {
    pub(super) ram: mystery_gift_game::RamExecution,
    pub(super) engine:ScriptEngine,
    /// The object's own label (the entry point).
    pub label: String,
    /// The NPC being talked to (`faceplayer`, `VAR_LAST_TALKED`).
    pub(super) owner: Option<usize>,
    /// `(label, next statement)`; the last frame is where we are.
    pub(super) frames: Vec<(String, usize)>,
    /// The trainer of the last `trainerbattle*` statement — what the ROM keeps
    /// in `gTrainerBattleOpponent_A` and the rematch specials read (M566).
    pub(super) last_trainer: Option<String>,
    /// Symbolic localData[0] text pointer loaded by a received-item macro.
    pub(super) text_pointer: Option<String>,
    pub(super) wait: ScriptWait,
    /// Frames a `delay` / `waitse` still owes.
    pub(super) delay: u32,
}

/// What a script is blocked on. The ROM blocks a script on its own task list
/// (`ScriptContext`), the port on the same field state it already tracks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ScriptWait {
    None,
    /// Script_FadeOutMapMusic waits for its map-music task, not a fixed delay.
    MapMusic,
    /// waitmoncry polls IsCryFinished's ducking task each frame.
    Cry,
    /// PicboxWait polls Task_ScriptShowMonPic, then returns before bytecode.
    Picbox,
    /// A script-started warp resumes after the arrival fade.
    Warp,
    /// A message box is up: the script resumes when the player closes it.
    Box,
    /// The native waitmessage predicate returned; next callback creates task80.
    YesNoCreate,
    /// Task80 enabled the script after its input phase; resume next callback.
    YesNoAnswer,
    /// `waitmessage`: the box's printer is still running (M743).
    Printer,
    /// Raw field Task80 owns this Legacy script message.
    FieldPrinter,
    /// Shared YESNO Task80 resumes this actual Legacy caller.
    FieldYesNo,
    /// Named preflight/runtime error; no partial execution fallback.
    FieldTextFault,
    /// `special ShowEasyChatScreen`: the picker owns the field until the
    /// player saves or backs out (M742).
    EasyChat,
    /// EnterHallOfFame/DoCredits switched the main callback. Only their
    /// own warp/reset replaces this stopped field context.
    Ending,
    /// ShowDiploma's independent screen resumes its caller after dismissal.
    Diploma,
    EggHatch,
    /// Stopped by original waitstate; only the approach followup enables it.
    TrainerApproach,
    /// Task_TryFieldPoisonWhiteOut enables its caller only after all faint boxes.
    FieldPoison,
    /// Task_HandleDaycareLevelMenuInput owns the matching waitstate return.
    DaycareLevelMenu,
    /// A battle this script started (by trainer id).
    Battle(String),
    /// Native wait target, resolved at the command's VarGet/map operands.
    Movement { map: String, local_id: u16 },
    /// event_object_lock.c task latches each actor stopping independently.
    Freeze { selected: bool, player_stopped: bool, selected_stopped: bool },
    /// `waitfanfare` / `waitse` / `waitmoncry`: a short cue hold.
    Cue,
    /// `waitfieldeffect`: the effect's own task is still running.
    FieldEffect,
    /// `special DoSSAnneDepartureCutscene`: the ship's own departure task
    /// (M792).
    SsAnne,
    /// Original waitbuttonpress predicate (A/B edges, terminal field inputs).
    Button,
    /// `pokemart`: the shop menu owns the field until it closes (M574).
    Shop,
    /// Stopped context owned by the vertical/grid priority-80 menu task.
    Multichoice,
    /// field_specials.c ListMenu task8 owns the stopped caller's return.
    ListMenu,
    StudioInterface,
    DeoxysSlide,
    /// Task80 has resolved the list; bytecode resumes next field callback.
    MultichoiceAnswer,
    /// `waitstate`: a `special`'s overlay owns the field (M576).
    Overlay,
    /// `waitdooranim`: the script's own door animation (M578).
    Door,
    /// `fadescreen`: the palette fade is still running
    /// (`SetupNativeScript(ctx, IsPaletteNotActive)` — the script resumes the
    /// frame the blend reaches its target, M761).
    Fade,
    /// `special ShakeScreen` / `AnimateElevator` (M580): the camera-shake task
    /// holds the script until its own last frame (`ScriptContext_Enable`
    /// in `Task_EndScreenShake`, src/field_specials.c:497-501).
    Shake,
}

impl ScriptWait {
    /// These waits are real ScriptContext_Stop states. Their task/return
    /// owner must explicitly enable the caller; they are not native
    /// predicates that RunScriptCommand may poll. Remaining Legacy UI waits
    /// are migrated as their actual return callbacks are connected.
    pub(super) fn context_stopped(&self) -> bool {
        matches!(self, Self::FieldYesNo | Self::Multichoice | Self::ListMenu | Self::TrainerApproach
            | Self::FieldPoison | Self::DaycareLevelMenu | Self::Ending)
    }
}

/// How many statements one frame may run before the port gives the frame back.
///
/// **This is a port-only safety valve, not a rule of the game**: the ROM's
/// `ScriptContext_RunScript` (src/script.c:82) keeps calling `RunScriptCommand`
/// until a command reports that it wants to wait, however many `setvar` /
/// `setflag` / `goto_if_*` that takes — so the *pacing* of every scene comes
/// from its explicit waits (`delay`, `waitmovement`, `msgbox`, `waitse`…), not
/// from a per-frame quota. The port had a quota of 4 until M585, which made
/// instant chains crawl and quietly frame-paced every scene; it now runs until
/// the script waits and only stops at this cap, which exists so a malformed
/// statement table cannot lock a frame up forever (a script this long would be
/// a bug in the extractor, and the run simply continues next frame).
pub(super) const SCRIPT_SANITY_CMDS: usize = 256;

/// The in-game trade scene's length and the frame its second caption starts
/// (M576): the port's own timing, pinned to the ROM's caption order — "…will
/// be sent to…" while the player's mon is alone, then "{OT} sent over …" and
/// "Take good care of …" once the partner's has arrived.
pub(super) const TRADE_SCENE_FRAMES: u16 = 260;

pub(super) const TRADE_PARTNER_AT: u16 = 120;
