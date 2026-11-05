
    /// The island harbours' Tri Pass menu and the var that unlocks VERMILION
    /// (M1080): `EventScript_ChooseDestFromOneIsland`
    /// (data/scripts/seagallop.inc:3-13) swaps `MULTICHOICE_ISLAND_23` for
    /// `MULTICHOICE_SEAGALLOP_V23` at `VAR_MAP_SCENE_CINNABAR_ISLAND >= 4` —
    /// the value `CinnabarIsland_EventScript_ReturnFromSeviiIslands` writes.
    /// The row the menu gains is the crossing back to KANTO: Vermilion's pier.
    #[test]
    fn the_island_harbours_menu_gains_vermilion_at_cinnabar_4() {
        let mut g = game_on("OneIsland_Harbor", 8, 5);
        for (ticket_var, want) in [
            (3, vec!["TWO ISLAND", "THREE ISLAND", "EXIT"]),
            (4, vec!["VERMILION", "TWO ISLAND", "THREE ISLAND", "EXIT"]),
        ] {
            g.vars.set("VAR_MAP_SCENE_CINNABAR_ISLAND", ticket_var);
            g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
                label: "OneIsland_Harbor_EventScript_Sailor".to_string(),
                owner: None,
                frames: vec![("OneIsland_Harbor_EventScript_Sailor".to_string(), 0)],
                last_trainer: None, text_pointer: None,
                wait: ScriptWait::None,
                delay: 0,
            });
            // "Where do you want to sail?" (a plain box: A closes it), then
            // the list the script's own `multichoice` opens.
            field029_multichoice(&mut g, "One Island script destination list initialized");
            let rows: Vec<String> = g
                .multichoice
                .as_ref()
                .expect("the sailor's own list is up")
                .menu
                .rows
                .iter()
                .map(|r| r.label.clone())
                .collect();
            assert_eq!(rows, want, "the var {ticket_var} picks the list");
            // …and the debug state carries the same labels (the field M1080
            // added for exactly this: whose list the script opened).
            assert_eq!(
                g.debug_server_state()["mchoice"]["items"],
                serde_json::json!(want),
                "the harness sees the rows, not just their count"
            );
            assert_eq!(g.vars.get("VAR_0x8004"), 1, "SEAGALLOP_ONE_ISLAND");
            if ticket_var == 3 {
                // …and the list closes without sailing (B's own cancel).
                field029_tap(&mut g, GbButton::B);
                idle_frames(&mut g, 8);
                assert!(g.multichoice.is_none(), "B backs out of the list");
                field029_scene_done(&mut g, "sailor B -> field release");
                continue;
            }
            // VERMILION is row 0: A takes it, and `sSeag` docks at (23,32).
            field029_tap(&mut g, GbButton::A);
            field029_drive_until(&mut g, "Seagallop voyage -> Vermilion dock", |g|
                g.map.name() == "VermilionCity");
            assert_eq!(g.vars.get("VAR_0x8006"), 0, "the pick became VERMILION");
            assert_eq!(g.map.name(), "VermilionCity", "the ship docked in KANTO");
            assert_eq!(g.actor.tile(), (23, 32), "`sSeag`'s own Vermilion tile");
        }
    }

    /// The Center's send-off end to end (M1080): the four exit tiles'
    /// `LeaveOneIslandScene` (`OneIsland_PokemonCenter_1F/scripts.inc:413-470`)
    /// walks the pair out, hands the player to `EventScript_SetSail` with
    /// `SEAGALLOP_ONE_ISLAND → SEAGALLOP_CINNABAR_ISLAND`, and the crossing
    /// docks at Cinnabar's own (21,7) — where the street's OnFrame row
    /// (`…_ReturnFromSeviiIslands`) runs BILL's good-bye and the var to 4.
    #[test]
    fn the_centers_send_off_hands_the_player_to_cinnabar() {
        let mut g = game_on("OneIsland_PokemonCenter_1F", 11, 9);
        // The scene's own arming state: what the METEORITE hand-over leaves
        // (m31's edge) and the pair standing behind the counter.
        g.vars.set("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 2);
        g.vars.set("VAR_MAP_SCENE_CINNABAR_ISLAND", 2);
        g.clear_flag("FLAG_HIDE_ONE_ISLAND_POKECENTER_BILL");
        g.set_flag("FLAG_HIDE_LOSTELLE_IN_HER_HOME");
        g.enter_map("OneIsland_PokemonCenter_1F", 11, 9);
        assert!(g.vars.get("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F") == 2);
        // The southern-most exit tile (12,9) is one step east.
        step(&mut g, GbButton::Right, STEP);
        let mut send_off: Vec<String> = Vec::new();
        for _ in 0..9000 {
            if g.map.name() == "CinnabarIsland" {
                break;
            }
            if let Some(t) = field082_registered_text(&g) {
                if !send_off.contains(&t) {
                    send_off.push(t);
                }
            }
            press(&mut g, GbButton::A);
        }
        let text = send_off.join(" ");
        assert!(
            text.contains("head back to KANTO"),
            "the scene's own send-off line: {text:.220}"
        );
        assert_eq!(g.map.name(), "CinnabarIsland", "the crossing docked");
        assert_eq!(g.actor.tile(), (21, 7), "`sSeag`'s own Cinnabar tile");
        assert_eq!(
            g.vars.get("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F"),
            3,
            "the scene's own write"
        );
        assert_eq!(g.vars.get("VAR_MAP_SCENE_CINNABAR_ISLAND"), 3);
        assert!(g.has_flag("FLAG_HIDE_ONE_ISLAND_POKECENTER_BILL"));
        // …and the street's own row takes the field the moment it lands: the
        // good-bye, the `removeobject` (flag up) and the var the menu reads.
        let mut goodbye: Vec<String> = Vec::new();
        for _ in 0..4000 {
            if let Some(t) = field082_registered_text(&g) {
                if !goodbye.contains(&t) {
                    goodbye.push(t);
                }
            }
            if g.script_run.is_none()
                && g.dialogue.is_none()
                && g.vars.get("VAR_MAP_SCENE_CINNABAR_ISLAND") == 4
            {
                break;
            }
            press(&mut g, GbButton::A);
        }
        let text = goodbye.join(" ");
        assert!(text.contains("TRI-PASS") && text.contains("VERMILION"),
                "the box that names the menu's new row: {text:.240}");
        assert_eq!(g.vars.get("VAR_MAP_SCENE_CINNABAR_ISLAND"), 4);
        assert!(
            g.has_flag("FLAG_HIDE_CINNABAR_BILL"),
            "`removeobject` raised his hide flag"
        );
        assert!(
            g.has_flag("FLAG_HIDE_TWO_ISLAND_GAME_CORNER_LOSTELLE")
                && !g.has_flag("FLAG_HIDE_LOSTELLE_IN_HER_HOME"),
            "the scene sends her home"
        );
        assert!(
            on_field(&g).all(|n| n.tile().0 != 21 || !(7..=15).contains(&n.tile().1)),
            "the pier is empty: {:?}",
            on_field(&g).map(|n| (n.sprite_name.clone(), n.tile())).collect::<Vec<_>>()
        );
    }

    /// `setescapewarp` (M1079) is the Berry Forest's own OnTransition line —
    /// the warp DIG / ESCAPE ROPE come back to is Bond Bridge (12,6).
    #[test]
    fn the_berry_forest_escape_warp_is_the_scenes_own() {
        let mut g = game_on("ThreeIsland_BondBridge", 12, 7);
        g.escape_warp = None;
        g.enter_map("ThreeIsland_BerryForest", 6, 20);
        assert_eq!(
            g.escape_warp,
            Some(("ThreeIsland_BondBridge".to_string(), 12, 6)),
            "the map's own `setescapewarp MAP_THREE_ISLAND_BOND_BRIDGE, 12, 6`"
        );
    }

    /// setmaplayoutindex selects the whole native table entry, even when
    /// its tileset/dimensions differ from the current header's default.
    #[test]
    fn setmaplayoutindex_swaps_the_layouts_the_port_carries() {
        // The stub's own root only has to be a label in the **object** table
        // (`step_script` looks the run's root up there) — the command itself
        // reads the map the player is on.
        let root = "ThreeIsland_BerryForest_EventScript_Lostelle";
        let run = || ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: root.to_string(),
            owner: None,
            frames: vec![(root.to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        };
        let mut g = game_on("SeafoamIslands_B3F", 6, 16);
        // Both of the floor's drain boulders are still pushed out, so the
        // current is running and neither the port's own map-load path nor the
        // map's OnTransition swaps the layout.
        g.set_flag("FLAG_HIDE_SEAFOAM_B3F_BOULDER_1");
        g.set_flag("FLAG_HIDE_SEAFOAM_B3F_BOULDER_2");
        g.clear_flag("FLAG_STOPPED_SEAFOAM_B3F_CURRENT");
        g.enter_map("SeafoamIslands_B3F", 6, 16);
        assert_ne!(
            g.map.block_at(15, 5),
            0x0720,
            "the calm block is not there yet"
        );
        g.script_run = Some(run());
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {
            cmd: "setmaplayoutindex",
            args: vec!["LAYOUT_SEAFOAM_ISLANDS_B3F_CURRENT_STOPPED"],
        });
        g.tick_script_run_budget(1);
        assert_eq!(g.map.block_at(15, 5), 0x0720, "the calm layout landed");
        // A valid layout from another header still selects its complete
        // native geometry; SetCurrentMapLayout has no map-name guard.
        g.script_run = Some(run());
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {
            cmd: "setmaplayoutindex",
            args: vec!["LAYOUT_SEVEN_ISLAND_HOUSE_ROOM1_DOOR_OPEN"],
        });
        g.tick_script_run_budget(1);
        let id = firered_data::map_layouts::id_of("LAYOUT_SEVEN_ISLAND_HOUSE_ROOM1_DOOR_OPEN").unwrap();
        assert_eq!(g.map.layout_id(), id);
        let layout = firered_data::map_layouts::get(id).unwrap();
        assert_eq!((g.map.map_width(), g.map.map_height()), (layout.width, layout.height));
        assert_eq!(g.map.name(), "SeafoamIslands_B3F", "map identity/events remain unchanged");
    }

    /// The link club's own three commands (M1079): `erasebox` is the ROM's own
    /// no-op (its body has the `Menu_EraseWindowRect` call commented out),
    /// `hideobjectat` takes an object off the field **without** its flag, and
    /// `messageautoscroll` opens the box like `message` — and
    /// `BufferBigGuyOrBigGirlString` fills `{STR_VAR_1}` for the two Lostelles.
    #[test]
    fn the_link_clubs_own_commands_do_what_they_say() {
        let root = "ThreeIsland_BerryForest_EventScript_Lostelle";
        let run = || ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: root.to_string(),
            owner: None,
            frames: vec![(root.to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        };
        let mut g = game_on("ThreeIsland_BerryForest", 4, 10);
        assert!(on_field(&g)
            .any(|n| n.local_id.as_deref() == Some("LOCALID_BERRY_FOREST_LOSTELLE")));
        // `hideobjectat`: off the field, and her flag stays down.
        g.script_run = Some(run());
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {
            cmd: "hideobjectat",
            args: vec!["LOCALID_BERRY_FOREST_LOSTELLE", "0"],
        });
        g.tick_script_run_budget(1);
        assert!(
            !on_field(&g).any(|n| n.local_id.as_deref() == Some("LOCALID_BERRY_FOREST_LOSTELLE")),
            "hidden"
        );
        assert!(
            !g.has_flag("FLAG_HIDE_LOSTELLE_IN_BERRY_FOREST"),
            "no flag — a `removeobject` would have raised it"
        );
        // `erasebox`: the ROM's own no-op.
        g.script_run = Some(run());
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {
            cmd: "erasebox",
            args: vec!["0", "0", "29", "19"],
        });
        g.tick_script_run_budget(1);
        assert!(g.script_run.is_some(), "the run walked straight on");
        // `messageautoscroll` shows its text and does not wait for a press.
        g.script_run = Some(run());
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {
            cmd: "messageautoscroll",
            args: vec!["CableClub_Text_PleaseEnter"],
        });
        g.tick_script_run_budget(1);
        assert!(field082_registered_text(&g).is_some(), "the box is up");
        assert_eq!(
            g.script_run.as_ref().map(|r| r.wait.clone()),
            Some(ScriptWait::None),
            "like `message`, it does not wait for the box"
        );
        // `BufferBigGuyOrBigGirlString`: the two spellings.
        g.script_run = Some(run());
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {
            cmd: "special",
            args: vec!["BufferBigGuyOrBigGirlString"],
        });
        g.tick_script_run_budget(1);
        assert_eq!(g.script_strings[0], "Big guy");
        g.player_female = true;
        g.script_run = Some(run());
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {
            cmd: "special",
            args: vec!["BufferBigGuyOrBigGirlString"],
        });
        g.tick_script_run_budget(1);
        assert_eq!(g.script_strings[0], "Big girl");
    }

    /// `special Field_AskSaveTheGame` (M1079): the START menu's own save
    /// dialog, asked from a script — YES writes the slot and answers
    /// `VAR_RESULT` TRUE, NO answers FALSE and writes nothing. The repo's own
    /// `save.json` is put back on the way out (M879's guard), so the tree is
    /// left exactly as it was found.
    #[test]
    fn field_ask_save_the_game_answers_the_script() {
        let _guard = RestoreSaveFile::snapshot();
        // `EventScript_AskSaveGame` is a *label* in the corpus (the link
        // club's scenes `call` it), so it rides the table of one of them.
        let root = "TwoIsland_JoyfulGameCorner_EventScript_LostellesDaddy";
        let run = || ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: root.to_string(),
            owner: None,
            frames: vec![("EventScript_AskSaveGame".to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        };
        let mut g = game_on("TwoIsland_JoyfulGameCorner", 5, 8);
        // NO first: the box goes up, the answer is FALSE, nothing is written.
        g.script_run = Some(run());
        g.vars.set("VAR_RESULT", 9);
        g.tick_script_run_budget(1);
        assert_eq!(g.script_run.as_ref().map(|r| r.wait.clone()), Some(ScriptWait::Box));
        assert!(g.dialogue.as_ref().is_some_and(|d| d.text().contains("save the game")));
        g.resolve_choice(Some(1)); // NO
        assert_eq!(g.vars.get("VAR_RESULT"), 0, "the refusal lands in VAR_RESULT");
        assert!(g.save_dialog.is_none());
        // YES: the overwrite ask (the repo's slot exists), then the write.
        g.dialogue = None;
        g.script_run = Some(run());
        g.tick_script_run_budget(1);
        g.resolve_choice(Some(0)); // YES
        assert!(
            g.dialogue.as_ref().is_some_and(|d| d.text().contains("already a saved file")),
            "the ROM's own second question"
        );
        g.resolve_choice(Some(0)); // YES, overwrite
        assert_eq!(g.vars.get("VAR_RESULT"), 0, "task has not returned while saving");
        assert_eq!(
            g.script_run.as_ref().map(|r| r.wait.clone()),
            Some(ScriptWait::Box),
            "the run is parked on the SAVING… box"
        );
        // The printers and SE finish before the 60-frame delay releases it.
        for _ in 0..1000 {
            idle_frames(&mut g, 1);
            g.tick_script_run();
            if g.dialogue.is_none() {
                break;
            }
        }
        assert!(g.dialogue.is_none(), "the dialog came down");
        assert_eq!(g.vars.get("VAR_RESULT"), 1, "successful task returns TRUE");
        assert!(crate::storage::read_save().is_some(), "the slot was written");
    }

    /// The One Island sailor's Tri Pass menu (M1079): the two-island leg's own
    /// first hop is a `multichoice` pick — TWO ISLAND is the first row — and
    /// the crossing docks at `sSeag`'s (8,5).
    #[test]
    fn the_one_island_sailor_sails_to_two_island() {
        let mut g = game_on("OneIsland_Harbor", 8, 5);
        g.vars.set("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 1);
        g.teleport(8, 5);
        g.actor.set_facing(Direction::Down); // he stands at (8,6), south of the pier
        field029_tap(&mut g, GbButton::A);
        // "Ahoy, there! Where do you want to sail?" is a plain box; the A that
        // closes it drops into the sailor's own `multichoice`
        // (`EventScript_ChooseDestFromOneIsland`'s `MULTICHOICE_ISLAND_23`).
        field029_multichoice(&mut g, "One Island sailor Tri Pass list initialized");
        assert!(g.multichoice.is_some(), "the Tri Pass menu is up");
        assert_eq!(g.vars.get("VAR_0x8004"), 1, "SEAGALLOP_ONE_ISLAND");
        assert_eq!(
            g.multichoice.as_ref().unwrap().rows(),
            ["TWO ISLAND", "THREE ISLAND", "EXIT"],
            "the One Island menu before the Vermilion page opens"
        );
        field029_tap(&mut g, GbButton::A); // row 0: TWO ISLAND
        field029_drive_until(&mut g, "Seagallop voyage -> Two Island dock", |g|
            g.map.name() == "TwoIsland_Harbor");
        assert_eq!(g.vars.get("VAR_0x8006"), 2, "the pick became TWO ISLAND");
        assert_eq!(g.map.name(), "TwoIsland_Harbor", "the ship docked");
        assert_eq!(g.actor.tile(), (8, 5), "at `sSeag`'s own dock tile");
    }

    #[test]
    fn scripted_gift_egg_storage_and_failure() {
        let mut g=game_on("PalletTown",8,8);
        while g.party.len()<6 {g.party.push(g.party[0].clone());}
        g.run_gift_mon(&["SPECIES_TOGEPI"],true);
        assert_eq!(g.vars.get("VAR_RESULT"),1);
        let egg=g.pc_boxes.iter().flat_map(|b|&b.mons).find(|m|m.species=="TOGEPI").unwrap().clone();
        assert!(egg.is_egg);assert!(!g.dex_caught.iter().any(|s|s=="TOGEPI"));
        let save:SaveState=serde_json::from_str(&serde_json::to_string(&g.to_save()).unwrap()).unwrap();
        g.load_save(&save);
        assert!(g.pc_boxes.iter().flat_map(|b|&b.mons).any(|m|m.species=="TOGEPI"&&m.is_egg&&m.ot_id==g.trainer_id));
        for b in &mut g.pc_boxes {while b.mons.len()<firered_data::save::PC_BOX_CAPACITY {b.mons.push(egg.clone());}}
        let before=serde_json::to_string(&g.party).unwrap();
        g.run_gift_mon(&["SPECIES_TOGEPI"],true);
        assert_eq!(g.vars.get("VAR_RESULT"),2);assert_eq!(serde_json::to_string(&g.party).unwrap(),before);
        assert!(!g.dex_caught.iter().any(|s|s=="TOGEPI"));
    }

    /// Sevii side quests (§4.8c/§4.8a): the egg gentleman's TOGEPI (full
    /// party refuses), and the Memorial Pillar elder's two-visit TM42.
    #[test]
    fn togepi_egg_and_memorial_tm42() {
        let mut g = game_on("FiveIsland_WaterLabyrinth", 14, 12);
        g.actor.set_facing(Direction::Up);
        g.party[0].friendship = 254;
        talk_and_drive(&mut g, 2000);
        assert!(!g.has_flag("FLAG_GOT_TOGEPI_EGG"), "254 friendship is not enough");
        assert!(!g.has_flag("FLAG_NO_ROOM_FOR_TOGEPI_EGG"));
        g.party[0].friendship = 255;
        while g.party.len() < 6 {
            g.party.push(firered_data::Mon::new(&g.pokedex, "RATTATA", 5, &["TACKLE"]));
        }
        let text = talk_and_drive(&mut g, 2000).join(" ");
        assert!(text.contains("space"), "{text}");
        assert!(g.has_flag("FLAG_NO_ROOM_FOR_TOGEPI_EGG"));
        assert!(!g.has_flag("FLAG_GOT_TOGEPI_EGG"));
        // Once he offered the egg, returning with room skips the friendship
        // recheck; the original ReturnForEgg branch owns that promise.
        g.party.truncate(1);
        g.party[0].friendship = 0;
        talk_and_drive(&mut g, 2000);
        let egg = g.party.iter().find(|m| m.species == "TOGEPI").expect("gift egg");
        assert!(egg.is_egg);
        assert_eq!(egg.level, 5);
        assert_eq!(egg.met_level, 0);
        assert_eq!(egg.language, 1);
        assert_eq!(egg.ot_id, g.trainer_id);
        assert_eq!(egg.egg_steps, g.pokedex.species("TOGEPI").unwrap().egg_cycles);
        assert!(!g.dex_caught.iter().any(|s| s == "TOGEPI"), "only hatching records the species");
        assert!(g.has_flag("FLAG_GOT_TOGEPI_EGG"));
        talk_and_drive(&mut g, 2000);
        assert_eq!(g.party.iter().filter(|m| m.species == "TOGEPI").count(), 1);
        let save = g.to_save();
        g.load_save(&save);
        assert!(g.party[1].is_egg, "saved eggs remain unhatched");
        assert_eq!(g.party[1].language, 1);

        // Original Memorial Man never rewards repeated conversation. TM42
        // is thanks for placing Lemonade at Tectonix's grave.
        let mut g2=game_on("FiveIsland_MemorialPillar",8,45);g2.text_speed=2;g2.actor.set_facing(Direction::Up);
        for _ in 0..2 {
            field082_tap(&mut g2,GbButton::A);field082_finish(&mut g2,"original Memorial Man conversation");
            assert_eq!(g2.bag.count("TM42"),0);assert!(!g2.has_flag("FLAG_GOT_TM42_AT_MEMORIAL_PILLAR"));
        }
        g2.actor.place(9,44,Direction::Up);
        field082_tap(&mut g2,GbButton::A);field082_finish(&mut g2,"original memorial without a drink");assert_eq!(g2.bag.count("TM42"),0);
        assert!(g2.bag.add("LEMONADE",1));field082_tap(&mut g2,GbButton::A);field082_wait_choice(&mut g2,"original Lemonade offering");
        assert_eq!(g2.bag.count("LEMONADE"),1);assert_eq!(g2.bag.count("TM42"),0);
        field082_tap(&mut g2,GbButton::Down);field082_tap(&mut g2,GbButton::A);field082_finish(&mut g2,"decline offering");assert_eq!(g2.bag.count("LEMONADE"),1);
        field082_tap(&mut g2,GbButton::A);field082_wait_choice(&mut g2,"accept offering");field082_tap(&mut g2,GbButton::A);field082_finish(&mut g2,"original Lemonade offering and TM42 thanks");
        assert_eq!(g2.bag.count("LEMONADE"),0);assert_eq!(g2.bag.count("TM42"),1);assert!(g2.has_flag("FLAG_GOT_TM42_AT_MEMORIAL_PILLAR"));
        g2.actor.place(8,45,Direction::Up);field082_tap(&mut g2,GbButton::A);field082_finish(&mut g2,"original Memorial Man repeat after TM42");assert_eq!(g2.bag.count("TM42"),1);
    }

    #[test]
    fn egg_gentleman_specials_use_non_egg_lead_and_original_trainer() {
        let mut g = game_on("FiveIsland_WaterLabyrinth", 14, 12);
        g.party[0].is_egg = true;
        g.party[0].friendship = 70;
        let mut fainted = firered_data::Mon::new(&g.pokedex, "TOGEPI", 5, &["GROWL"]);
        fainted.hp = 0;
        fainted.friendship = 255;
        fainted.ot_id = g.trainer_id;
        g.party.push(fainted);
        g.run_stmt_stub("specialvar", vec!["VAR_RESULT", "GetLeadMonFriendship"]);
        assert_eq!(g.vars.get("VAR_RESULT"), 6, "a fainted non-egg is still the lead");
        g.run_stmt_stub("setvar", vec!["VAR_0x8004", "SPECIES_TOGEPI"]);
        g.run_stmt_stub("specialvar", vec!["VAR_RESULT", "PlayerPartyContainsSpeciesWithPlayerID"]);
        assert_eq!(g.vars.get("VAR_RESULT"), 1);
        g.party[1].ot_id ^= 1;
        g.run_stmt_stub("specialvar", vec!["VAR_RESULT", "PlayerPartyContainsSpeciesWithPlayerID"]);
        assert_eq!(g.vars.get("VAR_RESULT"), 0, "other trainers' Togepi do not trigger Daisy's line");
        g.party[1].ot_id = g.trainer_id;
        g.party[1].is_egg = true;
        g.run_stmt_stub("specialvar", vec!["VAR_RESULT", "PlayerPartyContainsSpeciesWithPlayerID"]);
        assert_eq!(g.vars.get("VAR_RESULT"), 0, "species-or-egg excludes unhatched eggs");
    }

    #[test]
    fn gift_egg_hatches_on_zero_check_and_only_one_egg_per_check() {
        let mut g = game_on("PalletTown", 6, 8);
        g.run_giveegg("SPECIES_TOGEPI");
        g.run_giveegg("SPECIES_PICHU");
        g.party[1].egg_steps = 1;
        g.party[2].egg_steps = 0;
        g.daycare_breeding.step_counter = 254;
        g.daycare_step_tick();
        assert!(g.party[1].is_egg, "decrementing one to zero does not hatch yet");
        assert!(g.party[2].is_egg, "the ready step queues its field script without changing the egg");
        assert_eq!(g.vars.get("VAR_0x8004"), 2);
        hatch_until_animation(&mut g);
        assert!(!g.party[2].is_egg);
        hatch_finish_without_nickname(&mut g);
        g.daycare_step_tick();
        assert_eq!(g.daycare_breeding.step_counter, 0, "the original u8 counter wraps naturally");
        for _ in 0..254 { g.daycare_step_tick(); }
        assert!(g.party[1].is_egg);
        g.party[2].is_egg = true;
        g.party[2].egg_steps = 0;
        g.daycare_step_tick();
        assert_eq!(g.vars.get("VAR_0x8004"), 1);
        hatch_until_animation(&mut g);
        assert!(!g.party[1].is_egg);
        assert!(g.party[2].is_egg, "only the first ready egg is processed this check");
        let hatched = &g.party[1];
        assert_eq!(hatched.friendship, 120);
        assert_eq!(hatched.language, 2);
        assert_eq!(hatched.met_level, 0);
        assert_eq!(hatched.met_place, "PALLET TOWN");
        assert_eq!(hatched.ot_id, g.trainer_id);
        assert!(hatched.nickname.is_empty(), "the hatch restores the species name");
    }

    /// The original sailor requires both an event ticket and its enable flag.
    /// These fixtures represent an already completed distribution; they do not
    /// claim that the revision-0 Mystery Gift receiving flow is implemented.
    #[test]
    fn ticket_routes_to_event_islands() {
        // Celio's own talk is the compiled scene and grants no tickets.
        let mut g2b = game_on("OneIsland_PokemonCenter_1F", 15, 7);
        press(&mut g2b, GbButton::Up); // face Celio (15,6)
        press(&mut g2b, GbButton::A);
        drive_scene(&mut g2b, 400);
        assert_eq!(g2b.bag.count("MYSTIC_TICKET"), 0);
        assert_eq!(g2b.bag.count("AURORA_TICKET"), 0);
        for (ticket, enable, shown, label, harbor) in [
            ("MYSTIC_TICKET", "FLAG_ENABLE_SHIP_NAVEL_ROCK", "FLAG_SHOWN_MYSTIC_TICKET", "NAVEL ROCK", "NavelRock_Harbor"),
            ("AURORA_TICKET", "FLAG_ENABLE_SHIP_BIRTH_ISLAND", "FLAG_SHOWN_AURORA_TICKET", "BIRTH ISLAND", "BirthIsland_Harbor"),
        ] {
            for (has_ticket, enabled) in [(false, false), (false, true), (true, false), (true, true)] {
                let mut g = game_on("VermilionCity", 24, 32);
                g.vars.set("VAR_MAP_SCENE_VERMILION_CITY", 3);
                g.vars.set("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 5);
                g.bag.add("RAINBOW_PASS", 1);
                if has_ticket { g.bag.add(ticket, 1); }
                if enabled { g.set_flag(enable); }
                g.set_player_facing(Direction::Down);
                field029_tap(&mut g, GbButton::A);
                if !(has_ticket && enabled) {
                    field029_drive_until(&mut g, "ineligible event route keeps ordinary Sevii list", |g|
                        g.script_overlay_kind() == Some("seagallop"));
                    assert!(!g.has_flag(shown), "{ticket}: item={has_ticket} flag={enabled}");
                    assert!(g.multichoice.is_none());
                    assert!(!g.seagallop_rows_for_test(0).iter().any(|row| row == label));
                    field029_tap(&mut g, GbButton::B);
                    field029_scene_done(&mut g, "cancel ordinary Sevii destination list");
                    assert_eq!(g.map.name(), "VermilionCity");
                    continue;
                }
                field029_multichoice(&mut g, "event ticket is shown to the physical sailor");
                assert!(g.has_flag(shown));
                assert_eq!(g.multichoice.as_ref().unwrap().rows(), ["SEVII ISLANDS", label, "EXIT"]);
                field029_tap(&mut g, GbButton::Down);
                field029_tap(&mut g, GbButton::A);
                field029_drive_until(&mut g, "event voyage reaches its original harbor", |g|
                    g.map.name() == harbor);
                assert_eq!(g.actor.tile(), (8, 5));
                field029_scene_done(&mut g, "event harbor releases the player");
                ferry_test_sail_from_sailor(&mut g, "VERMILION", "VermilionCity");
                assert_eq!(g.actor.tile(), (23, 32));
                assert_eq!(g.bag.count(ticket), 1, "the original ticket is not consumed");
            }
        }
    }

    /// The original meeting owns movement, introduction, gifts and release.
    /// Champion status and an existing Town Map select independent branches.
    #[test]
    fn the_one_island_pc_runs_the_celio_meeting_from_data() {
        for tag in ["on_frame", "on_transition", "on_load"] {
            assert!(
                FireRedGame::map_script_wired("OneIsland_PokemonCenter_1F", tag),
                "the Center's `{tag}` script has to be wired"
            );
        }
        for champion in [false, true] {
            for has_map in [false, true] {
                let mut g = game_on("OneIsland_PokemonCenter_1F", 9, 9);
                if champion {
                    g.set_flag("FLAG_SYS_GAME_CLEAR");
                }
                if has_map {
                    assert!(g.bag.add("TOWN_MAP", 1));
                    g.set_flag("FLAG_HIDE_TOWN_MAP");
                    g.vars.set("VAR_MAP_SCENE_PALLET_TOWN_RIVALS_HOUSE", 2);
                }
                g.enter_map("OneIsland_PokemonCenter_1F", 9, 9);
                field029_wait_until(&mut g, "original OnFrame meeting admission", |g| {
                    g.script_run.is_some()
                });
                let bill = on_field(&g)
                    .find(|n| n.script == "OneIsland_PokemonCenter_1F_EventScript_Bill")
                    .expect("BILL is on the field");
                assert_eq!(bill.tile(), (9, 8), "BILL's first-meeting tile");
                let celio = on_field(&g)
                    .find(|n| n.script == "OneIsland_PokemonCenter_1F_EventScript_Celio")
                    .expect("CELIO is on the field");
                assert_eq!(celio.tile(), (15, 6), "CELIO's first-meeting tile");
                let said = field029_scene_done(&mut g, "complete Celio meeting and release");
                assert_eq!(g.vars.get("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F"), 1);
                assert!(g.has_flag("FLAG_SYS_SEVII_MAP_123"));
                assert!(g.has_flag("FLAG_SYS_PC_STORAGE_DISABLED"));
                for item in ["METEORITE", "TRI_PASS", "TOWN_MAP"] {
                    assert_eq!(g.bag.count(item), 1, "{item} received once");
                }
                assert!(
                    said.iter().any(|text| text.contains("METEORITE")),
                    "{said:?}"
                );
                // Preserve the source LF inside both introductions, rather
                // than expecting a phrase across two physical rows.
                let reigning = "CELIO, this is RED, the\nreigning POKéMON CHAMP!";
                let rising = "CELIO, this is RED, a rising\ncontender as the POKéMON CHAMP!";
                assert!(
                    said.iter()
                        .any(|text| text == if champion { reigning } else { rising }),
                    "{said:?}"
                );
                assert!(
                    !said
                        .iter()
                        .any(|text| text == if champion { rising } else { reigning }),
                    "{said:?}"
                );
                let page = "RED received an extra page\nfor the TOWN MAP!";
                let map = "RED received\na TOWN MAP!";
                assert!(
                    said.iter()
                        .any(|text| text == if has_map { page } else { map }),
                    "{said:?}"
                );
                assert!(
                    !said
                        .iter()
                        .any(|text| text == if has_map { map } else { page }),
                    "{said:?}"
                );
                assert_eq!(g.vars.get("VAR_MAP_SCENE_PALLET_TOWN_RIVALS_HOUSE"), 2);
                assert!(g.has_flag("FLAG_HIDE_TOWN_MAP"));
                // Re-entering the actual map must not repeat its OnFrame scene.
                g.enter_map("OneIsland_PokemonCenter_1F", 9, 9);
                idle_frames(&mut g, 60);
                assert!(g.script_run.is_none() && !g.script_lock_all);
                for item in ["METEORITE", "TRI_PASS", "TOWN_MAP"] {
                    assert_eq!(g.bag.count(item), 1, "no duplicate {item} on return");
                }
            }
        }
    }

    /// M1074：`special InitRoamer` —— 网络机房的蓝宝石一幕放的野兽。
    /// Celio 的编译脚本在 Sapphire 一幕末尾 `special InitRoamer`，port 的
    /// 兽种跟着初选御三家（`GetRoamerSpecies`）。
    #[test]
    fn the_sapphire_scene_unleashes_the_roamer() {
        let mut g = game_on("OneIsland_PokemonCenter_1F", 15, 7);
        g.vars.set("VAR_STARTER_MON", 2);
        assert!(g.roamer.is_none(), "nothing roams before the machine");
        g.vars
            .set("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 1);
        g.set_flag("FLAG_RECOVERED_SAPPHIRE");
        g.bag.add("SAPPHIRE", 1);
        press(&mut g, GbButton::Up); // face Celio (15,6)
        talk_and_drive(&mut g, 8000);
        assert!(g.has_flag("FLAG_SYS_CAN_LINK_WITH_RS"));
        assert!(g.bag.count("SAPPHIRE") == 0, "the gem went in the machine");
        let roamer = g.roamer.as_ref().expect("the beast is out");
        assert_eq!(roamer.species, "SUICUNE", "CHARMANDER's starter line");
    }

    /// M1084：调试面的队伍行带上**每招还剩多少 PP**（`moves` 的同序兄弟）。
    /// 一条捕猎团要打上百场，主力的四招合计 PP 就是它的续航上限；带里没有
    /// PP 道具、商店也不卖，宝可梦中心是唯一能回满的地方 —— 驱动的"回满"
    /// 政策靠这个字段判断，不再靠猜（M1083 §5 的白out 账：SCRATCH/CUT/
    /// STRENGTH/METAL_CLAW 合计 115 PP，整团 ~100 场）。
    #[test]
    fn the_debug_state_carries_the_pp_of_each_move() {
        let mut g = game_on("PalletTown", 8, 12);
        let state = g.debug_server_state();
        let lead = &state["party"][0];
        let moves: Vec<String> = lead["moves"]
            .as_array()
            .expect("moves")
            .iter()
            .map(|m| m.as_str().unwrap().to_string())
            .collect();
        let pp: Vec<u64> = lead["pp"]
            .as_array()
            .expect("pp (M1084)")
            .iter()
            .map(|v| v.as_u64().expect("PP is numeric"))
            .collect();
        assert!(!moves.is_empty(), "the starter knows moves");
        assert_eq!(moves.len(), pp.len(), "one PP counter per move slot");
        let dex = firered_data::pokedex::Pokedex::shared();
        for (name, pp) in moves.iter().zip(pp.iter()) {
            let table = dex.move_(name).map(|m| m.pp as u64).unwrap_or(0);
            assert_eq!(*pp, table, "{name}'s fresh PP is the move's own");
        }
        // …and it is the *remaining* PP, not the book value: spend the first
        // slot and read it back.
        g.party[0].moves[0].1 = 3;
        let state = g.debug_server_state();
        assert_eq!(state["party"][0]["pp"][0], 3, "the spent slot reads 3");
    }

    /// Dunsparce Tunnel prospector (§4.14): flavor talk until the National
    /// Dex, then a one-time NUGGET (FRLG FLAG_GOT_NUGGET_FROM_DUNSPARCE_
    /// TUNNEL).
    #[test]
    fn dunsparce_prospector_nugget() {
        let mut g = game_on("ThreeIsland_DunsparceTunnel", 5, 3);
        // Pre-Dex he stands by the west wall (6,3), flavor talk only.
        assert!(on_field(&g).any(|n| n.script
            == "ThreeIsland_DunsparceTunnel_EventScript_Prospector"
            && n.tile() == (6, 3)));
        press(&mut g, GbButton::Right); // face him
        field082_tap(&mut g, GbButton::A);
        assert!(g.script_run.is_some());
        assert!(field082_read_text(&mut g,"pre-Dex original prospecting line").contains("gold"));
        field082_finish(&mut g,"pre-Dex original facing and release");
        assert_eq!(g.bag.count("NUGGET"), 0);
        // Post-Dex (fresh load applies the DUG_OUT layout): the prospector
        // is back at his dig (23,2), reachable through the opened east
        // corridor that now also exposes the Port shortcut warp (25,5).
        // The question is the ROM's `IsNationalPokedexEnabled` (M1082), so the
        // save carries the pair Oak's scene writes — the port's own
        // `national_dex_ready` marker alone must not dig the room out.
        g.story_flags.push("national_dex_ready".into());
        let marker_only = g.to_save();
        let mut gm = FireRedGame::new("ThreeIsland_DunsparceTunnel").unwrap();
        gm.load_save(&marker_only);
        assert!(
            on_field(&gm).any(|n| n.script
                == "ThreeIsland_DunsparceTunnel_EventScript_Prospector"
                && n.tile() == (6, 3)),
            "the Hall-of-Fame marker is not the National Dex: he stays west"
        );
        assert!(gm.map.is_blocked(25, 4), "and the corridor stays shut");
        drop(gm);
        g.vars.set("VAR_NATIONAL_DEX", 0x6258);
        g.set_flag("FLAG_SYS_NATIONAL_DEX");
        g.national_dex_magic = 0xB9;
        // Granting the Dex within a visit does not execute OnTransition.
        // Continue preserves that visit's still-closed layout.
        let unentered = g.to_save();
        let mut kept = FireRedGame::new("ThreeIsland_DunsparceTunnel").unwrap();
        kept.load_save(&unentered);
        assert!(kept.map.is_blocked(25, 4), "Continue does not choose a new layout from changed flags");
        // A real new entry runs SetLayoutDugOut, then the saved layout survives.
        g.enter_map("ThreeIsland_DunsparceTunnel", 5, 3);
        let save = g.to_save();
        let mut g2 = FireRedGame::new("ThreeIsland_DunsparceTunnel").unwrap();
        g2.load_save(&save);
        assert!(!on_field(&g2).any(|n| n.script == "ThreeIsland_DunsparceTunnel_EventScript_Prospector"),
            "the eastern dig is outside the saved western viewport");
        g2.teleport(23, 1);
        assert!(
            on_field(&g2).any(|n| n.script
                == "ThreeIsland_DunsparceTunnel_EventScript_Prospector"
                && n.tile() == (23, 2)),
            "prospector back at the dig"
        );
        assert!(!g2.map.is_blocked(25, 4), "dug-out corridor open");
        g2.teleport(23, 1);
        press(&mut g2, GbButton::Down); // face him (23,2)
        field082_tap(&mut g2, GbButton::A);
        field082_finish(&mut g2,"original gift at the eastern dig");
        assert_eq!(g2.bag.count("NUGGET"), 1);
        assert!(g2.has_flag("FLAG_GOT_NUGGET_FROM_DUNSPARCE_TUNNEL"));
        field082_tap(&mut g2, GbButton::A);
        field082_finish(&mut g2,"original repeat gift branch");
        assert_eq!(g2.bag.count("NUGGET"), 1, "no repeat");
    }

    /// Tanoby chambers (§4.6): the Unown tables stay silent until the key
    /// puzzle unlocks the ruins (FRLG UnlockedTanobyOrAreNotInTanoby).
    #[test]
    fn tanoby_chambers_unlocked_encounters() {
        let mut g = game_on("SevenIsland_TanobyRuins_MoneanChamber", 10, 3);
        // Locked: crossing the chamber grass never rolls.
        for i in 0..80 {
            let btn = if i % 2 == 0 { GbButton::Right } else { GbButton::Left };
            step(&mut g, btn, STEP);
            pump_encounter(&mut g);
            assert!(g.battle.is_none() && g.pending_encounter.is_none(), "locked");
        }
        // Unlocked: UNOWN Lv25 rolls in.
        g.set_flag("FLAG_SYS_UNLOCKED_TANOBY_RUINS");
        let mut rolled = None;
        for i in 0..400 {
            let btn = if i % 2 == 0 { GbButton::Right } else { GbButton::Left };
            step(&mut g, btn, STEP);
            pump_encounter(&mut g);
            if let Some(b) = g.battle.as_ref() {
                rolled = Some((b.enemy.species.clone(), b.enemy.level));
                break;
            }
        }
        assert_eq!(rolled, Some(("UNOWN".to_string(), 25)));
    }

    /// A trainer battle's own opening (M728): `CreateBattleStartTask(
    /// GetTrainerBattleTransition(), 0)` plays the same `Task_Intro` blinks a
    /// wild encounter does, then the row's body and `FadeScreenBlack` — and the
    /// battle the port built waits behind all of it.
    #[test]
    fn trainer_battle_intro_runs_the_blinks_then_hands_over() {
        // Every table row's own bodies are ported now, so the gap this pins
        // the blink + handoff with is the League's mugshot scene
        // (`Transition::Mugshot`: the Elite Four's own transition, still the
        // recorded gap). The rows themselves have their own tests
        // (`..._plays_the_pokeball_trail` and friends).
        let mut g = game_on("MtMoon_1F", 5, 5);
        g.start_trainer_battle("ELITE_FOUR_AGATHA");
        assert!(g.battle.is_some(), "the battle is built up front");
        assert!(g.trainer_intro.is_some(), "the field keeps the frame");
        let mut frames = 0;
        let mut input = InputState::new();
        loop {
            input.begin_frame();
            g.update(&input);
            frames += 1;
            if g.trainer_intro.is_none() {
                break;
            }
            assert!(frames < 60, "the intro never ended");
        }
        // `Task_Intro`'s 32 blink frames, the chain's hand-over frame, then the
        // body (a recorded gap — the ball trail has no port yet, so it is over
        // at once) and one black frame of `FadeScreenBlack`.
        assert_eq!(frames, 35, "32 blinks, the hand-over, the body and the blackout");
        assert_eq!(g.fade_level, 0.0, "the blackout is over");
        assert!(g.battle.is_some(), "the battle takes the frame next");
    }

    /// A loss to a gym leader must still run the whiteout wake-up to its end
    /// (M729): the pending `trainerbattle` script goes with the battle, the
    /// player wakes at the centre, and the heal scene hands the field back.
    #[test]
    fn a_trainer_loss_whiteout_hands_the_field_back() {
        let mut g = game_on("PewterCity_Gym", 6, 6);
        g.last_heal = Some(("PewterCity_PokemonCenter_1F".into(), 7, 4));
        g.last_heal_warp = firered_data::heal_locations::LastHealWarp::from_legacy(g.last_heal.as_ref());
        g.start_trainer_battle("LEADER_BROCK");
        pump_trainer_intro(&mut g);
        assert!(g.battle.is_some(), "the leader's battle is up");
        // A 1 HP starter against a guaranteed damaging move checks the actual
        // loss pipeline independently of the trainer's sampled choice.
        {
            let b=g.battle.as_mut().unwrap();
            b.player.hp=1;b.player.moves=vec![("SPLASH".into(),40)];
            b.enemy.moves=vec![("TACKLE".into(),35)];
        }
        for _ in 0..1600 {
            press(&mut g, GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "the loss ended the battle");
        assert_eq!(g.battle_outcome, 2, "a loss");
        // …then the black hold, the wake-up message and the heal scene, whose
        // own boxes page on A like any other (`settle_whiteout`'s own habit).
        let mut after = 0;
        while after < 3000
            && (g.whiteout_blackout.is_some()
                || g.whiteout_text.is_some()
                || g.script_lock
                || g.script_run.is_some())
        {
            if g.debug_dialogue_open() || g.whiteout_text.is_some() {
                press(&mut g, GbButton::A);
            } else {
                idle_frames(&mut g, 1);
            }
            after += 1;
        }
        assert!(after < 3000, "the whiteout never let the field go: mode {:?} map {:?} lock {} dialogue {:?} run {:?} wait {:?} text {}",
            g.debug_state()["mode"], g.map.name(), g.script_lock,
            field082_registered_text(&g),
            g.script_run.as_ref().map(|r| r.label.clone()),
            g.script_run.as_ref().map(|r| format!("{:?}", r.wait)),
            g.whiteout_text.is_some());
        assert_eq!(g.map.name(), "PewterCity_PokemonCenter_1F", "woke at the centre");
        assert!(g.battle.is_none() && g.double_battle.is_none(), "the battle is over");
        assert!(g.script_run.is_none(), "and so is the leader's script");
        // The player wakes *on the counter tile*: a stray A there is the
        // nurse's own ask, and it has to run to its end like any other
        // dialogue (a guide that taps A at the counter must not be able to
        // leave the field locked).
        press(&mut g, GbButton::A);
        // The heal inside the ask is the same 185-frame animation plus its
        // `MUS_HEAL` fanfare, so the bound has to clear both.
        for _ in 0..600 {
            if g.debug_dialogue_open() || g.whiteout_text.is_some() || g.multichoice.is_some() {
                press(&mut g, GbButton::A);
            } else if g.script_run.is_some() {
                idle_frames(&mut g, 1);
            } else {
                break;
            }
        }
        // A second loss and its wake-up: the heal scene must release the
        // field again (the first one's lock is not re-entrant).
        g.start_trainer_battle("LEADER_BROCK");
        pump_trainer_intro(&mut g);
        for _ in 0..3000 {
            press(&mut g, GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none() && g.battle_outcome == 2, "lost again");
        let mut again = 0;
        while again < 3000
            && (g.whiteout_blackout.is_some()
                || g.whiteout_text.is_some()
                || g.script_lock
                || g.script_run.is_some())
        {
            if g.debug_dialogue_open() || g.whiteout_text.is_some() || g.multichoice.is_some() {
                press(&mut g, GbButton::A);
            } else {
                idle_frames(&mut g, 1);
            }
            again += 1;
        }
        assert!(again < 3000, "the second wake-up never let the field go");
        assert!(
            !g.script_lock,
            "the nurse's own ask let the field go: wait {:?} movements {} dialogue {:?} run {:?} heal {:?} busy {:?} frame {}",
            g.script_run.as_ref().map(|r| r.wait.clone()),
            g.movements.len(),
            field082_registered_text(&g),
            g.script_run.as_ref().map(|r| r.label.clone()),
            g.poke_heal.map(|h| (h.frame, h.placed, h.total)),
            g.sfx.fanfare_busy_until(),
            g.sfx.frame()
        );
        assert!(g.script_run.is_none(), "…and ended");
    }

    /// The WATER row's two bodies (M733): `WAVE` when the wild mon is below
    /// the lead's level, `RIPPLE` otherwise.
    #[test]
    fn wild_encounter_intro_plays_the_water_bodies() {
        // Route 12's dock tile is surfable water, so the map answers the water
        // transition type (`MetatileBehavior_IsSurfable`). A L5 lead against a
        // L3 wild mon: 3 < 5, so the row's first body.
        let mut g = game_on("Route12", 19, 65);
        g.pending_encounter = Some(("TENTACOOL".to_string(), 3));
        let mut input = InputState::new();
        let mut frames = 0;
        let mut edges = Vec::new();
        loop {
            input.begin_frame();
            g.update(&input);
            frames += 1;
            if let Some(intro) = &g.encounter_intro {
                assert_eq!(intro.transition.id(), 0x11, "the WAVE body");
                if intro.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES {
                    if let Some(wave) = &intro.wave {
                        edges.push(wave.visible(0).map(|(x, _)| x));
                    }
                }
            } else {
                break;
            }
            assert!(frames < 200, "the intro never ended");
        }
        assert_eq!(
            frames,
            INTRO_BLINK_FRAMES as usize
                + INTRO_HANDOVER_FRAMES as usize
                + firered_data::battle_transition::WAVE_FRAMES
        );
        // The body's first step has already moved `tX` on by its eight, so
        // the first *recorded* edge is a few pixels in, not zero.
        assert!(matches!(edges.first(), Some(Some(x)) if *x < 20), "the row starts whole");
        assert!(edges.iter().any(|e| e.is_some_and(|x| x > 100)), "and sweeps in");
        assert_eq!(edges.last(), Some(&None), "and is gone by the end");

        // The same water with a L9 wild mon: 9 is not below 5, the second body.
        let mut g = game_on("Route12", 19, 65);
        g.pending_encounter = Some(("TENTACOOL".to_string(), 9));
        let mut frames = 0;
        let mut phases = Vec::new();
        loop {
            input.begin_frame();
            g.update(&input);
            frames += 1;
            if let Some(intro) = &g.encounter_intro {
                assert_eq!(intro.transition.id(), 0x10, "the RIPPLE body");
                if intro.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES {
                    if let Some(r) = &intro.ripple {
                        phases.push(r.phase());
                    }
                }
            } else {
                break;
            }
            assert!(frames < 200, "the intro never ended");
        }
        assert_eq!(
            frames,
            INTRO_BLINK_FRAMES as usize
                + INTRO_HANDOVER_FRAMES as usize
                + firered_data::battle_transition::RIPPLE_FRAMES
        );
        assert!(phases.contains(&1), "the wave phase runs");
        assert!(phases.contains(&2), "…and the palette fade");
        assert_eq!(g.battle.as_ref().unwrap().enemy.species, "TENTACOOL");
    }

    /// M1012: `Slice`的 per-row pass and its screen row 0.
    #[test]
    fn the_slice_pass_shifts_every_row_but_the_first() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        // A row of distinct pixels, so a shift is visible: `x = 0..240` in the
        // red channel.
        for y in 0..SCREEN_H as usize {
            for x in 0..SCREEN_W as usize {
                let o = (y * SCREEN_W as usize + x) * 4;
                fb.data[o] = x as u8;
                fb.data[o + 1] = 0;
                fb.data[o + 2] = 0;
                fb.data[o + 3] = 0xFF;
            }
        }
        // 8 px in, the row-159-equivalent window still covering the left 30 px.
        crate::game::slice_shift_rows(&mut fb, 8, 1..SCREEN_H as i32);
        crate::game::slice_window(&mut fb, 8, 30);
        let red = |x: usize, y: usize| fb.data[(y * SCREEN_W as usize + x) * 4];
        // Rows 1..159 read the row above the one they write: screen row 1 is
        // the *even* row of the buffer (row 0), scrolled right.
        assert_eq!(red(10, 1), 2, "row 1 shifted right by 8 (even buffer row 0)");
        assert_eq!(red(10, 2), 18, "row 2 shifted left by 8 (odd buffer row 1)");
        assert_eq!(red(0, 1), 0, "…and the black band it leaves on its left");
        assert_eq!(red(0, 0), 0, "row 0's content is drawn by `slice_row0`");
        assert_ne!(red(29, 0), 0, "…and row 0's window keeps [0, 30)");
        assert_eq!(red(30, 0), 0, "…painting the backdrop from 30 on");
    }

    /// The water bodies' own post-passes (M733).
    #[test]
    fn the_water_bodies_draw_their_own_frames() {
        use dotzuki_engine::render_config::RenderConfig;
        let px = |fb: &FrameBuffer, x: usize, y: usize| {
            let o = (y * SCREEN_W as usize + x) * 4;
            [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
        };
        // WAVE: the rows' own edges are black on their left and the field
        // right of them.
        let mut wave = firered_data::battle_transition::WaveState::new();
        for _ in 0..8 {
            wave.step();
        }
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(255, 0, 0),
        );
        wave_transition(&mut fb, &wave);
        let (edge0, _) = wave.visible(0).unwrap();
        assert!(edge0 > 0, "the sweep has moved in: {edge0}");
        assert_eq!(px(&fb, 0, 0), [0, 0, 0], "left of the edge");
        assert_eq!(px(&fb, (edge0 + 4) as usize, 0), [255, 0, 0], "right of it");

        // RIPPLE: screen row y takes field row y + offset(y) — and offset(y) is
        // the buffer's row y - 1 (M1008's row account), while row 0 is not the
        // effect's at all. So the one white row of the field lands on exactly
        // the rows whose own offset points back at it.
        let mut ripple = firered_data::battle_transition::RippleState::new();
        for _ in 0..10 {
            ripple.step();
        }
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        // A field with one white row to follow.
        for x in 0..SCREEN_W as usize {
            let o = (40 * SCREEN_W as usize + x) * 4;
            fb.data[o..o + 4].copy_from_slice(&[255, 255, 255, 255]);
        }
        row_offsets(&mut fb, &ripple);
        for y in 0..SCREEN_H as usize {
            let from = (y as i32 + ripple.offset(y)).clamp(0, SCREEN_H as i32 - 1);
            let want = from == 40;
            assert_eq!(
                px(&fb, 10, y) == [255, 255, 255],
                want,
                "row {y} is field row {from}"
            );
        }
        assert_eq!(ripple.offset(0), 0, "and row 0 keeps the field's own scroll");
    }

    /// The trainer CAVE row's second body (M736): `BIG_POKEBALL` — the ball
    /// that cross-fades in over the field, shimmers, and closes its circle.
    #[test]
    fn trainer_battle_intro_plays_the_big_pokeball() {
        // Mt. Moon with the L5 starter against a L6 trainer: the enemy is not
        // below it, so the row's second body is the ball.
        let mut g = game_on("MtMoon_1F", 5, 5);
        g.start_trainer_battle("BUG_CATCHER_RICK");
        assert_eq!(
            g.trainer_intro.as_ref().unwrap().transition,
            firered_data::battle_transition::Transition::BigPokeball
        );
        let mut input = InputState::new();
        let mut frames = 0;
        let mut alphas = Vec::new();
        loop {
            input.begin_frame();
            g.update(&input);
            frames += 1;
            match &g.trainer_intro {
                Some(intro) => {
                    if intro.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES {
                        if let Some(big) = &intro.big {
                            alphas.push(big.alpha());
                        }
                    }
                }
                None => break,
            }
            assert!(frames < 300, "the intro never ended");
        }
        assert_eq!(
            frames,
            INTRO_BLINK_FRAMES as usize
                + INTRO_HANDOVER_FRAMES as usize
                + firered_data::battle_transition::BIG_POKEBALL_FRAMES
                + 1
        );
        assert_eq!(alphas.first(), Some(&(0, 16)), "the ball starts invisible");
        assert!(alphas.iter().any(|&(ball, _)| ball > 0), "…and fades in");
        assert!(g.battle.is_some(), "the battle takes the frame");
    }

    /// The ball's own post-pass (M736): the ball's own tiles over the field,
    /// cross-faded, shimmered and finally masked to a circle.
    ///
    /// The row account of M1008: during the shimmer `REG_WIN0H` still carries
    /// the *field's* own pair (the DMA only feeds the circle), so the port must
    /// show the field through the ball's gaps — the ROM's own playback has every
    /// shimmer frame at a mean luminance of 160..185 with the ball's silhouette
    /// measurable in it — and in the circle phase the black outside each row's
    /// own chord is the buffer's row `y - 1`.
    #[test]
    fn the_big_pokeball_shimmers_before_it_masks() {
        use dotzuki_engine::render_config::RenderConfig;
        let px = |fb: &FrameBuffer, x: usize, y: usize| {
            let o = (y * SCREEN_W as usize + x) * 4;
            [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
        };
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(255, 0, 255),
        );
        // Mid-shimmer (`PatternWeave_Blend1`, the ball's own layer already
        // half in): the mask is nowhere near yet.
        let mut big = firered_data::battle_transition::BigPokeballState::new();
        while big.alpha().0 < 8 {
            big.step();
        }
        assert!(!big.masking(), "the circle only starts in its own phase");
        fb.clear(Rgba::rgb(255, 0, 255));
        big_pokeball(&mut fb, &big);
        let field_px = (0..SCREEN_H as usize)
            .flat_map(|y| (0..SCREEN_W as usize).map(move |x| (x, y)))
            .filter(|&(x, y)| px(&fb, x, y) == [255, 0, 255])
            .count();
        assert!(field_px > 0, "the field still shows through the ball's gaps");

        // …and the circle phase: every row's black run is the span the state
        // hands out, which is the buffer's row above it.
        let mut big = firered_data::battle_transition::BigPokeballState::new();
        while big.radius() == 0 {
            big.step();
        }
        while big.radius() > 40 {
            big.step();
        }
        assert!(big.masking(), "the circle owns the frame now");
        fb.clear(Rgba::rgb(255, 0, 255));
        big_pokeball(&mut fb, &big);
        let mut outside_black = true;
        let mut inside_content = 0;
        for y in 0..SCREEN_H as usize {
            let span = big.circle_visible(y);
            for x in 0..SCREEN_W as usize {
                let inside = span.is_some_and(|(x1, x2)| (x as i32) >= x1 && (x as i32) < x2);
                if !inside && px(&fb, x, y) != [0, 0, 0] {
                    outside_black = false;
                }
                if inside && px(&fb, x, y) != [0, 0, 0] {
                    inside_content += 1;
                }
            }
        }
        assert!(outside_black, "everything outside each row's chord is the backdrop");
        assert!(inside_content > 0, "and the circle's own pixels show through");
    }

    /// The ball's own post-pass (M736): the ball's own tiles over the field,
    /// cross-faded, shimmered and finally masked to a circle.
    #[test]
    fn the_big_pokeball_draws_its_layer() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut big = firered_data::battle_transition::BigPokeballState::new();
        // Run to the point the ball owns the screen and the circle is closing.
        while big.alpha() != (16, 0) {
            big.step();
        }
        while big.radius() > 40 {
            big.step();
        }
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(255, 0, 255),
        );
        big_pokeball(&mut fb, &big);
        let px = |fb: &FrameBuffer, x: usize, y: usize| {
            let o = (y * SCREEN_W as usize + x) * 4;
            [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
        };
        // The centre is inside the circle (the ball's own art, not the
        // magenta field), a corner is outside it and black.
        assert_ne!(px(&fb, 120, 80), [255, 0, 255], "the centre shows the ball");
        assert_eq!(px(&fb, 0, 0), [0, 0, 0], "the corner is masked away");
    }

    /// The FLASH row's first body (M735): a darkened cave takes `BLUR` — the
    /// mosaic blocks growing over the field while it fades to black.
    #[test]
    fn the_flash_row_plays_the_blur() {
        // Mt. Moon with the field's flash state up: the map answers the flash
        // transition type, and a wild mon below the lead's level takes the
        // row's first body.
        let mut g = game_on("MtMoon_1F", 5, 5);
        g.flash_active = true;
        g.pending_encounter = Some(("ZUBAT".to_string(), 3));
        let mut input = InputState::new();
        let mut frames = 0;
        let mut sizes = Vec::new();
        loop {
            input.begin_frame();
            g.update(&input);
            frames += 1;
            if let Some(intro) = &g.encounter_intro {
                assert_eq!(intro.transition.id(), 0x0A, "the BLUR body");
                if intro.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES {
                    if let Some(blur) = &intro.blur {
                        sizes.push(blur.mosaic());
                    }
                }
            } else {
                break;
            }
            assert!(frames < 200, "the intro never ended");
        }
        assert_eq!(
            frames,
            INTRO_BLINK_FRAMES as usize
                + INTRO_HANDOVER_FRAMES as usize
                + firered_data::battle_transition::BLUR_FRAMES
        );
        assert!(sizes.iter().any(|&s| s >= 2), "the mosaic grew: {sizes:?}");
        assert!(sizes.iter().all(|&s| (1..=15).contains(&s)), "…and stayed in range");
        assert!(g.battle.is_some(), "the battle takes the frame");

        // A trainer battle on the same darkened cave reads the same row: the
        // second body is GRID_SQUARES, already in place from M732.
        let mut g = game_on("MtMoon_1F", 5, 5);
        g.flash_active = true;
        g.party[0].level = 30;
        g.start_trainer_battle("BUG_CATCHER_RICK");
        assert_eq!(
            g.trainer_intro.as_ref().unwrap().transition,
            firered_data::battle_transition::Transition::Blur
        );
        g.party[0].level = 5;
        let mut g = game_on("MtMoon_1F", 5, 5);
        g.flash_active = true;
        g.start_trainer_battle("BUG_CATCHER_RICK");
        assert_eq!(
            g.trainer_intro.as_ref().unwrap().transition,
            firered_data::battle_transition::Transition::GridSquares
        );
    }

    /// The blur's own post-pass (M735): each pixel takes the one at its own
    /// block's corner.
    #[test]
    fn the_blur_draws_its_mosaic_blocks() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut blur = firered_data::battle_transition::BlurState::new();
        for _ in 0..10 {
            blur.step();
        }
        assert!(blur.mosaic() >= 3, "the blocks are up: {}", blur.mosaic());
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(255, 0, 0),
        );
        // A single white pixel in the second block of the top row.
        fb.data[4 * 4..4 * 4 + 4].copy_from_slice(&[255, 255, 255, 255]);
        fb.data[0..4].copy_from_slice(&[0, 0, 0, 255]);
        blur_transition(&mut fb, &blur);
        let px = |fb: &FrameBuffer, x: usize, y: usize| {
            let o = (y * SCREEN_W as usize + x) * 4;
            [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
        };
        let size = blur.mosaic() as usize;
        // The block's own corner decides the whole block: the black corner
        // covers 0..size, the white one the block after it.
        assert_eq!(px(&fb, 0, 0), [0, 0, 0], "the first block's corner");
        assert_eq!(px(&fb, size - 1, 0), [0, 0, 0], "…stretched over it");
        assert_eq!(px(&fb, size, 0), [255, 255, 255], "the second block's corner");
        assert_eq!(px(&fb, 2 * size - 1, 0), [255, 255, 255], "…and its own stretch");
        assert_eq!(px(&fb, 2 * size, 0), [255, 0, 0], "the field beyond");
    }

    /// The Pewter Center's "Mystery Event Club" woman (M742): her corpus script
    /// (`MysteryEventClub_EventScript_Woman`) runs the profile flow — the
    /// `multichoice` ask, the Easy Chat picker with the profile's own **four**
    /// fields (`EASY_CHAT_TYPE_PROFILE`), and a cancel that records nothing.
    #[test]
    fn the_profile_woman_records_the_trainer_card_profile() {
        let mut g = game_on("PewterCity_PokemonCenter_1F", 13, 3);
        let mut g = talk_to_profile_woman(g);
        let chat = g.profile_chat.as_ref().expect("the profile picker opened");
        assert_eq!(chat.count, 4, "the profile writes four words, not nine");
        // Straight back out: B asks the screen's own cancel question and YES
        // takes it (`Cancel_HandleYesNoMenu`: `gSpecialVar_Result = 0`).
        chat_press(&mut g, GbButton::B);
        chat_press(&mut g, GbButton::Up); // native cancel defaults NO
        chat_press(&mut g, GbButton::A);
        assert!(g.profile_chat.is_none(), "the picker handed the field back");
        assert_eq!(g.vars.get("VAR_RESULT"), 0, "B cancels (`WasEasyChatSaved`)");
        // The screen's teardown is where the ROM sets the trainer-card flag
        // and answers the passphrase in `VAR_0x8004` — a cancel still does
        // both (src/easy_chat_2.c:191-198).
        assert!(g.has_flag("FLAG_SYS_SET_TRAINER_CARD_PROFILE"), "the flag is set");
        assert_eq!(g.vars.get("VAR_0x8004"), 1, "the typed words are not the passphrase");
        assert!(g.easy_chat_profile.is_empty(), "nothing was recorded");
        assert!(g.script_gaps.is_empty(), "every line she says is in the corpus");
        // Observe the actual published field window, then acknowledge its
        // raw printer waits. Legacy Dialogue is no longer the script owner.
        let said = field082_finish(&mut g, "cancel trainer card profile");
        assert!(
            said.iter().any(|t| t.starts_with("Oh, you've decided not to?")),
            "the cancel branch speaks: {said:?}"
        );
        // And the flag now routes her to the "we meet again" opening
        // (`goto_if_set FLAG_SYS_SET_TRAINER_CARD_PROFILE`).
        let mut g = talk_to_profile_woman(g);
        let chat = g.profile_chat.as_ref().expect("the second talk opens the picker after the ask");
        assert_eq!(chat.count, 4);
    }

    /// The same woman, written through: four words committed, `VAR_RESULT`
    /// TRUE, and the profile read back two words to a line
    /// (`ConvertEasyChatWordsToString`'s own layout).
    #[test]
    fn the_profile_woman_writes_the_profile_through() {
        let mut g = game_on("PewterCity_PokemonCenter_1F", 13, 3);
        let mut g = talk_to_profile_woman(g);
        // Four fields, each filled with the first group's first word: A on a
        // field opens the group list, A on the group its word list, A on the
        // word drops it in and hands the screen back. The cursor walks the
        // 2 × 2 grid — down to the second row, right along it, up again.
        for step in [GbButton::Down, GbButton::Right, GbButton::Up] {
            fill_profile_field(&mut g);
            chat_press(&mut g, step);
        }
        fill_profile_field(&mut g);
        let typed = g.profile_chat.as_ref().unwrap().edited();
        let first = typed[0].clone();
        assert!(!first.is_empty(), "a word landed in every field");
        assert!(typed.iter().all(|w| *w == first), "all four are the same word: {typed:?}");
        // START asks "Your PROFILE / Is as shown okay?"; YES writes it.
        chat_press(&mut g, GbButton::Start);
        chat_press(&mut g, GbButton::A);
        assert!(g.profile_chat.is_none(), "the picker handed the field back");
        assert!(g.has_flag("FLAG_SYS_SET_TRAINER_CARD_PROFILE"), "the flag is set");
        assert_eq!(g.vars.get("VAR_RESULT"), 1, "a changed message is a write");
        assert_eq!(g.easy_chat_profile.len(), 4, "the profile holds four words");
        assert!(g.easy_chat_profile.iter().all(|w| *w == first), "what was typed");
        // `EventScript_GaveProfile` reads it back out (two words to a line),
        // waits out an 80-frame `delay`, and closes on
        // `Text_ProfileSaysSomethingAboutYou`.
        let mut said: Vec<String> = Vec::new();
        for _ in 0..240 {
            if let Some(d) = g.dialogue.as_ref() {
                let t = d.text().to_string();
                let closing = t.starts_with("Hmhm");
                if said.last() != Some(&t) {
                    said.push(t);
                }
                if closing {
                    break;
                }
            }
            if g.script_run.is_none() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        let laid_out = format!("{first} {first}\n{first} {first}");
        assert!(
            said.iter().any(|t| t.contains(&laid_out)),
            "the message lays the four words out 2 × 2 ({laid_out:?}): {said:?}"
        );
        assert!(
            said.iter().any(|t| t.starts_with("Hmhm")),
            "and closes with `Text_ProfileSaysSomethingAboutYou`: {said:?}"
        );
    }

    /// M743 — the message box's own life, straight from `src/scrcmd.c`: a bare
    /// `message` opens the box and **does not wait** (:1264-1272), so the next
    /// command runs with it still on screen; `waitmessage` then waits for the
    /// *printer*, not for the player (`IsFieldMessageBoxHidden` is the flag the
    /// box's own draw task clears when the printer stops, src/field_message_box.c:
    /// 46-53, :128); `closemessage` (:1307-1311) and `release`/`releaseall`
    /// (:1235-1252) put it away.
    #[test]
    fn a_message_does_not_wait_and_waitmessage_waits_for_the_printer() {
        // `PalletTown_EventScript_FatMan` is two statements long
        // (`msgbox …, end`): the stub takes the first, so the `end` behind it is
        // what runs right after — which is the whole point.
        let root = "PalletTown_EventScript_FatMan";
        let run = |pc: usize| ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: root.to_string(),
            owner: None,
            frames: vec![(root.to_string(), pc)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        };
        let mut g = game_on("PalletTown", 10, 10);
        g.script_run = Some(run(0));
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {
            cmd: "message",
            args: vec!["Text_HiWeMeetAgain"],
        });
        g.tick_script_run();
        assert_eq!(
            field082_registered_text(&g).as_deref(),
            Some("Hi! We meet again!"),
            "the box opened"
        );
        assert!(
            g.script_run.is_none(),
            "and the run went straight on through the `end` behind it"
        );
        // `waitmessage` parks on the printer, and the printer alone frees it:
        // no press anywhere.
        g.script_run = Some(run(1));
        g.stub_stmt = Some(firered_data::object_scripts::Stmt { cmd: "waitmessage", args: vec![] });
        g.tick_script_run();
        assert_eq!(
            g.script_run.as_ref().map(|r| r.wait.clone()),
            Some(ScriptWait::FieldPrinter),
            "`waitmessage` parks on the printer"
        );
        for _ in 0..600 {
            idle_frames(&mut g, 1);
            if g.script_run.as_ref().map(|r| r.wait.clone()) != Some(ScriptWait::FieldPrinter) {
                break;
            }
        }
        assert_ne!(
            g.script_run.as_ref().map(|r| r.wait.clone()),
            Some(ScriptWait::FieldPrinter),
            "the printer finished by itself"
        );
        assert!(field082_registered_text(&g).is_some(), "and the box is still on screen");
        // `closemessage` puts it away (and the `end` behind it ends the run).
        g.script_run = Some(run(0));
        g.stub_stmt = Some(firered_data::object_scripts::Stmt { cmd: "closemessage", args: vec![] });
        g.tick_script_run();
        assert!(field082_registered_text(&g).is_none(), "`closemessage` hid the box");
        // `release` does too, for a box a bare `message` left open.
        g.script_run=Some(run(0));
        g.stub_stmt=Some(firered_data::object_scripts::Stmt{cmd:"message",args:vec!["Text_HiWeMeetAgain"]});
        g.tick_script_run();
        assert_eq!(g.native_field_message.debug()["script_owner"],"Legacy");
        assert!(g.dialogue.is_none(),"real script printer, no synthetic Dialogue");
        g.script_run = Some(run(0));
        g.stub_stmt = Some(firered_data::object_scripts::Stmt { cmd: "release", args: vec![] });
        g.tick_script_run();
        assert!(field082_registered_text(&g).is_none(), "`release` hid it");
    }

    /// `checkitemspace` asks the bag (M744): `CheckBagHasSpace` is per stack
    /// and per pocket (src/item.c:167-199), and the port's bag has carried that
    /// model since M578 — the command just never used it.
    #[test]
    fn checkitemspace_asks_the_bag() {
        let root = "PalletTown_EventScript_FatMan";
        let run = || ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: root.to_string(),
            owner: None,
            frames: vec![(root.to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        };
        let check = |g: &mut FireRedGame, item: &'static str| -> u16 {
            g.script_run = Some(run());
            g.stub_stmt = Some(firered_data::object_scripts::Stmt {
                cmd: "checkitemspace",
                args: vec![item, "1"],
            });
            g.tick_script_run();
            g.vars.get("VAR_RESULT")
        };
        let mut g = game_on("PalletTown", 10, 10);
        g.bag = firered_data::Bag::default();
        // A stack that can still grow takes one more…
        g.bag.add("POTION", 998);
        assert_eq!(check(&mut g, "ITEM_POTION"), 1, "998 + 1 still fits the stack");
        // …and FR/LG's answer for a stack already at the cap is no
        // (src/item.c:186-191: the one stack decides, no other is looked at).
        g.bag.add("POTION", 1);
        assert_eq!(g.bag.count("POTION"), 999);
        assert_eq!(check(&mut g, "ITEM_POTION"), 0, "the stack is at MAX_ITEM_QUANTITY");
        // A full *pocket* refuses a new stack too: ITEMS holds 42
        // (include/constants/global.h:36).
        const STOCK: [&str; 42] = [
            "POTION", "ANTIDOTE", "BURN_HEAL", "ICE_HEAL", "AWAKENING", "PARALYZE_HEAL",
            "FULL_RESTORE", "MAX_POTION", "HYPER_POTION", "SUPER_POTION", "FULL_HEAL",
            "REVIVE", "MAX_REVIVE", "FRESH_WATER", "SODA_POP", "LEMONADE", "MOOMOO_MILK",
            "ENERGY_POWDER", "ENERGY_ROOT", "HEAL_POWDER", "REVIVAL_HERB", "ETHER",
            "MAX_ETHER", "ELIXIR", "MAX_ELIXIR", "LAVA_COOKIE", "BLUE_FLUTE", "YELLOW_FLUTE",
            "RED_FLUTE", "BLACK_FLUTE", "WHITE_FLUTE", "BERRY_JUICE", "SACRED_ASH",
            "SHOAL_SALT", "SHOAL_SHELL", "RED_SHARD", "BLUE_SHARD", "YELLOW_SHARD",
            "GREEN_SHARD", "HP_UP", "PROTEIN", "IRON",
        ];
        let mut g = game_on("PalletTown", 10, 10);
        g.bag = firered_data::Bag::default();
        for name in STOCK {
            assert!(g.bag.add(name, 1), "{name} took a slot");
        }
        assert!(!g.bag.can_add("CARBOS", 1), "the 42 slots are gone");
        assert_eq!(check(&mut g, "ITEM_CARBOS"), 0, "no room for a new stack");
        // The same pocket with one slot free says yes.
        g.bag.take("IRON");
        assert_eq!(check(&mut g, "ITEM_CARBOS"), 1, "one slot opened up");
    }

    /// `finditem` runs the ROM's own pickup script (M745): `Std_FindItem` +
    /// `EventScript_PickUpItem` add the item, play the fanfare and print "found
    /// one X!" and the put-away box — and with a full pocket
    /// `EventScript_NoRoomToPickUpItem` shows "Too bad! The BAG is full…" and
    /// clears `VAR_RESULT`, which is what leaves the ball on the ground.
    #[test]
    /// M858: a TM's pickup line prints the move the machine holds *by name* —
    /// `Std_FindItem`'s "Text_FoundTMHMContainsMove" is "{PLAYER} found a
    /// {STR_VAR_2}!\nIt contains {STR_VAR_1}.", and `BufferTMHMMoveName`
    /// fills `gStringVar1` from `gMoveNames` (the *name*, not the move's
    /// description: that slot used to hold the description, so the line read
    /// "It contains …" with the flavour text).
    #[test]
    fn a_tm_pickup_prints_the_move_name() {
        let root = "MtMoon_1F_EventScript_ItemTM09";
        let mut g = game_on("PalletTown", 10, 10);
        g.bag = firered_data::Bag::default();
        g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: root.to_string(),
            owner: None,
            frames: vec![(root.to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        });
        let said=drive_scene(&mut g,600);
        assert_eq!(g.bag.count("TM09"), 1, "the TM landed in the bag");
        assert!(
            said.iter().any(|t| t.contains("It contains BULLET SEED.")),
            "the machine's move prints by name ({said:?})"
        );
    }

    fn finditem_runs_the_roms_own_pickup_scene() {
        // A root whose own table carries the std closure — every script that
        // calls the macro has it compiled in (M745), so the stub can reach it.
        let root = "ViridianCity_EventScript_ItemPotion";
        let run = || ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: root.to_string(),
            owner: None,
            frames: vec![(root.to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        };
        // Drive the scene out: the fanfare's wait is a delay, so it needs
        // frames as well as the presses the boxes take.
        let drive = |g: &mut FireRedGame| {
            let mut said: Vec<String> = Vec::new();
            for _ in 0..600 {
                if let Some(d) = g.dialogue.as_ref() {
                    let t = d.text().to_string();
                    if said.last() != Some(&t) {
                        said.push(t);
                    }
                }
                if g.script_run.is_none() && g.dialogue.is_none() {
                    break;
                }
                if g.dialogue.is_some() {
                    press(g, GbButton::A);
                } else {
                    idle_frames(g, 1);
                }
            }
            said
        };
        let mut g = game_on("PalletTown", 10, 10);
        g.bag = firered_data::Bag::default();
        g.script_run = Some(run());
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {
            cmd: "finditem",
            args: vec!["ITEM_CARBOS", "1"],
        });
        let said = drive(&mut g);
        assert_eq!(g.bag.count("CARBOS"), 1, "the item landed in the bag");
        assert!(g.dialogue.is_none(), "and the scene is over");
        assert!(
            said.iter().any(|t| t.starts_with("RED found one CARBOS!")),
            "`Text_FoundOneItem`: {said:?}"
        );
        assert!(
            said.iter().any(|t| t.contains("put the CARBOS")),
            "`Text_PutItemAway`: {said:?}"
        );
        // A full pocket: "Too bad! The BAG is full…" and nothing taken.
        let mut g = game_on("PalletTown", 10, 10);
        g.bag = firered_data::Bag::default();
        assert!(g.bag.add("CARBOS", 999), "the stack is at the cap");
        g.script_run = Some(run());
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {
            cmd: "finditem",
            args: vec!["ITEM_CARBOS", "1"],
        });
        let said = drive(&mut g);
        assert_eq!(g.bag.count("CARBOS"), 999, "the bag is untouched");
        assert_eq!(g.vars.get("VAR_RESULT"), 0, "no room, so VAR_RESULT is false");
        assert!(
            said.iter().any(|t| t.starts_with("Too bad!")),
            "`Text_TooBadBagFull`: {said:?}"
        );
    }

    /// M746 — an `applymovement` whose sequence the asset does not carry plays
    /// *nothing*, and the miss is named instead of staying silent. The early
    /// maps' own scenes are audited for it (`verify_script_coverage.py`), this
    /// is the runtime's own record.
    #[test]
    fn a_movement_label_the_asset_lacks_is_recorded() {
        let root = "PalletTown_EventScript_FatMan";
        let run = || ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: root.to_string(),
            owner: None,
            frames: vec![(root.to_string(), 0)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 0,
        };
        // A real early-map sequence: the Cerulean rival's own exit walk (M746).
        let mut g = game_on("CeruleanCity", 20, 20);
        g.script_run = Some(run());
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {
            cmd: "applymovement",
            args: vec!["LOCALID_PLAYER", "CeruleanCity_Movement_RivalExit"],
        });
        g.tick_script_run();
        let player_slot = g.object_slot_for(ObjectSlotOwner::Player).unwrap();
        assert_eq!(g.native_movement_registered_finished(Some(player_slot)), Some(false), "the actual sequence is registered");
        let channel = g.native_movement_channel(player_slot).unwrap();
        assert!(g.native_movement_programs.pointers[channel].is_some());
        assert!(g.script_gaps.is_empty(), "and nothing is missing: {:?}", g.script_gaps);
        // A label the asset does not carry: the scene goes on, the miss named.
        let mut g = game_on("CeruleanCity", 20, 20);
        g.script_run = Some(run());
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {
            cmd: "applymovement",
            args: vec!["LOCALID_PLAYER", "CeruleanCity_Movement_NotInTheAsset"],
        });
        g.tick_script_run();
        assert_eq!(native_observer_registration_count(&g), 0, "missing label creates no playable native program");
        assert_eq!(g.script_gaps, ["unknown original movement program CeruleanCity/CeruleanCity_Movement_NotInTheAsset"]);
    }

    /// A missing macro operand faults through loadword/callstd/message0,
    /// preserving the real caller instead of silently treating it as END.
    #[test]
    fn a_msgbox_with_a_label_the_corpus_lacks_is_recorded() {
        let mut g = game_on("PalletTown", 10, 10);
        let root = "Route22_NorthEntrance_EventScript_BoulderBadgeGuard";
        g.script_run=Some(ScriptRun {ram:Default::default(),engine:ScriptEngine::Legacy,
            label:root.into(),owner:None,frames:vec![(root.into(),0)],last_trainer:None,
            text_pointer:None,wait:ScriptWait::None,delay:0});
        assert!(firered_data::text_lines::line("Text_NotInTheCorpus").is_none());
        let before=g.native_field_message.debug();
        g.stub_stmt=Some(firered_data::object_scripts::Stmt{cmd:"msgbox",args:vec!["Text_NotInTheCorpus"]});
        for _ in 0..100 {
            idle_frames(&mut g,1);
            if g.legacy_field_text.fault.is_some(){break;}
        }
        let run=g.script_run.as_ref().expect("fault retains the actual caller");
        assert_eq!(run.label,root);
        assert_eq!(run.text_pointer.as_deref(),Some("Text_NotInTheCorpus"));
        assert_eq!(run.wait,ScriptWait::FieldTextFault);
        assert!(run.frames.iter().any(|(label,_)|label=="Std_MsgboxDefault"));
        assert!(g.script_debug_paused);
        assert!(g.legacy_field_text.fault.as_ref().unwrap().contains("Text_NotInTheCorpus"));
        assert!(g.script_gaps.iter().any(|gap|gap.contains("Text_NotInTheCorpus")));
        assert!(!g.script_gaps.iter().any(|gap|gap=="0"));
        assert_eq!(g.native_field_message.debug(),before,"invalid source never registers a printer/window/task");
        assert!(g.dialogue.is_none());
    }

    /// The trainer rows' other bodies (M734): the CAVE, WATER and FLASH rows
    /// reuse the bodies the wild side already plays, picked by the same level
    /// rule.
    #[test]
    fn trainer_battle_intro_plays_the_cave_and_water_rows() {
        use firered_data::battle_transition::Transition as T;
        let run = |g: &mut FireRedGame| -> usize {
            let mut input = InputState::new();
            let mut frames = 0;
            loop {
                input.begin_frame();
                g.update(&input);
                frames += 1;
                if g.trainer_intro.is_none() {
                    break;
                }
                assert!(frames < 300, "the intro never ended");
            }
            frames
        };
        // Mt. Moon (an underground map): a L6 trainer against the L5 starter is
        // not below it, so the CAVE row's second body — BIG_POKEBALL, still a
        // gap; a weaker trainer takes SHUFFLE, which this round plays.
        let mut g = game_on("MtMoon_1F", 5, 5);
        g.start_trainer_battle("BUG_CATCHER_RICK");
        assert_eq!(g.trainer_intro.as_ref().unwrap().transition, T::BigPokeball);
        let mut g = game_on("MtMoon_1F", 5, 5);
        g.party[0].level = 30;
        g.start_trainer_battle("BUG_CATCHER_RICK");
        assert_eq!(g.trainer_intro.as_ref().unwrap().transition, T::Shuffle);
        let frames = run(&mut g);
        assert_eq!(
            frames,
            INTRO_BLINK_FRAMES as usize
                + INTRO_HANDOVER_FRAMES as usize
                + firered_data::battle_transition::SHUFFLE_FRAMES
                + 1
        );
        assert!(g.battle.is_some(), "the battle takes the frame");

        // Route 12's surfable tile is the water type: the same trainer takes
        // SWIRL when the party is strong enough, RIPPLE when it is not.
        let mut g = game_on("Route12", 19, 65);
        g.party[0].level = 30;
        g.start_trainer_battle("BUG_CATCHER_RICK");
        assert_eq!(g.trainer_intro.as_ref().unwrap().transition, T::Swirl);
        let frames = run(&mut g);
        assert_eq!(
            frames,
            INTRO_BLINK_FRAMES as usize
                + INTRO_HANDOVER_FRAMES as usize
                + firered_data::battle_transition::SWIRL_FRAMES
                + 1
        );
        let mut g = game_on("Route12", 19, 65);
        g.start_trainer_battle("BUG_CATCHER_RICK");
        assert_eq!(g.trainer_intro.as_ref().unwrap().transition, T::Ripple);
        let frames = run(&mut g);
        assert_eq!(
            frames,
            INTRO_BLINK_FRAMES as usize
                + INTRO_HANDOVER_FRAMES as usize
                + firered_data::battle_transition::RIPPLE_FRAMES
                + 1
        );
    }

    /// The wild CAVE row's *second* body (M732): a cave's L5-lead encounter
    /// takes `GRID_SQUARES` — the shrinking square filling the screen.
    #[test]
    fn wild_encounter_intro_plays_the_grid_squares() {
        let mut g = game_on("MtMoon_1F", 5, 5);
        // A L5 ZUBAT against the L5 starter: 5 is not below 5, so the CAVE
        // row's second body (`sBattleTransitionTable_Wild[CAVE][1]`).
        g.pending_encounter = Some(("ZUBAT".to_string(), 5));
        let mut input = InputState::new();
        let mut frames = 0;
        let mut stages = Vec::new();
        loop {
            input.begin_frame();
            g.update(&input);
            frames += 1;
            if let Some(intro) = &g.encounter_intro {
                assert_eq!(intro.transition.id(), 0x14, "the grid body");
                if intro.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES {
                    if let Some(grid) = &intro.grid {
                        stages.push(grid.stage());
                    }
                }
            } else {
                break;
            }
            assert!(frames < 200, "the intro never ended");
        }
        // 32 blinks, the chain's hand-over, `Task_GridSquares`' own 55
        // frames, and the handoff.
        assert_eq!(
            frames,
            INTRO_BLINK_FRAMES as usize
                + INTRO_HANDOVER_FRAMES as usize
                + firered_data::battle_transition::GRID_SQUARES_FRAMES
        );
        assert_eq!(stages.first(), Some(&0), "the full tile first");
        assert_eq!(
            stages.iter().max(),
            Some(&(firered_data::battle_transition::GRID_SQUARE_STAGES - 1))
        );
        assert!(g.battle.is_some(), "the battle takes the frame next");
    }

    /// The grid's own post-pass (M732): the tile repeats across the screen and
    /// its transparent pixels let the field show through.
    #[test]
    fn the_grid_squares_draw_their_tile() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut grid = firered_data::battle_transition::GridSquaresState::new();
        grid.step(); // Init
        for _ in 0..3 {
            grid.step();
        }
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(255, 0, 0),
        );
        grid_squares(&mut fb, &grid);
        let px = |fb: &FrameBuffer, x: usize, y: usize| {
            let o = (y * SCREEN_W as usize + x) * 4;
            [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
        };
        let stage = grid.stage();
        assert!(stage >= 1, "the swap has begun: {stage}");
        // Stage 1's own first row is transparent, its middle rows are the
        // square: the same tile at every 8x8 cell.
        assert_eq!(px(&fb, 0, 0), [255, 0, 0], "the tile's transparent row");
        assert_eq!(px(&fb, 8, 0), [255, 0, 0], "…repeated at the next cell");
        assert_eq!(px(&fb, 0, 4), [0, 0, 0], "the square's own row");
        assert_eq!(px(&fb, 8, 4), [0, 0, 0], "…and the same one there");
    }

    /// The wild NORMAL row's *second* body (M731): a wild mon at or above the
    /// lead's level takes `WHITE_BARS_FADE` — the six staggered bars that light
    /// the field toward white and then darken it for the battle.
    #[test]
    fn wild_encounter_intro_plays_the_white_bars() {
        let mut g = game_on("Route1", 10, 6);
        // A L5 PIDGEY against the L5 starter: 5 is not below 5, so the row's
        // second body (`sBattleTransitionTable_Wild[NORMAL][1]`).
        g.pending_encounter = Some(("PIDGEY".to_string(), 5));
        let mut input = InputState::new();
        let mut frames = 0;
        let mut phases = Vec::new();
        loop {
            input.begin_frame();
            g.update(&input);
            frames += 1;
            if let Some(intro) = &g.encounter_intro {
                assert_eq!(intro.transition.id(), 0x13, "the bars body");
                if intro.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES {
                    if let Some(bars) = &intro.bars {
                        phases.push(bars.phase());
                    }
                }
            } else {
                break;
            }
            assert!(frames < 200, "the intro never ended");
        }
        // 32 blinks, the chain's hand-over, `Task_WhiteBarsFade`'s own 46
        // frames, and the handoff.
        assert_eq!(
            frames,
            INTRO_BLINK_FRAMES as usize
                + INTRO_HANDOVER_FRAMES as usize
                + firered_data::battle_transition::WHITE_BARS_FADE_FRAMES
        );
        assert!(phases.contains(&2), "the bars phase runs");
        assert!(phases.iter().any(|&p| p >= 4), "…and the darkening too");
        assert!(g.battle.is_some(), "the battle takes the frame next");
    }

    /// The bars' own post-pass (M731): the lit rows go toward white, the
    /// darkening pass takes the whole screen back to black.
    #[test]
    fn the_white_bars_draw_their_lightening() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut bars = firered_data::battle_transition::WhiteBarsFadeState::new();
        bars.step(); // Init
        bars.step(); // StartBars
        for _ in 0..6 {
            bars.step();
        }
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(128, 128, 128),
        );
        white_bars_fade(&mut fb, &bars);
        let px = |fb: &FrameBuffer, x: usize, y: usize| {
            let o = (y * SCREEN_W as usize + x) * 4;
            [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
        };
        // The first bar's own rows (0..27) are lit and climbing; the delay-15
        // bar's band (54..81) still shows the field untouched.
        let lit = px(&fb, 10, 0);
        assert!(lit[0] > 128, "the first bar's rows are lighter: {lit:?}");
        assert_eq!(px(&fb, 10, 20), lit, "the whole band, not a part");
        assert_eq!(px(&fb, 10, 60), [128, 128, 128], "the delay-15 bar waits");
    }

    /// The `POKEBALLS_TRAIL` body itself (M729): five balls cross the field,
    /// each wiping its own 32-pixel band black before `FadeScreenBlack`.
    #[test]
    fn trainer_battle_intro_plays_the_pokeball_trail() {
        let mut g = game_on("Route3", 24, 10);
        g.party[0].level = 30; // 6 < 30 → the NORMAL row's first body
        g.start_trainer_battle("BUG_CATCHER_RICK");
        let mut input = InputState::new();
        let mut frames = 0;
        let mut samples: Vec<Vec<i32>> = Vec::new();
        loop {
            input.begin_frame();
            g.update(&input);
            frames += 1;
            match &g.trainer_intro {
                Some(intro) => {
                    if intro.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES {
                        if let Some(trail) = &intro.trail {
                            samples.push(trail.balls().iter().map(|b| b.x).collect());
                        }
                    }
                }
                None => break,
            }
            assert!(frames < 200, "the intro never ended");
        }
        // `Task_Intro`'s 32 blinks, the chain's hand-over frame, then
        // `PokeballsTrail_Init` + `Main`, the longest of the balls' own delays
        // (32) and its 34-frame crossing, and the body's `FadeScreenBlack`
        // frame — 32 + 1 + 68 + 1.
        assert_eq!(
            frames,
            INTRO_BLINK_FRAMES as usize + INTRO_HANDOVER_FRAMES as usize + 68 + 1
        );
        // The first recorded frame is `PokeballsTrail_Init` (nothing placed
        // yet); `Main`'s own frame is the second, and it lays the five balls
        // out one per 32-pixel band, alternating sides from the RNG's pick.
        assert_eq!(samples[0], vec![0; 5], "Init");
        let start = &samples[1];
        let first_left = match start[0] {
            -16 => true,
            256 => false,
            other => panic!("the first ball's own edge: {other}"),
        };
        for (i, x) in start.iter().enumerate() {
            let expect = if (i % 2 == 0) == first_left { -16 } else { 256 };
            assert_eq!(*x, expect, "ball {i} of {start:?}");
        }
        // The first ball crosses the whole screen and leaves it on the far
        // side — 272 pixels at 8 a frame, its own delay included.
        assert_eq!(samples[1 + 34][0], if first_left { 256 } else { -16 });
        let last = samples.last().expect("the trail keeps its own clock");
        assert_eq!(last[0], if first_left { 256 } else { -16 });
        assert!(g.trainer_intro.is_none(), "the battle takes the frame");
        assert!(g.battle.is_some());
    }

    /// The `ANGLED_WIPES` body (M730) — the NORMAL row's *second* column, the
    /// one every trainer stronger than the player's lead gets: seven diagonal
    /// sweeps that close each scanline's window before `FadeScreenBlack`.
    #[test]
    fn trainer_battle_intro_plays_the_angled_wipes() {
        let mut g = game_on("Route3", 24, 10);
        // A L6 BUG_CATCHER against the L5 starter: 6 is not below 5, so the
        // row's second body (the same pick the golden sight trace records).
        g.start_trainer_battle("BUG_CATCHER_RICK");
        let mut input = InputState::new();
        let mut frames = 0;
        let mut wipes = Vec::new();
        loop {
            input.begin_frame();
            g.update(&input);
            frames += 1;
            match &g.trainer_intro {
                Some(intro) => {
                    if intro.frame > INTRO_BLINK_FRAMES + INTRO_HANDOVER_FRAMES {
                        if let Some(angled) = &intro.angled {
                            wipes.push(angled.wipe());
                        }
                    }
                }
                None => break,
            }
            assert!(frames < 300, "the intro never ended");
        }
        // 32 blinks, the chain's hand-over, `Task_AngledWipes`' own 76 frames
        // and the black one.
        assert_eq!(
            frames,
            INTRO_BLINK_FRAMES as usize
                + INTRO_HANDOVER_FRAMES as usize
                + firered_data::battle_transition::ANGLED_WIPE_FRAMES
                + 1
        );
        assert_eq!(wipes.first(), Some(&0), "the first sweep");
        assert_eq!(wipes.last(), Some(&(firered_data::battle_transition::ANGLED_WIPES - 1)));
        assert!(wipes.windows(2).all(|w| w[1] >= w[0]), "the sweeps run in order");
        assert!(g.battle.is_some(), "the battle takes the frame next");
    }

    /// The angled wipes' own post-pass (M730): each row keeps only the span
    /// its window still shows, everything else goes black.
    #[test]
    fn the_angled_wipes_draw_their_windows() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut w = firered_data::battle_transition::AngledWipesState::new();
        // Run into the middle of the first sweep (a row's window has closed
        // from the left by then).
        for _ in 0..20 {
            w.step();
        }
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(255, 0, 0),
        );
        angled_wipes(&mut fb, &w);
        let px = |fb: &FrameBuffer, x: usize, y: usize| {
            let o = (y * SCREEN_W as usize + x) * 4;
            [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
        };
        // The sweep's own line runs from (56, 0) to (0, 160) closing rows from
        // the left, so by row 0 the closed part starts at x = 56.
        assert_eq!(px(&fb, 0, 0), [0, 0, 0], "the row's closed left part");
        assert_eq!(px(&fb, 100, 0), [255, 0, 0], "…and what it still shows");
        assert_eq!(px(&fb, 0, 159), [0, 0, 0], "the bottom row by then too");
    }

    /// The trail's own post-pass (M729): the ball's band goes black from its
    /// entry edge to the bar it has left, and the 32x32 ball is blitted over
    /// it.
    #[test]
    fn the_pokeball_trail_draws_its_bars_and_balls() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut t = firered_data::battle_transition::PokeballsTrailState::new(0);
        for _ in 0..20 {
            t.step();
        }
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(255, 0, 0),
        );
        pokeballs_trail(&mut fb, &t);
        let px = |fb: &FrameBuffer, x: usize, y: usize| {
            let o = (y * SCREEN_W as usize + x) * 4;
            [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
        };
        // Ball 0's own band is the top 32 rows: black from the left edge to
        // the column it has written (x = 128 after 18 moves, so the bar ends
        // at 136), and still the field beyond it.
        assert_eq!(px(&fb, 0, 16), [0, 0, 0], "the bar");
        assert_eq!(px(&fb, 200, 16), [255, 0, 0], "the field beyond it");
        // The ball itself is blitted over the bar: its own centre pixel is
        // white whatever the spin.
        assert_eq!(px(&fb, 128, 16), [255, 255, 255], "the ball");
        // Ball 1 comes from the right and has only just reached the screen's
        // right edge: its band (rows 32..64) is still the field.
        assert_eq!(px(&fb, 200, 48), [255, 0, 0], "the other band");
    }

    /// The early-game scope's own gate (M740): every map hook the maps from
    /// Pallet Town to Cerulean carry has to be **runnable and wired** — none of
    /// them may ride [`FireRedGame::MAP_SCRIPTS_HAND_WRITTEN`], where the port
    /// answers from its own field code instead. `scripts/verify_script_coverage.py`
    /// audits the same list from the corpus side; the two have to be kept in
    /// step (the list below is that script's `EARLY_MAPS`).
    #[test]
    fn the_early_maps_drive_their_own_script_hooks() {
        const EARLY_MAPS: &[&str] = &[
            "PalletTown", "PalletTown_ProfessorOaksLab", "PalletTown_PlayersHouse_1F",
            "PalletTown_PlayersHouse_2F", "PalletTown_RivalsHouse",
            "ViridianCity", "ViridianCity_Gym", "ViridianCity_Mart",
            "ViridianCity_PokemonCenter_1F",
            "Route1", "Route2", "ViridianForest", "ViridianForest_SouthEntrance",
            "PewterCity", "PewterCity_Gym", "PewterCity_Mart",
            "PewterCity_Museum_1F", "PewterCity_Museum_2F",
            "PewterCity_PokemonCenter_1F",
            "Route3", "Route3_PokemonCenter_1F", "MtMoon_1F", "MtMoon_B1F",
            "MtMoon_B2F", "MtMoon_PokemonCenter_1F",
            "Route4", "Route4_PokemonCenter_1F",
            "CeruleanCity", "CeruleanCity_Gym", "CeruleanCity_Mart",
            "CeruleanCity_PokemonCenter_1F",
            "Route24", "Route25", "Route25_SeaCottage",
        ];
        const TAGS: &[&str] = &[
            "on_load", "on_transition", "on_frame", "on_resume",
            "on_return_to_field", "on_warp_into_map",
        ];
        // The one shared hook that crosses map families: the Cable Club's
        // wireless resume. The port carries no link play, so it is out of
        // scope rather than missing — the audit records the same row in its
        // `EARLY_OUT_OF_SCOPE`.
        const OUT_OF_SCOPE: &[&str] = &["CableClub_OnResume"];
        let mut with_hooks = 0;
        for map in EARLY_MAPS {
            for tag in TAGS {
                let Some(label) = firered_data::object_scripts::map_script_label(map, tag) else {
                    continue;
                };
                if OUT_OF_SCOPE.contains(&label) {
                    continue;
                }
                with_hooks += 1;
                assert!(
                    firered_data::object_scripts::is_map_script_runnable(map, tag),
                    "{map}'s {tag} ({label}) is not runnable: feed it to the executor or \
                     record why in scripts/verify_script_coverage.py"
                );
                assert!(
                    FireRedGame::map_script_wired(map, tag),
                    "{map}'s {tag} ({label}) is hand-written; the early scope drives its \
                     hooks from the corpus (M740)"
                );
            }
        }
        assert!(with_hooks >= 12, "the early maps carry hooks: {with_hooks}");
    }

    /// `GetTrainerBattleTransition`'s own row pick (`src/battle_setup.c:627-
    /// 658`): the enemy's first `minPartyCount` mons' levels against the
    /// player's same count, on the map's own transition type — and
    /// `minPartyCount` is 2 for a double battle, so both sides count two.
    #[test]
    fn trainer_battle_intro_picks_the_row_by_levels() {
        let body = |g: &FireRedGame| {
            g.trainer_intro
                .as_ref()
                .expect("an intro is rolling")
                .transition
        };
        // A L6 BUG_CATCHER against the L5 starter: 6 is not below 5, so the
        // NORMAL row's *second* body (ANGLED_WIPES).
        let mut g = game_on("Route3", 24, 10);
        g.start_trainer_battle("BUG_CATCHER_RICK");
        assert_eq!(body(&g), firered_data::battle_transition::Transition::AngledWipes);
        // The same trainer against a L30 lead takes the first body, the
        // POKEBALLS_TRAIL.
        let mut g = game_on("Route3", 24, 10);
        g.party[0].level = 30;
        g.start_trainer_battle("BUG_CATCHER_RICK");
        assert_eq!(body(&g), firered_data::battle_transition::Transition::PokeballsTrail);
        // The double battle counts two on both sides: the couple's NIDORAN_M
        // and NIDORAN_F are L24 each (48 together), so a L30 lead alone would
        // read as the first body while the ROM's own rule reads the L5 backup
        // too (35) and picks the second (NORMAL's ANGLED_WIPES).
        let mut g = game_on("Route3", 24, 10);
        g.party[0].level = 30;
        g.party.push(firered_data::Mon::new(&g.pokedex, "RATTATA", 5, &["TACKLE"]));
        g.start_trainer_battle("YOUNG_COUPLE_GIA_JES");
        assert_eq!(body(&g), firered_data::battle_transition::Transition::AngledWipes);
        // A cave map reads through the CAVE row instead: the same couple in
        // Mt. Moon takes the row's second body, BIG_POKEBALL (the port still
        // owes both of that row's bodies).
        let mut g = game_on("MtMoon_1F", 5, 5);
        g.party[0].level = 30;
        g.party.push(firered_data::Mon::new(&g.pokedex, "RATTATA", 5, &["TACKLE"]));
        g.start_trainer_battle("YOUNG_COUPLE_GIA_JES");
        assert_eq!(body(&g), firered_data::battle_transition::Transition::BigPokeball);
    }

    /// M319: the Route 12 young couple (trainerbattle_double) opens the
    /// doubles skeleton — both actives out, the singles engine untouched.
    #[test]
    fn double_battle_starts_from_route12_couple() {
        let mut g = game_on("Route12", 19, 65);
        g.party.push(firered_data::Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]));
        assert!(g.double_battle.is_none());
        press(&mut g, GbButton::Up); // face Gia (19,64)
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g, "original contact callback", |g| g.battle.is_some() || g.double_battle.is_some());
        let db = g.double_battle.as_ref().expect("doubles battle opens");
        assert_eq!(db.trainer_id.as_deref(), Some("YOUNG_COUPLE_GIA_JES"));
        assert_eq!(db.enemy[0].mon.species, "NIDORAN_M");
        assert_eq!(db.enemy[1].mon.species, "NIDORAN_F");
        // The send-out pages through first (A skips a line).
        assert!(matches!(db.phase, crate::double_battle::DPhase::Intro));
        for _ in 0..4 {
            press(&mut g, GbButton::A);
        }
        settle_double_entry(&mut g);
        let db = g.double_battle.as_ref().unwrap();
        assert!(
            matches!(db.phase, crate::double_battle::DPhase::Choose { slot: 0 }),
            "phase {:?} page {}/{} messages {:?}",
            db.phase,
            db.intro_page,
            db.intro_pages,
            db.messages
        );
    }

    /// Export only when explicitly requested by the isolated browser harness.
    /// Never reads or overwrites the player's normal save.
    #[test]
    fn studio_double_browser_save_fixture() {
        let mut g = game_on("Route12", 19, 65);
        g.party = vec![
            firered_data::Mon::new(&g.pokedex, "CHARMANDER", 30, &["SCRATCH", "GROWL"]),
            firered_data::Mon::new(&g.pokedex, "SQUIRTLE", 30, &["TACKLE", "TAIL_WHIP"]),
        ];
        let mut save = g.to_save();
        save.facing = firered_data::FACING_UP;
        if let Ok(path) = std::env::var("STUDIO_DOUBLE_TEST_SAVE") {
            let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(path).unwrap();
            serde_json::to_writer(&mut file, &save).unwrap();
        }
        let before = serde_json::to_value(g.to_save()).unwrap();
        let empty = g.studio_script_debug(&serde_json::json!({"cmd":"get_battle_state"})).unwrap();
        assert!(empty["double_battle"].is_null());
        assert_eq!(before, serde_json::to_value(g.to_save()).unwrap());
        g.start_trainer_battle("YOUNG_COUPLE_GIA_JES");
        let first = g.studio_script_debug(&serde_json::json!({"cmd":"get_battle_state"})).unwrap();
        assert_eq!(first["double_battle"]["battlers"][2]["species"], "SQUIRTLE");
        assert_eq!(first, g.studio_script_debug(&serde_json::json!({"cmd":"get_battle_state"})).unwrap());
    }

    /// M825: the doubles session settles exp at each foe's faint, like the
    /// singles battle — the row is credited while the other foe still stands,
    /// and the ROM's own line rides the session's page queue.
    #[test]
    fn early_rival_defeat_flags_follow_callback_return_order() {
        for outcome in [crate::battle::BattleOutcome::Lost, crate::battle::BattleOutcome::Drew] {
            for heal_after in [false, true] {
                let mut g = game_on("PalletTown_ProfessorOaksLab", 5, 4);
                g.party[0].pp_ups[0] = 2;
                g.party[0].moves[0].1 = 1;
                g.run_stmt_stub("trainerbattle_earlyrival", vec![
                    "TRAINER_RIVAL_OAKS_LAB_SQUIRTLE", "RIVAL_BATTLE_TUTORIAL",
                    "PalletTown_ProfessorOaksLab_Text_RivalDefeat", "Text_RivalVictory"]);
                g.early_rival_battle.as_mut().unwrap().1 = u16::from(heal_after);
                g.money = 3000;
                let b = g.battle.as_mut().unwrap();
                b.player.hp = 0;
                b.outcome = Some(outcome);
                for _ in 0..240 { if g.battle.is_none() { break; } press(&mut g, GbButton::A); }
                assert!(g.battle.is_none());
                assert_eq!(g.vars.get("VAR_RESULT"), 1, "early rival answers defeated boolean");
                assert_eq!(g.defeated_trainers.contains(&"RIVAL_OAKS_LAB_SQUIRTLE".into()), heal_after);
                assert_eq!(g.whiteout_blackout.is_some(), !heal_after);
                if heal_after {
                    assert_eq!(g.money, 3000);
                    assert_eq!(g.party[0].moves[0].1, 49, "SCRATCH with two PP Ups");
                    assert!(g.party.iter().all(|m| m.hp == m.max_hp));
                }
            }
        }
    }

    #[test]
    fn trainer_tower_draw_uses_script_lobby_return_without_money_loss() {
        use firered_data::trainer_tower as tt;
        for mode in [tt::CHALLENGE_SINGLE, tt::CHALLENGE_DOUBLE] {
            let mut g = game_on("TrainerTower_1F", if mode == tt::CHALLENGE_SINGLE { 11 } else { 10 }, 13);
            g.party.push(firered_data::Mon::new(&g.pokedex, "RATTATA", 40, &["TACKLE"]));
            g.party[1].pp_ups[0] = 3;
            g.party[1].moves[0].1 = 1;
            g.money = 3000;
            g.vars.set("VAR_0x8005", mode as u16);
            tower_call(&mut g, tt::FUNC_START_CHALLENGE);
            g.apply_tower_floor_npcs();
            step(&mut g, GbButton::Left, STEP);
            for _ in 0..240 {
                if g.battle.is_some() || g.double_battle.is_some() { break; }
                press(&mut g, GbButton::A);
            }
            if mode == tt::CHALLENGE_DOUBLE {
                let mut db = g.double_battle.take().expect("tower doubles opens");
                for row in &mut db.player_party { row.hp = 0; }
                for live in &mut db.player { live.mon.hp = 0; }
                db.outcome = Some(crate::battle::BattleOutcome::Drew);
                g.finish_double(db);
            } else {
                let b = g.battle.as_mut().expect("tower singles opens");
                b.player.hp = 0;
                b.outcome = Some(crate::battle::BattleOutcome::Drew);
            }
            for _ in 0..600 {
                if g.map.name() == "TrainerTower_Lobby" { break; }
                press(&mut g, GbButton::A);
            }
            assert_eq!(g.map.name(), "TrainerTower_Lobby");
            assert_eq!(g.money, 3000);
            assert_eq!(g.party[1].moves[0].1, 56, "TACKLE with three PP Ups");
            assert!(g.whiteout_blackout.is_none());
            assert!(g.party.iter().all(|m| m.hp == m.max_hp));
            let tw = g.tower.as_ref().unwrap();
            assert!(tw.has_lost);
            assert_eq!(tw.floors_cleared, 0);
        }
    }

    #[test]
    fn roamer_draw_deactivates_via_won_bit_before_whiteout() {
        let mut g = game_on("Route1", 10, 6);
        g.roamer = Some(firered_data::roamer::RoamerState {
            species: "SUICUNE".into(), level: 50, ivs: [0; 6], hp: 2,
            personality: None, status: None, active: true,
            location: "Route1".into(), history: Default::default(),
        });
        g.roamer_battle = true;
        let mut b = Battle::new(&g.pokedex, g.party.clone(), "SUICUNE", 50, 0);
        b.player.hp = 0; b.enemy.hp = 0;
        b.outcome = Some(crate::battle::BattleOutcome::Drew);
        g.battle = Some(b);
        for _ in 0..240 { if g.battle.is_none() { break; } press(&mut g, GbButton::A); }
        assert!(g.battle.is_none());
        assert_eq!(g.battle_outcome, 3);
        let roamer = g.roamer.as_ref().unwrap();
        assert!(!roamer.active);
        assert_eq!(roamer.hp, 0);
        assert_ne!(roamer.location, "Route1");
        assert!(g.whiteout_blackout.is_some());
        assert!(!g.dex_caught.contains(&"SUICUNE".into()));
    }

    #[test]
    fn heal_party_restores_each_pp_slot_with_its_bonus() {
        let mut g = game_on("Route1", 10, 6);
        let notice = g.notice.clone();
        let fanfare = g.sfx.fanfare_busy_until();
        g.party.clear();
        for _ in 0..6 {
            let mut mon = firered_data::Mon::new(&g.pokedex, "SMEARGLE", 40,
                &["TACKLE", "RECOVER", "SKETCH", "SPLASH"]);
            mon.pp_ups = [0, 1, 2, 3];
            mon.hp = 0;
            mon.status = Some(firered_data::StatusCondition::Poison);
            mon.held_item = Some("LEFTOVERS".into());
            for (_, pp) in &mut mon.moves { *pp = 0; }
            g.party.push(mon);
        }
        g.run_stmt_stub("special", vec!["HealPlayerParty"]);
        assert_eq!(g.notice, notice, "the caller owns its dialogue");
        assert_eq!(g.sfx.fanfare_busy_until(), fanfare, "HealPlayerParty does not play music");
        for mon in &g.party {
            assert_eq!(mon.moves.iter().map(|(_, pp)| *pp).collect::<Vec<_>>(), [35, 24, 1, 64]);
            assert_eq!(mon.pp_ups, [0, 1, 2, 3]);
            assert_eq!(mon.held_item.as_deref(), Some("LEFTOVERS"));
            assert_eq!(mon.hp, mon.max_hp);
            assert!(mon.status.is_none());
        }
    }

    #[test]
    fn native_heal_special_keeps_center_respawn_in_every_healing_context() {
        let mut g = game_on("Route1", 10, 6);
        g.enter_map("SaffronCity_PokemonCenter_1F", 7, 4);
        let respawn = (g.last_heal.clone(), g.last_heal_id.clone(), g.last_heal_warp);
        assert_eq!(respawn.1.as_deref(), Some("SAFFRON_CITY"));
        for (map, x, y) in [
            ("SaffronCity_PokemonCenter_1F", 7, 4),
            ("SilphCo_9F", 2, 17),
            ("SSAnne_1F_Room6", 5, 4),
            ("Route1", 10, 6),
        ] {
            g.enter_map(map, x, y);
            g.party[0].hp = 1;
            g.party[0].status = Some(firered_data::StatusCondition::Poison);
            g.party[0].moves[0].1 = 0;
            g.run_stmt_stub("special", vec!["HealPlayerParty"]);
            assert_eq!(g.party[0].hp, g.party[0].max_hp, "{map}");
            assert!(g.party[0].status.is_none(), "{map}");
            assert!(g.party[0].moves[0].1 > 0, "{map}");
            assert_eq!((g.last_heal.clone(), g.last_heal_id.clone(), g.last_heal_warp),
                respawn, "HealPlayerParty must not replace setrespawn: {map}");
            let saved = g.to_save();
            g.load_save(&saved);
            assert_eq!((g.last_heal.clone(), g.last_heal_id.clone(), g.last_heal_warp),
                respawn, "SAVE/Continue must retain the same destination: {map}");
        }
        g.enter_map("CeladonCity_PokemonCenter_1F", 7, 4);
        assert_eq!(g.last_heal_id.as_deref(), Some("CELADON_CITY"),
            "entering another Center still runs its original setrespawn");
        assert_ne!(g.last_heal_warp, respawn.2);
    }

    #[test]
    fn defeated_battles_preserve_party_until_whiteout_frame_120() {
        for outcome in [crate::battle::BattleOutcome::Lost, crate::battle::BattleOutcome::Drew] {
            for doubles in [false, true] {
                let mut g = game_on("Route12", 19, 65);
                g.party = vec![firered_data::Mon::new(&g.pokedex, "SMEARGLE", 40, &["SPLASH"]),
                    firered_data::Mon::new(&g.pokedex, "SQUIRTLE", 40, &["SPLASH"])];
                g.money = 3000;
                for (index, row) in g.party.iter_mut().enumerate() {
                    row.pp_ups[0] = index as u8 + 1;
                    row.hp = if doubles { 1 } else { 0 };
                    row.status = Some(firered_data::StatusCondition::Burn);
                    row.moves[0].1 = 1;
                }
                if doubles {
                    let mut db = DoubleBattle::new_trainer(&g.pokedex, &g.party, "DRAW_TEST", "TEST", 0,
                        vec![firered_data::Mon::new(&g.pokedex, "MAGIKARP", 5, &["SPLASH"]); 2], 0);
                    // Admission requires two live mons. Inject the defeated
                    // state after entry, at the settlement boundary under test.
                    for row in &mut db.player_party { row.hp = 0; }
                    for active in &mut db.player { active.mon.hp = 0; }
                    db.outcome = Some(outcome);
                    g.finish_double(db);
                } else {
                    let mut b = Battle::new(&g.pokedex, g.party.clone(), "MAGIKARP", 5, 0);
                    b.player.hp = 0;
                    b.outcome = Some(outcome);
                    g.battle = Some(b);
                    for _ in 0..240 { if g.battle.is_none() { break; } press(&mut g, GbButton::A); }
                    assert!(g.battle.is_none());
                }
                assert_eq!(g.battle_outcome, outcome.code());
                assert_eq!(g.vars.get("VAR_RESULT"), outcome.code() as u16);
                assert_eq!(g.whiteout_blackout, Some(CB2_WHITEOUT_FRAMES));
                for frame in 0..CB2_WHITEOUT_FRAMES {
                    assert!(g.party.iter().all(|m| m.hp == 0
                        && m.status == Some(firered_data::StatusCondition::Burn)
                        && m.moves[0].1 == 1), "HP/status/PP preserved before frame {}", frame + 1);
                    assert_eq!(g.money, 3000);
                    assert_eq!(g.map.name(), "Route12");
                    g.update(&InputState::new());
                }
                assert!(g.whiteout_blackout.is_none());
                assert!(g.money < 3000);
                assert!(g.party.iter().all(|m| m.hp == m.max_hp && m.status.is_none()));
                assert_eq!(g.party[0].moves[0].1, 48, "SPLASH with one PP Up");
                assert_eq!(g.party[1].moves[0].1, 56, "SPLASH with two PP Ups");
                assert_eq!(g.party[0].pp_ups[0], 1);
                assert_eq!(g.party[1].pp_ups[0], 2);
                assert_ne!(g.map.name(), "Route12");
                assert!(!g.defeated_trainers.contains(&"DRAW_TEST".into()));
            }
        }
    }

    #[test]
    fn double_copy_persistence_writeback_keeps_mimic_original_pp() {
        let mut g = game_on("Route12", 19, 65);
        g.party = vec![firered_data::Mon::new(&g.pokedex, "SMEARGLE", 40, &["MIMIC"]),
            firered_data::Mon::new(&g.pokedex, "SQUIRTLE", 40, &["SPLASH"])];
        let mut db = DoubleBattle::new_trainer(&g.pokedex, &g.party, "TEST", "TEST", 0,
            vec![firered_data::Mon::new(&g.pokedex, "MAGIKARP", 5, &["SPLASH"]); 2], 0);
        db.player[0].restore_party_moves(&[("MIMIC".into(), 8)]);
        db.player[0].mon.moves = vec![("SURF".into(), 5)];
        db.outcome = Some(crate::battle::BattleOutcome::Won);
        g.finish_double(db);
        assert_eq!(g.party[0].moves[0], ("MIMIC".into(), 8));
        assert_eq!(g.to_save().party[0].moves[0], ("MIMIC".into(), 8));
    }

    #[test]
    fn double_sketch_rules_writeback_preserves_spent_pp() {
        let mut g = game_on("Route12", 19, 65);
        g.party = vec![firered_data::Mon::new(&g.pokedex, "SMEARGLE", 40, &["SKETCH"]),
            firered_data::Mon::new(&g.pokedex, "SQUIRTLE", 40, &["SPLASH"])];
        let mut db = DoubleBattle::new_trainer(&g.pokedex, &g.party, "TEST", "TEST", 0,
            vec![firered_data::Mon::new(&g.pokedex, "MAGIKARP", 5, &["SPLASH"]); 2], 0);
        let full = g.pokedex.move_("TACKLE").unwrap().pp;
        db.player_party[0].moves[0] = ("TACKLE".into(), full);
        db.player[0].mon.moves[0] = ("TACKLE".into(), full - 3);
        db.player[0].restore_party_moves(&[("TACKLE".into(), full - 3)]);
        db.player[0].sketched = Some((0, "TACKLE".into(), full));
        db.outcome = Some(crate::battle::BattleOutcome::Won);
        g.finish_double(db);
        assert_eq!(g.party[0].moves[0], ("TACKLE".into(), full - 3));
        let saved = g.to_save();
        assert_eq!(saved.party[0].moves[0], ("TACKLE".into(), full - 3));
    }

    #[test]
    fn double_battle_exp_lands_when_the_faint_reward_controller_runs() {
        let mut g = game_on("Route12", 19, 65);
        g.party.push(firered_data::Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]));
        let mut lead = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 20, &["SCRATCH"]);
        lead.speed = 200;
        g.party[0] = lead;
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g, "original contact callback", |g| g.battle.is_some() || g.double_battle.is_some());
        assert!(g.double_battle.is_some());
        for _ in 0..4 {
            press(&mut g, GbButton::A); // the send-out's pages
        }
        settle_double_entry(&mut g);
        let before = g.double_battle.as_ref().unwrap().player_party[0].exp;
        // Only the first foe goes down.
        {
            let db = g.double_battle.as_mut().unwrap();
            db.enemy[0].mon.hp = 1;
        }
        let c = firered_data::TypeChart::load();
        {
            let d = &g.pokedex;
            let db = g.double_battle.as_mut().unwrap();
            db.choose_action(d, &c, 0, "SCRATCH", 0);
            db.choose_action(d, &c, 1, "TACKLE", 0);
        }
        assert!(g.double_battle.as_ref().unwrap().fainted_foes.is_empty(),"HP and faint wait for the attack controller");
        for _ in 0..2000 {
            let waiting=g.double_battle.as_ref().unwrap().debug_strike_controller()
                .is_some_and(|p|p["phase"]=="FaintCaption" && p["waiting"]==true);
            if waiting {break;}
            tick_double_resolution(&mut g,false);
        }
        assert!(g.double_battle.as_ref().unwrap().debug_strike_controller()
            .is_some_and(|p|p["phase"]=="FaintCaption" && p["waiting"]==true));
        assert!(g.double_battle.as_ref().unwrap().fainted_foes.is_empty(),"paragraph confirmation precedes EXP registration");
        for _ in 0..120 {tick_double_resolution(&mut g,false);}
        assert!(g.double_battle.as_ref().unwrap().fainted_foes.is_empty());
        tick_double_resolution(&mut g,true); // acknowledge the original trailing \p
        for _ in 0..2000 {
            if !g.double_battle.as_ref().unwrap().fainted_foes.is_empty() {break;}
            tick_double_resolution(&mut g,false);
        }
        let db = g.double_battle.as_ref().unwrap();
        assert_eq!(db.fainted_foes.len(), 1, "one foe down so far");
        assert_eq!(db.player_party[0].exp,before,"EXP is queued, not already granted");
        assert!(
            db.messages.iter().any(|m| m.contains("EXP. Points!")),
            "the ROM's own line is on the page queue: {:?}",
            db.messages
        );
        assert!(db.enemy[1].mon.hp > 0, "the other foe still stands");
        // Confirm the queued caption before the controller credits the row.
        for _ in 0..4000 {
            if g.double_battle.as_ref().unwrap().player_party[0].exp>before {break;}
            tick_double_resolution(&mut g,true);
        }
        let credited=g.double_battle.as_ref().unwrap().player_party[0].exp;
        assert!(credited>before);
        // The session writes the credited row back when it closes.
        let mut db = g.double_battle.take().unwrap();
        db.outcome = Some(crate::battle::BattleOutcome::Ran);
        g.finish_double(db);
        assert_eq!(g.party[0].exp, credited, "the exp reaches the field's party");
    }

    /// M319: a full doubles session — headless action picks through a win,
    /// then the close writes back the record, exp and prize money.
    #[test]
    fn double_battle_win_flow() {
        let mut g = game_on("Route12", 19, 65);
        g.party.push(firered_data::Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]));
        // A lead that outspeeds and outguns the level-24 foes (set up
        // BEFORE the battle clones the party).
        let mut lead = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 50, &["SCRATCH"]);
        lead.speed = 200;
        lead.max_hp = 300;
        lead.hp = 300;
        g.party[0] = lead;
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g, "original contact callback", |g| g.battle.is_some() || g.double_battle.is_some());
        assert!(g.double_battle.is_some());
        for _ in 0..4 {
            press(&mut g, GbButton::A); // the send-out's pages
        }
        settle_double_entry(&mut g);
        let money_before = g.money;
        let exp_before = g.party[0].exp;
        // Both foes at 1 HP: any two hits end it.
        {
            let db = g.double_battle.as_mut().unwrap();
            for e in db.enemy.iter_mut() {
                e.mon.hp = 1;
            }
        }
        let c = firered_data::TypeChart::load();
        {
            let d = &g.pokedex;
            let db = g.double_battle.as_mut().unwrap();
            db.choose_action(d, &c, 0, "SCRATCH", 0);
            db.choose_action(d, &c, 1, "TACKLE", 0);
        }
        assert!(g.double_battle.as_ref().unwrap().fainted_foes.is_empty(),"HP and faint wait for the attack controller");
        for _ in 0..2000 {
            let waiting=g.double_battle.as_ref().unwrap().debug_strike_controller()
                .is_some_and(|p|p["phase"]=="FaintCaption" && p["waiting"]==true);
            if waiting {break;}
            tick_double_resolution(&mut g,false);
        }
        assert!(g.double_battle.as_ref().unwrap().debug_strike_controller()
            .is_some_and(|p|p["phase"]=="FaintCaption" && p["waiting"]==true));
        assert!(g.double_battle.as_ref().unwrap().fainted_foes.is_empty(),"paragraph confirmation precedes EXP registration");
        for _ in 0..120 {tick_double_resolution(&mut g,false);}
        assert!(g.double_battle.as_ref().unwrap().fainted_foes.is_empty());
        tick_double_resolution(&mut g,true); // acknowledge the original trailing \p
        for _ in 0..2000 {
            if !g.double_battle.as_ref().unwrap().fainted_foes.is_empty() {break;}
            tick_double_resolution(&mut g,false);
        }
        let db = g.double_battle.as_ref().unwrap();
        assert_eq!(db.fainted_foes.len(),1,"the first reward interrupts the second action");
        assert!(db.outcome.is_none());
        // Page the resolution and close on Done.
        for _ in 0..4000 {
            if g.double_battle.is_none() {
                break;
            }
            let done = g.double_battle.as_ref().unwrap().phase
                == crate::double_battle::DPhase::Done;
            if done {
                let db = g.double_battle.take().unwrap();
                assert_eq!(db.fainted_foes.len(),2);
                assert_eq!(db.outcome,Some(crate::battle::BattleOutcome::Won));
                g.finish_double(db);
                break;
            }
            tick_double_resolution(&mut g,true);
        }
        assert!(g.double_battle.is_none(), "session closed");
        assert!(g.defeated_trainers.contains(&"YOUNG_COUPLE_GIA_JES".to_string()));
        assert!(g.money > money_before, "prize money paid");
        assert!(g.party[0].exp > exp_before, "exp granted to the active");
    }

    /// The doubles menu: cursor over the move list, target pick, and the
    /// slot-1 hand-off all run through update_ui.
    #[test]
    fn double_battle_menu_navigation() {
        let mut g = game_on("Route12", 19, 65);
        g.party.push(firered_data::Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]));
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g, "original contact callback", |g| g.battle.is_some() || g.double_battle.is_some());
        for _ in 0..4 {
            press(&mut g, GbButton::A); // the send-out's pages
        }
        settle_double_entry(&mut g);
        // Slot 0: A picks FIGHT from the action list, then A on the first
        // move opens the target picker.
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A);
        {
            let db = g.double_battle.as_ref().unwrap();
            assert!(db.picking_target, "single-target move asks for a target");
            assert_eq!(db.target_pick(), (crate::double_battle::Side::Enemy, 0));
        }
        // Right walks the cursor on to the second foe; A confirms; slot 1 is
        // now choosing.
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A);
        let db = g.double_battle.as_ref().unwrap();
        assert!(matches!(db.phase, crate::double_battle::DPhase::Choose { slot: 1 }));
        // Slot 1: A=FIGHT, A=move (target picker), A=confirm; the turn
        // resolves into message paging.
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A);
        let db = g.double_battle.as_ref().unwrap();
        assert_eq!(db.phase, crate::double_battle::DPhase::Resolve);
        assert!(!g.double_battle.as_ref().unwrap().messages.is_empty());
    }

    /// M321: the breeding chain end-to-end — two mons board at the Four
    /// Island day-care, steps roll compatibility for an egg (0/20/50/70
    /// score vs rand%100), the egg lands in the party and hatches after
    /// its eggCycles counter ticks through the 255-step cadence.
    #[test]
    fn daycare_breeding_chain_produces_and_hatches() {
        let mut g = game_on("FourIsland_PokemonDayCare", 6, 6);
        // Female + male RATTATA with different OT ids → MAX 70%.
        let mut f = firered_data::Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]);
        f.apply_personality(0, &g.pokedex);
        f.ot_id = 1;
        let mut m = firered_data::Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]);
        m.apply_personality(255, &g.pokedex);
        m.ot_id = 2;
        g.party.push(f);
        g.party.push(m);
        // Deposit both (last mon pops first).
        g.daycare_interact();
        g.daycare_interact();
        assert!(g.daycare_four_island.is_some() && g.daycare2.is_some(), "two boarded");
        // Production: roll every 256 steps; at 70% it lands fast. The egg is
        // *held* at the counter (`TriggerPendingDaycareEgg`, M769) — the party
        // does not see it until the man hands it over.
        let mut pending = false;
        for _ in 0..2000 {
            g.daycare_step_tick();
            if g.daycare_has_pending_egg() {
                pending = true;
                break;
            }
        }
        assert!(pending, "the counter holds an egg");
        assert_eq!(g.party.iter().filter(|m| m.is_egg).count(), 0, "not in the party yet");
        assert!(g.has_flag("FLAG_PENDING_DAYCARE_EGG"), "and the flag is up");
        assert_eq!(g.value_special("GetDaycareState"), Some(1), "DAYCARE_EGG_WAITING");
        // The man hands it over (`GiveEggFromDaycare` = `_GiveEggFromDaycare`
        // + `RemoveEggFromDayCare`).
        g.value_special("GiveEggFromDaycare");
        assert!(!g.daycare_has_pending_egg(), "handed over");
        assert!(g.has_flag("FLAG_PENDING_DAYCARE_EGG"), "the caller script owns clearing the flag");
        g.clear_flag("FLAG_PENDING_DAYCARE_EGG");
        assert_eq!(g.party.iter().filter(|m| m.is_egg).count(), 1, "egg in the party");
        assert_eq!(g.party.last().unwrap().species, "RATTATA");
        let received=g.party.last().unwrap();
        assert_eq!((received.ot_id,received.ot_name.as_str()),(g.trainer_id,g.player_name.as_str()));
        assert_eq!(received.met_game,firered_data::summary_egg::VERSION_FIRE_RED);
        assert_eq!(received.met_location,firered_data::quest_log::native_map_section(g.map.name()).map(|id|id as u8));
        assert_eq!(received.met_level,0);
        assert_eq!(firered_data::summary_egg::for_mon(received,g.trainer_id,&g.player_name),firered_data::summary_egg::EggOrigin::DayCare);
        // Hatch: set the counter to its last tick — the step tick starts the
        // hatch cutscene and drops the shell (M477).
        let last = g.party.last_mut().unwrap();
        last.markings=0xb7;last.pokerus=0x31;
        last.egg_steps = 0;
        for _ in 0..256 {
            g.daycare_step_tick();
        }
        hatch_until_animation(&mut g);
        assert!(!g.party.last().unwrap().is_egg, "hatched at loader state 4");
        assert_eq!((g.party.last().unwrap().markings,g.party.last().unwrap().pokerus),(0xb7,0x31));
        let sc = g.egg_hatch.as_ref().expect("the hatch cutscene is up");
        assert_eq!(sc.species, "RATTATA");
        assert_eq!(sc.idx, g.party.len() - 1, "the scene knows which egg hatched");
    }
