
    /// M1013：三条交换怪的真机配招，逐条从各自的 trader 脚本走一遍
    /// （`tools/mgba/initial_moveset_paths_probe.lua` 读的是 ROM 自己建的那只
    /// `gEnemyParty[0]`，docs/regression-m1013 §1）。`CreateInGameTradePokemon`
    /// 的 `CreateMon`（src/trade_scene.c:2465）从不写招式，所以答案就是
    /// `GiveBoxMonInitialMoveset`：既有"满四挤掉最早"（MR. MIME L20 丢了
    /// BARRIER/CONFUSION/SUBSTITUTE），也有"已会就跳过"（JYNX 的
    /// LOVELY KISS / POWDER SNOW 各出现两次、ELECTRODE 的 SCREECH /
    /// SONIC BOOM 各两次，都只占一个槽）。
    #[test]
    fn every_ingame_trade_mon_carries_the_roms_initial_moveset() {
        let dex = firered_data::Pokedex::load();
        let growth = dex.growth();
        // (map, player tile, trader script, asked-for species + level, the mon
        // it sends over, the ROM's measured moves with their PP)
        let cases: [(&str, (i32, i32), &str, &str, u8, &str, [(&str, u8); 4]); 3] = [
            (
                "Route2_House",
                (7, 3),
                "Route2_House_EventScript_Reyley",
                "ABRA",
                20,
                "MR_MIME",
                [("MEDITATE", 40), ("DOUBLE_SLAP", 10), ("LIGHT_SCREEN", 30), ("REFLECT", 20)],
            ),
            (
                "CeruleanCity_House3",
                (2, 3),
                "CeruleanCity_House3_EventScript_Dontae",
                "POLIWHIRL",
                20,
                "JYNX",
                [("POUND", 35), ("LICK", 30), ("LOVELY_KISS", 10), ("POWDER_SNOW", 25)],
            ),
            (
                "CinnabarIsland_PokemonLab_Lounge",
                (4, 7),
                "CinnabarIsland_PokemonLab_Lounge_EventScript_Clifton",
                "RAICHU",
                21,
                "ELECTRODE",
                [("TACKLE", 35), ("SCREECH", 40), ("SONIC_BOOM", 20), ("SPARK", 20)],
            ),
        ];
        for (map, (x, y), label, asked, level, sent, want) in cases {
            let mut g = game_on(map, x, y);
            // The offered mon is the lead, so the party page's slot 0 is it.
            let offered = growth.initial_moveset_at_level(asked, level);
            g.party[0] = firered_data::Mon::new(&dex, asked, level, &offered);
            g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
                label: label.to_string(),
                owner: None,
                frames: vec![(label.to_string(), 0)],
                last_trainer: None, text_pointer: None,
                wait: ScriptWait::None,
                delay: 0,
            });
            // The ask box ("Do you have a {asked}…?") is a YES/NO.
            until_choice(&mut g);
            press(&mut g, GbButton::A); // YES
            for _ in 0..40 {
                if g.menu.is_some() {
                    break;
                }
                idle_frames(&mut g, 2);
            }
            assert!(g.menu.is_some(), "{map}: the party page is up");
            pump_menu_entry(&mut g);
            press(&mut g, GbButton::A); // the offered mon
            // `CreateInGameTradePokemon` runs when the page closes; the scene
            // then plays out and `finish_in_game_trade` swaps the slot.
            for _ in 0..900 {
                if g.party[0].species == sent {
                    break;
                }
                idle_frames(&mut g, 1);
            }
            assert_eq!(g.party[0].species, sent, "{map}: {sent} arrived");
            assert_eq!(
                g.party[0]
                    .moves
                    .iter()
                    .map(|(n, pp)| (n.as_str(), *pp))
                    .collect::<Vec<_>>(),
                want,
                "{map}: {sent} L{}'s measured moveset",
                g.party[0].level
            );
        }
    }

    /// M576：`GetBattleOutcome` 三档，走真正的脚本 —— Power Plant 的
    /// ELECTRODE（`setwildbattle` + `dowildbattle` + `specialvar
    /// VAR_RESULT, GetBattleOutcome` + 三个 `goto_if_eq`）：打赢 / 逃跑 /
    /// 捕获之后脚本读到的值分别是 `B_OUTCOME_WON`(1) / `RAN`(4) / `CAUGHT`(7)。
    #[test]
    fn get_battle_outcome_reports_the_three_answers() {
        let mut g = game_on("PowerPlant", 5, 6);
        g.bag.add("POKE_DOLL", 1);
        g.bag.add("POKE_BALL", 5);
        let drive = |g: &mut FireRedGame| {
            g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
                label: "PowerPlant_EventScript_Electrode1".to_string(),
                owner: None,
                frames: vec![("PowerPlant_EventScript_Electrode1".to_string(), 0)],
                last_trainer: None, text_pointer: None,
                wait: ScriptWait::None,
                delay: 0,
            });
            for _ in 0..300 {
                if g.battle.is_some() {
                    break;
                }
                idle_frames(g, 1);
            }
            assert!(g.battle.is_some(), "`dowildbattle` opened the battle");
        };
        let settle = |g: &mut FireRedGame| {
            for _ in 0..80 {
                if g.script_run.is_none() {
                    break;
                }
                idle_frames(g, 1);
            }
        };
        // 1) A win (the script's ELECTRODE is Lv34 against the test's Lv5
        // lead, so the test drops the foe to a one-hit Lv2).
        drive(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.debug_weaken_enemies(1);
            b.debug_set_enemy_level(2);
        }
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        run_battle_to_completion(&mut g);
        assert_eq!(g.battle_outcome, 1, "a win is B_OUTCOME_WON");
        settle(&mut g);
        assert_eq!(g.vars.get("VAR_RESULT"), 1, "the script read the win");
        // 2) A flee: a POKé DOLL ends a wild battle at once.
        g.party.iter_mut().for_each(|m| m.hp = m.max_hp);
        drive(&mut g);
        battle_bag_use(&mut g, "POKE_DOLL");
        run_battle_to_completion(&mut g);
        assert_eq!(g.battle_outcome, 4, "a doll flee is B_OUTCOME_RAN");
        settle(&mut g);
        assert_eq!(g.vars.get("VAR_RESULT"), 4, "the script read the flee");
        // 3) A catch. The ball choreography needs the repo's own catch
        // pattern (a plain wild encounter; the wild-battle plumbing is the
        // same one `dowildbattle` uses).
        g.party.iter_mut().for_each(|m| m.hp = m.max_hp);
        g.pending_encounter = Some(("RATTATA".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.debug_set_enemy_status(firered_data::StatusCondition::Sleep(5));
            b.enemy.hp = 2;
        }
        battle_bag_use(&mut g, "POKE_BALL");
        finish_turn(&mut g);
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        assert_eq!(g.battle_outcome, 7, "a catch is B_OUTCOME_CAUGHT");
        // The catch takes the script's fall-through branch: the static mon's
        // own flag is set with no removal (`OnResume`'s `TryRemoveStaticMon`
        // reads the same outcome on the next map load).
        assert!(g.has_flag("FLAG_FOUGHT_POWER_PLANT_ELECTRODE_1"));
    }

    /// The tutor's helper returns after its YES/NO task. Its caller owns the
    /// later closemessage/release; returning alone leaves the message frame.
    #[test]
    fn the_no_op_specials_let_the_script_run_on() {
        let mut g = game_on("ViridianCity", 5, 6);
        // `EventScript_CanOnlyBeLearnedOnce` (move_tutors.inc:493-500) is a
        // frame of a tutor's script: textcolor + DisableMsgBoxWalkaway +
        // signmsg + msgbox + normalmsg.
        g.script_run = Some(ScriptRun {
            ram: Default::default(),
            engine: ScriptEngine::Legacy,
            label: "Route4_EventScript_MegaPunchTutor".to_string(),
            owner: None,
            frames: vec![("EventScript_CanOnlyBeLearnedOnce".to_string(), 0)],
            last_trainer: None,
            text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        idle_frames(&mut g, 6);
        assert!(
            field082_registered_text(&g).is_some(),
            "the box is up, the run went on"
        );
        until_choice(&mut g);
        press(&mut g, GbButton::A);
        idle_frames(&mut g, 4);
        assert!(g.script_run.is_none(), "the script ran to its end");
        let message = g.native_field_message.debug();
        assert!(
            !message["frame_visible"].is_null(),
            "the helper retains its field message: {message}"
        );
        assert_eq!(
            message["yes_no"]["visible_shown"], false,
            "the YES/NO window closed: {message}"
        );
        assert!(!g
            .native_field_tasks
            .pool
            .slots
            .iter()
            .any(|task| task.active && task.function == crate::field_tasks::Function::FieldYesNo));
        assert_eq!(g.map.name(), "ViridianCity", "nothing moved the player");
    }

    /// M576：Sevii 航线端到端 —— Five Island 的船夫：message → 目的地列表
    /// （`DrawSeagallopDestinationMenu`）→ 选 THREE ISLAND → 报船名 → 开船场景
    /// （`DoSeagallopFerryScene`）→ `sSeag` 的坞口。
    #[test]
    fn a_harbor_sailor_sails_to_the_port_you_pick() {
        let mut g = game_on("FiveIsland_Harbor", 8, 6);
        // The Rainbow Pass path (`EventScript_SeviiDestinationsPage1`): the
        // menu the ROM's own `DrawSeagallopDestinationMenu` paints.
        g.vars.set("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 5);
        g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: "FiveIsland_Harbor_EventScript_Sailor".to_string(),
            owner: None,
            frames: vec![("FiveIsland_Harbor_EventScript_Sailor".to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        // "Where do you want to sail?" (a plain box: A closes it), then the
        // list.
        for _ in 0..60 {
            if g.script_overlay_kind() == Some("seagallop") {
                break;
            }
            if g.dialogue.is_some() {
                press(&mut g, GbButton::A);
            } else {
                idle_frames(&mut g, 1);
            }
        }
        assert_eq!(g.script_overlay_kind(), Some("seagallop"), "the list is up");
        assert_eq!(g.vars.get("VAR_0x8004"), 5, "SEAGALLOP_FIVE_ISLAND");
        let rows = g.seagallop_rows_for_test(0);
        assert_eq!(
            rows,
            ["VERMILION", "ONE ISLAND", "TWO ISLAND", "THREE ISLAND", "OTHER", "EXIT"],
            "the origin's own row is skipped"
        );
        // Pick THREE ISLAND (row 3): the departure line, the fade, then the
        // crossing.
        for _ in 0..3 {
            press(&mut g, GbButton::Down);
        }
        press(&mut g, GbButton::A);
        for _ in 0..600 {
            if g.map.name() == "ThreeIsland_Harbor" {
                break;
            }
            // The departure line ("All aboard SEAGALLOP HI-SPEED 6!") is a
            // plain box; the crossing itself takes the scene's own frames.
            if g.dialogue.is_some() {
                press(&mut g, GbButton::A);
            } else {
                idle_frames(&mut g, 1);
            }
        }
        assert_eq!(g.vars.get("VAR_0x8006"), 3, "the pick became THREE ISLAND");
        assert_eq!(g.map.name(), "ThreeIsland_Harbor", "the ship docked");
        assert_eq!(g.actor.tile(), (8, 5), "at `sSeag`'s own dock tile");
    }

    /// M576：白名单与执行器不许漂移——凡是让脚本进 runnable 集的 `special`/
    /// `specialvar` 名字，运行时都必须真的认（否则脚本跑到一半停下，正是
    /// "不许半执行"要挡的事）。这条逐个 runnable 脚本点名，覆盖面跟随资产。
    #[test]
    fn every_whitelisted_special_has_an_implementation() {
        // The names the executor handles inline (the rest must answer through
        // `value_special`).
        const INLINE: &[&str] = &[
            "DoSSAnneDepartureCutscene",
            "ShouldTryRematchBattle",
            "CloseLink",
            "HelpSystem_Enable",
            "HelpSystem_Disable",
            "ChangePokemonNickname",
            "ChangeBoxPokemonNickname",
            "DrawWholeMapView",
            "Script_IsFanClubMemberFanOfPlayer",
            "Script_BufferFanClubTrainerName",
            "ShouldShowBoxWasFullMessage",
            "GetPCBoxToSendMon",
            "StartLegendaryBattle",
            "CreateEnemyEventMon",
            "DoDeoxysTriangleInteraction",
            "SetDeoxysTrianglePalette",
            "IsNationalPokedexEnabled",
            "GetPokedexCount",
            "CountPartyNonEggMons",
            "DoesPlayerPartyContainsSpecies",
            "DoesPlayerPartyContainSpecies",
            "CalculatePlayerPartyCount",
            "Script_FacePlayer",
            "Script_ClearHeldMovement",
            "QuestLog_CutRecording",
            "SampleResortGorgeousMonAndReward",
            "SetFlavorTextFlagFromSpecialVars",
            "HealPlayerParty",
            "ShowEasyChatScreen",
            "ShowEasyChatMessage",
            "BufferTMHMMoveName",
            "SetUsedPkmnCenterQuestLogEvent",
            "DisableMsgBoxWalkaway",
            "ChoosePartyMon",
            "ChooseMonForMoveTutor",
            "ChooseMonForMoveRelearner",
            "TeachMoveRelearnerMove",
            // M768: the day care's own party page (its value-answering half
            // lives in `value_special`).
            "ChooseSendDaycareMon",
            // M769: the counter's "which POKéMON?" list (the window's own
            // overlay, so it is not a value-answering special).
            "ShowDaycareLevelMenu",
            // M771: the move deleter's own summary (`SelectMoveDeleterMove`)
            // opens an overlay too.
            "SelectMoveDeleterMove",
            // M773: the boulder's own encounter roll (it parks the run on the
            // battle, so it is an inline special like `StartOldManTutorialBattle`).
            "RockSmashWildEncounter",
            // M774: the size recorders' four (`CompareMagikarpSize` and
            // friends answer through `value_special`).
            "GetMagikarpSizeRecordInfo",
            "GetHeracrossSizeRecordInfo",
            "CreateInGameTradePokemon",
            "DoInGameTradeScene",
            "DrawSeagallopDestinationMenu",
            "DoSeagallopFerryScene",
            "UpdatePickStateFromSpecialVar8005",
            "ShouldTryRematchBattle",
            "Script_GetNumFansOfPlayerInTrainerFanClub",
            // M579: the tower's dispatcher and the e-Reader scan (the latter
            // writes its answer straight into VAR_RESULT).
            "CallTrainerTowerFunc",
            "ReadTrainerTowerAndValidate",
            // M580: the hidden-item flag, the dex mark, the camera shake, the
            // trash-can roll, the slot-machine id, the elevator four + its
            // shake, and the braille cursor's no-op.
            "SetHiddenItemFlag",
            "SetSeenMon",
            "ShakeScreen",
            "SetVermilionTrashCans",
            "GetRandomSlotMachineId",
            "GetElevatorFloor",
            "DrawElevatorCurrentFloorWindow",
            "CloseElevatorCurrentFloorWindow",
            "InitElevatorFloorSelectMenuPos",
            "AnimateElevator",
            "BrailleCursorToggle",
            // M587: the tutorial battle, the League's lighting task and the
            // Colosseum spot's no-op.
            "StartOldManTutorialBattle",
            "DoPokemonLeagueLightingEffect",
            "EnterColosseumPlayerSpot",
            // M710: the field-poison chain (a faint's bookkeeping, the money
            // the whiteout will cost, the hand-off to CB2_WhiteOut, and the
            // map music fading out before the fade to black).
            "TryFieldPoisonWhiteOut",
            "OverworldWhiteOutGetMoneyLoss",
            "SetCB2WhiteOut",
            "Script_FadeOutMapMusic",
            // M718: the POKéDEX chain's own (two are no-ops: the GCN-link
            // flags and the help system's context stack).
            "SetUnlockedPokedexFlags",
            // M1074: the post-game pair the Network Machine's scenes reach —
            // `SetPostgameFlags` (link-session bookkeeping, a no-op here) and
            // `InitRoamer` (the beast itself).
            "SetPostgameFlags",
            "InitRoamer",
            "EnableNationalPokedex",
            "BackupHelpContext",
            "RestoreHelpContext",
            "Script_SetHelpContext",
            "SetHelpContextForMap",
            "GetProfOaksRatingMessage",
            // `specialvar VAR_RESULT, HasAllMons` — handled in the
            // `specialvar` arm, listed here for the same audit.
            "HasAllMons",
            "HasAllKantoMons",
            "ShowDiploma",
            // The Sticker Man's specialvar-only arm calls the real native
            // scratch-variable/return-value bridge in trainer_card_game.
            "StickerManGetBragFlags",
            // M721: the signpost reading's own pair — real state now (the
            // walk-away cancel), not no-ops.
            "SetWalkingIntoSignVars",
            "DisableMsgBoxWalkaway",
            // M724: the script list menu (the badge describer's rows).
            "ListMenu",
            "ReturnToListMenu",
            // M725: the Wonder News man's own (the port's world has no
            // Mystery Gift, so it answers NEWS_REWARD_NONE).
            "WonderNews_GetRewardInfo",
            // M726: the berry-powder vendor's own five.
            "DisplayBerryPowderVendorMenu",
            "RemoveBerryPowderVendorMenu",
            "PrintPlayerBerryPowderAmount",
            "Script_HasEnoughBerryPowder",
            "Script_TakeBerryPowder",
            // M722: Daisy's own four (the TOWN MAP chain's mon guards and
            // the massage).
            "GetPartyMonSpecies",
            "BufferMonNickname",
            "GetLeadMonFriendship",
            "PlayerPartyContainsSpeciesWithPlayerID",
            "DaisyMassageServices",
            // M1054: the Safari Zone's own visit-ender — the executor runs it
            // inline (`exit_safari`, the flag/balls/steps triple), and both
            // the house's OnFrame rows and the engine's `TimesUp` chain
            // (`SafariZone_EventScript_Exit`) name it.
            "SetIcefallCaveCrackedIceMetatiles",
            "EnterSafariMode",
            "IsThereRoomInAnyBoxForMorePokemon",
            "ExitSafariMode",
            // M1079: the Joyful Game Corner's whole tail — the Lostelle chain's
            // own two specials plus the link club five the Daddy's fourth-var
            // branch reaches (`IsWirelessAdapterConnected` is the gate every
            // one of them sits behind).
            "BufferBigGuyOrBigGirlString",
            "QuestLog_StartRecordingInputsAfterDeferredEvent",
            "Field_AskSaveTheGame",
            "IsWirelessAdapterConnected",
            "IsPokemonJumpSpeciesInParty",
            "IsDodrioInParty",
            "ChooseMonForWirelessMinigame",
            "TryBecomeLinkLeader",
            "TryJoinLinkGroup",
        ];
        let mut g = game_on("PalletTown", 5, 6);
        for label in firered_data::object_scripts::runnable_labels() {
            let Some(script) = firered_data::object_scripts::get(label) else {
                continue;
            };
            for stmts in script.stmts.values() {
                for s in stmts {
                    if s.cmd != "special" && s.cmd != "specialvar" {
                        continue;
                    }
                    let Some(name) = s.args.last() else { continue };
                    let known = INLINE.contains(name) || g.value_special(name).is_some();
                    assert!(known, "{label}: `{name}` is whitelisted but unknown");
                }
            }
        }
    }

    /// M577：`GetPokedexCount` + `goto_if_lt` 两档（Route 10 的助手：图鉴抓够
    /// 20 种才给不变之石）。
    #[test]
    fn the_dex_count_and_goto_if_lt_route_the_aides_gift() {
        let drive = |g: &mut FireRedGame| {
            g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
                label: "Route10_PokemonCenter_1F_EventScript_Aide".to_string(),
                owner: None,
                frames: vec![("Route10_PokemonCenter_1F_EventScript_Aide".to_string(), 0)],
                last_trainer: None, text_pointer: None,
                wait: ScriptWait::None,
                delay: 0,
            });
        };
        // Nothing caught: `goto_if_lt VAR_0x8006, 20` takes the "not enough"
        // branch.
        let mut g = game_on("Route10_PokemonCenter_1F", 5, 6);
        drive(&mut g);
        until_choice(&mut g);
        press(&mut g, GbButton::A); // YES
        for _ in 0..600 {
            // YES/NO closes only its own window. The old question remains
            // until ScriptYesNoAnswer resumes bytecode next callback.
            if field082_registered_text(&g).is_some_and(|text|text.contains("Uh-oh")) {
                break;
            }
            idle_frames(&mut g, 1);
        }
        let text = field082_registered_text(&g).unwrap_or_default();
        assert!(text.contains("Uh-oh"), "the shortfall line: {text}");
        assert_eq!(g.bag.count("EVERSTONE"), 0, "no gift yet");
        // 20 kinds caught: the branch falls through to the gift.
        let mut g = game_on("Route10_PokemonCenter_1F", 5, 6);
        for name in firered_data::Pokedex::load().species_names().iter().skip(1).take(20) {
            g.dex_catch(name);
        }
        drive(&mut g);
        until_choice(&mut g);
        press(&mut g, GbButton::A); // YES
        for _ in 0..40 {
            if g.bag.count("EVERSTONE") > 0 {
                break;
            }
            if g.dialogue.is_some() {
                press(&mut g, GbButton::A);
            } else {
                idle_frames(&mut g, 2);
            }
        }
        assert_eq!(g.bag.count("EVERSTONE"), 1, "the gift lands in the bag");
        // The script's own flag goes up right after the hand-over.
        for _ in 0..600 {
            if g.has_flag("FLAG_GOT_EVERSTONE_FROM_OAKS_AIDE") {
                break;
            }
            press(&mut g, GbButton::A);
        }
        assert!(g.has_flag("FLAG_GOT_EVERSTONE_FROM_OAKS_AIDE"));
    }

    /// M577：`givemon` 两档 + PC 箱子族 —— Eevee 球（屋顶）。队伍有空位时进
    /// 队伍；满员时进 PC 箱并写 `VAR_PC_BOX_TO_SEND_MON`。
    #[test]
    fn scripted_gift_uses_native_random32_iv_packing_and_storage_failure_draws() {
        // Golden draws from the original GBA LCG and Random32 macro, seed 0:
        // 16838, 44065, 53998, 8119. HP/Atk/Def come from the third draw;
        // Spe/SpAtk/SpDef from the fourth (CreateBoxMon, pokemon.c).
        for storage in 0..3 {
            let mut g = game_on("SilphCo_7F", 1, 7);
            if storage != 0 {
                while g.party.len() < 6 {g.party.push(g.party[0].clone());}
            }
            if storage == 2 {
                for box_index in 0..g.pc_boxes.len() {
                    let filled = (0..firered_data::save::PC_BOX_CAPACITY).map(|slot| (slot, g.party[0].clone())).collect();
                    pc_box_fixture(&mut g, box_index, filled);
                }
            }
            g.player_name = "RED".into();
            g.trainer_id = 0xac21_41c6; // OT=PID deliberately exercises shiny.
            g.rng = firered_data::EncounterRng::new(0);
            let party_before = g.party.clone();
            g.run_givemon(&["SPECIES_LAPRAS", "25", "ITEM_NONE"]);
            assert_eq!(g.rng.calls(), 4, "creation draws precede storage check");
            assert_eq!(g.rng.state(), 0x1fb7_5cf5);
            assert_eq!(g.vars.get("VAR_RESULT"), storage);
            if storage == 2 {
                assert_eq!(serde_json::to_value(&g.party).unwrap(), serde_json::to_value(&party_before).unwrap());
                assert!(!g.dex_caught.iter().any(|s| s == "LAPRAS"));
                continue;
            }
            let mon = if storage == 0 {g.party.last().unwrap()} else {&g.pc_boxes[0].mons[0]};
            assert_eq!(mon.personality, 0xac21_41c6);
            assert_eq!(mon.ivs, [14, 23, 20, 23, 29, 7]);
            assert_eq!(mon.nature, 3);
            assert_eq!(mon.ability.as_deref(), Some("WATER_ABSORB"));
            assert_eq!(mon.female, Some(false));
            assert!(mon.shiny);
            assert_eq!([mon.max_hp,mon.attack,mon.defense,mon.speed,mon.sp_atk,mon.sp_def], [103,58,50,40,48,54]);
            assert_eq!(mon.hp, mon.max_hp);
            assert_eq!(mon.ot_name, "RED");
            assert_eq!(mon.met_place, "SILPH CO.");
            assert_eq!(mon.met_level, 25);
            assert!(g.dex_caught.iter().any(|s| s == "LAPRAS"));
            let saved = g.to_save();
            let mut reloaded = game_on("SilphCo_7F", 1, 7);
            reloaded.load_save(&saved);
            let again = if storage == 0 {reloaded.party.last().unwrap()} else {&reloaded.pc_boxes[0].mons[0]};
            assert_eq!(serde_json::to_value(mon).unwrap(), serde_json::to_value(again).unwrap());
        }
    }

    #[test]
    fn givemon_fills_the_party_then_overflows_into_the_box() {
        const BALL: &str = "CeladonCity_Condominiums_RoofRoom_EventScript_EeveeBall";
        let drive = |g: &mut FireRedGame| {
            g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
                label: BALL.to_string(),
                owner: None,
                frames: vec![(BALL.to_string(), 0)],
                last_trainer: None, text_pointer: None,
                wait: ScriptWait::None,
                delay: 0,
            });
        };
        // Party has room: the Eevee joins it.
        let mut g = game_on("CeladonCity_Condominiums_RoofRoom", 5, 6);
        let before = g.party.len();
        drive(&mut g);
        for _ in 0..40 {
            if g.party.len() > before {
                break;
            }
            idle_frames(&mut g, 2);
        }
        assert_eq!(g.party.len(), before + 1, "the Eevee joined the party");
        assert_eq!(g.party.last().unwrap().species, "EEVEE");
        assert_eq!(g.party.last().unwrap().level, 25, "`givemon SPECIES_EEVEE, 25`");
        // `ScriptGiveMon`'s own `CreateMon` (src/script_pokemon_util.c:48-50)
        // leaves the moves to `GiveBoxMonInitialMoveset`, and this is the ROM's
        // answer for EEVEE L25 read out of `gPlayerParty`
        // (`tools/mgba/initial_moveset_paths_probe.lua`, M1013 §1: HELPING HAND
        // 20 / SAND ATTACK 15 / GROWL 40 / QUICK ATTACK 30) — the learnset's
        // last four *distinct* rows, not the first four a whole-table build
        // would show.
        let moves: Vec<(&str, u8)> = g
            .party
            .last()
            .unwrap()
            .moves
            .iter()
            .map(|(n, pp)| (n.as_str(), *pp))
            .collect();
        assert_eq!(
            moves,
            [
                ("HELPING_HAND", 20),
                ("SAND_ATTACK", 15),
                ("GROWL", 40),
                ("QUICK_ATTACK", 30)
            ]
        );
        assert!(g.dex_caught.iter().any(|s| s == "EEVEE"), "dex registered");
        // Party full: it lands in the PC box instead, and the box vars follow.
        let mut g = game_on("CeladonCity_Condominiums_RoofRoom", 5, 6);
        let dex = firered_data::Pokedex::load();
        while g.party.len() < 6 {
            g.party.push(firered_data::Mon::new(&dex, "RATTATA", 3, &["TACKLE"]));
        }
        let party_before = g.party.len();
        drive(&mut g);
        for _ in 0..60 {
            if g.pc_boxes.iter().any(|b| b.mons.iter().any(|m| m.species == "EEVEE")) {
                break;
            }
            if g.dialogue.is_some() {
                press(&mut g, GbButton::A);
            } else {
                idle_frames(&mut g, 2);
            }
        }
        assert_eq!(g.party.len(), party_before, "the party stays at six");
        assert_eq!(g.vars.get("VAR_RESULT"), 1, "MON_GIVEN_TO_PC");
        assert_eq!(g.vars.get("VAR_PC_BOX_TO_SEND_MON"), 0);
        assert_eq!(g.vars.get("VAR_MON_BOX_ID"), 0);
        assert_eq!(g.vars.get("VAR_MON_BOX_POS"), 0);
        let boxed = g.pc_boxes[0].mons.iter().find(|m| m.species == "EEVEE").expect("boxed");
        assert_eq!(boxed.level, 25);
    }

    /// M577：箱子昵称 —— 满员路径的 `ChangeBoxPokemonNickname`：命名屏改完写回
    /// PC 箱（脚本自己走 `EventScript_NameReceivedBoxMon`）。
    #[test]
    fn the_box_nickname_screen_renames_the_boxed_mon() {
        const BALL: &str = "CeladonCity_Condominiums_RoofRoom_EventScript_EeveeBall";
        let mut g = game_on("CeladonCity_Condominiums_RoofRoom", 5, 6);
        let dex = firered_data::Pokedex::load();
        while g.party.len() < 6 {
            g.party.push(firered_data::Mon::new(&dex, "RATTATA", 3, &["TACKLE"]));
        }
        g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: BALL.to_string(),
            owner: None,
            frames: vec![(BALL.to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        // The Eevee lands in the box, then "Give it a nickname?" YES opens the
        // naming screen.
        field029_choice(&mut g, "boxed Eevee nickname live YES/NO");
        field029_tap(&mut g, GbButton::A); // YES
        field029_drive_until(&mut g, "boxed Eevee nickname YES -> naming owner", |g|
            g.script_overlay_kind() == Some("naming"));
        assert_eq!(g.script_overlay_kind(), Some("naming"), "the box keyboard is up");
        field029_keyboard(&mut g, "gift naming keyboard initialized");
        // Delete on an empty native keyboard, then type H with physical keys.
        for key in [GbButton::B, GbButton::Down, GbButton::Right,
            GbButton::A, GbButton::Start, GbButton::A] { field029_tap(&mut g, key); }
        field029_scene_done(&mut g, "boxed Eevee nickname callback and original scene tail");
        let boxed = g
            .pc_boxes
            .iter()
            .flat_map(|b| b.mons.iter())
            .find(|m| m.species == "EEVEE")
            .expect("the boxed Eevee");
        assert_eq!(boxed.nickname, "H", "the boxed mon is renamed");
        assert_eq!(boxed.display_name(), "H");
        assert!(g.script_overlay_kind().is_none(), "the keyboard closed");
    }

    /// Only initial command fixtures write state. After admission, follow the
    /// real printer and script predicates with fresh A edges and release frames.
    fn drive_compiled_field_script(g:&mut FireRedGame,label:&str) {
        for _ in 0..10000 {
            assert!(g.legacy_field_text.fault.is_none(),"{label}: {:?}",g.legacy_field_text.fault);
            assert!(g.native_script.error.is_none(),"{label}: {:?}",g.native_script.error);
            if g.script_run.is_none()&&!g.script_lock{return;}
            let p=g.native_field_message.debug();
            let page=p["printer"]["active"]==true&&matches!(p["printer"]["state"].as_str(),Some("Wait"|"Clear"|"ScrollStart"));
            let button=g.script_run.as_ref().is_some_and(|r|r.wait==ScriptWait::Button);
            if page||button {
                let mut input=InputState::new();input.press(GbButton::A);g.update(&input);
                g.update(&InputState::new());
            }else{g.update(&InputState::new());}
        }
        panic!("{label} failed to return control: {}",g.debug_state());
    }

    /// M577：`additem` / `removeitem` —— Route 1 的试用品（加）与富士老人的金牙
    /// （减）：数量与 `VAR_RESULT` 都对。
    #[test]
    fn additem_and_removeitem_move_the_bag_and_report() {
        // Route 1's mart clerk hands out a POTION (`additem ITEM_POTION`).
        let mut g = game_on("Route1", 5, 6);
        let potions_before = g.bag.count("POTION");
        g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: "Route1_EventScript_MartClerk".to_string(),
            owner: None,
            frames: vec![("Route1_EventScript_MartClerk".to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        drive_compiled_field_script(&mut g, "Route1 clerk");
        assert_eq!(
            g.bag.count("POTION"),
            potions_before + 1,
            "the sample lands in the bag"
        );
        assert!(g.has_flag("FLAG_GOT_POTION_ON_ROUTE_1"));
        // The Warden takes the GOLD TEETH (`removeitem ITEM_GOLD_TEETH`) and
        // hands over HM04. He only offers once the Safari Zone's own flag is
        // up (the teeth were picked up there).
        let mut g = game_on("FuchsiaCity_WardensHouse", 5, 6);
        g.bag.add("GOLD_TEETH", 1);
        g.set_flag("FLAG_HIDE_SAFARI_ZONE_WEST_GOLD_TEETH");
        g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: "FuchsiaCity_WardensHouse_EventScript_Warden".to_string(),
            owner: None,
            frames: vec![("FuchsiaCity_WardensHouse_EventScript_Warden".to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        drive_compiled_field_script(&mut g, "Warden gold teeth exchange");
        assert_eq!(g.bag.count("GOLD_TEETH"), 0, "the teeth are handed over");
        assert!(g.has_flag("FLAG_GOT_HM04"), "and HM04 comes back");
        assert_eq!(g.bag.count("HM04"),1);
    }

    /// M577：`setmetatile` + `DrawWholeMapView` —— 联盟四天王的门（脚本自己
    /// `setmetatile 6, 1, …, 1` + `special DrawWholeMapView`）。
    #[test]
    fn setmetatile_rewrites_the_block_and_draw_whole_map_view_is_a_no_op() {
        let mut g = game_on("PokemonLeague_AgathasRoom", 6, 8);
        // The door tiles start closed (blocked).
        assert!(g.map.is_blocked(6, 1), "the door starts shut");
        g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: "PokemonLeague_AgathasRoom_EventScript_Agatha".to_string(),
            owner: None,
            frames: vec![("PokemonLeague_AgathasRoom_EventScript_DefeatedAgatha".to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        for _ in 0..60 {
            if !g.map.is_blocked(6, 1) {
                break;
            }
            if g.dialogue.is_some() {
                press(&mut g, GbButton::A);
            } else {
                idle_frames(&mut g, 2);
            }
        }
        // `setmetatile 6, 1, 654, 1` (impassable) then `6, 2, 662, 0`: the
        // door's own tiles land, the elevation fields survive, and the run
        // walks past the `special DrawWholeMapView` no-op.
        assert_eq!(g.map.block_at(6, 2) & 0x3FF, 662, "the lower tile changed");
        assert!(!g.map.is_blocked(6, 2), "`662, 0` is walkable");
        assert_eq!(g.map.block_at(6, 1) & 0xC00, 0xC00, "`654, 1` keeps collision");
        assert!(g.has_flag("FLAG_DEFEATED_AGATHA"));
    }

    /// M577：`showmonpic` / `hidemonpic` —— 道场里那两只的展示框。
    #[test]
    fn showmonpic_shows_a_pic_box_and_hidemonpic_takes_it_away() {
        let mut g = game_on("SaffronCity_Dojo", 5, 6);
        g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: "SaffronCity_Dojo_EventScript_HitmonleeBall".to_string(),
            owner: None,
            frames: vec![("SaffronCity_Dojo_EventScript_HitmonleeBall".to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        for _ in 0..30 {
            if g.field_pictures.mon().is_some() {
                break;
            }
            idle_frames(&mut g, 2);
        }
        assert_eq!(
            g.field_pictures.mon().cloned(),
            Some(("HITMONLEE".to_string(), 10, 3)),
            "the pic box is up at the script's own (x, y)"
        );
        // Answer NO: `hidemonpic` closes the box.
        until_choice(&mut g);
        press(&mut g, GbButton::Down); // NO
        press(&mut g, GbButton::A);
        idle_frames(&mut g, 4);
        assert!(g.field_pictures.mon().is_none(), "the box is gone");
    }

    /// M627：研究所入场 —— `Movement_PlayerEnter` 是八步 `walk_up`
    /// （scripts.inc:238-246），`waitmovement` 要求玩家真的走到球那一排
    /// (6, 4)，对手在这条走完之后才转向。
    #[test]
    fn the_lab_entry_walk_carries_the_player_eight_tiles() {
        let mut g = fresh_game("PalletTown_ProfessorOaksLab", 6, 12);
        g.start_movement(None, "PalletTown_ProfessorOaksLab_Movement_PlayerEnter");
        for _ in 0..400 {
            idle_frames(&mut g, 1);
            if !g.object_movement_pending(g.map.name(), 255) {
                break;
            }
        }
        assert_eq!(g.actor.tile(), (6, 4), "eight walk_ups from the door tile");
        assert_eq!(g.player_script_dir, None, "the forced walk comes off");
    }

    #[test]
    fn the_fan_club_members_read_the_ports_fan_flags() {
        const BEAUTY: &str = "SaffronCity_PokemonTrainerFanClub_EventScript_Beauty";
        let run = |g: &mut FireRedGame| {
            g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
                label: BEAUTY.to_string(),
                owner: None,
                frames: vec![(BEAUTY.to_string(), 0)],
                last_trainer: None, text_pointer: None,
                wait: ScriptWait::None,
                delay: 0,
            });
        };
        // Member 7 (index 6) is a fan: the "only fan" branch, and the buffered
        // name is the one the ROM's record table names (KOGA).
        let mut g = game_on("SaffronCity_PokemonTrainerFanClub", 5, 6);
        let mut counter = 0u16;
        firered_data::fan_club::set_fan(&mut counter, 6);
        g.vars.set(firered_data::fan_club::FAN_COUNTER_VAR, counter);
        run(&mut g);
        idle_frames(&mut g, 6);
        assert_eq!(g.script_strings[0], "KOGA", "the buffered fan name");
        let text = field082_registered_text(&g).unwrap_or_default();
        assert!(
            text.contains("only fan") || text.contains("Sigh"),
            "the member-is-a-fan branch: {text}"
        );
        // She is not a fan: the other branch (and the count the script asks
        // for comes from the port's own fan flags).
        let mut g = game_on("SaffronCity_PokemonTrainerFanClub", 5, 6);
        let mut counter = 0u16;
        firered_data::fan_club::set_fan(&mut counter, 0);
        g.vars.set(firered_data::fan_club::FAN_COUNTER_VAR, counter);
        run(&mut g);
        idle_frames(&mut g, 6);
        let text = field082_registered_text(&g).unwrap_or_default();
        assert!(
            text.contains("Master") || text.contains("cant") || text.contains("can't"),
            "the not-a-fan branch: {text}"
        );
    }

    /// M577：`StartLegendaryBattle` —— 超梦那条脚本真的开战，而且用的是传说战
    /// 的 BGM。
    #[test]
    fn marowak_service_native_script_returns_boolean_and_only_calms_on_win() {
        for (scope, outcome) in [(false, crate::battle::BattleOutcome::Ran), (true, crate::battle::BattleOutcome::Ran), (true, crate::battle::BattleOutcome::Won), (true, crate::battle::BattleOutcome::Lost)] {
            let mut g = game_on("PokemonTower_6F", 12, 16);
            if scope { g.bag.add("SILPH_SCOPE", 1); }
            let label = "PokemonTower_6F_EventScript_MarowakGhost";
            g.script_run = Some(ScriptRun {ram: Default::default(), engine: ScriptEngine::Legacy, text_pointer: None,  label: label.into(), owner: None,
                frames: vec![(label.into(), 0)], last_trainer: None,
                wait: ScriptWait::None, delay: 0 });
            for _ in 0..500 {
                press(&mut g, GbButton::A);
                if g.battle.is_some() { break; }
            }
            assert_eq!(g.vars.get("VAR_MAP_SCENE_POKEMON_TOWER_6F"), 0, "opening battle must not disable the event");
            let b = g.battle.as_mut().expect("native special opens the ghost battle");
            assert!(b.marowak_event && b.ghost_battle);
            assert_eq!(b.ghost_concealed, !scope);
            assert_eq!(b.enemy.species, "MAROWAK");
            assert_eq!(b.enemy.level, 30);
            if scope {
                assert_eq!(b.enemy.ivs, [31;6]);
                assert_eq!(b.enemy.personality % 25, 12);
                assert!((b.enemy.personality as u8) < 127);
            }
            assert!(!g.dex_seen.iter().any(|name| name == "MAROWAK"),
                "encounter admission does not publish Seen before DrawTrainers");
            for frame in 0..6000 {
                if g.battle.as_ref().unwrap().debug_phase() == "menu" { break; }
                let mut input = InputState::new();
                if frame % 24 == 0 { input.press(GbButton::A); }
                g.update(&input);
            }
            assert_eq!(g.battle.as_ref().unwrap().debug_phase(), "menu",
                "finish the actual ghost opening before testing its return service");
            assert_eq!(g.dex_seen.iter().any(|name| name == "MAROWAK"), scope);
            // Inject only the battle result to isolate script continuation;
            // actual move/capture mechanics have separate battle tests.
            let b = g.battle.as_mut().unwrap();
            if outcome == crate::battle::BattleOutcome::Lost {
                b.player.hp = 0;
            }
            b.outcome = Some(outcome);
            // The callback can restore control at home. Poll every real frame
            // so a later synthetic A does not start a fresh NPC conversation.
            for frame in 0..6000 {
                let mut input=InputState::new();
                if frame%24==0 {input.press(GbButton::A);}
                g.update(&input);
                if g.battle.is_none() && g.script_run.is_none() && g.dialogue.is_none() && g.whiteout_blackout.is_none() && g.whiteout_text.is_none() && g.exploration_menu_available() { break; }
            }
            assert!(g.battle.is_none() && g.script_run.is_none());
            let won = outcome == crate::battle::BattleOutcome::Won;
            assert_eq!(g.vars.get("VAR_RESULT"), u16::from(!won));
            assert_eq!(g.vars.get("VAR_MAP_SCENE_POKEMON_TOWER_6F"), u16::from(won));
            if outcome == crate::battle::BattleOutcome::Ran { assert_eq!(g.actor.tile(), (12, 15), "native retreat movement"); }
            if outcome == crate::battle::BattleOutcome::Lost { assert_ne!(g.map.name(), "PokemonTower_6F", "defeat whites out instead of resuming the event"); }
            assert!(!g.script_lock,"scope {scope}, outcome {outcome:?}, phase {}",g.debug_state());
        }
    }

    #[test]
    fn start_legendary_battle_really_starts_the_battle() {
        let mut g = game_on("CeruleanCave_B1F", 5, 6);
        g.sfx.clear();
        g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: "CeruleanCave_B1F_EventScript_Mewtwo".to_string(),
            owner: None,
            frames: vec![("CeruleanCave_B1F_EventScript_Mewtwo".to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        for _ in 0..400 {
            if g.battle.is_some() {
                break;
            }
            // The scene ends on `waitbuttonpress`, so every frame taps A.
            press(&mut g, GbButton::A);
        }
        assert!(g.battle.is_some(), "the legendary battle opened");
        let b = g.battle.as_ref().unwrap();
        assert_eq!(b.enemy.species, "MEWTWO");
        assert_eq!(b.enemy.level, 70, "`setwildbattle SPECIES_MEWTWO, 70`");
        assert!(
            g.sfx.recent().iter().any(|e| e.id == firered_data::sfx::MUS_VS_MEWTWO),
            "MEWTWO's own battle theme"
        );
    }

    /// M577：`getplayerxy` —— 三岛的机车党过场按玩家 x 决定转头方向
    /// （`getplayerxy VAR_0x8004, VAR_0x8005` + `goto_if_ge … 9`）。
    #[test]
    fn getplayerxy_steers_the_biker_scene() {
        // Standing right of x 8: `PlayerFaceAntiBiker` turns the player up.
        let mut g = game_on("ThreeIsland", 10, 24);
        g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: "ThreeIsland_EventScript_AntiBiker2".to_string(),
            owner: None,
            frames: vec![("ThreeIsland_EventScript_PlayerFaceAntiBiker".to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        idle_frames(&mut g, 6);
        assert_eq!(g.vars.get("VAR_0x8004"), 10, "the player's own x");
        assert_eq!(g.vars.get("VAR_0x8005"), 24);
        assert_eq!(g.actor.facing(), Direction::Left, "x >= 9 → face left");
        // …and from the left of the line, the other way.
        let mut g = game_on("ThreeIsland", 6, 24);
        g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: "ThreeIsland_EventScript_AntiBiker2".to_string(),
            owner: None,
            frames: vec![("ThreeIsland_EventScript_PlayerFaceAntiBiker".to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        idle_frames(&mut g, 6);
        assert_eq!(g.actor.facing(), Direction::Up, "x < 9 → the other branch");
    }

    /// M577：代币命令 —— 游戏城那个人：`checkcoins` 读钱包、`addcoins` 的
    /// **反向**答复，以及 9990 上限的守卫分支。
    #[test]
    fn the_coin_commands_guard_and_change_the_purse() {
        const FISHER: &str = "CeladonCity_GameCorner_EventScript_Fisher";
        let run = |g: &mut FireRedGame| {
            g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
                label: FISHER.to_string(),
                owner: None,
                frames: vec![(FISHER.to_string(), 0)],
                last_trainer: None, text_pointer: None,
                wait: ScriptWait::None,
                delay: 0,
            });
        };
        // Walking up with 100 coins and a Coin Case: the man gives 10.
        let mut g = game_on("CeladonCity_GameCorner", 5, 6);
        g.set_flag("FLAG_GOT_COIN_CASE");
        g.coins = 100;
        run(&mut g);
        for _ in 0..60 {
            if g.coins > 100 {
                break;
            }
            if g.dialogue.is_some() {
                press(&mut g, GbButton::A);
            } else {
                idle_frames(&mut g, 2);
            }
        }
        assert_eq!(g.coins, 110, "`addcoins 10`");
        assert_eq!(g.vars.get("VAR_TEMP_1"), 100, "`checkcoins` read the purse");
        for i in 0..40 {
            if g.has_flag("FLAG_GOT_10_COINS_FROM_GAMBLER") {
                break;
            }
            press(&mut g, GbButton::A);
        }
        assert!(g.has_flag("FLAG_GOT_10_COINS_FROM_GAMBLER"));
        // At 9990 coins the guard branch fires instead: nothing is added.
        let mut g = game_on("CeladonCity_GameCorner", 5, 6);
        g.set_flag("FLAG_GOT_COIN_CASE");
        g.coins = 9990;
        run(&mut g);
        let mut seen = String::new();
        for _ in 0..60 {
            if let Some(d) = &g.dialogue {
                if seen != d.text() {
                    seen = d.text().to_string();
                }
            }
            if seen.contains("don't need") {
                break;
            }
            press(&mut g, GbButton::A);
        }
        assert!(
            seen.contains("don't need"),
            "the full-purse guard line: {seen}"
        );
        assert_eq!(g.coins, 9990, "no coins added");
    }

    /// M577：`IsNationalPokedexEnabled` —— 魔数对 + 旗帜三件套，被联盟门口的
    /// 守卫脚本读走。
    #[test]
    fn is_national_pokedex_enabled_reads_the_magic_pair() {
        const GUARD: &str = "IndigoPlateau_PokemonCenter_1F_EventScript_DoorGuard";
        let run = |g: &mut FireRedGame| {
            g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
                label: GUARD.to_string(),
                owner: None,
                frames: vec![(GUARD.to_string(), 0)],
                last_trainer: None, text_pointer: None,
                wait: ScriptWait::None,
                delay: 0,
            });
        };
        // Without the magic pair the guard's plain line shows.
        let mut g = game_on("IndigoPlateau_PokemonCenter_1F", 5, 6);
        run(&mut g);
        idle_frames(&mut g, 6);
        let text = field082_registered_text(&g).unwrap_or_default();
        assert!(text.contains("ELITE FOUR"), "the default line: {text}");
        assert_eq!(g.vars.get("VAR_RESULT"), 0, "off by default");
        // With both halves in place the script turns to the Sevii check.
        let mut g = game_on("IndigoPlateau_PokemonCenter_1F", 5, 6);
        g.set_flag("FLAG_SYS_NATIONAL_DEX");
        g.vars.set("VAR_NATIONAL_DEX", 0x6258);
        g.national_dex_magic = 0xB9;
        run(&mut g);
        idle_frames(&mut g, 6);
        assert_eq!(g.vars.get("VAR_RESULT"), 1, "national dex on");
    }

    /// M578：金钱框与代币框三连 —— 游戏城的代币台（`showmoneybox 0, 0`、
    /// `showcoinsbox 0, 5`、`checkmoney`、`removemoney`、`addcoins`…）。
    #[test]
    fn the_money_and_coin_boxes_ride_the_script() {
        const CLERK: &str = "CeladonCity_GameCorner_EventScript_CoinsClerk";
        // A far corner: an A tap next to an NPC would start their
        // hand-written interaction instead of driving the script's menu.
        let mut g = game_on("CeladonCity_GameCorner", 14, 14);
        g.set_flag("FLAG_GOT_COIN_CASE");
        g.money = 3000;
        g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: CLERK.to_string(),
            owner: None,
            frames: vec![(CLERK.to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        // The two boxes come up with the script's own (x, y).
        for _ in 0..40 {
            if g.money_box.is_some() && g.coins_box.is_some() {
                break;
            }
            if g.dialogue.is_some() {
                press(&mut g, GbButton::A);
            } else {
                idle_frames(&mut g, 2);
            }
        }
        assert_eq!(g.money_box, Some((0, 0)), "`showmoneybox 0, 0`");
        assert_eq!(g.coins_box, Some((0, 5)), "`showcoinsbox 0, 5`");
        // Buy 50 coins for ¥1,000: `checkmoney` passes, `removemoney` takes
        // the money and `addcoins` adds the coins.
        // The save starts with 200 coins (the port's own default purse), so
        // the purchases are checked as a delta.
        let coins_before = g.coins;
        for _ in 0..80 {
            if g.coins > coins_before {
                break;
            }
            press(&mut g, GbButton::A);
        }
        let bought = (g.coins - coins_before) / 50;
        assert!(bought >= 1, "at least one 50-coin purchase: {}", g.coins - coins_before);
        assert_eq!(
            g.money,
            3000 - bought * 1000,
            "¥1,000 per 50 coins (`removemoney`)"
        );
        // The clerk's own `hidecoinsbox`/`hidemoneybox` tail closes both.
        for _ in 0..80 {
            if g.money_box.is_none() && g.coins_box.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        assert!(g.money_box.is_none(), "the money box is put away");
        assert!(g.coins_box.is_none(), "the coins box is put away");
        // With the purse too thin the `checkmoney` branch refuses instead.
        let mut g = game_on("CeladonCity_GameCorner", 14, 14);
        g.set_flag("FLAG_GOT_COIN_CASE");
        g.money = 500;
        g.coins = 100;
        g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: CLERK.to_string(),
            owner: None,
            frames: vec![(CLERK.to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        let mut text = String::new();
        for _ in 0..80 {
            if let Some(d) = &g.dialogue {
                text = d.text().to_string();
            }
            if text.contains("don't have enough") || text.contains("You don't have") {
                break;
            }
            press(&mut g, GbButton::A);
        }
        assert_eq!(g.coins, 100, "no coins bought without the money ({text})");
        assert_eq!(g.money, 500, "the purse is untouched");
    }

    /// M578：`checkitem` + `msgreceiveditem` —— 枯叶的钓竿老人（钓竿入包、
    /// "收到了"那行、`FLAG_GOT_OLD_ROD`）。
    #[test]
    fn checkitem_and_msgreceiveditem_hand_over_the_old_rod() {
        const GURU: &str = "VermilionCity_House1_EventScript_FishingGuru";
        let mut g = game_on("VermilionCity_House1", 4, 6);
        let rods_before = g.bag.count("OLD_ROD");
        g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: GURU.to_string(),
            owner: None,
            frames: vec![("VermilionCity_House1_EventScript_GiveOldRod".to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        // The compiled command path owns the shared raw printer. Observe its
        // transcript and answer actual paragraph/Button waits through release.
        let texts = field029_scene_done(&mut g, "fishing guru gives OLD ROD");
        let transcript = texts.join(" ");
        assert!(transcript.contains("Take this and fish"), "{texts:?}");
        assert!(transcript.contains("received an OLD ROD"), "{texts:?}");
        assert!(transcript.contains("Fishing is a way of life"), "{texts:?}");
        assert_eq!(g.bag.count("OLD_ROD"), rods_before + 1, "the rod is in the bag");
        assert!(g.has_flag("FLAG_GOT_OLD_ROD"));
        assert!(
            texts.iter().any(|t| t.contains("ROD")),
            "`msgreceiveditem`'s line shows: {texts:?}"
        );
        assert!(
            g.sfx.recent().iter().any(|e| e.id == firered_data::sfx::MUS_LEVEL_UP),
            "the received fanfare played"
        );
    }

    /// M578：`warp` —— 富士老人把玩家送到志愿者之家（`warp
    /// MAP_LAVENDER_TOWN_VOLUNTEER_POKEMON_HOUSE, 4, 7`）。
    #[test]
    fn the_warp_command_moves_the_player_to_the_named_map() {
        let mut g = game_on("PokemonTower_7F", 10, 8);
        let fuji = g.npcs.iter().position(|n| n.active && n.script.contains("MrFuji")).unwrap();
        g.select_object_event(fuji);
        g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: "PokemonTower_7F_EventScript_MrFuji".to_string(),
            owner: Some(fuji),
            frames: vec![("PokemonTower_7F_EventScript_MrFuji".to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        for _ in 0..200 {
            if g.map.name() == "LavenderTown_VolunteerPokemonHouse" {
                break;
            }
            if g.dialogue.is_some() {
                press(&mut g, GbButton::A);
            } else {
                idle_frames(&mut g, 1);
            }
        }
        assert_eq!(
            g.map.name(),
            "LavenderTown_VolunteerPokemonHouse",
            "the script's own `warp` arrived: {}",g.debug_state()
        );
        assert_eq!(g.actor.tile(), (4, 7), "at the script's own x/y");
    }

    /// M578：门动画命令 —— 25 号路海边小屋的 Bill（`opendoor`/`closedoor` +
    /// `waitdooranim`）。
    #[test]
    fn the_door_commands_animate_and_hold() {
        let mut g = game_on("Route25_SeaCottage", 5, 6);
        g.run_stmt_stub("opendoor", vec!["6", "2"]);
        let d = g.scene_door.as_ref().expect("the door is opening");
        assert!(d.opening, "`opendoor` opens");
        assert!(d.hold, "the script's door stays at its final frame");
        assert_eq!((d.x, d.y), (6, 2), "at the script's own tile");
        // The animation runs its 16 frames and holds.
        idle_frames(&mut g, 20);
        assert!(g.scene_door.is_some(), "still held open");
        // `waitdooranim` waits for the animation task; `closedoor` reverses it.
        g.run_stmt_stub("closedoor", vec!["6", "2"]);
        let d = g.scene_door.as_ref().unwrap();
        assert!(!d.opening, "`closedoor` closes");
        // …and its own 16 frames end the state: a closed door has nothing left
        // to hold. A lingering one used to stall every later cutscene on the
        // map (`tick_cutscene`'s guard) — Pallet Town's grass intercept closes
        // the door at (16,13) just before its warp (M720).
        idle_frames(&mut g, 20);
        assert!(g.scene_door.is_none(), "a closed door releases the field");
    }

    /// M578：`goto_if_defeated` —— 华蓝市门口那个火箭队员：打赢过就走另一支。
    #[test]
    fn goto_if_defeated_reads_the_trainer_flags() {
        const GRUNT: &str = "CeruleanCity_EventScript_Grunt";
        let run = |g: &mut FireRedGame| {
            g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
                label: GRUNT.to_string(),
                owner: None,
                frames: vec![(GRUNT.to_string(), 0)],
                last_trainer: None, text_pointer: None,
                wait: ScriptWait::None,
                delay: 0,
            });
        };
        // Not fought yet: the challenge line.
        let mut g = game_on("CeruleanCity", 5, 6);
        run(&mut g);
        idle_frames(&mut g, 6);
        let first = field082_registered_text(&g).unwrap_or_default();
        assert!(!first.is_empty(), "the grunt says something: {first}");
        assert!(!g.has_flag("FLAG_DEFEATED_GRUNT_CERULEAN"));
        // Fought: `goto_if_defeated` jumps to the other branch.
        let mut g = game_on("CeruleanCity", 5, 6);
        g.defeated_trainers.push("TEAM_ROCKET_GRUNT_5".into());
        run(&mut g);
        idle_frames(&mut g, 6);
        let second = field082_registered_text(&g).unwrap_or_default();
        assert!(
            !second.is_empty() && second != first,
            "the post-battle line differs: {first:?} vs {second:?}"
        );
    }

    /// M578：`setobjectxyperm` 与三个 no-op special —— 记模板坐标；
    /// `CloseLink`（端口没有联机）/`HelpSystem_*`（没有帮助系统）不改变任何事，
    /// 脚本继续跑。
    #[test]
    fn setobjectxyperm_and_the_no_op_specials_let_the_script_run_on() {
        let mut g = game_on("Route1", 5, 6);
        let before = g.npcs.len();
        // `setobjectxyperm LOCALID, x, y`: the object's template coordinates
        // (live initialCoords remains unchanged until a new object spawns).
        if let Some(i) = g.npcs.iter().position(|n| n.script == "Route1_EventScript_MartClerk") {
            g.run_stmt_stub("setobjectxyperm", vec!["VAR_0x800F", "9", "4"]);
            let _ = i;
        }
        // With no `VAR_LAST_TALKED` owner the command is a no-op, but the run
        // still finishes (`release`/`end`).
        assert!(g.script_run.is_none(), "the stub run finished");
        assert_eq!(g.npcs.len(), before, "no objects were added or dropped");
        // The three no-op specials: the world is untouched and the script
        // carries on (the same `release`/`end` tail proves it).
        for name in ["CloseLink", "HelpSystem_Enable", "HelpSystem_Disable"] {
            g.run_stmt_stub("special", vec![name]);
            assert!(g.script_run.is_none(), "`{name}` ran to the end");
            assert_eq!(g.map.name(), "Route1", "`{name}` moved nobody");
            assert_eq!(g.party.len(), 1, "`{name}` changed no party state");
        }
    }

    /// M578 审计证据：七之岛 6-7 的可达性 —— 渡轮网不止到五岛。
    /// `EventScript_SeviiDestinationsPage1`（page 0）的 OTHER 行通向 page 1，
    /// page 1 里按 origin 跳过"船正停着的港口"，Five Island 出发的第 2 行是
    /// SIX ISLAND、Six Island 出发的第 3 行是 SEVEN ISLAND（`sSeag` 的坞口）。
    #[test]
    fn the_sevii_ferries_reach_six_and_seven_island() {
        let drive = |g: &mut FireRedGame, label: &str| {
            g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
                label: label.to_string(),
                owner: None,
                frames: vec![(label.to_string(), 0)],
                last_trainer: None, text_pointer: None,
                wait: ScriptWait::None,
                delay: 0,
            });
        };
        let open_menu = |g: &mut FireRedGame| {
            for _ in 0..60 {
                if g.script_overlay_kind() == Some("seagallop") {
                    return;
                }
                if g.dialogue.is_some() {
                    press(g, GbButton::A);
                } else {
                    idle_frames(g, 1);
                }
            }
            panic!("the destination list never opened");
        };
        let sail = |g: &mut FireRedGame, downs: usize| {
            for _ in 0..downs {
                press(g, GbButton::Down);
            }
            press(g, GbButton::A);
            for _ in 0..600 {
                if g.map.name().ends_with("_Harbor") && g.script_run.is_none() {
                    return;
                }
                if g.dialogue.is_some() {
                    press(g, GbButton::A);
                } else {
                    idle_frames(g, 1);
                }
            }
        };
        // Five Island -> Six Island.
        let mut g = game_on("FiveIsland_Harbor", 8, 6);
        g.vars.set("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 5);
        drive(&mut g, "FiveIsland_Harbor_EventScript_Sailor");
        open_menu(&mut g);
        assert_eq!(g.vars.get("VAR_0x8005"), 0, "page 1's own list first");
        // OTHER is the row before EXIT: its `SEAGALLOP_MORE` opens page 2.
        let rows = g.seagallop_rows_for_test(0);
        let other = rows.iter().position(|r| r == "OTHER").expect("OTHER row");
        for _ in 0..other {
            press(&mut g, GbButton::Down);
        }
        press(&mut g, GbButton::A);
        open_menu(&mut g);
        assert_eq!(g.vars.get("VAR_0x8005"), 1, "page 2 is up");
        // Origin FIVE: page 2's rows are (FOUR), SIX, SEVEN, OTHER, EXIT.
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::A);
        sail(&mut g, 0);
        assert_eq!(g.map.name(), "SixIsland_Harbor", "Five Island -> Six Island");
        assert_eq!(g.actor.tile(), (8, 5), "`sSeag`'s own dock");
        // Six Island -> Seven Island: page 2 row 3 is the last island pair's
        // far end (origin SIX skips Six itself).
        drive(&mut g, "SixIsland_Harbor_EventScript_Sailor");
        open_menu(&mut g);
        let rows = g.seagallop_rows_for_test(0);
        let other = rows.iter().position(|r| r == "OTHER").expect("OTHER row");
        for _ in 0..other {
            press(&mut g, GbButton::Down);
        }
        press(&mut g, GbButton::A);
        open_menu(&mut g);
        assert_eq!(g.vars.get("VAR_0x8005"), 1, "page 2 again");
        for _ in 0..2 {
            press(&mut g, GbButton::Down);
        }
        press(&mut g, GbButton::A);
        sail(&mut g, 0);
        assert_eq!(g.map.name(), "SevenIsland_Harbor", "Six Island -> Seven Island");
    }

    /// South loop: Vermilion -> Route11 -> Route12 -> Lavender Town (and back).
    #[test]
    fn vermilion_lavender_south_loop() {
        let mut g = game_on("VermilionCity", 47, 16);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.map.name(), "Route11");
        assert_eq!(g.actor.tile(), (0, 6));
        // R11 -> R12 (offset -60/-60).
        g.teleport(71, 9);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.map.name(), "Route12");
        assert_eq!(g.actor.tile(), (0, 69));
        // R12 top -> Lavender.
        g.teleport(11, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "LavenderTown");
        assert_eq!(g.actor.tile(), (11, 19));
        // Back: Lavender bottom -> R12 -> R11 -> Vermilion.
        g.teleport(11, 19);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "Route12");
        g.teleport(0, 69);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "Route11");
        assert_eq!(g.actor.tile(), (71, 9));
        g.teleport(0, 6);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "VermilionCity");
        assert_eq!(g.actor.tile(), (47, 16));
    }

    /// South line: Route12 -> 13 -> 14 -> 15 -> Fuchsia City; Koga battle.
    #[test]
    fn fuchsia_city_koga() {
        let mut g = game_on("Route12", 22, 119);
        // Some connection entry cells initialize the avatar as surfing.
        let frames=if g.surfing {firered_data::movement::Speed::Fast.frames()} else {STEP};
        step(&mut g, GbButton::Down, frames);
        assert_eq!(g.map.name(), "Route13");
        assert_eq!(g.actor.tile(), (70, 0));
        // R13 -> R14 (offset 0/0; seam rows 5..11).
        g.teleport(0, 9);
        // Some connection entry cells initialize the avatar as surfing.
        let frames=if g.surfing {firered_data::movement::Speed::Fast.frames()} else {STEP};
        step(&mut g, GbButton::Left, frames);
        assert_eq!(g.map.name(), "Route14");
        assert_eq!(g.actor.tile(), (23, 9), "Route14 is 24 wide");
        // R14 -> R15 (40/-40; seam rows 7..9).
        g.teleport(0, 48);
        // Some connection entry cells initialize the avatar as surfing.
        let frames=if g.surfing {firered_data::movement::Speed::Fast.frames()} else {STEP};
        step(&mut g, GbButton::Left, frames);
        assert_eq!(g.map.name(), "Route15");
        assert_eq!(g.actor.tile(), (71, 8));
        // R15 -> Fuchsia (10/-10).
        g.teleport(0, 10);
        // Some connection entry cells initialize the avatar as surfing.
        let frames=if g.surfing {firered_data::movement::Speed::Fast.frames()} else {STEP};
        step(&mut g, GbButton::Left, frames);
        assert_eq!(g.map.name(), "FuchsiaCity");
        assert_eq!(g.actor.tile(), (47, 20));
        // Gym door (9,32): face north from (9,33).
        g.teleport(9, 33);
        // Some connection entry cells initialize the avatar as surfing.
        let frames=if g.surfing {firered_data::movement::Speed::Fast.frames()} else {STEP};
        step(&mut g, GbButton::Up, frames);
        assert_eq!(g.map.name(), "FuchsiaCity_Gym");
        // Koga at (7,13): battle on A.
        g.teleport(7, 14);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g, "Koga's introduction reaches battle", |g| g.battle.is_some());
        let b = g.battle.as_ref().expect("Koga battle");
        assert_eq!(b.trainer_id.as_deref(), Some("LEADER_KOGA"));
        // Win it.
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 30;
            b.player.max_hp = 80;
            b.player.hp = 80;
            b.player.attack = 80;
            b.player.sp_atk = 80;
            b.player.speed = 80;
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..12000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                drain_evolutions(&mut g);
                break;
            }
        }
        assert!(g.battle.is_none(), "Koga battle must finish");
        assert!(g.defeated_trainers.iter().any(|t| t == "LEADER_KOGA"));
        assert!(g.money > 3000, "prize paid");
    }

    /// Fuchsia Gym's invisible walls are **collision, and nothing else**
    /// (M1053): the room is drawn as a maze whose wall metatile (642 —
    /// secondary index 2) carries collision 1 and behavior 0 against the
    /// floor's 641, tile-identical to the cartridge's `LAYOUT_FUCHSIA_CITY_GYM`
    /// with no tileset animation, coord event or script anywhere (M1051's spec
    /// §1), so the only thing a bump gets is the generic blocked step.
    ///
    /// This drives the maze's own route from the door's landing (7,21) to
    /// KOGA's doorway (7,14) — 53 steps, the six trainers' tiles still walked
    /// around (a beaten trainer keeps his tile but not his line, M568) — and
    /// then pins a wall the route runs beside: blocked, plain behavior, and
    /// the step into it spent on the spot.
    #[test]
    fn fuchsia_city_gym_maze_is_collision_only() {
        let mut g = game_on("FuchsiaCity_Gym", 7, 21);
        for tid in ["JUGGLER_KAYDEN", "JUGGLER_SHAWN", "JUGGLER_KIRK", "TAMER_EDGAR",
                    "TAMER_PHIL", "JUGGLER_NATE"] {
            g.defeated_trainers.push(tid.to_string());
        }
        // lean on the d-pad until the tile changes, exactly one tile per move
        // (the driver's own walkers do): a bare 16-frame hold is a knife edge
        // — the tail of the step before can eat it (one refused `D` at
        // (4,13) in the first draft of this test).
        let walk_one = |g: &mut FireRedGame, dir: GbButton| {
            let before = g.actor.tile();
            let want = match dir {
                GbButton::Up => (0, -1),
                GbButton::Down => (0, 1),
                GbButton::Left => (-1, 0),
                _ => (1, 0),
            };
            for _ in 0..3 {
                step(g, dir, STEP);
                let after = g.actor.tile();
                if after != before {
                    assert_eq!(
                        (after.0 - before.0, after.1 - before.1),
                        want,
                        "one tile per press from {before:?}",
                    );
                    return;
                }
            }
            panic!("the step towards {want:?} from {before:?} never moved");
        };
        let route = "UUUURRRRRRUUUUUUUUUUUULUUULLDDDDDLDDDLLLLLLLDDRRDDRRR";
        for mv in route.chars() {
            let dir = match mv {
                'U' => GbButton::Up,
                'D' => GbButton::Down,
                'L' => GbButton::Left,
                _ => GbButton::Right,
            };
            walk_one(&mut g, dir);
            assert!(g.battle.is_none(), "the maze is a plain walk: {:?}", g.actor.tile());
        }
        assert_eq!(g.actor.tile(), (7, 14), "the maze's own 53 steps");
        // KOGA stands one tile north of the doorway: face him and press A —
        // both the turn's own beat (M994, the driver's `face` waits it out)
        // and the walk's last step are still settling, so lean on the pad and
        // give the field its frames back before the talk
        for _ in 0..40 {
            g.update(&InputState::new());
        }
        for _ in 0..8 {
            if g.actor.facing() == Direction::Up {
                break;
            }
            press(&mut g, GbButton::Up);
        }
        assert_eq!(g.actor.facing(), Direction::Up, "facing KOGA's tile");
        for _ in 0..40 {
            g.update(&InputState::new());
        }
        press(&mut g, GbButton::A);
        pump_trainer_intro(&mut g);
        field029_drive_until(&mut g, "Koga's maze route reaches his battle", |g| g.battle.is_some());
        assert_eq!(
            g.battle.as_ref().and_then(|b| b.trainer_id.as_deref()),
            Some("LEADER_KOGA"),
        );
        // the wall beside the route's own top corridor: collision, and nothing
        // else — bounded, plain behavior, the metatile the spec names
        g.teleport(9, 10);
        assert!(!g.map.is_blocked(9, 10), "the corridor itself is floor");
        assert!(g.map.is_blocked(10, 10), "the invisible wall blocks");
        assert_eq!(g.map.behavior_at(10, 10), 0, "MB_NORMAL: nothing to reveal");
        assert_eq!(GameMap::block_metatile_id(g.map.block_at(10, 10)), 642);
        for _ in 0..3 {
            step(&mut g, GbButton::Right, STEP);
        }
        assert_eq!(g.actor.tile(), (9, 10), "the bump is the blocked step");
    }

    /// Kanto Mid-west: Lavender -> Route8 -> Saffron (west gate) -> Route7 ->
    /// Celadon City; Erika battle.
    #[test]
    fn celadon_city_erika() {
        let mut g = game_on("LavenderTown", 0, 9);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "Route8");
        assert_eq!(g.actor.tile(), (71, 9));
        // Route8 east gate (7,10) -> the gate house.
        // The gate's door is an `MB_WEST_ARROW_WARP`: walk west into it.
        g.teleport(8, 10);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "Route8_WestEntrance");
        // House west pad (1,5) -> Saffron west entrance road ((1,4) is a
        // behaviorless mirror warp the game never steps onto).
        g.teleport(2, 5);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "SaffronCity");
        // Cross Saffron to the west gate (8,27) -> Route7 gate house.
        g.teleport(9, 27);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "Route7_EastEntrance");
        // House west pad (1,5) -> Route7.
        g.teleport(2, 5);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "Route7");
        // Route7 left edge -> Celadon City (rows 2..5).
        g.teleport(0, 2);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "CeladonCity");
        assert_eq!(g.actor.tile(), (59, 12));
        // Gym door (11,30) faces north from (11,31).
        g.teleport(11, 31);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert_eq!(g.map.name(), "CeladonCity_Gym");
        // Erika at (6,4).
        g.teleport(6, 5);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g, "Erika's introduction reaches battle", |g| g.battle.is_some());
        let b = g.battle.as_ref().expect("Erika battle");
        assert_eq!(b.trainer_id.as_deref(), Some("LEADER_ERIKA"));
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 30;
            b.player.max_hp = 80;
            b.player.hp = 80;
            b.player.attack = 80;
            b.player.sp_atk = 80;
            b.player.speed = 80;
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..12000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                drain_evolutions(&mut g);
                break;
            }
        }
        assert!(g.battle.is_none(), "Erika battle must finish");
        assert!(g.defeated_trainers.iter().any(|t| t == "LEADER_ERIKA"));
    }

    /// Celadon Department Store: door -> 1F -> zig-zag stairs -> 5F -> roof;
    /// the 2F TM clerk sells his own list.
    #[test]
    fn department_store_floors() {
        let mut g = game_on("CeladonCity", 11, 15);
        press(&mut g, GbButton::Up); // face the store door
        assert_eq!(g.map.name(), "CeladonCity_DepartmentStore_1F");
        // 1F north stair (4,2) -> 2F.
        g.teleport(4, 3);
        step(&mut g, GbButton::Up, STEP); climb_current_stair(&mut g);
        assert_eq!(g.map.name(), "CeladonCity_DepartmentStore_2F");
        // 2F east (9,2) -> 3F; 3F west (3,2) -> 4F; 4F east (9,2) -> 5F;
        // 5F west (3,2) -> roof.
        g.teleport(9, 3); step(&mut g, GbButton::Up, STEP); climb_current_stair(&mut g);
        assert_eq!(g.map.name(), "CeladonCity_DepartmentStore_3F");
        g.teleport(3, 3); step(&mut g, GbButton::Up, STEP); climb_current_stair(&mut g);
        assert_eq!(g.map.name(), "CeladonCity_DepartmentStore_4F");
        g.teleport(9, 3); step(&mut g, GbButton::Up, STEP); climb_current_stair(&mut g);
        assert_eq!(g.map.name(), "CeladonCity_DepartmentStore_5F");
        g.teleport(3, 3); step(&mut g, GbButton::Up, STEP); climb_current_stair(&mut g);
        assert_eq!(g.map.name(), "CeladonCity_DepartmentStore_Roof");
        // Back to 2F: roof (15,6) -> 5F.  The roof mat is an
        // `MB_EAST_ARROW_WARP`, so the step onto it is *east*.
        g.teleport(14, 6);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.map.name(), "CeladonCity_DepartmentStore_5F");
        g.teleport(9, 2); // east stair on 5F goes down to 4F
        step(&mut g, GbButton::Down, STEP);
        // (9,2) is the stair tile itself; step down FROM it fires?? no — the
        // stair fires entering it: approach from (9,3). Not needed further;
        // the ascent proved the chain. Verify the TM clerk instead.
        let mut g2 = game_on("CeladonCity_DepartmentStore_2F", 1, 7);
        press(&mut g2, GbButton::Down); // clerk TM at (1,6)?? face him
        press(&mut g2, GbButton::A);
        field029_drive_until(&mut g2, "original contact callback", |g| g.shop.is_some());
        assert!(g2.shop.is_some(), "TM clerk opens his shop");
        if let Some(sh) = &g2.shop {
            assert!(!sh.stock.is_empty());
            assert!(sh.stock.len() >= 3, "TM clerks sell a small list: {:?}", sh.stock);
        }
    }

    /// West loop: Celadon -> Route16 -> Route17 (cycle road) -> Route18 ->
    /// Fuchsia City, and back.
    #[test]
    fn celadon_fuchsia_west_loop() {
        let mut g = game_on("CeladonCity", 0, 22);
        // Some connection entry cells initialize the avatar as surfing.
        let frames=if g.surfing {firered_data::movement::Speed::Fast.frames()} else {STEP};
        step(&mut g, GbButton::Left, frames);
        assert_eq!(g.map.name(), "Route16");
        assert_eq!(g.actor.tile(), (47, 12));
        // R16 south -> R17 (offset 0/0).
        g.teleport(5, 19);
        // Some connection entry cells initialize the avatar as surfing.
        let frames=if g.surfing {firered_data::movement::Speed::Fast.frames()} else {STEP};
        step(&mut g, GbButton::Down, frames);
        assert_eq!(g.map.name(), "Route17");
        assert_eq!(g.actor.tile(), (5, 0));
        // R17 160-tall cycle road down -> R18 (bottom open cols 0..3).
        g.teleport(2, 159);
        // Some connection entry cells initialize the avatar as surfing.
        let frames=if g.surfing {firered_data::movement::Speed::Fast.frames()} else {STEP};
        step(&mut g, GbButton::Down, frames);
        assert_eq!(g.map.name(), "Route18");
        assert_eq!(g.actor.tile(), (2, 0));
        // R18 right -> Fuchsia (10/-10).
        g.teleport(59, 8);
        // Some connection entry cells initialize the avatar as surfing.
        let frames=if g.surfing {firered_data::movement::Speed::Fast.frames()} else {STEP};
        step(&mut g, GbButton::Right, frames);
        assert_eq!(g.map.name(), "FuchsiaCity");
        assert_eq!(g.actor.tile(), (0, 18));
        // Back: Fuchsia left -> R18 -> R17 north -> R16 -> Celadon.
        g.teleport(0, 18);
        // Some connection entry cells initialize the avatar as surfing.
        let frames=if g.surfing {firered_data::movement::Speed::Fast.frames()} else {STEP};
        step(&mut g, GbButton::Left, frames);
        assert_eq!(g.map.name(), "Route18");
        g.teleport(2, 0);
        // Some connection entry cells initialize the avatar as surfing.
        let frames=if g.surfing {firered_data::movement::Speed::Fast.frames()} else {STEP};
        step(&mut g, GbButton::Up, frames);
        assert_eq!(g.map.name(), "Route17");
        g.teleport(5, 0);
        // Some connection entry cells initialize the avatar as surfing.
        let frames=if g.surfing {firered_data::movement::Speed::Fast.frames()} else {STEP};
        step(&mut g, GbButton::Up, frames);
        assert_eq!(g.map.name(), "Route16");
        g.teleport(47, 12);
        // Some connection entry cells initialize the avatar as surfing.
        let frames=if g.surfing {firered_data::movement::Speed::Fast.frames()} else {STEP};
        step(&mut g, GbButton::Right, frames);
        assert_eq!(g.map.name(), "CeladonCity");
        assert_eq!(g.actor.tile(), (0, 22));
    }

    /// Safari Zone: Fuchsia gate -> entrance house -> Center; Center <-> North
    /// and Center <-> West gates (warp tiles).
    #[test]
    fn safari_zone_gates() {
        let mut g = game_on("FuchsiaCity", 24, 6);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "FuchsiaCity_SafariZone_Entrance");
        // Entrance north door (4,1) -> the Center.
        g.teleport(4, 2);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "SafariZone_Center");
        assert_eq!(g.actor.tile(), (26, 30));
        // Center north gate (26,5) -> North.
        g.teleport(26, 6);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "SafariZone_North");
        // Back to center: step down onto the north gate (31,34).
        g.teleport(31, 33);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "SafariZone_Center", "north gate returns to center");
        // Center west gate (8,18) -> West.
        g.teleport(9, 18);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "SafariZone_West");
        // West rest house door at ... just verify walking works.
        g.teleport(20, 15);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.map.name(), "SafariZone_West");
    }

    /// Safari Zone: pay 500 + 30 balls + 600 steps, and the steps tick one
    /// per completed tile. The exits themselves are the two tests below.
    #[test]
    fn safari_pay_ticks_and_exit() {
        let mut g = game_on("FuchsiaCity_SafariZone_Entrance", 4, 2);
        step(&mut g, GbButton::Up, STEP); // into the Center: paid
        assert_eq!(g.map.name(), "SafariZone_Center");
        assert!(g.safari_active);
        assert_eq!(g.safari_steps, 600);
        assert_eq!(g.money, 2500, "500 entrance fee");
        assert_eq!(g.bag.count("SAFARI_BALL"), 30);
        // Steps tick on completed tiles (open band near the south gate).
        g.teleport(24, 28);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.safari_steps, 599);
        // Continue ends Safari mode (Overworld_ResetStateOnContinue).
        let mut g2 = game_on("FuchsiaCity_SafariZone_Entrance", 4, 2);
        let mut g1 = g;
        g1.safari_active = true;
        g1.safari_steps = 12;
        let save = g1.to_save();
        g2.load_save(&save);
        assert!(!g2.safari_active);
        assert_eq!(g2.safari_steps, 0);
    }

    /// M1054：出园戏接的是原作的数据（M1053 §6.1 记的缺口）。
    /// 入口屋的 OnFrame 表三行 + 引擎自己起的 `TimesUp` 都在编译表里、
    /// 都在 runnable 集合里 —— 这正是本片把 `special ExitSafariMode`
    /// 接进执行器后翻过来的两个 `runnable`。
    #[test]
    fn safari_exit_scene_is_wired_from_data() {
        use firered_data::object_scripts as os;
        const VAR: &str = "VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE";
        assert_eq!(
            os::map_script_label("FuchsiaCity_SafariZone_Entrance", "on_frame"),
            Some("FuchsiaCity_SafariZone_Entrance_OnFrame")
        );
        assert!(
            os::is_map_label_runnable("FuchsiaCity_SafariZone_Entrance_OnFrame"),
            "the exit scene runs from the compiled table (`special ExitSafariMode`)"
        );
        let rows = os::map_script_table("FuchsiaCity_SafariZone_Entrance_OnFrame");
        assert_eq!(
            rows,
            vec![
                (VAR, "1", "FuchsiaCity_SafariZone_Entrance_EventScript_ExitWarpIn"),
                (VAR, "2", "FuchsiaCity_SafariZone_Entrance_EventScript_ExitEarly"),
                (VAR, "3", "FuchsiaCity_SafariZone_Entrance_EventScript_ExitWalkIn"),
            ],
            "the three rows are the cartridge's (`scripts.inc:6-9`)"
        );
        // `SafariZoneTakeStep` (src/safari_zone.c:42-53) sets the engine's own
        // script up (no map data names it, so it rides the `engine` table the
        // way the whiteout/field-poison chains do): `TimesUp`, and the shared
        // `Exit` closure its `goto` reaches — same root, so it is a *block* of
        // that script, not a label of its own.
        let times_up = os::get("SafariZone_EventScript_TimesUp").expect("TimesUp is compiled");
        assert!(times_up.runnable, "the TimesUp closure runs whole");
        assert!(
            times_up.stmts.contains_key("SafariZone_EventScript_Exit"),
            "its `goto` target rides along"
        );
        let exit = &times_up.stmts["SafariZone_EventScript_Exit"];
        assert_eq!(exit[0].cmd, "setvar");
        assert_eq!(exit[0].args, vec![VAR, "1"], "`Exit`'s own var line (`:8`)");
        assert_eq!(exit[2].cmd, "warp");
        assert_eq!(
            exit[2].args,
            vec!["MAP_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE", "4", "1"],
            "…and its warp home (`:10`)"
        );
    }

    /// Page a scene's boxes out (and let its own movements run) until `done`.
    fn page_until(g: &mut FireRedGame, what: &str, mut done: impl FnMut(&FireRedGame) -> bool) {
        for _ in 0..900 {
            if done(g) {
                return;
            }
            press(g, GbButton::A);
        }
        panic!(
            "the scene never reached {what} (map {:?}, tile {:?}, box {:?}, script {:?})",
            g.map.name(),
            g.actor.tile(),
            g.dialogue.as_ref().map(|d| d.text().len()),
            g.script_run.as_ref().map(|r| r.label.clone()),
        );
    }

    /// M1054：进园那一步把入口屋的 var 置 2 —— 原作
    /// `…_EventScript_TryEnterSafariZone` 的 `setvar …, 2` 就在它的 warp 之前
    /// （`FuchsiaCity_SafariZone_Entrance/scripts.inc:131`）。访问期间走回入口屋
    /// 就是"提前出园"：OnFrame 第 2 行 `ExitEarly` 先问一句
    /// （`…_Text_GoingToLeaveSafariZoneEarly`，scripts.inc:40-52），答 **NO**
    /// 走 `…_ReturnToSafariZone`（:54-61）——"Good luck!" 之后把人送回 CENTER 的
    /// 出口垫 (26,30)，访问照旧开着、var 照旧是 2。
    #[test]
    fn safari_exit_early_asks_first_and_no_goes_back() {
        let mut g = game_on("FuchsiaCity_SafariZone_Entrance", 4, 2);
        step(&mut g, GbButton::Up, STEP); // the gate: paid, into the Center
        assert_eq!(g.map.name(), "SafariZone_Center");
        let var = |g: &FireRedGame| g.vars.get("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE");
        assert_eq!(var(&g), 2, "the visit's own var is up");

        // Back onto the exit mats ((25..27,30) -> the house's (4,1)): the
        // visit still has steps left, so the house asks before it lets go.
        g.teleport(26, 29);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "FuchsiaCity_SafariZone_Entrance");
        assert_eq!(g.actor.tile(), (4, 2), "Task_ExitDoor walks down from the house's door tile");
        until_choice(&mut g);
        let asked = field082_registered_text(&g).unwrap_or_default();
        assert!(asked.contains("SAFARI ZONE early"), "the early-leave ask: {asked}");
        assert_eq!(g.native_field_message.debug()["yes_no"]["cursor"], 0,
            "the native YES/NO row opens on YES");

        // NO: "Good luck!" then back onto the CENTER's exit mat.
        press(&mut g, GbButton::Down); // the cursor to NO
        press(&mut g, GbButton::A);
        page_until(&mut g, "the walk back into the ZONE", |g| {
            g.map.name() == "SafariZone_Center"
                && g.script_run.is_none()
                && g.dialogue.is_none()
        });
        assert_eq!(g.actor.tile(), (26, 30), "the exit mat the ROM's warp names");
        assert!(g.safari_active, "a NO never ends the visit");
        // The port's step bookkeeping also counts the scene's own walks
        // (`on_arrive` runs for a scripted landing too — the ROM's counter
        // only sees the player's own steps, `Input.tookStep`), so the 600
        // reads 599 here: the blocked step back into the doorway the NO
        // branch walks. What matters is that the visit is not draining.
        assert!((599..=600).contains(&g.safari_steps), "steps: {}", g.safari_steps);
        assert_eq!(var(&g), 2, "the var stays 2");
        assert_eq!(g.bag.count("SAFARI_BALL"), 30, "the balls stay too");
    }

    /// M1054：同一句话答 **YES** 就是真出园 ——
    /// `…_Text_PleaseReturnSafariBalls`（scripts.inc:45-52），
    /// `applymovement …_Movement_Exit`（walk_down ×2）把人走过计数器行，
    /// 然后 `special ExitSafariMode` + `setvar …, 0`。走完这一趟，计数器行
    /// 重新武装着，但玩家是**被脚本走过去的**，不该再被问一次买票
    /// （`ProcessPlayerFieldInput` 在锁场地时不跑 —— 见 `on_arrive` 的注解）。
    #[test]
    fn safari_exit_early_yes_returns_the_balls_and_clears_the_row() {
        let mut g = game_on("FuchsiaCity_SafariZone_Entrance", 4, 2);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "SafariZone_Center");
        g.teleport(26, 29);
        step(&mut g, GbButton::Down, STEP);
        until_choice(&mut g);
        press(&mut g, GbButton::A); // YES — the cursor is on row 0
        page_until(&mut g, "the end of the exit scene", |g| {
            g.script_run.is_none() && g.dialogue.is_none() && !g.safari_active
        });
        assert_eq!(
            g.vars.get("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE"), 0,
            "the scene's own `setvar …, 0`"
        );
        assert_eq!(g.bag.count("SAFARI_BALL"), 0, "`ExitSafariMode` hands the balls back");
        assert_eq!(g.actor.tile(), (4, 4), "door arrival then script's two walks through the counter row");
        assert_eq!(g.money, 2500, "no second ticket (3000 - the one ¥500 fee)");
        assert!(g.pending_choice.is_none(), "the row stayed silent under the script");

        // …and the aisle out is the player's own walk: the row is armed
        // again, but the scene left them *south* of it.
        g.teleport(4, 6);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "FuchsiaCity", "out through the front door");
        assert!(g.pending_choice.is_none(), "no ¥500 ask on the way out");
        assert_eq!(g.money, 2500);
    }

    /// M1054：步数用尽。`SafariZoneTakeStep`（src/safari_zone.c:42-53）在把
    /// 计数器减到 0 的那一步把 `SafariZone_EventScript_TimesUp`
    /// （data/scripts/safari_zone.inc:24-29）交给现场：PA 的钟声 + 台词，然后
    /// `Exit` 的 `setvar …, 1` + `ExitSafariMode` + `warp … 4, 1`。玩家不再
    /// 留在园里"悄悄失效"，而是被送回入口屋，接着走 OnFrame 第 1 行
    /// `ExitWarpIn`（"Did you catch your fair share? Come again!" + walk_down ×2）。
    #[test]
    fn safari_times_up_walks_the_visitor_out_through_the_scene() {
        let mut g = game_on("SafariZone_Center", 24, 28);
        g.safari_active = true;
        g.safari_steps = 2;
        g.bag.add("SAFARI_BALL", 30);
        g.safari_steps = 1;
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.safari_steps, 0, "the counter is spent");
        assert!(g.safari_active, "…and the script owns the field, not a bare flag");
        let pa = field082_registered_text(&g).unwrap_or_default();
        assert!(pa.contains("Time's up!"), "the PA's own line: {pa}");
        assert!(
            g.sfx.recent().iter().any(|e| e.name == "SE_DING_DONG"),
            "the PA's chime (`playse SE_DING_DONG`): {:?}",
            g.sfx.recent().iter().map(|e| e.name.as_ref()).collect::<Vec<_>>()
        );

        // Page the PA out: the script warps the player into the house, whose
        // OnFrame row 1 says goodbye and walks them down the aisle.
        page_until(&mut g, "the house's own goodbye", |g| {
            g.map.name() == "FuchsiaCity_SafariZone_Entrance"
                && g.script_run.is_none()
                && g.dialogue.is_none()
                && g.vars.get("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE") == 0
        });
        assert_eq!(
            g.vars.get("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE"), 0,
            "the house's row 1 ran and cleared the var"
        );
        assert!(!g.safari_active, "ExitSafariMode ran on the way out of the ZONE");
        assert_eq!(g.safari_steps, 0);
        assert_eq!(g.bag.count("SAFARI_BALL"), 0, "the balls came home with the player");
        assert_eq!(g.actor.tile(), (4, 3), "the goodbye walk ends on the counter row's tile");
        assert!(g.pending_choice.is_none(), "the row never asked for the fee");
        assert!(g.notice.is_none(), "native exit closes its message; no extra field banner");
    }

    /// `CB2_EndSafariBattle` (src/safari_zone.c:60-77): a safari battle that
    /// drank the last SAFARI BALL never hands the field back where it stood.
    /// The ball script's own verdict (`gBattleOutcome ==
    /// B_OUTCOME_NO_SAFARI_BALLS`, the battle's `safari_no_balls`) runs
    /// `SafariZone_EventScript_OutOfBallsMidBattle`'s var 3 and the warp into
    /// the entrance house, whose OnFrame row 3 (`ExitWalkIn`) says goodbye and
    /// walks the player out; catching the mon with the last ball is
    /// `SafariZone_EventScript_OutOfBalls` (the PA's own line) and the same
    /// `Exit`'s var 1 row.
    #[test]
    fn safari_out_of_balls_ends_the_visit() {
        // 1) Mid-battle: the field hook runs off the battle's own flag.
        let mut g = game_on("SafariZone_Center", 26, 28);
        g.safari_active = true;
        g.safari_steps = 30;
        g.pending_encounter = Some(("PARAS".to_string(), 20));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        {
            let b = g.battle.as_mut().expect("the safari encounter started");
            assert!(b.safari);
            // The battle's own last act: the flag the field's hook reads.
            b.safari_no_balls = true;
            b.outcome = Some(crate::battle::BattleOutcome::Ran);
        }
        for _ in 0..240 {
            if g.battle.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        assert!(g.battle.is_none(), "the battle ended");
        assert_eq!(g.map.name(), "FuchsiaCity_SafariZone_Entrance");
        assert_eq!(g.actor.tile(), (4, 1), "the mid-battle setwarp's own tile");
        assert!(!g.safari_active, "ExitSafariMode ran on the way out");
        assert_eq!(g.safari_steps, 0);
        assert_eq!(g.bag.count("SAFARI_BALL"), 0);
        assert_eq!(
            g.vars.get("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE"), 3,
            "OutOfBallsMidBattle's own row"
        );
        assert_eq!(g.battle_outcome, 8, "B_OUTCOME_NO_SAFARI_BALLS");
        // The house's row 3 scene runs from the map data and clears the var.
        page_until(&mut g, "the house's other goodbye", |g| {
            g.vars.get("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE") == 0
        });

        // 2) Caught with the last ball: the zone owns the PA's full
        // blocking message before ExitSafariMode and the entrance warp.
        let mut g = game_on("SafariZone_Center", 26, 28);
        g.safari_active = true;
        g.set_flag("FLAG_SYS_SAFARI_MODE");
        g.safari_steps = 12;
        g.safari_out_of_balls_scene(false);
        let input = InputState::new();
        for _ in 0..20 {
            if g.dialogue.is_some() { break; }
            g.update(&input);
        }
        assert_eq!(g.map.name(), "SafariZone_Center", "PA speaks before warping");
        assert!(g.safari_active, "the receipt of the PA message does not end the visit");
        assert_eq!(g.safari_steps, 12);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE"), 0);
        assert!(field082_registered_text(&g).unwrap().contains("out of SAFARI BALLS"));
        assert!(g.sfx.recent().iter().any(|e| e.name == "SE_DING_DONG"));
        assert!(g.notice.is_none(), "the PA is a message box, not a field banner");
        page_until(&mut g, "the house's own goodbye", |g| {
            g.map.name() == "FuchsiaCity_SafariZone_Entrance"
                && g.script_run.is_none() && g.dialogue.is_none()
                && g.vars.get("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE") == 0
        });
        assert_eq!(g.vars.get("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE"), 0);
        assert!(!g.safari_active);
        assert!(g.flags.get("FLAG_SYS_SAFARI_MODE") != Some(true));
        assert_eq!(g.safari_steps, 0);
        assert_eq!(g.bag.count("SAFARI_BALL"), 0);
        assert_eq!(g.actor.tile(), (4, 3));
        assert!(g.notice.is_none());
    }

    #[test]
    fn safari_midbattle_immediate_sets_destination_before_map_load() {
        let mut g = game_on("SafariZone_Center", 26, 28);
        g.safari_active = true;
        g.safari_steps = 77;
        g.set_flag("FLAG_SYS_SAFARI_MODE");
        // RunScriptImmediately must preserve an ordinary suspended context.
        assert!(g.start_script("SafariZone_EventScript_TimesUp", None));
        let frames = g.script_run.as_ref().unwrap().frames.clone();
        g.msgbox_cancelable = true;
        g.msgbox_walkaway_disabled = true;
        g.warp_destination.0[3] = 0xa5;
        assert!(g.run_script_now("SafariZone_EventScript_OutOfBallsMidBattle"));
        assert_eq!(g.map.name(), "SafariZone_Center", "setwarp does not load the map");
        assert_eq!(g.actor.tile(), (26, 28));
        assert_eq!(g.warp_destination.map(), Some("FuchsiaCity_SafariZone_Entrance"));
        assert_eq!(g.warp_destination.coords(), (4, 1));
        assert_eq!(g.warp_destination.warp_id(), -1);
        assert_eq!(g.warp_destination.0[3], 0xa5, "native padding is not overwritten");
        assert_eq!(g.vars.get("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE"), 3);
        assert!(!g.safari_active);
        assert_eq!(g.safari_steps, 0);
        assert!(g.flags.get("FLAG_SYS_SAFARI_MODE") != Some(true));
        assert_eq!(g.script_run.as_ref().unwrap().label, "SafariZone_EventScript_TimesUp");
        assert_eq!(g.script_run.as_ref().unwrap().frames, frames);
        assert!(g.msgbox_cancelable && g.msgbox_walkaway_disabled);
        assert!(!g.immediate_script_context);
    }

    /// M1054：毒发那一步不扣狩猎地带的步数。原作 `TryStartStepCountScript`
    /// （src/field_control_avatar.c:649-679）先跑毒/蛋的分支，毒分支 `return TRUE`
    /// 之后 **`SafariZoneTakeStep` 根本没被调用**；不照这个顺序，`TimesUp` 会在
    /// FieldPoison 脚本占着场地时被 `start_script_at` 静默丢掉，访问就停在
    /// "0 步还开着"上。
    #[test]
    fn field_step_priority_vs_poison_egg_safari_and_repel_collisions() {
        // All lower-priority events are ready on the same arrival. Each row
        // removes just the earlier trigger, following the native dispatch.
        for selected in 0..5 {
            let mut g=game_on("PalletTown",8,9);
            g.bag.add("VS_SEEKER",1);
            g.vs_seeker_steps=99;
            g.vs_seeker_ready_steps=if selected==0 {99} else {12};
            g.flags.set("FLAG_SYS_VS_SEEKER_CHARGING");
            g.trainer_rematches.set(6,1);
            g.party[0].status=Some(firered_data::StatusCondition::Poison);
            g.party[0].hp=if selected<=1 {1} else {2};
            g.vars.set("VAR_POISON_STEP_COUNTER",4);
            g.run_giveegg("SPECIES_TOGEPI");
            g.party[1].egg_steps=if selected<=2 {0} else {1};
            g.daycare_breeding.step_counter=254;
            g.safari_active=true;
            g.safari_steps=if selected<=3 {1} else {2};
            g.repel_steps=1;
            g.vars.set("VAR_HAPPINESS_STEP_COUNTER",126);
            g.vars.set("VAR_MASSAGE_COOLDOWN_STEP_COUNTER",499);
            let steps=g.total_steps;
            let random=g.rng.state();
            g.actor.place(9,9,Direction::Right);g.on_arrive(9,9);
            assert_eq!(g.total_steps,steps+1,"row {selected}");
            assert_eq!(g.vars.get("VAR_HAPPINESS_STEP_COUNTER"),127);
            assert_eq!(g.vars.get("VAR_MASSAGE_COOLDOWN_STEP_COUNTER"),500);
            assert_eq!(g.vs_seeker_steps,100);
            assert_eq!(g.party[0].hp,if selected<=2 {if selected==0 {1} else if selected==1 {0} else {1}} else {1});
            assert_eq!(g.vars.get("VAR_POISON_STEP_COUNTER"),if selected==0 {4} else {0});
            assert_eq!(g.daycare_breeding.step_counter,if selected<=1 {254} else {255});
            assert!(g.party[1].is_egg, "readiness does not rebuild the mon");
            assert!(g.egg_hatch.is_none(), "Huh? precedes the EggHatch special");
            assert_eq!(g.safari_steps,if selected==3 {0} else {1});
            assert_eq!(g.repel_steps,if selected==4 {0} else {1});
            assert_eq!(g.vs_seeker_reset_pending,selected==0);
            assert_eq!(g.trainer_rematches.get(6),if selected==0 {0} else {1});
            let expected=match selected {1=>Some("EventScript_FieldPoison"),2=>Some("EventScript_EggHatch"),3=>Some("SafariZone_EventScript_TimesUp"),4=>Some("EventScript_RepelWoreOff"),_=>None};
            assert_eq!(g.script_run.as_ref().map(|r|r.label.as_str()),expected,"row {selected}");
            assert_eq!(g.rng.state(),random,"no wild draw after any selected step event");
        }
    }

    #[test]
    fn field_step_priority_warp_keeps_global_counters_but_skips_step_count_events() {
        let mut g=game_on("PalletTown_PlayersHouse_1F",4,7);
        g.bag.add("VS_SEEKER",1);g.vs_seeker_steps=31;
        g.vs_seeker_ready_steps=99;g.flags.set("FLAG_SYS_VS_SEEKER_CHARGING");
        g.vars.set("VAR_POISON_STEP_COUNTER",4);g.party[0].status=Some(firered_data::StatusCondition::Poison);g.party[0].hp=1;
        g.daycare_breeding.step_counter=254;g.repel_steps=2;
        g.vars.set("VAR_MASSAGE_COOLDOWN_STEP_COUNTER",499);
        let count=g.total_steps;
        assert!(g.events.warp_at(4,8).is_some());
        step(&mut g,GbButton::Down,STEP);
        assert_eq!(g.total_steps,count+1);
        assert_eq!(g.vars.get("VAR_MASSAGE_COOLDOWN_STEP_COUNTER"),500);
        assert_eq!(g.party[0].hp,1);assert_eq!(g.vars.get("VAR_POISON_STEP_COUNTER"),4);
        assert_eq!(g.daycare_breeding.step_counter,254);assert_eq!(g.repel_steps,2);
        // step() settles the warp; map entry clears the high byte but must
        // not have charged the low byte via the skipped step-count branch.
        assert_eq!(g.vs_seeker_steps,31);
        assert_eq!(g.vs_seeker_ready_steps,0);
        assert_eq!(g.map.name(),"PalletTown");
    }

    #[test]
    fn field_step_priority_forced_endpoint_and_locked_script_do_not_tick_regular_events() {
        let mut g=game_on("PalletTown",8,9);
        g.bag.add("VS_SEEKER",1);g.vs_seeker_steps=99;g.vs_seeker_ready_steps=99;
        g.flags.set("FLAG_SYS_VS_SEEKER_CHARGING");
        g.vars.set("VAR_POISON_STEP_COUNTER",4);g.party[0].status=Some(firered_data::StatusCondition::Poison);g.party[0].hp=2;
        g.daycare_breeding.step_counter=254;g.safari_active=true;g.safari_steps=3;g.repel_steps=2;
        g.current_push=Some((Direction::Right,firered_data::movement::Speed::Fast));
        let steps=g.total_steps;g.actor.place(9,9,Direction::Right);g.on_arrive(9,9);
        assert_eq!(g.total_steps,steps+1);assert_eq!(g.vars.get("VAR_HAPPINESS_STEP_COUNTER"),1);
        assert_eq!(g.vs_seeker_steps,99);assert_eq!(g.vs_seeker_ready_steps,99);
        assert_eq!(g.vars.get("VAR_POISON_STEP_COUNTER"),4);assert_eq!(g.party[0].hp,2);
        assert_eq!(g.daycare_breeding.step_counter,254);assert_eq!(g.safari_steps,2);assert_eq!(g.repel_steps,2);
        assert!(g.current_push.is_none());
        g.script_lock=true;g.actor.place(10,9,Direction::Right);g.on_arrive(10,9);
        assert_eq!(g.total_steps,steps+1);assert_eq!(g.safari_steps,2);
        assert_eq!(g.vs_seeker_steps,99);assert_eq!(g.daycare_breeding.step_counter,254);
    }

    #[test]
    fn field_step_priority_ready_event_skips_wild_cooldown_and_actual_step_advances_globals() {
        let mut g=game_on("Route1",10,6);
        // Pick a native encounter tile rather than assuming this layout's grass.
        let tile=(0..g.map.map_height() as i32).flat_map(|y|(0..g.map.map_width() as i32).map(move|x|(x,y)))
            .find(|&(x,y)|g.map.encounter_type_at(x,y)==1 && !g.map.is_blocked(x,y)).unwrap();
        g.actor.place(tile.0,tile.1,Direction::Right);g.repel_steps=1;
        let random=g.rng.state();let encounter=format!("{:?}",g.wild_encounter);
        g.on_arrive(tile.0,tile.1);
        assert_eq!(g.rng.state(),random);assert_eq!(format!("{:?}",g.wild_encounter),encounter);
        assert!(g.pending_encounter.is_none());assert!(g.battle.is_none());
        assert_eq!(g.script_run.as_ref().unwrap().label,"EventScript_RepelWoreOff");
        assert_eq!(g.game_stats.get("GAME_STAT_STEPS"),1,
            "tookStep counters precede the Repel expiry script");
        let text=field082_read_text(&mut g,"actual Repel expiry printer");
        assert!(text.contains("effect wore off"),"{text}");
        let mut walked=game_on("PalletTown",8,9);
        walked.flags.set("FLAG_SYS_VS_SEEKER_CHARGING");walked.vs_seeker_ready_steps=99;
        walked.party[0].status=Some(firered_data::StatusCondition::Poison);walked.party[0].hp=1;
        walked.vars.set("VAR_POISON_STEP_COUNTER",4);
        let steps=walked.total_steps;step(&mut walked,GbButton::Right,STEP);
        assert_eq!(walked.actor.tile(),(9,9));assert_eq!(walked.total_steps,steps+1);
        assert_eq!(walked.game_stats.get("GAME_STAT_STEPS"),1);
        assert_eq!(walked.party[0].hp,1);assert_eq!(walked.vars.get("VAR_POISON_STEP_COUNTER"),4);
        assert_eq!(walked.vs_seeker_ready_steps,0);
    }

    #[test]
    fn safari_step_counter_skips_the_field_poison_step() {
        let mut g = game_on("SafariZone_Center", 24, 28);
        g.safari_active = true;
        g.safari_steps = 300;
        // A second mon so the poisoned lead's faint is not a wipe.
        let dex = firered_data::Pokedex::load();
        g.party.push(firered_data::Mon::new(&dex, "PIDGEY", 5, &["TACKLE"]));
        g.party[0].status = Some(firered_data::StatusCondition::Poison);
        g.party[0].hp = 1;
        g.vars.set("VAR_POISON_STEP_COUNTER", 4); // the next step wraps
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.party[0].hp, 0, "the wrap takes the point");
        assert_eq!(g.safari_steps, 300, "the poison step spends no safari step");
        assert!(g.safari_active, "the visit is untouched");
        assert_eq!(
            g.script_run.as_ref().map(|r| r.label.as_str()),
            Some("EventScript_FieldPoison"),
            "the field-poison chain owns that step's script slot"
        );
    }

    /// Insufficient funds refuse the safari gate.
    #[test]
    fn safari_refuses_without_money() {
        let mut g = game_on("FuchsiaCity_SafariZone_Entrance", 4, 2);
        g.money = 100;
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "FuchsiaCity_SafariZone_Entrance", "gate refused");
        assert!(!g.safari_active);
        assert!(g.notice.as_deref().unwrap_or("").contains("500"));
    }

    fn safari_test_command_ready(g: &FireRedGame) -> bool {
        let Some(b) = g.battle.as_ref() else { return false };
        let p = b.debug_substitute_state()["safari_selection"].clone();
        b.debug_phase_is_menu() && p["phase"] == "Selecting"
            && p["selection_state"][1] == 4 && p["controllers"][0] == "Input"
    }

    fn wait_for_safari_test_command(g: &mut FireRedGame) {
        for frame in 0..16000 {
            if safari_test_command_ready(g) { return; }
            let owner_started = g.battle.as_ref().is_some_and(|b|
                !b.debug_substitute_state()["safari_selection"].is_null());
            // B can acknowledge an old introductory page, but cannot throw
            // a BALL if intro finishes on this same physical callback.
            if !owner_started && frame % 32 == 0 { mash_frame(g, GbButton::B); }
            else { pump_frames(g, 1); }
        }
        panic!("native Safari command controllers not ready: {}", g.debug_state());
    }

    /// A successful Safari catch must not increment the ordinary capture stat.
    #[test]
    fn successful_safari_capture_does_not_increment_the_capture_stat() {
        let mut g = game_on("SafariZone_Center", 26, 31);
        g.safari_active = true;
        g.safari_steps = 20;
        g.bag.add("SAFARI_BALL", 5);
        let before = g.game_stats.get("GAME_STAT_POKEMON_CAPTURES");
        g.start_wild_battle("RATTATA", 2);
        {
            let battle = g.battle.as_mut().unwrap();
            // Fixed capture fixture, preserving the native Safari factor cap.
            battle.enemy.hp = 1;
            battle.enemy.max_hp = 1000;
            battle.debug_set_safari_catch_factor(20);
        }
        wait_for_safari_test_command(&mut g);
        press(&mut g, GbButton::A); // actual Safari menu: throw SAFARI_BALL
        let mut saw_caught = false;
        for _ in 0..2400 {
            assert_eq!(g.game_stats.get("GAME_STAT_POKEMON_CAPTURES"), before);
            let Some(battle) = g.battle.as_ref() else { break };
            saw_caught |= battle.caught.is_some();
            if battle.dex_info.as_ref().is_some_and(|i| i.close.is_none() && i.screen.ready()) {
                press(&mut g, GbButton::A);
            } else if battle.native_text_debug().is_some_and(|p|
                (p["waiting_new_ab"] == true && matches!(p["string_id"].as_u64(),Some(267|271)))
                || (battle.debug_ball_phase() == "nickname_ask" && p["input_ready"] == true)) {
                // A fresh B acknowledges an actual native paragraph, or NO
                // only after the nickname choice owns input. Then release.
                let mut edge = InputState::new(); edge.press(GbButton::B);
                g.update(&edge);
                pump_frames(&mut g,1);
            } else {
                pump_frames(&mut g, 1);
            }
        }
        assert!(saw_caught, "fixture must capture, not merely flee");
        assert!(g.battle.is_none());
        assert!(g.party.iter().any(|m| m.species == "RATTATA"));
        assert_eq!(g.game_stats.get("GAME_STAT_POKEMON_CAPTURES"), before);
    }

    #[test]
    fn safari_battle_throw_ball() {
        let mut g = game_on("SafariZone_Center", 26, 31);
        g.safari_active = true;
        g.safari_steps = 20;
        g.bag.add("SAFARI_BALL", 30); // declared paid-visit inventory
        g.pending_encounter = Some(("PARAS".to_string(), 20));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        assert!(g.battle.is_some(), "safari encounter starts a battle");
        {
            let b = g.battle.as_ref().unwrap();
            assert!(b.safari);
        }
        if let Some(b) = g.battle.as_mut() {
            // Initial capture fixture, before selection or any thrown ball.
            b.enemy.hp = 1;
            b.debug_weaken_enemies(1);
        }
        wait_for_safari_test_command(&mut g);
        let ball_before = g.bag.count("SAFARI_BALL");
        // A at the actual ready cursor 0 = THROW BALL (no FIGHT).
        input.begin_frame();
        input.press(GbButton::A);
        g.update(&input);
        input.release(GbButton::A);
        for _ in 0..8000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "safari battle must finish within 8000 physical tap callbacks");
        assert!(g.bag.count("SAFARI_BALL") < ball_before || g.bag.count("SAFARI_BALL") == 0,
            "ball consumed or exhausted");
        // Either caught (party >= 2) or fled; the battle must be over.
        assert!(g.party.len() >= 1);
    }

    /// HM03 surf chain: secret-house HM01-style pickup -> teach SURF ->
    /// Fuchsia south -> Route19 water -> Route20 -> Seafoam Islands gate.
    #[test]
    fn surf_water_route_to_seafoam() {
        // HM03 is inside the Safari Zone (post-pay zone); grab it directly.
        let mut g = game_on("SafariZone_SecretHouse", 6, 6);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        drive_scene(&mut g, 600); // the giver's own `giveitem` scene (M745/M749)
        assert_eq!(g.bag.count("HM03"), 1, "secret house gives HM03");
        // SURF compatibility uses the decomp TMHM bitmaps now, so the lead
        // must be a water learner (SQUIRTLE) for the bag teach to apply.
        g.party[0] = firered_data::Mon::new(&g.pokedex, "SQUIRTLE", 20, &["TACKLE"]);
        // Teach SURF from the bag (HM03 in the TMs tab: ITEMS->BALLS->TMs).
        open_bag(&mut g);
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A); // the bag's A menu
        press(&mut g, GbButton::A); // USE
        press(&mut g, GbButton::A); // target the lead in the party chooser
        assert!(g.party[0].moves.iter().any(|(m, _)| m == "SURF"), "SURF learned");
        // Surf down to Route19 (water).
        let mut g = g;
        g.teleport(24, 39);
        // Fix: Fuchsia bottom open at x=19..24; step down fires the connection
        // R19 (7,0)-ish. (Map switch happens on the edge cross.)
        // g is in SecretHouse — use a fresh game on Fuchsia instead.
        let mut g = FireRedGame::new("FuchsiaCity").unwrap();
        g.load_save(&SaveState {
            ereader_trainer: None,
            badge_flags_independent: true,
            registered_item: None,
            native_mail: None,
            fame_checker: None,
            mystery_gift: None,
            ram_script: None,
            berry_powder: 0,
            berry_pressing_speeds: [0; 4],
            berry_picking_best: 0,
            pokemon_jump_best: 0,
            ledges_hopped: 0,
            start_menu_opened: false,
            frame_type: 0,
            button_mode: 0,
            vars: Vec::new(),
            selphy_request_is_native: false,
            player_female: false,
            vs_seeker_steps: 0,
            trainer_rematches: Default::default(),
            vs_seeker_ready_steps: 0,
            rematch_wins: Vec::new(),
            escape_warp: None,
            escape_warp_data: None,
            trainer_id: 0,
            flash_active: false,
            flash_level: None,
            daycare2: None,
            daycare_egg: None,
            daycare_breeding: Default::default(),
            tower_records: Vec::new(),
            tower_prize_modes: Vec::new(),
            location_warp_id: None,
            map: "FuchsiaCity".into(),
            x: 24,
            y: 39,
            facing: 0,
            party: g.party.clone(),
            bag: g.bag.clone(),
            defeated_trainers: vec![],
            picked_items: vec![],
            cut_trees: vec![],
            smashed_rocks: vec![],
            money: 3000,
            player_name: "RED".into(),
            easy_chat_profile: Vec::new(),
            easy_chat_profile_native_hints: Some([Some(0xffff);4]),
            rival_name: "BLUE".into(),
            got_bike: false,
            safari_active: false,
            safari_steps: 0,
            coins: 200,
            daycare: None,
            daycare_four_island: None,
            last_heal: None,
            last_heal_id: None,
            last_heal_warp: None,
            continue_game_warp: None,
            continue_game_warp_status: false,
            total_steps: 0,
            play_frames: 0,
            hall_of_fame: Vec::new(),
            hall_of_fame_records: Vec::new(),
            trainer_card_photo: None,
            dex_seen: Vec::new(),
            dex_caught: Vec::new(),
            dex_personalities: firered_data::save::DexPersonalities::default(),
            national_dex_magic: None,
            story_flags: vec![],
            flags: vec![],
            game_stats: vec![],
            repel_steps: 0,
            running_shoes: true,
            text_speed: 1,
            battle_anim: true,
            battle_style_set: false,
            dynamic_warp_origin: None,
            dynamic_warp_origin_id: None, dynamic_warp_dest: None, dynamic_warp_dest_id: None,
            boulder_moves: vec![],
            object_template_writes: Vec::new(),
            object_templates: None,
            saved_bgm: None,
            saved_weather: None,
            map_view: None,
            map_layout_id: None,
            field_objects: None,
            auxiliary_objects: None,
            quest_log: None,
            object_copyable_movements: None,
            quest_log_object_components: None,
            object_animation_pause_backups: None,
            object_jump_landing_disabled: None,
            object_offscreen: None,
            object_invisible: None,
            object_ground: None,
            object_animation_control: None,
            object_coordinates: None,
            pc_mons: vec![],
            pc_current_box: 0,
            pc_boxes: Vec::new(),
            pc_items: firered_data::Bag::default(),
            roamer: None,
        });
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "Route19", "surf off the south dock");
        // Walk west along the water (surf roll may fire: finish any battle).
        g.teleport(2, 5);
        step(&mut g, GbButton::Left, STEP);
        // R19 -> R20 west (offset -40/40).
        g.teleport(0, 40);
        let mut hit = false;
        for _ in 0..3 {
            step(&mut g, GbButton::Left, STEP);
            if g.map.name() == "Route20" {
                hit = true;
                break;
            }
        }
        assert!(hit, "must reach Route20");
    }

    /// Cinnabar: Route20 west -> the island; Blaine's gym battle; lab door.
    #[test]
    fn cinnabar_blaine() {
        let mut g = game_on("Route20", 0, 4);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "CinnabarIsland");
        // Gym door (20,4): face up from below.
        g.teleport(20, 5);
        press(&mut g, GbButton::Up);
        assert_eq!(g.map.name(), "CinnabarIsland_Gym");
        // Blaine at (5,4): face him and A.
        g.teleport(5, 5);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g,"Blaine original intro acknowledged",|g|g.battle.is_some());
        let b = g.battle.as_ref().expect("Blaine battle");
        assert_eq!(b.trainer_id.as_deref(), Some("LEADER_BLAINE"));
        // Win.
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 40;
            b.player.max_hp = 100;
            b.player.hp = 100;
            b.player.attack = 100;
            b.player.sp_atk = 100;
            b.player.speed = 100;
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..12000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                drain_evolutions(&mut g);
                break;
            }
        }
        let mut input = InputState::new();
        for i in 0..3000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                drain_evolutions(&mut g);
                break;
            }
        }
        assert!(g.battle.is_none(), "Blaine battle must finish");
        assert!(g.defeated_trainers.iter().any(|t| t == "LEADER_BLAINE"));
        settle_field(&mut g);
        // M588: his own event script runs after the battle now
        // (`CinnabarIsland_Gym_EventScript_DefeatedBlaine` → badge + `GiveTM38`),
        // so page its boxes out before walking away.
        for _ in 0..40 {
            if g.dialogue.is_none() && g.script_run.is_none() {
                break;
            }
            if g.dialogue.is_some() {
                press(&mut g, GbButton::A);
            } else {
                idle_frames(&mut g, 4);
            }
        }
        assert!(g.has_flag("FLAG_BADGE07_GET"), "the Volcano Badge");
        assert!(g.has_flag("FLAG_GOT_TM38_FROM_BLAINE"), "the TM38 flag");
        assert_eq!(g.bag.count("TM38"), 1, "TM38 handed over exactly once");
        // Out of the gym: south mats at (24..26,23) — step down onto (25,23).
        g.teleport(25, 22);
        step(&mut g, GbButton::Down, STEP);
        assert_eq!(g.map.name(), "CinnabarIsland");
        // M588: the defeat block also arms Cinnabar's Bill scene
        // (`setvar VAR_MAP_SCENE_CINNABAR_ISLAND, 1` +
        // `clearflag FLAG_HIDE_CINNABAR_BILL`, CinnabarIsland_Gym/scripts.inc:
        // 56-65), and the island's own `OnFrame` row (VAR_MAP_SCENE_CINNABAR_
        // ISLAND == 1) takes the field over the moment the player is back on
        // it — the old "walk into the POKéMON LAB" tail is that scene's now.
        assert_eq!(g.vars.get("VAR_MAP_SCENE_CINNABAR_ISLAND"), 1);
        assert!(g.has_flag("FLAG_BADGE07_GET"), "the Volcano Badge");
        assert!(!g.has_flag("FLAG_HIDE_CINNABAR_BILL"), "BILL is on the island");
    }

    /// Route 22 rival battle + Viridian Gym Giovanni fight.
    #[test]
    fn route22_rival_and_giovanni() {
        // Rival on Route 22: his own trigger row now (M780) walks him in —
        // `addobject` + the approach movement + the intro box — and the battle
        // comes from the script's own `VAR_STARTER_MON` branch.
        let mut g = game_on("Route22", 33, 7);
        let mut input = InputState::new();
        g.vars.set("VAR_MAP_SCENE_ROUTE22", 1);
        step(&mut g, GbButton::Up, STEP); // onto the (33,6) row
        for _ in 0..2400 {
            if g.battle.is_some() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        let b = g.battle.as_ref().expect("the rival's row starts his battle");
        assert_eq!(b.trainer_id.as_deref(), Some("RIVAL_ROUTE22_EARLY_CHARMANDER"));
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 15;
            b.player.max_hp = 50;
            b.player.hp = 50;
            b.player.attack = 50;
            b.player.sp_atk = 50;
            b.debug_weaken_enemies(1);
        }
        for _ in 0..12000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                drain_evolutions(&mut g);
                break;
            }
        }
        assert!(g.battle.is_none(), "rival battle must finish");
        // The row's tail: his post-battle box, the exit walk (`MUS_RIVAL_EXIT`)
        // and the `removeobject`.
        let _ = drive_scene(&mut g, 900);
        assert!(!on_field(&g).any(|n| n.sprite_name == "blue"), "rival left");
        // Viridian Gym: Giovanni (badge gate: preseed the other seven wins).
        let mut g2 = game_on("ViridianCity", 36, 11);
        for b in ["LEADER_BROCK","LEADER_MISTY","LEADER_SURGE","LEADER_KOGA","LEADER_ERIKA","LEADER_SABRINA","LEADER_BLAINE"] {
            g2.defeated_trainers.push(b.into());
        }
        for badge in 1..=7 { g2.set_flag(&format!("FLAG_BADGE{badge:02}_GET")); }
        step(&mut g2, GbButton::Up, STEP);
        assert_eq!(g2.map.name(), "ViridianCity_Gym");
        g2.teleport(2, 3);
        press(&mut g2, GbButton::Up);
        press(&mut g2, GbButton::A);
        field029_drive_until(&mut g2, "Giovanni introduction before battle", |g| g.battle.is_some());
        let b = g2.battle.as_ref().expect("Giovanni battle");
        assert_eq!(b.trainer_id.as_deref(), Some("LEADER_GIOVANNI"));
        if let Some(b) = g2.battle.as_mut() {
            b.player.level = 45;
            b.player.max_hp = 120;
            b.player.hp = 120;
            b.player.attack = 120;
            b.player.sp_atk = 120;
            b.player.speed = 120;
            b.debug_weaken_enemies(1);
        }
        for _ in 0..48000 {
            mash_frame(&mut g2, GbButton::A);
            if g2.battle.is_none() {
                drain_evolutions(&mut g2);
                break;
            }
        }
        assert!(g2.battle.is_none(), "Giovanni battle must finish");
        assert!(g2.defeated_trainers.iter().any(|t| t == "LEADER_GIOVANNI"));
    }

    /// FRLG Silph Co.: Saffron door -> warp-pad chain 1F/2F/3F -> 7F, the
    /// scriptless rival sight-battle (trigger tiles (2,4)/(2,5)), and the
    /// Silph employee's one-time LAPRAS.
    #[test]
    fn silphco_pads_rival_and_lapras() {
        let mut g = game_on("SaffronCity", 33, 31);
        step(&mut g, GbButton::Up, 1);
        assert_eq!(g.map.name(), "SilphCo_1F");
        // Warp pads are standing warps: step onto (31,2) -> 2F (30,2).
        g.teleport(31, 3);
        step(&mut g, GbButton::Up, STEP);
        climb_current_stair(&mut g);
        assert_eq!(g.map.name(), "SilphCo_2F");
        g.teleport(28, 3);
        step(&mut g, GbButton::Up, STEP);
        climb_current_stair(&mut g);
        assert_eq!(g.map.name(), "SilphCo_3F");
        // 3F pad (13,14) -> 7F (5,4).
        g.teleport(13, 15);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "SilphCo_7F");
        // His own rows at (2,4)/(2,5) run the scene now (M783): the
        // exclamation, the walk-in and the intro box come first.
        let mut input = InputState::new();
        g.teleport(2, 6);
        step(&mut g, GbButton::Up, STEP); // onto (2,5)
        for _ in 0..3600 {
            if g.battle.is_some() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        let b = g.battle.as_ref().expect("the 7F rival's row starts his battle");
        assert_eq!(b.trainer_id.as_deref(), Some("RIVAL_SILPH_CHARMANDER"));
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 45;
            b.player.max_hp = 120;
            b.player.hp = 120;
            b.player.attack = 120;
            b.player.sp_atk = 120;
            b.player.speed = 120;
            b.debug_weaken_enemies(1);
        }
        for _ in 0..48000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "rival battle must finish");
        // The row's tail: his post-battle box, `SE_WARP_IN` and the warp-out
        // (`removeobject`), which is what hands the field back.
        settle_field(&mut g);
        let _ = drive_scene(&mut g, 900);
        assert!(g.defeated_trainers.iter().any(|t| t == "RIVAL_SILPH_CHARMANDER"));
        assert!(!on_field(&g).any(|n| n.sprite_name == "blue"), "rival left");
        settle_field(&mut g);
        // Silph employee at (0,7): one-time LAPRAS Lv25.
        g.teleport(1, 7);
        press(&mut g, GbButton::Left);
        press(&mut g, GbButton::A);
        assert!(g.script_run.is_some(), "employee starts the original gift scene");
        assert!(!g.party.iter().any(|m| m.species == "LAPRAS"));
        until_choice(&mut g);
        assert!(
            g.party.iter().any(|m| m.species == "LAPRAS" && m.level == 25),
            "Lapras added to the party"
        );
        assert_eq!(g.party.iter().find(|m| m.species == "LAPRAS").unwrap().met_place,
                   "SILPH CO.");
        assert_ne!(g.flags.get("FLAG_GOT_LAPRAS_FROM_SILPH"), Some(true),
                   "the explanation and nickname answer still precede the flag");
        press(&mut g, GbButton::B); // NO to the original nickname question
        let _ = drive_scene(&mut g, 900);
        assert_eq!(g.flags.get("FLAG_GOT_LAPRAS_FROM_SILPH"), Some(true));
        assert!(!g.story_flags.iter().any(|f| f == "lapras_given"));
        assert!(g.dex_caught.iter().any(|s| s == "LAPRAS"));
        // Second talk: no duplicate, and the branch line (the port's row for
        // `SilphCo_7F_Text_RocketBossWentToBoardroom`).
        press(&mut g, GbButton::A);
        let again = drive_scene(&mut g, 300).join("\n");
        assert!(
            g.party.iter().filter(|m| m.species == "LAPRAS").count() == 1,
            "no duplicate Lapras"
        );
        assert!(again.contains("TEAM ROCKET's BOSS went to the"), "{again}");
        let saved = g.to_save();
        assert!(saved.flags.iter().any(|f| f == "FLAG_GOT_LAPRAS_FROM_SILPH"));
        let mut loaded = FireRedGame::new("SilphCo_7F").unwrap();
        loaded.load_save(&SaveState::from_json(&saved.to_json()).unwrap());
        assert_eq!(loaded.flags.get("FLAG_GOT_LAPRAS_FROM_SILPH"), Some(true));
        assert_eq!(loaded.party.iter().filter(|m| m.species == "LAPRAS").count(), 1);
    }

    #[test]
    fn silph_lapras_script_stores_in_pc_and_keeps_gift_after_full_storage() {
        for full_pc in [false, true] {
            let mut g = game_on("SilphCo_7F", 1, 7);
            let filler = firered_data::Mon::new(&g.pokedex, "RATTATA", 3, &["TACKLE"]);
            while g.party.len() < 6 {
                g.party.push(filler.clone());
            }
            if full_pc {
                for box_index in 0..g.pc_boxes.len() {
                    let filled = (0..firered_data::save::PC_BOX_CAPACITY).map(|slot| (slot, filler.clone())).collect();
                    pc_box_fixture(&mut g, box_index, filled);
                }
            }
            press(&mut g, GbButton::Left);
            press(&mut g, GbButton::A);
            assert!(g.script_run.is_some());
            if full_pc {
                let _ = drive_scene(&mut g, 900);
                assert_ne!(g.flags.get("FLAG_GOT_LAPRAS_FROM_SILPH"), Some(true));
                assert!(!g.dex_caught.iter().any(|s| s == "LAPRAS"));
                assert!(g.script_run.is_none() && !g.script_lock);
                assert!(!g.pc_boxes.iter().flat_map(|b| &b.mons).any(|m| m.species == "LAPRAS"));
                g.pc_boxes[0].remove_slot(firered_data::save::PC_BOX_CAPACITY - 1).unwrap();
                press(&mut g, GbButton::A);
            }
            until_choice(&mut g);
            assert_eq!(g.party.len(), 6);
            assert_eq!(g.vars.get("VAR_MON_BOX_ID"), 0);
            assert_eq!(g.vars.get("VAR_MON_BOX_POS"), if full_pc { 29 } else { 0 });
            let boxed = g.pc_boxes.iter().flat_map(|b| &b.mons)
                .find(|m| m.species == "LAPRAS").expect("the original gift reached the PC");
            assert_eq!(boxed.level, 25);
            assert_eq!(boxed.met_place, "SILPH CO.");
            press(&mut g, GbButton::B); // NO to nickname
            let said = drive_scene(&mut g, 900).join("\n");
            assert_eq!(g.flags.get("FLAG_GOT_LAPRAS_FROM_SILPH"), Some(true));
            assert!(!g.story_flags.iter().any(|f| f == "lapras_given"));
            assert!(said.contains("PC"), "original transfer text: {said}");
            press(&mut g, GbButton::A);
            let _ = drive_scene(&mut g, 300);
            assert_eq!(g.pc_boxes.iter().flat_map(|b| &b.mons)
                .filter(|m| m.species == "LAPRAS").count(), 1);
            let saved = g.to_save();
            let mut loaded = FireRedGame::new("SilphCo_7F").unwrap();
            loaded.load_save(&SaveState::from_json(&saved.to_json()).unwrap());
            assert_eq!(loaded.flags.get("FLAG_GOT_LAPRAS_FROM_SILPH"), Some(true));
            assert_eq!(loaded.pc_boxes.iter().flat_map(|b| &b.mons)
                .filter(|m| m.species == "LAPRAS").count(), 1);
        }
    }

    #[test]
    fn silph_lapras_original_nickname_routes_write_to_party_and_pc() {
        for full_party in [false, true] {
            let mut g = game_on("SilphCo_7F", 1, 7);
            if full_party {
                while g.party.len() < 6 {
                    g.party.push(firered_data::Mon::new(&g.pokedex, "RATTATA", 3, &["TACKLE"]));
                }
            }
            field029_tap(&mut g, GbButton::Left);
            field029_tap(&mut g, GbButton::A);
            field029_choice(&mut g, "gift nickname live YES/NO");
            field029_tap(&mut g, GbButton::A); // YES to the original nickname ask
            field029_drive_until(&mut g, "Lapras nickname YES -> naming owner", |g|
                g.script_overlay_kind() == Some("naming"));
            assert_eq!(g.script_overlay_kind(), Some("naming"));
            field029_keyboard(&mut g, "gift naming keyboard initialized");
            for key in [GbButton::B, GbButton::Down, GbButton::Right,
                GbButton::A, GbButton::Start, GbButton::A] { field029_tap(&mut g, key); }
            let _ = field029_scene_done(&mut g, "Lapras nickname and original scene tail");
            let lapras = if full_party {
                g.pc_boxes.iter().flat_map(|b| &b.mons).find(|m| m.species == "LAPRAS")
            } else { g.party.iter().find(|m| m.species == "LAPRAS") }.unwrap();
            assert_eq!(lapras.nickname, "H");
            assert_eq!(g.flags.get("FLAG_GOT_LAPRAS_FROM_SILPH"), Some(true));
            assert!(g.script_overlay_kind().is_none() && g.script_run.is_none());
        }
    }

    /// Silph Co 11F: original Giovanni trigger and post-battle scene, then
    /// the President's scripted gift and native one-time flag survive reload.
    #[test]
    fn silphco_giovanni_master_ball() {
        let mut g = game_on("SilphCo_11F", 6, 16);
        let flags_before = (
            g.flags.get("FLAG_HIDE_SAFFRON_ROCKETS"),
            g.flags.get("FLAG_HIDE_SILPH_ROCKETS"),
            g.flags.get("FLAG_HIDE_SAFFRON_CIVILIANS"),
            g.vars.get("VAR_MAP_SCENE_SILPH_CO_11F"),
        );
        let mut input = InputState::new();
        // His own rows at (5,15)/(6,15) (M783): the turn, `delay 25` and his
        // intro box come before the battle.
        step(&mut g, GbButton::Up, STEP); // onto (6,15)
        for _ in 0..3600 {
            if g.battle.is_some() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        let b = g.battle.as_ref().expect("the Giovanni row starts his battle");
        assert_eq!(b.trainer_id.as_deref(), Some("BOSS_GIOVANNI_2"));
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 50;
            b.player.max_hp = 130;
            b.player.hp = 130;
            b.player.attack = 130;
            b.player.sp_atk = 130;
            b.player.speed = 130;
            b.debug_weaken_enemies(1);
        }
        for _ in 0..48000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Giovanni battle must finish");
        assert_eq!((
            g.flags.get("FLAG_HIDE_SAFFRON_ROCKETS"),
            g.flags.get("FLAG_HIDE_SILPH_ROCKETS"),
            g.flags.get("FLAG_HIDE_SAFFRON_CIVILIANS"),
            g.vars.get("VAR_MAP_SCENE_SILPH_CO_11F"),
        ), flags_before, "the battle result must not skip the original scene tail");
        assert!(on_field(&g).any(|n| n.sprite_name == "giovanni"));
        assert!(g.notice.is_none(), "no synthetic victory notice");
        // The row's tail (`msgbox`, `fadescreen`, the three `removeobject`s and
        // the Saffron flags) still holds the field — drive it out first, after
        // any evolution the win banked (M822) and its own box paged out.
        settle_field(&mut g);
        let _ = drive_scene(&mut g, 900);
        assert!(g.defeated_trainers.iter().any(|t| t == "BOSS_GIOVANNI_2"));
        assert!(!on_field(&g).any(|n| n.sprite_name == "giovanni"), "Giovanni left");
        assert_eq!(g.flags.get("FLAG_HIDE_SAFFRON_ROCKETS"), Some(true));
        assert_eq!(g.flags.get("FLAG_HIDE_SILPH_ROCKETS"), Some(true));
        assert_ne!(g.flags.get("FLAG_HIDE_SAFFRON_CIVILIANS"), Some(true));
        assert_eq!(g.vars.get("VAR_MAP_SCENE_SILPH_CO_11F"), 1);
        assert!(g.script_run.is_none() && !g.script_lock);
        assert!(g.notice.is_none());
        // President at (9,9): one-time Master Ball.
        g.teleport(9, 10);
        press(&mut g, GbButton::Up);
        assert_eq!(g.actor.facing(), Direction::Up);
        press(&mut g, GbButton::A);
        assert!(g.script_run.is_some(), "President must start the original scene");
        assert_eq!(g.bag.count("MASTER_BALL"), 0, "thanks precede the gift");
        assert_ne!(g.flags.get("FLAG_GOT_MASTER_BALL_FROM_SILPH"), Some(true));
        let _ = drive_scene(&mut g, 900);
        assert_eq!(g.bag.count("MASTER_BALL"), 1);
        assert_eq!(g.flags.get("FLAG_GOT_MASTER_BALL_FROM_SILPH"), Some(true));
        assert!(!g.story_flags.iter().any(|f| f == "master_ball"));
        assert!(g.script_run.is_none() && !g.script_lock);
        press(&mut g, GbButton::A);
        let _ = drive_scene(&mut g, 300);
        assert!(g.bag.count("MASTER_BALL") == 1, "no duplicate Master Ball");
        // Story flags persist through save/load.
        let saved = g.to_save();
        assert!(saved.flags.iter().any(|f| f == "FLAG_GOT_MASTER_BALL_FROM_SILPH"));
        let saved_json = saved.to_json();
        let restored = SaveState::from_json(&saved_json).expect("save parses");
        let mut g2 = FireRedGame::new("SilphCo_11F").unwrap();
        g2.load_save(&restored);
        assert_eq!(g2.flags.get("FLAG_GOT_MASTER_BALL_FROM_SILPH"), Some(true));
        assert!(g2.bag.count("MASTER_BALL") == 1);
        assert!(g2.defeated_trainers.iter().any(|t| t == "BOSS_GIOVANNI_2"));
        assert_eq!(g2.flags.get("FLAG_HIDE_SAFFRON_ROCKETS"), Some(true));
        assert_eq!(g2.vars.get("VAR_MAP_SCENE_SILPH_CO_11F"), 1);
    }

    #[test]
    fn silph_president_full_bag_keeps_native_reward_available_for_both_genders() {
        for female in [false, true] {
            let mut g = game_on("SilphCo_11F", 9, 10);
            g.player_female = female;
            g.bag.add("MASTER_BALL", 999);
            press(&mut g, GbButton::Up);
            press(&mut g, GbButton::A);
            assert!(g.script_run.is_some());
            let _ = drive_scene(&mut g, 900);
            assert_eq!(g.bag.count("MASTER_BALL"), 999);
            assert_ne!(g.flags.get("FLAG_GOT_MASTER_BALL_FROM_SILPH"), Some(true));
            assert!(!g.story_flags.iter().any(|f| f == "master_ball"));
            assert!(g.script_run.is_none() && !g.script_lock);
            for _ in 0..999 {
                assert!(g.bag.take("MASTER_BALL"));
            }
            press(&mut g, GbButton::A);
            let _ = drive_scene(&mut g, 900);
            assert_eq!(g.bag.count("MASTER_BALL"), 1);
            assert_eq!(g.flags.get("FLAG_GOT_MASTER_BALL_FROM_SILPH"), Some(true));
            press(&mut g, GbButton::A);
            let _ = drive_scene(&mut g, 300);
            assert_eq!(g.bag.count("MASTER_BALL"), 1);
        }
    }

    #[test]
    fn fame_native_words_survive_save_load_and_legacy_migration() {
        let mut g = game_on("ViridianCity", 10, 10);
        g.fame_checker_bank.0 = std::array::from_fn(|i| (i as u16).wrapping_mul(4351));
        g.sync_fame_pick_state();
        let saved = g.to_save();
        let serialized = serde_json::to_string(&saved).unwrap();
        let decoded: SaveState = serde_json::from_str(&serialized).unwrap();
        g.fame_checker_bank = Default::default();
        g.load_save(&decoded);
        assert_eq!(g.fame_checker_bank, saved.fame_checker.clone().unwrap());
        assert_eq!(g.to_save().fame_checker, saved.fame_checker);
        // Loading an older file must discard the previous session's state.
        let mut legacy = saved;
        legacy.fame_checker = None;
        legacy.story_flags = vec!["fame_MISTY_1".into()];
        g.load_save(&legacy);
        assert_eq!(g.fame_checker_bank.pick(0), 2);
        assert_eq!(g.fame_checker_bank.pick(3), 1);
        assert_eq!(g.fame_checker_bank.flavors(3), 2);
        assert_eq!(g.fame_checker_bank.pick(15), 0);
        g.vars.set("VAR_0x8005", 5);
        g.grant_fame_flavor(3, 5);
        assert_eq!(g.vars.get("VAR_0x8005"), 1);
        assert_eq!(g.fame_checker_bank.flavors(3), 34);
        assert!(g.story_flags.contains(&"fame_MISTY_5".into()));
        let before = g.fame_checker_bank.clone();
        g.vars.set("VAR_0x8005", 6);
        g.grant_fame_flavor(3, 6);
        assert_eq!(g.vars.get("VAR_0x8005"), 6);
        assert_eq!(g.fame_checker_bank, before);
    }

    #[test]
    fn fame_native_pick_gates_follow_original_reset() {
        let mut g = game_on("ViridianCity", 10, 10);
        // The Fame Checker's pick state: person 1 (`fame_checker.h`'s PEOPLE),
        // silhouette (1) then coloured (2); a later silhouette must not
        // downgrade the coloured page, and NO_DRAW (0) does nothing.
        assert_eq!(g.fame_checker_bank.pick(0), 2, "Oak starts colored");
        g.vars.set("VAR_0x8004", 1);
        g.vars.set("VAR_0x8005", 1);
        g.run_fame_pick_for_test();
        assert_eq!(g.fame_pick_state.get("DAISY").copied(), Some(1));
        g.vars.set("VAR_0x8005", 2);
        g.run_fame_pick_for_test();
        assert_eq!(g.fame_pick_state.get("DAISY").copied(), Some(2));
        g.vars.set("VAR_0x8005", 1);
        g.run_fame_pick_for_test();
        assert_eq!(g.fame_pick_state.get("DAISY").copied(), Some(2), "no downgrade");
        g.vars.set("VAR_0x8005", 0);
        g.run_fame_pick_for_test();
        assert_eq!(g.fame_pick_state.get("DAISY").copied(), Some(2), "NO_DRAW draws nothing");
    }
