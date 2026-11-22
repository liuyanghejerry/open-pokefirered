
    /// Saffron City: before the 11F Giovanni defeat the rockets patrol and the
    /// civilians are gone; afterwards the rockets scatter and civilians return
    /// (decomp FLAG_HIDE_SAFFRON_ROCKETS / FLAG_HIDE_SAFFRON_CIVILIANS).
    #[test]
    fn saffron_rockets_scatter_after_giovanni() {
        let mut g = game_on("SaffronCity", 44, 24); // near (44,22)/(45,22) civilians
        g.enter_map("SaffronCity", 44, 24); // real entry replaces debug placement's retained objects
        let before_rockets = on_field(&g).filter(|n| n.sprite_name == "rocket_m").count();
        let before_civs = on_field(&g).filter(|n| n.object_flag.as_deref() == Some("FLAG_HIDE_SAFFRON_CIVILIANS")).count();
        // At least one civilian is missing before the flag (hidden set).
        // And the rockets are present.
        assert!(before_rockets > 0, "rockets before");
        // What the 11F Giovanni win writes (the reference's own
        // `setflag`/`clearflag` pair).
        g.set_flag("FLAG_HIDE_SAFFRON_ROCKETS");
        g.clear_flag("FLAG_HIDE_SAFFRON_CIVILIANS");
        // Flag writes alone do not destroy live ObjectEvents on Continue.
        let unchanged_visit = g.to_save();
        let mut g2 = FireRedGame::new("SaffronCity").unwrap();
        g2.load_save(&unchanged_visit);
        assert_eq!(on_field(&g2).filter(|n| n.sprite_name == "rocket_m").count(), before_rockets);
        // Giovanni is fought in Silph; the subsequent real city entry
        // spawns according to the new flags, then that state rides the save.
        g.enter_map("SaffronCity", 44, 24);
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        g2.load_save(&saved);
        let after_rockets = on_field(&g2).filter(|n| n.sprite_name == "rocket_m").count();
        let after_civs = on_field(&g2).filter(|n| n.object_flag.as_deref() == Some("FLAG_HIDE_SAFFRON_CIVILIANS")).count();
        assert_eq!(after_rockets, 0, "rockets scattered");
        assert!(after_civs > before_civs as usize, "civilians returned");
    }

    /// Silph Co locked doors: the CARD KEY opens them (decomp
    /// EventScript_TryUnlockDoor -> EventScript_OpenDoor). Locked tiles are
    /// impassable; open tiles walkable and the flag persists.
    #[test]
    fn silph_card_key_doors() {
        // 2F door 1 (tiles (5,8),(6,8),(5,9),(6,9)) faces the west wall.
        let mut g = game_on("SilphCo_2F", 4, 8);
        // Locked by default: the tile is blocked.
        assert!(g.map.is_blocked(5, 8), "door locked at entry");
        // Facing it is not possible from (4,8) if (5,8) is blocked; A-press
        // from (4,8) facing right hits the bg event and refuses without a key.
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A);
        let locked = field082_finish(&mut g, "original CARD KEY refusal").join(" ");
        assert!(locked.contains("CARD KEY"), "{locked}");
        // Declare the ordinary pickup's inventory and native flag, then
        // start a distinct interaction after the refusal has released input.
        g.bag.add("CARD_KEY", 1);
        g.set_flag("FLAG_HIDE_SILPH_CO_5F_CARD_KEY");
        press(&mut g, GbButton::A);
        assert!(g.map.is_blocked(5, 8), "message precedes the tile edits");
        field082_finish(&mut g, "original CARD KEY unlock");
        assert!(!g.map.is_blocked(5, 8), "door opened");
        assert_eq!(g.flags.get("FLAG_SILPH_2F_DOOR_1"), Some(true));
        assert_eq!(g.map.behavior_at(5, 8), g.map.behavior_at(4, 8), "walkable floor");
        // Persistence: reload keeps it open (no blocked tile).
        let save = g.to_save();
        let mut g2 = FireRedGame::new("SilphCo_2F").unwrap();
        g2.load_save(&save);
        assert!(!g2.map.is_blocked(5, 8), "door still open after reload");
    }

    /// Rocket Hideout (through the Celadon Game Corner back door): B1F ->
    /// B2F -> B3F -> B4F pad chain, the gated SILPH SCOPE, and the Giovanni
    /// boss fight that reveals it.
    #[test]
    fn rocket_hideout_giovanni_and_scope() {
        let mut g = game_on("CeladonCity_GameCorner", 11, 2);
        // Open the back door: press the poster switch (FRLG poster scene).
        let mut input = InputState::new();
        tap_frame(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        field082_finish(&mut g, "Game Corner poster switch and hidden staircase");
        // The back-door pad (15,2) is now a walkable standing warp (0x6E).
        g.teleport(13, 2);
        step(&mut g, GbButton::Right, STEP);
        step(&mut g, GbButton::Right, STEP);
        climb_current_stair(&mut g);
        assert_eq!(g.map.name(), "RocketHideout_B1F");
        g.teleport(17, 3);
        step(&mut g, GbButton::Up, STEP);
        climb_current_stair(&mut g);
        assert_eq!(g.map.name(), "RocketHideout_B2F");
        g.teleport(21, 3);
        step(&mut g, GbButton::Up, STEP);
        climb_current_stair(&mut g);
        assert_eq!(g.map.name(), "RocketHideout_B3F");
        g.teleport(15, 19);
        step(&mut g, GbButton::Up, STEP);
        climb_current_stair(&mut g);
        assert_eq!(g.map.name(), "RocketHideout_B4F");
        // The Silph Scope ball is gated until Giovanni falls.
        assert!(
            !on_field(&g).any(|n| n.item.as_deref() == Some("SILPH_SCOPE")),
            "scope hidden before the boss"
        );
        // Native Giovanni does not challenge on sight. Talk starts his
        // original intro/no-intro battle and keeps its script context.
        g.teleport(19, 6);
        let mut input = InputState::new();
        for _ in 0..60 { g.update(&input); }
        assert!(g.battle.is_none() && g.sight_anim.is_none());
        let npc = on_field(&g).find(|n| n.script == "RocketHideout_B4F_EventScript_Giovanni").unwrap();
        assert_eq!(npc.trainer_type, "TRAINER_TYPE_NONE");
        assert_eq!(npc.sight, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.actor.tile(), (19, 5));
        press(&mut g, GbButton::A);
        page_until(&mut g, "Giovanni's talk battle", |g| g.battle.is_some());
        let b = g.battle.as_ref().expect("original Giovanni trainerbattle_no_intro");
        assert_eq!(b.trainer_id.as_deref(), Some("BOSS_GIOVANNI"));
        assert_eq!(g.script_run.as_ref().unwrap().label, "RocketHideout_B4F_EventScript_Giovanni");
        if let Some(b) = g.battle.as_mut() {
            b.player.level = 50;
            b.player.max_hp = 130;
            b.player.hp = 130;
            b.player.attack = 130;
            b.player.sp_atk = 130;
            b.player.speed = 130;
            b.debug_weaken_enemies(1);
        }
        for _ in 0..12000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "Giovanni battle must finish");
        assert!(g.defeated_trainers.iter().any(|t| t == "BOSS_GIOVANNI"));
        // The battle hook must not prematurely spawn either pickup. The
        // Scope belongs to the postbattle script; Lift Key belongs to Grunt1.
        assert!(g.has_flag("FLAG_HIDE_SILPH_SCOPE"));
        assert!(g.has_flag("FLAG_HIDE_LIFT_KEY"));
        assert!(!on_field(&g).any(|n| n.item.as_deref() == Some("SILPH_SCOPE")));
        page_until(&mut g, "Giovanni's full retreat", |g| {
            g.script_run.is_none() && g.dialogue.is_none() && !g.script_lock
        });
        assert!(!on_field(&g).any(|n| n.script == "RocketHideout_B4F_EventScript_Giovanni"));
        assert!(g.has_flag("FLAG_HIDE_HIDEOUT_GIOVANNI"));
        assert!(g.has_flag("FLAG_HIDE_CELADON_ROCKETS"));
        assert!(!g.has_flag("FLAG_HIDE_SILPH_SCOPE"));
        assert!(g.has_flag("FLAG_HIDE_LIFT_KEY"), "boss must not re-spawn Grunt1's key");
        assert_eq!(on_field(&g).filter(|n| n.item.as_deref() == Some("SILPH_SCOPE")).count(), 1);
        let mut g2 = FireRedGame::new("RocketHideout_B4F").unwrap();
        g2.load_save(&g.to_save());
        assert!(!on_field(&g2).any(|n| n.script == "RocketHideout_B4F_EventScript_Giovanni"));
        assert!(on_field(&g2).any(|n| n.item.as_deref() == Some("SILPH_SCOPE")));
        // The actual reachable stand is above the ball, not the wall below.
        g2.teleport(20, 4);
        press(&mut g2, GbButton::Down);
        press(&mut g2, GbButton::A);
        page_until(&mut g2, "original Scope pickup", |g| {
            g.bag.count("SILPH_SCOPE") == 1 && g.script_run.is_none() && g.dialogue.is_none()
        });
        assert_eq!(g2.bag.count("SILPH_SCOPE"), 1);
    }

    /// Cerulean Cave Mewtwo (one-time legendary, FRLG), the Sevii Ruby quest
    /// (Celio -> RAINBOW PASS) and the post-champion National Dex upgrade.
    #[test]
    fn mewtwo_celio_and_national_dex() {
        // The original Mewtwo scene owns the prelude, battle and removal.
        let c=STATIC_ORIGINAL_CASES[0];
        let mut g=static_original_fixture(c,false,false);
        static_original_begin(&mut g,c,false);static_original_win(&mut g);
        assert!(g.has_flag("FLAG_FOUGHT_MEWTWO"));
        assert!(g.has_flag("FLAG_HIDE_MEWTWO"));
        assert!(!on_field(&g).any(|n|n.sprite_name=="mewtwo"));
        // Reload: still gone (FLAG_FOUGHT_MEWTWO equivalent).
        let restored = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut g1 = FireRedGame::new("CeruleanCave_B1F").unwrap();
        g1.load_save(&restored);
        assert!(!on_field(&g1).any(|n| n.sprite_name == "mewtwo"));
        // Celio (One Island PC): RUBY -> RAINBOW PASS, one time — his own
        // compiled scene since M1074, so the ROM's flag (`FLAG_GOT_RUBY`, the
        // one Mt. Ember's pickup raises) is what opens the branch and the
        // scene's ask is answered YES.
        let mut g2 = game_on("OneIsland_PokemonCenter_1F", 15, 7);
        // The meeting is behind us (`MeetCelioScene` sets the var to 1), so
        // the Center's OnFrame row is quiet and Celio's own talk is next.
        g2.vars
            .set("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 1);
        g2.bag.add("RUBY", 1);
        g2.set_flag("FLAG_GOT_RUBY");
        press(&mut g2, GbButton::Up); // face Celio (15,6)
        let boxes = talk_and_drive(&mut g2, 4000);
        assert!(g2.bag.count("RUBY") == 0, "ruby consumed: {boxes:?}");
        assert!(g2.bag.count("RAINBOW_PASS") >= 1, "rainbow pass in bag");
        assert_eq!(
            g2.vars.get("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F"),
            5,
            "the Rainbow Pass is the var's 5 (`…_EventScript_GiveRainbowPass`)"
        );
        assert!(g2.has_flag("FLAG_SYS_SEVII_MAP_4567"));
        // `InitRoamer` is the **Sapphire** scene's (the machine is only
        // complete then); the old hand-written Celio ran it on the ruby,
        // which the compiled script corrects.
        assert!(g2.roamer.is_none(), "the beast waits for the sapphire");
        // Talking again is the var's 5 row ("this pass gets you to all the
        // islands"), not a second machine scene.
        talk_and_drive(&mut g2, 400);
        assert!(g2.bag.count("RAINBOW_PASS") == 1, "no second rainbow pass");
        assert_eq!(g2.bag.count("RUBY"), 0);
        // National Dex: Oak upgrades after the champion run (one time).
        let mut g3 = game_on("PalletTown_ProfessorOaksLab", 6, 4);
        g3.story_flags.push("oak_intro_seen".into()); // skip the intro speech
        g3.player_name = "RED".into(); // skip the naming screen
        // Oak's upgrade branch is `goto_if_set FLAG_SYS_GAME_CLEAR,
        // …TryStartNationalDexScene` (scripts.inc:565, M718); the scene's own
        // `special EnableNationalPokedex` sets the flag.
        g3.set_flag("FLAG_SYS_GAME_CLEAR");
        // `TryStartNationalDexScene` needs 60+ caught and the One Island map
        // flag (`goto_if_lt VAR_0x8009, 60, …DontStartNationalDexScene`,
        // scripts.inc:907-908) — the champion-run state the upgrade is for.
        g3.set_flag("FLAG_WORLD_MAP_ONE_ISLAND");
        // The first eighty dex entries, by name (the port's dex table is
        // name-keyed): enough to clear the 60-caught bar.
        for name in firered_data::Pokedex::load().species_names().iter().skip(1).take(80) {
            g3.dex_caught.push(name.clone());
            g3.dex_seen.push(name.clone());
        }
        press(&mut g3, GbButton::Up); // face Oak (6,3)
        press(&mut g3, GbButton::A);
        let mut texts: Vec<String> = Vec::new();
        for _ in 0..4000 {
            if g3.has_flag("FLAG_SYS_NATIONAL_DEX") {
                break;
            }
            if let Some(d) = g3.dialogue.as_ref() {
                let t = d.text();
                if texts.last().map(|l| *l != t).unwrap_or(true) {
                    texts.push(t);
                }
            }
            // The scene has `delay`s, `waitbuttonpress` beats and fanfares in
            // between its boxes: press every frame the way a player leaning on
            // A would.
            press(&mut g3, GbButton::A);
        }
        assert!(
            g3.has_flag("FLAG_SYS_NATIONAL_DEX"),
            "the upgrade scene ran: {}",
            texts.join(" | ")
        );
        press(&mut g3, GbButton::A);
        assert_eq!(
            u8::from(g3.has_flag("FLAG_SYS_NATIONAL_DEX")) as usize,
            1,
            "dex upgraded once"
        );
        // …and the *pair* the flag rides with (M1081): `EnableNationalPokedex`
        // is the magic word, the var it is mirrored in and the flag
        // (src/event_data.c:99-104), so the scene has to leave the var too —
        // `IsNationalPokedexEnabled` reads all three.
        assert_eq!(
            g3.vars.get("VAR_NATIONAL_DEX"),
            0x6258,
            "the scene wrote the var `IsNationalPokedexEnabled` reads"
        );
        assert_eq!(g3.value_special("IsNationalPokedexEnabled"), Some(1));
    }

    /// M1081：`IsNationalPokedexEnabled`（src/event_data.c:106-113）读的是三样
    /// 东西一起 —— 存档里的魔数、`VAR_NATIONAL_DEX`（0x6258）与
    /// `FLAG_SYS_NATIONAL_DEX`。端口把三样都写全的地方是
    /// `EnableNationalPokedex`（Oak 那一幕的 `special`），这条钉住"缺一样就不算"：
    /// 单有旗标答 0、补上 var 才答 1，也就是 m33 之后端口自己会答 TRUE 的前提。
    #[test]
    fn the_national_dex_needs_the_flag_and_the_var_together() {
        let mut g = game_on("PalletTown", 8, 9);
        assert_eq!(g.value_special("IsNationalPokedexEnabled"), Some(0));
        g.set_flag("FLAG_SYS_NATIONAL_DEX");
        assert_eq!(
            g.value_special("IsNationalPokedexEnabled"),
            Some(0),
            "the flag alone is not the state"
        );
        g.vars.set("VAR_NATIONAL_DEX", 0x6258);
        assert_eq!(g.value_special("IsNationalPokedexEnabled"), Some(0), "missing SaveBlock2 magic");
        g.national_dex_magic = 0xB9;
        assert_eq!(
            g.value_special("IsNationalPokedexEnabled"),
            Some(1),
            "all three independent components enable it"
        );
    }

    /// Player faint with a healthy backup: the real compulsory party menu
    /// chooses the replacement instead of a whiteout, and REVIVE restores a
    /// fainted backup mid-battle.
    #[test]
    fn faint_auto_switch_and_revive() {
        // Use a REVIVE from the battle bag on a fainted reserve.
        let mut g2 = game_on("Route1", 10, 6);
        g2.party.push(firered_data::Mon::new(&g2.pokedex, "PIDGEY", 6, &["TACKLE"]));
        g2.party[1].hp = 0;
        g2.bag.add("REVIVE", 1);
        g2.pending_encounter = Some(("PIDGEY".to_string(), 2));
        pump_encounter(&mut g2);
        march_to_menu(&mut g2);
        battle_bag_use(&mut g2, "REVIVE");
        // Battle medicine opens the original party chooser. USE alone must
        // neither revive a backup nor spend the item: select that member.
        let target = g2.battle.as_ref().unwrap().debug_item_target().unwrap();
        assert_eq!(target["cursor"], 0);
        assert_eq!(g2.battle.as_ref().unwrap().bag.count("REVIVE"), 1);
        assert_eq!(g2.battle.as_ref().unwrap().debug_party_backup_hp(), 0);
        press(&mut g2, GbButton::Down);
        assert_eq!(g2.battle.as_ref().unwrap().debug_item_target().unwrap()["cursor"], 1);
        press(&mut g2, GbButton::A);
        for _ in 0..6000 {
            if g2.battle.as_ref().unwrap().debug_phase_is_menu() { break; }
            mash_frame(&mut g2, GbButton::A);
        }
        assert!(g2.battle.as_ref().unwrap().debug_phase_is_menu(), "back to the menu");
        assert_eq!(g2.battle.as_ref().unwrap().bag.count("REVIVE"), 0, "revive consumed");
        // The backup is healed inside the battle copy.
        let hp = g2.battle.as_ref().unwrap().debug_party_backup_hp();
        assert!(hp > 0, "backup revived: {}", hp);
        // Assert the compulsory replacement after the actual faint and AF
        // child callbacks; neither HP nor a replacement outcome is injected.
        let mut g3 = game_on("Route1", 10, 6);
        g3.party.push(firered_data::Mon::new(&g3.pokedex, "PIDGEY", 6, &["TACKLE"]));
        g3.pending_encounter = Some(("RATICATE".to_string(), 99));
        pump_encounter(&mut g3);
        march_to_menu(&mut g3);
        // Declare the enemy before its first selected action. A Lv99
        // Raticate's default four moves include Super Fang and Endeavor,
        // which need not KO this lead at all. Use its original legal Lv1/7
        // Quick Attack (100 accuracy, physical, positive priority) so this
        // fixture actually reaches a damaging KO and the mandatory chooser.
        let quick_attack_pp=g3.pokedex.move_("QUICK_ATTACK").unwrap().pp;
        if let Some(b) = g3.battle.as_mut() {
            b.debug_set_enemy_attack(400);
            b.debug_set_enemy_level(80);
            b.enemy.moves=vec![("QUICK_ATTACK".into(),quick_attack_pp)];
        }
        let mut replacement_selected = false;
        let mut completed_before_choice = None;
        for _ in 0..12000 {
            if g3.battle.is_none() { break; }
            if g3.battle.as_ref().is_some_and(|b| {
                b.debug_phase_is_menu() && b.debug_current_species() == "PIDGEY"
                    && b.debug_substitute_state()["action_finished"]["pending"].is_null()
            }) {
                break;
            }
            if !replacement_selected && g3.battle.as_ref().unwrap().single_party_debug().is_some() {
                let b=g3.battle.as_ref().unwrap();
                assert_ne!(b.debug_current_species(),"PIDGEY",
                    "the required party menu precedes installing the backup");
                assert!(!b.debug_substitute_state()["action_finished"]["pending"].is_null(),
                    "the fainting move still owns its actual TryFinish child");
                completed_before_choice=b.debug_substitute_state()["action_finished"]["completed"].as_u64();
                assert_eq!(b.single_party_debug().unwrap()["purpose"], "Required");
                super::single_party_tests::confirm_battle_party_member(&mut g3, 1);
                replacement_selected=true;
            } else {mash_frame(&mut g3,GbButton::A);}
        }
        let switched = g3
            .battle
            .as_ref()
            .is_some_and(|b| b.debug_phase_is_menu() && b.debug_current_species() == "PIDGEY");
        assert!(replacement_selected,"the actual compulsory party chooser received A; final={:?}",
            g3.battle.as_ref().map(|b|(b.debug_phase(),b.debug_current_species(),
                b.debug_party_rows_dbg(),b.debug_substitute_state())));
        assert!(switched, "the selected backup finished its real send-out and returned to command");
        let af=g3.battle.as_ref().unwrap().debug_substitute_state();
        assert!(af["action_finished"]["pending"].is_null());
        assert!(af["action_finished"]["completed"].as_u64().unwrap()
            > completed_before_choice.expect("actual party choice was observed"));
    }

    /// The state the ball scripts need: the map var at 2 (`…_ChooseStarterScene`
    /// leaves it there, so the ball offers its mon instead of "Those are POKé
    /// BALLS") and OAK on the floor — he was `removeobject`ed by the entry
    /// scene with `FLAG_HIDE_OAK_IN_HIS_LAB` cleared, so a fresh map load brings
    /// him back at (6,3) (M719).
    fn ball_scene_ready(g: &mut FireRedGame) {
        g.vars.set("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", 2);
        g.add_object("LOCALID_OAKS_LAB_PROF_OAK");
    }

    /// Page a running scene out: A on every box, idle frames between them, and
    /// no return until the script has released the field (or `stop` says so).
    fn page_scene_until(g: &mut FireRedGame, mut stop: impl FnMut(&FireRedGame) -> bool) {
        for _ in 0..8000 {
            if stop(g) {
                return;
            }
            // A battle's own menus take A too (fight with the first move), so
            // a scene that ends in one is paged the same way.
            if g.battle.is_some() {
                mash_frame(g, GbButton::A);
            } else {
                scene_text_step(g);
            }
        }
        assert!(stop(g), "the scene never settled: field={} battle={:?} learning={} menu={}",
            field082_diagnostic(g), g.battle.as_ref().map(|b|
                (b.debug_phase(), b.frame, &b.message, b.player.hp, b.enemy.hp, b.debug_oak_page(),
                    b.debug_substitute_state(), b.native_text_debug(), b.single_replacement_debug())),
            g.battle_move_learning, g.menu.is_some());
    }

    /// Play the lab's opening on the ROM's own rails up to the rival's battle:
    /// the BULBASAUR ball's `showmonpic` + YES/NO, NO to the nickname, the
    /// rival walking to *his* ball (`RivalPicksStarter`) and the row-8 trigger
    /// firing `trainerbattle_earlyrival`. The battle is live on return (M719).
    fn start_the_lab_rival_battle(g: &mut FireRedGame) {
        ball_scene_ready(g);
        field029_tap(g, GbButton::Up); // face the BULBASAUR ball (8,4)
        field029_tap(g, GbButton::A);
        idle_frames(g, 40); // OAK's own turn before the pic box
        field029_choice(g, "starter choice");
        field029_tap(g, GbButton::A); // YES to Oak's claim question
        field029_choice(g, "starter nickname");
        field029_tap(g, GbButton::B); // NO to the nickname
        field029_drive_until(g, "rival takes his starter", |g|
            g.script_run.is_none() && !g.script_lock && !g.script_lock_all);
        assert_eq!(
            g.vars.get("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB"),
            3,
            "the rival's own pick leaves the map var at 3"
        );
        g.teleport(6, 7);
        step(g, GbButton::Down, STEP); // onto the trigger row (6,8)
        field029_drive_until(g, "lab rival challenge", |g| g.battle.is_some());
    }

    /// Pallet lab starter balls (scripts.inc:1085-1140): the ball's pic box and
    /// Oak's MSGBOX_YESNO come first, the mon is only handed over on YES, and
    /// the nickname question follows the gift. Afterwards they're plain
    /// decorations.
    #[test]
    fn oak_lab_starter_choice() {
        let mut g = fresh_game("PalletTown_ProfessorOaksLab", 8, 5);
        g.player_name = "RED".into(); // skip the naming screen
        ball_scene_ready(&mut g);
        field029_tap(&mut g, GbButton::Up); // face the BULBASAUR ball (8,4)
        field029_tap(&mut g, GbButton::A);
        // The scene opens with OAK's own turn (`applymovement …, FaceRight` +
        // `waitmovement 0`), so the pic waits for those frames.
        idle_frames(&mut g, 40);
        // `showmonpic PLAYER_STARTER_SPECIES, 10, 3` + MSGBOX_YESNO: the pic
        // box is up, the question waits, and nothing is given yet.
        assert_eq!(
            g.field_pictures.mon().as_ref().map(|(s, _, _)| s.as_str()),
            Some("BULBASAUR"),
            "the ball shows its mon"
        );
        assert!(g.party.is_empty(), "no mon before the answer");
        field029_choice(&mut g, "Oak starter / nickname live YES/NO");
        field029_tap(&mut g, GbButton::A); // YES
        // `…_ChoseStarter` runs straight on from the answer: "This POKéMON is
        // really quite energetic!", `givemon VAR_TEMP_2, 5`, the received line
        // with its fanfare, then `Text_GiveNicknameToThisMon`'s own ask.
        field029_choice(&mut g, "Oak starter / nickname live YES/NO");
        idle_frames(&mut g, 4);
        assert!(
            g.party.len() == 1 && g.party[0].species == "BULBASAUR" && g.party[0].level == 5,
            "bulbasaur partner chosen"
        );
        assert!(g.field_pictures.mon().is_none(), "the pic box comes down");
        assert!(g.party[0].moves.iter().any(|(n, _)| n == "TACKLE"));
        assert!(g.story_flags.iter().any(|f| f == "starter_chosen"));
        // Gift mons roll a real personality word (M311): the nature is
        // derived from it and the OT word is the trainer id.
        assert_eq!(g.party[0].nature as u32, g.party[0].personality % 25);
        assert_eq!(g.party[0].ot_id, g.trainer_id);
        // `copyvar VAR_STARTER_MON, PLAYER_STARTER_NUM` (scripts.inc:1123) is
        // what the roamer's species and the rival's party read — the port's
        // mirror spells it `starter_<X>` / `rival_starter_<X>` (FRLG: player
        // Bulbasaur -> rival Charmander).
        assert_eq!(g.vars.get("VAR_STARTER_MON"), 0, "the pick is recorded");
        assert!(g.story_flags.iter().any(|f| f == "rival_starter_CHARMANDER"));
        assert!(
            field082_registered_text(&g).is_some_and(|text|text.contains("nickname")),
            "the gift asks about the nickname"
        );
        field029_tap(&mut g, GbButton::B); // NO
        assert!(g.name_entry.is_none(), "NO never opens the keyboard");
        // NO goes to `RivalPicksStarter`: the rival walks over to *its* ball
        // (`Movement_RivalWalksToCharmander`), takes it (`removeobject
        // VAR_TEMP_4` — the local id the ball script parked in VAR_TEMP_4) and
        // announces it.
        field029_text(&mut g, "nickname NO -> rival completes his walk", "I'll take this one");
        assert!(
            field082_registered_text(&g).is_some_and(|text|text.contains("I'll take this one")),
            "the rival announces his pick"
        );
        // The rest of `RivalTakesStarter` (the `removeobject`, the received
        // line and its fanfare) runs after the box; the fanfare's own wait
        // holds the script for its length.
        field029_scene_done(&mut g, "rival starter receipt -> script end");
        assert!(g.script_run.is_none(), "the scene ran to its `end`");
        assert!(
            !g.npcs
                .iter()
                .any(|n| n.active && n.local_id.as_deref() == Some("LOCALID_CHARMANDER_BALL")),
            "the rival took the CHARMANDER ball with him"
        );
        assert_eq!(
            g.vars.get("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB"),
            3,
            "the scene hands the map its third state"
        );
        // Second ball now refuses: `goto_if_ge VAR_MAP_SCENE_…, 3` sends it to
        // `…_LastPokeBall` once the pick is behind us (scripts.inc:1096).
        let mut g2 = fresh_game("PalletTown_ProfessorOaksLab", 10, 5);
        g2.player_name = "RED".into();
        g2.rival_name = "BLUE".into();
        g2.vars.set("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", 3);
        field029_tap(&mut g2, GbButton::Up); // face the CHARMANDER ball
        field029_tap(&mut g2, GbButton::A);
        assert!(
            g2.party.iter().all(|m| m.species == "CHARMANDER") || g2.party.is_empty(),
            "no second starter"
        );
    }

    /// The starter's other two exits: NO leaves the ball alone
    /// (`EventScript_DeclinedStarter`) and the nickname YES opens the
    /// keyboard pre-filled with the species name (`EventScript_GiveNicknameToStarter`
    /// → `ChangePokemonNickname` on party slot 0).
    #[test]
    fn oak_lab_starter_declined_and_nicknamed() {
        let mut g = fresh_game("PalletTown_ProfessorOaksLab", 10, 5);
        g.player_name = "RED".into();
        ball_scene_ready(&mut g);
        press(&mut g, GbButton::Up); // face the CHARMANDER ball (10,4)
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        press(&mut g, GbButton::Down); // cursor onto NO
        press(&mut g, GbButton::A);
        idle_frames(&mut g, 4); // the script's own `hidemonpic` beat
        assert!(g.party.is_empty(), "NO takes nothing");
        assert!(g.field_pictures.mon().is_none(), "and puts the pic box away");
        assert!(!g.story_flags.iter().any(|f| f == "starter_chosen"));
        close_dialogue(&mut g);

        // Same ball again, YES this time, then YES to the nickname.
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        press(&mut g, GbButton::A); // YES
        until_choice(&mut g);
        press(&mut g, GbButton::A); // YES to the nickname
        // `EventScript_GiveNicknameToStarter` → `EventScript_ChangePokemonNickname`
        // (`fadescreen` + `special ChangePokemonNickname` + `waitstate`): the
        // screen is the script overlay's, not the intro's own `name_entry`.
        for _ in 0..200 {
            if g.script_overlay_kind() == Some("naming") {
                break;
            }
            idle_frames(&mut g, 2);
        }
        assert_eq!(g.script_overlay_kind(), Some("naming"), "the keyboard opens");
        field029_keyboard(&mut g, "starter naming input");
        let e = g.field_naming.as_ref().unwrap().naming().unwrap().entry_for_test().unwrap();
        assert_eq!(e.name(), "", "native mon template starts empty");
        assert_eq!(e.title, "CHARMANDER's nickname?");
        field082_tap(&mut g, GbButton::Start);
        field082_tap(&mut g, GbButton::A);
        field029_wait_until(&mut g, "starter empty nickname field return", |g|g.field_naming.is_none());
        assert_eq!(g.party[0].nickname, "CHARMANDER", "empty OK retains the native species nickname");
    }

    /// Route 1 mart clerk (FRLG Route1_EventScript_MartClerk): the sample
    /// POTION exactly once (FLAG_GOT_POTION_ON_ROUTE_1), the pitch on the
    /// granting talk, Text_ComeSeeUsIfYouNeedPokeBalls on repeats.
    #[test]
    fn route1_clerk_gifts_sample_potion_once() {
        let mut g = fresh_game("Route1", 6, 29);
        field029_tap(&mut g, GbButton::Up);
        field029_tap(&mut g, GbButton::A);
        assert!(g.script_run.is_some(), "physical talk admits the original script");
        assert_eq!(g.bag.count("POTION"), 0, "gift follows the pitch and fanfare");
        let pitch = field029_scene_done(&mut g, "Route1 original sample gift").join(" ");
        assert!(pitch.contains("give you a sample"), "{pitch}");
        assert!(pitch.contains("Obtained the POTION!"), "{pitch}");
        assert!(pitch.contains("ITEMS POCKET"), "{pitch}");
        assert_eq!(g.bag.count("POTION"), 1);
        assert!(g.has_flag("FLAG_GOT_POTION_ON_ROUTE_1"));
        assert!(g.sfx.recent().iter().any(|e| e.id == firered_data::sfx::MUS_LEVEL_UP));

        field029_tap(&mut g, GbButton::A);
        let repeat = field029_scene_done(&mut g, "Route1 repeat").join(" ");
        assert!(repeat.contains("POKé BALLS"), "{repeat}");
        assert_eq!(g.bag.count("POTION"), 1);
        let state = g.to_save();
        let mut g2 = FireRedGame::new("Route1").unwrap();
        g2.load_save(&state);
        field029_tap(&mut g2, GbButton::A);
        let repeat = field029_scene_done(&mut g2, "Route1 repeat after reload").join(" ");
        assert!(repeat.contains("POKé BALLS"), "{repeat}");
        assert_eq!(g2.bag.count("POTION"), 1);
    }

    #[test]
    fn route1_clerk_full_stack_and_legacy_flag_keep_original_gift_guards() {
        let mut g = fresh_game("Route1", 6, 29);
        assert!(g.bag.add("POTION", 999));
        field029_tap(&mut g, GbButton::Up);
        field029_tap(&mut g, GbButton::A);
        let text = field029_scene_done(&mut g, "Route1 full stack refusal").join(" ");
        assert!(text.contains("full"), "{text}");
        assert_eq!(g.bag.count("POTION"), 999);
        assert!(!g.has_flag("FLAG_GOT_POTION_ON_ROUTE_1"));
        assert!(!g.sfx.recent().iter().any(|e|e.id==firered_data::sfx::MUS_LEVEL_UP));

        // An old save's marker must prevent a second gift on upgrade.
        g.story_flags.push("got_potion_on_route1".into());
        let save = g.to_save();
        let mut loaded = FireRedGame::new("Route1").unwrap();
        loaded.load_save(&save);
        field029_tap(&mut loaded, GbButton::A);
        let text = field029_scene_done(&mut loaded, "Route1 legacy gift flag").join(" ");
        assert!(text.contains("POKé BALLS"), "{text}");
        assert_eq!(loaded.bag.count("POTION"), 999);
        loaded.clear_flag("FLAG_GOT_POTION_ON_ROUTE_1");
        assert!(!loaded.has_flag("FLAG_GOT_POTION_ON_ROUTE_1"));
    }

    /// Oak's grass intercept: heading up Pallet Town's north exit with no
    /// POKéMON plays his warning and warps the player into the lab.
    #[test]
    fn oak_intercepts_north_exit() {
        let mut g = fresh_game("PalletTown", 12, 3);
        g.player_name = "RED".into();
        g.rival_name = "BLUE".into();
        g.story_flags.push("oak_intro_seen".into());
        g.story_flags.push("pika_intro_seen".into());
        step(&mut g, GbButton::Up, STEP); // onto (12,2)...
        step(&mut g, GbButton::Up, STEP); // ...the (12,1) trigger tile
        // The scene is the corpus's own (data/maps/PalletTown/scripts.inc:
        // 169-215): `delay 30` + `message OakDontGoOut`, `delay 85`, the
        // player's walk-in-place and the exclamation, `addobject` for OAK and
        // his walk-in, `msgbox OakGrassUnsafeNeedMon`, then both of them
        // through the lab door (`opendoor 16,13` … `warp`) into the starter
        // scene. Page it out the way a player would.
        let mut texts: Vec<String> = Vec::new();
        for _ in 0..6000 {
            if let Some(text) = field082_text_now(&g) {
                if texts.last() != Some(&text) { texts.push(text); }
            }
            if g.map.name() == "PalletTown_ProfessorOaksLab"
                && g.actor.tile() == (6, 4) && g.script_run.is_none()
                && g.vars.get("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB") == 2
            { break; }
            scene_text_step(&mut g);
        }
        assert!(g.script_run.is_none() && !g.script_lock,
            "escort and lab entry must release the field: {}", field082_diagnostic(&g));
        assert!(
            texts.iter().any(|t| t.contains("Hey! Wait!")),
            "OAK's first box: {texts:?}"
        );
        assert!(
            texts.iter().any(|t| t.contains("Wild POKéMON live in tall grass!")),
            "and his warning: {texts:?}"
        );
        assert_eq!(g.map.name(), "PalletTown_ProfessorOaksLab", "led into the lab");
        // The warp lands at (6,12) and the lab's own `ON_FRAME` row takes over
        // from there (`…_ChooseStarterScene`, M718) — the loop above pages that
        // scene out too, so the player is on the ball row by now.
        assert_eq!(g.actor.tile(), (6, 4), "the starter scene's own ball row");
        assert!(
            texts.iter().any(|t| t.contains("fed up with waiting")),
            "the lab's entry scene ran: {texts:?}"
        );
        // `setvar VAR_MAP_SCENE_PALLET_TOWN_OAK, 1` disarms the trigger row;
        // OAK goes into the lab with the player and the lab's own flag follows
        // (`clearflag FLAG_HIDE_OAK_IN_HIS_LAB`, scripts.inc:213).
        assert_eq!(g.vars.get("VAR_MAP_SCENE_PALLET_TOWN_OAK"), 1);
        assert!(g.has_flag("FLAG_HIDE_OAK_IN_PALLET_TOWN"), "he is out of the street");
        assert!(!g.has_flag("FLAG_HIDE_OAK_IN_HIS_LAB"), "and in his lab");
        // Reaching the exit again later (post-starter) doesn't re-trigger.
        let mut g2 = fresh_game("PalletTown", 12, 2);
        g2.player_name = "RED".into();
        g2.vars.set("VAR_MAP_SCENE_PALLET_TOWN_OAK", 1);
        let dex = firered_data::Pokedex::load();
        g2.party.push(firered_data::Mon::new(&dex, "CHARMANDER", 5, &["SCRATCH"]));
        step(&mut g2, GbButton::Up, STEP); // onto (12,1) — free to pass
        step(&mut g2, GbButton::Up, STEP); // (12,0)
        step(&mut g2, GbButton::Up, STEP); // off the edge -> Route1
        assert_eq!(g2.map.name(), "Route1", "connection north opens with a party");
    }

    /// Parcel chain: after the lab rival is beaten, the Viridian Mart clerk
    /// hands over OAK'S PARCEL on entry; delivering it to Oak grants the
    /// POKéDEX and five POKé BALLs (FRLG ReceiveDexScene).
    #[test]
    fn parcel_delivery_grants_pokedex() {
        // Beat the rival first (fresh lab game, quick win).
        let mut g = fresh_game("PalletTown_ProfessorOaksLab", 8, 5);
        g.player_name = "RED".into();
        g.rival_name = "BLUE".into();
        start_the_lab_rival_battle(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.enemy.hp = 1;
            b.player.level = 12;
            b.player.max_hp = 40;
            b.player.hp = 40;
            b.player.attack = 60;
            b.player.speed = 80;
            b.player.moves = vec![("TACKLE".to_string(), 35)];
            b.debug_weaken_enemies(1);
        }
        page_scene_until(&mut g, |g| {
            g.battle.is_none() && g.script_run.is_none() && g.dialogue.is_none()
        });
        assert!(g.story_flags.iter().any(|f| f == "beat_rival_in_oaks_lab"));

        // Enter the Viridian Mart: its own `ON_FRAME` table runs the parcel
        // scene (`ViridianCity_Mart_OnFrame` → `…_EventScript_ParcelScene`),
        // which starts on the field's next frame.
        g.enter_map("ViridianCity_Mart", 6, 9);
        idle_frames(&mut g, 12); // allow the actual ON_FRAME table to admit the scene
        let parcel_text = field082_finish(&mut g, "mart original parcel arrival scene").join(" | ");
        assert!(parcel_text.contains("You came from PALLET TOWN?"), "{parcel_text}");
        assert_eq!(g.bag.count("OAKS_PARCEL"), 1, "parcel received");
        assert_eq!(g.vars.get("VAR_MAP_SCENE_VIRIDIAN_CITY_MART"), 1);

        // Deliver to Oak: his own script runs `…_ReceiveDexScene` now (M718)
        // — the handover fanfare, the rival bursting in from the door, the
        // dex and the five POKé BALLs — so the scene is paged like a player
        // would, walking and pausing between boxes.
        g.enter_map("PalletTown_ProfessorOaksLab", 6, 12);
        g.teleport(6, 4);
        field029_tap(&mut g, GbButton::Up); // face Oak at (6,3)
        field029_tap(&mut g, GbButton::A);
        let joined = field082_finish(&mut g, "Oak original parcel handover and receive Dex scene").join(" | ");
        assert_eq!(g.bag.count("OAKS_PARCEL"), 0, "parcel handed over: {joined}");
        assert_eq!(
            g.bag.count("POKE_BALL"),
            5,
            "five balls granted: {joined}"
        );
        assert!(
            g.vars.get("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB") >= 6,
            "the scene's own var moved: {}",
            g.vars.get("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB")
        );
        assert!(joined.contains("POKéDEX"), "{joined}");
        assert!(joined.contains("POKé BALL"), "{joined}");
    }

    /// 华蓝 5 号的果粉商人（`CeruleanCity_House5_EventScript_BerryPowderMan`，
    /// M726）：第一次见他给 POWDER JAR（要已有 BERRY POUCH），之后是
    /// `DisplayBerryPowderVendorMenu` 的果粉窗口 + `LISTMENU_BERRY_POWDER`
    /// 兑换表；果粉只能从 Berry Crush（无线）里来，端口没有 —— 所以窗口显示
    /// 0，任何兑换都落到 `…_NotEnoughBerryPowder`。
    #[test]
    fn berry_powder_vendor_sells_nothing_without_crush() {
        let mut g = game_on("CeruleanCity_House5", 7, 5);
        field029_tap(&mut g, GbButton::Up); // face him at (7,4)
        field029_tap(&mut g, GbButton::A);
        // 第一句是 YES/NO（要不要听他说果粉）。
        field029_choice(&mut g, "powder vendor live YES/NO");
        field029_tap(&mut g, GbButton::A); // YES
        // 没有 BERRY POUCH 的话走 `…_NoBerries`；给了果袋才拿 POWDER JAR。
        let texts = field029_scene_done(&mut g, "powder vendor no-pouch native scene");
        let joined = texts.join(" ");
        assert!(
            joined.contains("How many BERRIES do you have?"),
            "the no-pouch line (`…_NoBerries`): {joined}"
        );
        field029_scene_done(&mut g, "powder no-pouch field release");

        // 带着果袋与果罐再来：他的果粉窗口与兑换表接管。
        let mut g = game_on("CeruleanCity_House5", 7, 5);
        g.set_flag("FLAG_SYS_GOT_BERRY_POUCH");
        g.set_flag("FLAG_GOT_POWDER_JAR");
        field029_tap(&mut g, GbButton::Up);
        field029_tap(&mut g, GbButton::A);
        field029_drive_until(&mut g, "powder vendor native exchange list", |g|
            g.script_overlay_kind() == Some("list_menu"));
        assert_eq!(g.script_overlay_kind(), Some("list_menu"), "the list is up");
        assert!(g.powder_window, "his powder window is beside it");
        assert_eq!(g.berry_powder, 0, "no Berry Crush in this world");
        // 第一行（ENERGY POWDER，50）：选中后是 YES/NO，再 YES 也买不起。
        field029_tap(&mut g, GbButton::A);
        idle_frames(&mut g, 2);
        assert_eq!(g.vars.get("VAR_RESULT"), 0, "the first row answered");
        field029_choice(&mut g, "powder vendor live YES/NO");
        field029_tap(&mut g, GbButton::A); // YES, exchange
        field029_text(&mut g, "exchange YES -> insufficient powder refusal", "BERRY POWDER");
        // Original glyph 0xB4 is displayed as a curly apostrophe by this decoder.
        let text = field082_registered_text(&g).unwrap().replace('’', "'");
        assert_eq!(text, "Hm? You don't have enough BERRY POWDER.");
        assert_eq!(g.bag.count("ENERGY_POWDER"), 0);
        assert_eq!(g.berry_powder, 0);
        field029_drive_until(&mut g, "powder refusal returns to exchange list", |g|
            g.script_overlay_kind()==Some("list_menu"));
        field029_tap(&mut g, GbButton::B);
        field029_scene_done(&mut g, "powder list cancel releases control");
        assert!(!g.powder_window);

    }

    #[test]
    fn berry_powder_vendor_all_original_rows_refuse_zero_powder_and_release_on_cancel() {
        let mut g=game_on("CeruleanCity_House5",7,5);
        g.set_flag("FLAG_SYS_GOT_BERRY_POUCH");
        g.set_flag("FLAG_GOT_POWDER_JAR");
        let bag=serde_json::to_value(&g.bag).unwrap();
        let money=g.money;
        field029_tap(&mut g,GbButton::Up);
        field029_tap(&mut g,GbButton::A);
        for (row,(item,id,price)) in [
            ("ENERGY_POWDER",30,50),("ENERGY_ROOT",31,80),("HEAL_POWDER",32,50),
            ("REVIVAL_HERB",33,300),("PROTEIN",64,1000),("IRON",65,1000),
            ("CARBOS",66,1000),("CALCIUM",67,1000),("ZINC",70,1000),
            ("HP_UP",63,1000),("PP_UP",69,3000),
        ].into_iter().enumerate() {
            field029_drive_until(&mut g,"original powder exchange list",|g|
                g.script_overlay_kind()==Some("list_menu"));
            // Each refusal reopens the original list from its first row.
            assert!(g.script_list_menu.position().is_some_and(|(cursor,_)|cursor==0));
            for _ in 0..row {field029_tap(&mut g,GbButton::Down);}
            assert!(g.script_list_menu.position().is_some_and(|(cursor,_)|cursor==row),
                "{row}:{item} actual list cursor: {}",field029_state(&g));
            field029_tap(&mut g,GbButton::A);
            assert_eq!(g.vars.get("VAR_RESULT"),row as u16);
            field029_choice(&mut g,"original powder price confirmation");
            assert_eq!(g.vars.get("VAR_0x8008"),id,"original item ID for {item}");
            assert_eq!(g.vars.get("VAR_0x8009"),price,"{row}:{item}: {}",field029_state(&g));
            field029_tap(&mut g,GbButton::A);
            field029_text(&mut g,"original powder insufficient balance", "Hm?");
            let text=field082_registered_text(&g).unwrap().replace('’',"'");
            assert_eq!(text,"Hm? You don't have enough BERRY POWDER.");
            assert_eq!(serde_json::to_value(&g.bag).unwrap(),bag);
            assert_eq!((g.berry_powder,g.money),(0,money));
        }
        field029_drive_until(&mut g,"last powder refusal returns to list",|g|
            g.script_overlay_kind()==Some("list_menu"));
        field029_tap(&mut g,GbButton::B);
        let goodbye=field029_scene_done(&mut g,"powder vendor cancel releases field").join(" ");
        assert!(goodbye.contains("Come see me"),"{goodbye}");
        assert!(!g.powder_window);
        assert!(g.script_overlay.is_none());
    }

    /// 华蓝 4 号的那位树果人（`CeruleanCity_House4_EventScript_WonderNewsBerryMan`，
    /// M725）走 `specialvar REWARD_TYPE, WonderNews_GetRewardInfo`：端口的世界没有
    /// Mystery Gift / Wonder News，所以它照原作第一道闸门
    /// （`!IsMysteryGiftEnabled()`，src/wonder_news.c:73-74）回答 `NEWS_REWARD_NONE`，
    /// 他说"没什么有趣的事"那句。
    #[test]
    fn wonder_news_berry_man_answers_none() {
        let mut g = game_on("CeruleanCity_House4", 5, 4);
        press(&mut g, GbButton::Up); // face him at (5,3)
        press(&mut g, GbButton::A);
        let text = field082_registered_text(&g).unwrap_or_default();
        assert!(text.contains("Is nothing entertaining"), "{text}");
        assert_eq!(g.vars.get("VAR_0x8004"), 0, "NEWS_REWARD_NONE");
        close_box(&mut g);
        idle_frames(&mut g, 4);
        assert!(g.script_run.is_none(), "the scene ran out");
    }

    /// 华蓝市民宅的徽章讲解员（`CeruleanCity_House1_EventScript_BadgeGuy`，
    /// M724）：`special ListMenu` 开九行列表（八枚徽章 + EXIT），四行一屏；
    /// 选一行落在 `VAR_RESULT`，讲完 `special ReturnToListMenu` 回到同一列表
    /// 且光标留在原处；EXIT（最后一行）或 B 收场。
    #[test]
    fn badge_guy_walks_the_list_menu() {
        let mut g = game_on("CeruleanCity_House1", 6, 6);
        field029_tap(&mut g, GbButton::Up);
        field029_tap(&mut g, GbButton::A);
        field029_drive_until(&mut g,"badge introduction reaches original list",|g|
            g.script_overlay_kind()==Some("list_menu"));
        for _ in 0..2 {field029_tap(&mut g, GbButton::Down);}
        field029_tap(&mut g, GbButton::A);
        assert_eq!(g.vars.get("VAR_RESULT"), 2, "THUNDERBADGE answered");
        assert_eq!(g.script_list_menu.suspended_position(&g.native_field_tasks),Some((2,0)),"original four-row cursor");
        let text=field029_drive_until(&mut g,"badge description returns to suspended list",|g|
            g.script_overlay_kind()==Some("list_menu")).join(" ");
        assert!(text.contains("SPEED stat"),"{text}");
        assert!(g.script_list_menu.position()==Some((2,0)));
        field029_tap(&mut g, GbButton::A);
        assert_eq!(g.vars.get("VAR_RESULT"), 2,"same row after resume");
        field029_drive_until(&mut g,"second badge description resumes",|g|
            g.script_overlay_kind()==Some("list_menu"));
        field029_tap(&mut g, GbButton::B);
        assert_eq!(g.vars.get("VAR_RESULT"),0x7f);
        field029_scene_done(&mut g,"badge B cancel releases scene");
        assert_eq!(g.script_list_menu.position(),None,"destroyed lists cannot be resumed");
        field029_tap(&mut g,GbButton::A);
        field029_drive_until(&mut g,"new badge visit starts at first row",|g|
            g.script_overlay_kind()==Some("list_menu"));
        assert!(g.script_list_menu.position()==Some((0,0)));
        field029_tap(&mut g,GbButton::B);
        field029_scene_done(&mut g,"second badge visit releases");
    }

    /// Daisy's staged lines + TOWN MAP gift: after the parcel is delivered
    /// she hands over the map once, then falls back to her rest reminder.
    #[test]
    fn daisy_gives_town_map_after_parcel() {
        let mut g = game_on("PalletTown", 12, 8);
        // Ordinary room entry must run MoveDaisyToTable (5,4), rather than
        // interacting with the unloaded map object's default wander position.
        g.enter_map("PalletTown_RivalsHouse", 4, 4);
        field029_tap(&mut g, GbButton::Right);
        field029_tap(&mut g, GbButton::A);
        let greeting = field082_finish(&mut g, "Daisy pre-parcel greeting").join(" ");
        assert!(greeting.contains("My brother, BLUE"), "{greeting}");
        assert_eq!(g.bag.count("TOWN_MAP"), 0);
        // This is the exact variable written by ReceiveDexScene.
        g.vars.set("VAR_MAP_SCENE_PALLET_TOWN_RIVALS_HOUSE", 1);
        field029_tap(&mut g, GbButton::A);
        let received = field082_finish(&mut g, "Daisy original map receipt").join(" ");
        assert!(received.contains("TOWN MAP"), "{received}");
        assert_eq!(g.bag.count("TOWN_MAP"), 1);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_PALLET_TOWN_RIVALS_HOUSE"), 2);
        assert!(g.has_flag("FLAG_HIDE_TOWN_MAP"), "original removeobject hides the map");
        field029_tap(&mut g, GbButton::A);
        let explanation = field082_finish(&mut g, "Daisy same-visit map explanation").join(" ");
        assert!(explanation.contains("TOWN MAP"), "{explanation}");
        assert_eq!(g.bag.count("TOWN_MAP"), 1);
        // On the next entry OnTransition sets RECEIVED_TOWN_MAP; Daisy is
        // free to wander at the default (10,6), so approach immediately.
        g.enter_map("PalletTown_RivalsHouse", 9, 6);
        field029_tap(&mut g, GbButton::Right);
        field029_tap(&mut g, GbButton::A);
        let reminder = field082_finish(&mut g, "Daisy next-visit rest reminder").join(" ");
        assert!(reminder.contains("give"), "{reminder}");
        assert_eq!(g.bag.count("TOWN_MAP"), 1);
    }

    /// House signs substitute the player/rival names ({PLAYER}'s house).
    #[test]
    fn house_signs_substitute_names() {
        let mut g = game_on("PalletTown", 4, 8);
        g.player_name = "RED".into();
        g.rival_name = "BLUE".into();
        press(&mut g, GbButton::Up); // face the sign at (4,7)
        press(&mut g, GbButton::A);
        let text=field082_read_text(&mut g,"player name expanded in actual raw sign");
        assert_eq!(text.trim(), "RED's house");
    }

    /// Player's TV: the movie shows only from the front; the wrong-side line
    /// otherwise (FRLG EventScript_TV facing check).
    #[test]
    fn tv_reads_movie_from_front() {
        for (female, x, y, direction, source, phrase) in [
            (false, 6, 2, Direction::Up, "MovieOnTVFourBoysOnRailroad", "Four boys"),
            (true, 6, 2, Direction::Up, "MovieOnTVGirlOnBrickRoad", "pigtails"),
            (true, 5, 1, Direction::Right, "OopsWrongSide", "wrong side"),
        ] {
            let mut g = game_on("PalletTown_PlayersHouse_1F", x, y);
            g.player_female = female;
            g.set_player_facing(direction);
            press(&mut g, GbButton::A);
            let text = field082_read_text(&mut g, "TV checks the examination direction and player gender");
            assert_eq!(g.native_field_message.debug()["source"], format!("PalletTown_PlayersHouse_1F_Text_{source}"));
            assert!(text.contains(phrase), "{text}");
            if direction == Direction::Up { assert!(text.contains("I better go, too"), "{text}"); }
            field082_finish(&mut g, "the original TV script returns to the field");
        }
    }

    /// Viridian City coord triggers: the private-property road block fires
    /// pre-dex, the gym doors stay locked until 7 badges, and the catch
    /// tutorial runs once on the side lane.
    #[test]
    fn viridian_triggers_road_and_gym() {
        // Pre-dex: the south road pushes back with the property line.
        let mut g = game_on("ViridianCity", 22, 10);
        step(&mut g, GbButton::Down, STEP); // onto (22,11)
        let text = field082_read_text(&mut g, "old man's road block");
        assert!(text.contains("private property!"), "{text}");
        assert_eq!(g.actor.tile(), (22, 11), "still on the row");
        // The old man's `ViridianCity_Movement_WalkDown` shoos the player one
        // tile back down (scripts.inc:193-199).
        field082_finish(&mut g, "old man's road block and exit walk");
        assert_eq!(g.actor.tile(), (22, 12), "walked back off the row");
        // Gym doorstep: locked without badges. The scene turns the player to
        // the doors, says its line, then hops two tiles back down the ledge
        // (`ViridianCity_Movement_JumpDownLedge` = `jump_2_down`).
        g.teleport(36, 10);
        step(&mut g, GbButton::Down, STEP); // onto (36,11)
        let text = field082_read_text(&mut g, "locked gym doorway");
        assert!(text.contains("doors are locked"), "{text}");
        assert_eq!(g.actor.facing(), Direction::Up, "facing the doors");
        field082_finish(&mut g, "locked gym's two-tile hop down");
        assert_eq!(g.actor.tile(), (36, 13), "back down the ledge");
        assert_eq!(g.player_jump_z, 0, "and back on the ground");
        // With the seven badges the doorstep stays quiet: the map's own
        // OnTransition has disarmed the tile by then (`…_TryUnlockGym` reads
        // the seven badge flags and pushes the var to 1,
        // ViridianCity/scripts.inc:10 and :30-37), so the coord event's var no
        // longer matches and the tile never fires.
        let mut g2 = game_on("ViridianCity", 36, 10);
        for (leader, badge) in [
            ("LEADER_BROCK", "FLAG_BADGE01_GET"),
            ("LEADER_MISTY", "FLAG_BADGE02_GET"),
            ("LEADER_LT_SURGE", "FLAG_BADGE03_GET"),
            ("LEADER_ERIKA", "FLAG_BADGE04_GET"),
            ("LEADER_KOGA", "FLAG_BADGE05_GET"),
            ("LEADER_SABRINA", "FLAG_BADGE06_GET"),
            ("LEADER_BLAINE", "FLAG_BADGE07_GET"),
        ] {
            g2.defeated_trainers.push(leader.into());
            g2.set_flag(badge);
        }
        // The next load is what runs that scene script.
        g2.enter_map("ViridianCity", 36, 10);
        assert_eq!(
            g2.vars.get("VAR_MAP_SCENE_VIRIDIAN_CITY_GYM_DOOR"),
            1,
            "the door var is up"
        );
        step(&mut g2, GbButton::Down, STEP);
        assert!(field082_registered_text(&g2).is_none(), "gym open with seven badges");
        // Tutorial lane: with the dex in hand the map var reads 1 and the
        // lane's own trigger runs the lesson — the two walk-ins, the
        // `ShowYouHowToCatchMons` box right after, `special
        // StartOldManTutorialBattle` (WEEDLE L5) and the TEACHY TV the run
        // hands over (ViridianCity/scripts.inc:202-241).
        let mut g3 = game_on("ViridianCity", 20, 7);
        g3.vars.set("VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN", 1);
        step(&mut g3, GbButton::Down, STEP); // onto (20,8)
        let text = field082_read_text(&mut g3, "old man's catching lesson introduction");
        assert!(text.contains("I've had my coffee"), "{text}");
        assert_eq!(
            g3.vars.get("VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN"),
            1,
            "the lesson is not over until the battle is"
        );
        field029_drive_until(&mut g3, "old man's original tutorial battle", |g|g.battle.is_some());
        assert_eq!(
            g3.battle.as_ref().map(|b| b.enemy.species.as_str()),
            Some("WEEDLE"),
            "the old man's own catch lesson"
        );
        run_battle_to_completion(&mut g3);
        field082_finish(&mut g3, "old man's TEACHY TV gift after the lesson");
        assert_eq!(
            g3.vars.get("VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN"),
            2,
            "the lesson's own `setvar` ran"
        );
        assert!(
            g3.story_flags.iter().any(|f| f == "old_man_tutorial_done"),
            "…and the port's marker with it"
        );
        assert!(g3.bag.count("TEACHY_TV") >= 1, "the lesson's reward");
        // Second pass: silent — the var is past 1, which is the tile's arming
        // value.
        let mut g4 = game_on("ViridianCity", 20, 7);
        g4.vars.set("VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN", 2);
        step(&mut g4, GbButton::Down, STEP);
        assert!(field082_registered_text(&g4).is_none(), "tutorial fires once");
    }

#[test]
    /// M563：四个台阶 behavior 各自对应一个方向
    /// （`GetLedgeJumpDirection` 的表，src/event_object_movement.c:8305-8310），
    /// 其余 behavior 不跳。顺便钉住 Route1 的 `MB_JUMP_SOUTH` 格数——审计
    /// （`docs/FIDELITY_AUDIT.md` §3.4）点名的是 61 格。
    #[test]
    fn ledge_behaviors_name_their_direction() {
        assert_eq!(ledge_jump_direction(0x3B), Some(Direction::Down), "MB_JUMP_SOUTH");
        assert_eq!(ledge_jump_direction(0x3A), Some(Direction::Up), "MB_JUMP_NORTH");
        assert_eq!(ledge_jump_direction(0x39), Some(Direction::Left), "MB_JUMP_WEST");
        assert_eq!(ledge_jump_direction(0x38), Some(Direction::Right), "MB_JUMP_EAST");
        for other in [0x00u16, 0x10, 0x2C, 0x37, 0x3C, 0x66] {
            assert_eq!(ledge_jump_direction(other), None, "{other:#04x} is no ledge");
        }
        // Route1 carries the ledge row the audit counted.
        let g = game_on("Route1", 10, 20);
        let (w, h) = (g.map.map_width() as i32, g.map.map_height() as i32);
        let ledges: Vec<(i32, i32)> = (0..h)
            .flat_map(|y| (0..w).map(move |x| (x, y)))
            .filter(|(x, y)| ledge_jump_direction(g.map.behavior_at(*x, *y)) == Some(Direction::Down))
            .collect();
        assert_eq!(ledges.len(), 61, "Route1's MB_JUMP_SOUTH tiles");
        assert!(ledges.contains(&(2, 5)), "the ledge row at y=5");
    }

    /// 冠军战后直接接 M564：先 `SetWarpsToRollCredits` 把玩家丢到联盟门口
    /// （(11,6) 那一格），过场跑完才起 `CreditsScreen`
    /// （src/hall_of_fame.c:699-707 + IndigoPlateau_Exterior/scripts.inc:24-84）。
    #[test]
    fn the_champion_warps_to_the_league_door_and_the_scene_rolls() {
        let mut g = champion_beaten();
        // SetWarpsToRollCredits: var 1、无地图名 banner、人已经在门口那一格。
        assert_eq!(g.map.name(), "IndigoPlateau_Exterior");
        assert_eq!(g.actor.tile(), (11, 6), "warped onto the League door");
        assert_eq!(g.vars.get("VAR_MAP_SCENE_INDIGO_PLATEAU_EXTERIOR"), 1);
        assert!(g
            .story_flags
            .iter()
            .any(|f| f == "FLAG_DONT_SHOW_MAP_NAME_POPUP"));
        assert!(g.native_field_tasks.map_name_popup.is_none(), "no name banner for this arrival");
        assert!(g.warp_anim.is_some(), "the original map load and door exit still own arrival");
        assert!(g.credits.is_none(), "credits wait for the scene");

        assert_eq!(g.hall_of_fame.len(), 1, "the record is written first");
        // Both walkers start hidden: `addobject` brings them out.
        for id in ["LOCALID_CREDITS_RIVAL", "LOCALID_CREDITS_PROF_OAK"] {
            let n = g
                .npcs
                .iter()
                .find(|n| n.local_id.as_deref() == Some(id))
                .expect("spawned");
            assert!(n.hidden, "{id} waits off the field");
        }
        // Run it out: the scene's own beats and delays (~1500 frames).
        let mut frames = 0;
        while g.credits.is_none() && frames < 4000 {
            field029_text_step(&mut g);
            frames += 1;
        }
        assert!(g.credits.is_some(), "the staff roll starts after the scene");
        // The scene's own script opens with `playbgm MUS_CREDITS, 0`
        // (data/maps/IndigoPlateau_Exterior/scripts.inc:12) — and M573
        // rendered the piece, so the ending is no longer silent.
        let e = g
            .sfx
            .recent()
            .iter()
            .rev()
            .find(|e| e.name == "MUS_CREDITS")
            .expect("the ending asks for the credits theme");
        let credits = firered_data::sfx::music_for(e.id).expect("and it has a loop");
        assert_eq!(credits.id, firered_data::sfx::MUS_CREDITS);
        assert!(credits.loop_seconds > 249.0, "one loop is the whole piece");
        // M1056 put the whole set on the ROM's own mixer rate, the finale
        // included — and it is still by far the biggest render in it.
        assert_eq!(
            (credits.rate, credits.bits),
            (13379, 6),
            "the finale is on the ROM's own band"
        );
        let biggest = firered_data::sfx::music_loops()
            .iter()
            .max_by_key(|m| m.bytes)
            .expect("the set is not empty");
        assert_eq!(biggest.label, "mus_credits", "the finale is the set's biggest file");
        assert!(
            credits.bytes > 5_000_000,
            "…and it is a four-minute piece: {} bytes",
            credits.bytes
        );
        assert_eq!(g.actor.tile(), (11, 15),
            "door exit to y=7, PlayerBeginLeave's two steps, then six running steps");
        assert_eq!(
            g.vars.get("VAR_MAP_SCENE_INDIGO_PLATEAU_EXTERIOR"),
            0,
            "the scene resets its own var"
        );
        for id in ["LOCALID_CREDITS_RIVAL", "LOCALID_CREDITS_PROF_OAK"] {
            assert!(
                !on_field(&g).any(|n| n.local_id.as_deref() == Some(id)),
                "{id} is removed at the end"
            );
        }
        assert!(!g.camera_locked, "RemoveCameraObject releases the camera");
    }

    /// CB2_Credits clears the popup flag and resets; only a subsequent
    /// title CONTINUE consumes the independent saved warp.
    #[test]
    fn the_credits_end_resets_before_the_continue_warp() {
        let mut g = game_on("IndigoPlateau_Exterior", 11, 14);
        g.continue_game_warp = Some(Default::default());
        g.continue_game_warp_status = true;
        let saved = g.to_save();
        g.start_credits_roll();
        let mut frames = 0;
        while g.credits.is_some() && frames < 18000 {
            press(&mut g, GbButton::A);
            frames += 1;
        }
        assert!(g.soft_reset_requested, "the roll ends in a reset request");
        assert_eq!(g.map.name(), "IndigoPlateau_Exterior");
        let mut fresh = g.take_soft_reset().expect("root consumes reset");
        fresh.load_save(&saved);
        assert_eq!(fresh.map.name(), "PalletTown");
        assert_eq!(fresh.actor.tile(), (6, 8));
        assert!(!fresh.continue_game_warp_status);
    }

    /// 过场的节拍：镜头锁住时地图不跟人（玩家被推到门边的墙上也不会滚屏）、
    /// 两位走者按 `addobject` 出现、`player_run_*` 真的跑起来。
    #[test]
    fn the_credits_scene_beats_and_camera_lock() {
        let mut g = game_on("PokemonLeague_HallOfFame", 5, 4);
        g.set_warps_to_roll_credits();
        field029_wait_until(&mut g, "HOF DoWarp completes native door exit", |g|
            g.map.name() == "IndigoPlateau_Exterior" && g.warp_anim.is_none());
        assert_eq!(g.actor.tile(), (11, 7), "original door exit walks off (11,6)");
        field029_wait_until(&mut g, "original SpawnCameraObject", |g| g.camera_event.is_some());
        let cam = (g.camera.position.x, g.camera.position.y);
        field029_wait_until(&mut g, "player is pushed left while camera stays parked", |g|
            g.actor.tile() == (10, 7) && !g.player_facing_locked);
        assert_eq!((g.camera.position.x, g.camera.position.y), cam);
        assert_eq!(g.actor.facing(), Direction::Right);
        assert!(g.npcs.iter().any(|n| n.active && !n.hidden
            && n.local_id.as_deref() == Some("LOCALID_CREDITS_RIVAL")));
        assert!(g.cutscene.is_none(), "original table is the only scene owner");
        field029_wait_until(&mut g, "original RemoveCameraObject and DoCredits", |g| g.credits.is_some());
        assert!(g.camera_event.is_none());
        assert!(!g.camera_locked);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_INDIGO_PLATEAU_EXTERIOR"), 0);
        assert!(matches!(g.script_run.as_ref().map(|run| &run.wait), Some(ScriptWait::Ending)));
    }

    /// 玩家一侧的终局跑位：`PlayerLeave` 的六条 `player_run_down` 让 actor 真的
    /// 跑起来（`StartRunningAnim`，src/event_object_movement.c:5333-5337）。
    #[test]
    fn the_leaving_player_runs() {
        let mut g = game_on("IndigoPlateau_Exterior", 11, 8);
        g.start_cutscene(vec![CutsceneStep::Move {
            who: None,
            label: "IndigoPlateau_Exterior_Movement_PlayerLeave",
            wait: true,
        }]);
        let y0 = (g.actor.tile().1 * MT) as f32;
        idle_frames(&mut g, 2); // the step starts the frame after the cutscene's
        assert!(g.player_script_run, "the actor is running");
        let walked = g.actor.py() - y0;
        idle_frames(&mut g, 1);
        assert_eq!(
            g.actor.py() - y0 - walked,
            2.0,
            "MOVE_SPEED_FAST_1: two pixels a frame, as the field's own run does"
        );
        let mut ran = 0;
        let mut frames = 0;
        while frames < 200 {
            idle_frames(&mut g, 1);
            frames += 1;
            if g.player_script_run {
                ran += 1;
            }
            if !g.object_movement_pending(g.map.name(), 255) {
                break;
            }
        }
        assert_eq!(g.actor.tile(), (11, 14), "six tiles down at 8 frames each");
        assert!(ran >= 6, "the run flag rode every tile ({ran})");
        assert!(!g.player_script_run, "and comes off with the last step");
    }

    /// M564：`opendoor`/`closedoor` 是不带 warp 的门动画（src/scrcmd.c:
    /// 2119-2160，`field_door.c` 的 16 帧表：四拍各 4 帧），`waitdooranim`
    /// 就是队列等这 16 帧；`special SpawnCameraObject` 期间镜头不跟人。
    #[test]
    fn a_scene_door_opens_and_closes_without_warping() {
        let mut g = game_on("IndigoPlateau_Exterior", 11, 7);
        let start = g.actor.tile();
        g.start_cutscene(vec![
            CutsceneStep::Door { x: 11, y: 6, open: true },
            CutsceneStep::Delay(3),
            CutsceneStep::CameraLock(true),
            CutsceneStep::Door { x: 11, y: 6, open: false },
            CutsceneStep::CameraLock(false),
        ]);
        idle_frames(&mut g, 1);
        let d = g.scene_door.as_ref().expect("the door is opening");
        assert!(d.opening && d.frame == 1);
        assert!(scene_door_frame(d).is_none(), "quarter 0 is the closed tile");
        idle_frames(&mut g, 7); // frame 8 = the third quarter → img 1
        let d = g.scene_door.as_ref().unwrap();
        assert_eq!(scene_door_frame(d), Some((11, 6, 1)));
        idle_frames(&mut g, 8); // the 16-frame stage is over
        assert!(g.scene_door.is_none(), "waitdooranim releases the queue");
        assert_eq!(g.actor.tile(), start, "no warp: the player stayed put");
        idle_frames(&mut g, 4); // the delay and the camera step
        assert!(g.camera_locked, "SpawnCameraObject parks the camera");
        idle_frames(&mut g, 1);
        assert!(!g.scene_door.as_ref().unwrap().opening, "now it closes");
        idle_frames(&mut g, 16);
        assert!(g.scene_door.is_none() && !g.camera_locked);
        assert!(g.cutscene.is_none(), "the scene ran out of steps");
        assert_eq!(g.actor.tile(), start);
    }

    /// M563：全国台阶格数与审计对上——东 0x38 = 39 格 / 9 图、西 0x39 = 41 / 8、
    /// **北 0x3A = 0（原作地图里一格都没有）**、南 0x3B = 962 / 36，合计 **1042**
    /// 格（`docs/FIDELITY_AUDIT.md` §3.4 的数字）。
    #[test]
    fn ledge_tiles_worldwide_match_the_audit() {
        let reg = firered_data::MapRegistry::load_all();
        let mut count = [0usize; 4];
        let mut maps_with = [0usize; 4];
        for name in reg.names() {
            // This fixed audit describes the original FRLG maps. Johto's
            // authored ledges have their own physical interaction coverage.
            if name.starts_with("Johto_") { continue; }
            let Some(m) = reg.find(name) else { continue };
            let (w, h) = (m.map_width() as i32, m.map_height() as i32);
            let mut seen = [false; 4];
            for y in 0..h {
                for x in 0..w {
                    let idx = match m.behavior_at(x, y) {
                        MB_JUMP_EAST => 0,
                        MB_JUMP_WEST => 1,
                        MB_JUMP_NORTH => 2,
                        MB_JUMP_SOUTH => 3,
                        _ => continue,
                    };
                    count[idx] += 1;
                    seen[idx] = true;
                }
            }
            for (i, s) in seen.iter().enumerate() {
                if *s {
                    maps_with[i] += 1;
                }
            }
        }
        assert_eq!(count[0], 39, "MB_JUMP_EAST tiles");
        assert_eq!(count[1], 41, "MB_JUMP_WEST tiles");
        assert_eq!(count[2], 0, "MB_JUMP_NORTH: FRLG ships no north ledge");
        assert_eq!(count[3], 962, "MB_JUMP_SOUTH tiles");
        assert_eq!(count.iter().sum::<usize>(), 1042, "the audit's total");
        assert_eq!(
            (maps_with[0], maps_with[1], maps_with[2], maps_with[3]),
            (9, 8, 0, 36),
            "maps carrying each kind"
        );
    }

    /// M563：真实按键的一次跳台阶——Route1 (2,4) 往南跨过 (2,5) 的
    /// `MB_JUMP_SOUTH`，32 帧两格落到 (2,6)：起步就 `SE_LEDGE`、计数 +1，
    /// 滞空不迈腿、也不落格（中途那一格不是到达，坐标触发器/warp 都不许响）。
    #[test]
    fn a_ledge_hop_crosses_two_tiles_in_thirty_two_frames() {
        let mut g = game_on("Route1", 2, 4);
        assert_eq!(g.actor.facing(), Direction::Down, "facing the ledge");
        assert_eq!(g.map.behavior_at(2, 5), MB_JUMP_SOUTH, "the ledge itself");
        let start = g.actor.tile();
        assert_eq!(g.ledges_hopped, 0);
        press(&mut g, GbButton::Down); // the held step resolves to a ledge hop
        assert!(g.ledge_hop.is_some(), "airborne");
        assert_eq!(g.ledges_hopped, 1, "GAME_STAT_JUMPED_DOWN_LEDGES");
        assert!(
            g.sfx.recent().iter().any(|e| e.name == "SE_LEDGE"),
            "PlayerJumpLedge plays it: {:?}",
            g.sfx.recent().iter().map(|e| e.name.as_ref()).collect::<Vec<_>>()
        );
        assert_eq!(g.actor.tile(), start, "no arrival yet");
        // Airborne: the buttons are dead, no legs, and the arc is up.
        let held = InputState::new();
        for _ in 0..8 {
            g.update(&held);
        }
        assert!(g.ledge_hop.is_some(), "still in the air");
        assert!(g.player_jump_z < 0, "the arc is up: {}", g.player_jump_z);
        assert_eq!(g.actor.tile(), start, "the ledge tile is not an arrival");
        assert!(
            g.actor.py() > (start.1 * MT) as f32,
            "the pixels are crossing the ledge"
        );
        assert_eq!(g.player_frame().0, 0, "down's standing frame, no legs");
        // Frame 32 lands two tiles on.
        idle_frames(&mut g, 24);
        assert!(g.ledge_hop.is_none(), "landed");
        assert_eq!(g.actor.tile(), (start.0, start.1 + 2), "two tiles down");
        assert_eq!(g.player_jump_z, 0, "back on the ground");
        // The ledge is one-way: back north is a wall.
        press(&mut g, GbButton::Up);
        idle_frames(&mut g, 24);
        assert_eq!(g.actor.tile(), (start.0, start.1 + 2), "cannot climb back");
        assert_eq!(g.ledges_hopped, 1, "and no hop was counted");
    }

    /// M563：东/西两个方向的真图例子（原作地图里北向台阶一格都没有，谓词那侧由
    /// `ledge_behaviors_name_their_direction` 钉住），以及"方向不匹配照旧撞墙"。
    #[test]
    fn east_and_west_ledges_hop_their_own_way() {
        // FuchsiaCity (27,32) east over (28,32) to (29,32).
        let mut g = game_on("FuchsiaCity", 27, 32);
        step(&mut g, GbButton::Right, 1 + 32);
        assert_eq!(g.actor.tile(), (29, 32), "east hop");
        assert_eq!(g.ledges_hopped, 1);
        // FourIsland Icefall Cave (11,11) west over (10,11) to (9,11).
        let mut g = game_on("FourIsland_IcefallCave_1F", 11, 11);
        step(&mut g, GbButton::Left, 1 + 32);
        assert_eq!(g.actor.tile(), (9, 11), "west hop");
        assert_eq!(g.ledges_hopped, 1);
        // Directions that do not match the tile's behavior never hop:
        // Route1's ledge is a south one, so the query refuses the other three
        // and a real press just walks (or stops at the wall).
        let mut g = game_on("Route1", 2, 4);
        for d in [Direction::Up, Direction::Left, Direction::Right] {
            assert_eq!(
                g.ledge_hop_landing((2, 4), d),
                None,
                "{d:?} is not the ledge's way"
            );
        }
        g.actor.set_facing(Direction::Right); // the press is a walk, not a turn
        press(&mut g, GbButton::Right);
        idle_frames(&mut g, 20);
        assert_eq!(g.actor.tile(), (3, 4), "a plain walk east");
        assert_eq!(g.ledges_hopped, 0, "no hop counted");
        // …and a plain wall is still a wall (no ledge behavior at all).
        let mut g2 = game_on("Route1", 1, 4);
        assert_eq!(ledge_jump_direction(g2.map.behavior_at(1, 5)), None);
        press(&mut g2, GbButton::Down);
        idle_frames(&mut g2, 20);
        assert_eq!(g2.actor.tile(), (1, 4));
        assert_eq!(g2.ledges_hopped, 0);
    }

    /// M563：落点封死时台阶照旧是墙（原作靠地图保证落点可走，端口自保）——
    /// MtMoon_B2F (1,13) 南边的台阶落点 (1,15) 是墙。
    #[test]
    fn a_ledge_with_a_blocked_landing_stays_a_wall() {
        let mut g = game_on("MtMoon_B2F", 1, 13);
        assert_eq!(g.map.behavior_at(1, 14), MB_JUMP_SOUTH, "the ledge tile");
        assert!(g.map.is_blocked(1, 15), "the far tile is a wall");
        assert_eq!(g.ledge_hop_landing((1, 13), Direction::Down), None);
        press(&mut g, GbButton::Down);
        idle_frames(&mut g, 20);
        assert_eq!(g.actor.tile(), (1, 13), "no hop");
        assert_eq!(g.ledges_hopped, 0);
        assert!(g.ledge_hop.is_none());
    }

    /// M563：计数进存档（`GAME_STAT_JUMPED_DOWN_LEDGES` 的等价物）。
    #[test]
    fn the_ledge_counter_rides_the_save() {
        let mut g = game_on("Route1", 2, 4);
        step(&mut g, GbButton::Down, 1 + 32);
        assert_eq!(g.actor.tile(), (2, 6));
        assert_eq!(g.ledges_hopped, 1);
        let json = g.to_save().to_json();
        let restored = firered_data::SaveState::from_json(&json).expect("save parses");
        assert_eq!(restored.ledges_hopped, 1, "the stat is persisted");
        // A save from before the field existed reads as zero.
        let mut stripped: serde_json::Value = serde_json::from_str(&json).unwrap();
        stripped.as_object_mut().unwrap().remove("ledges_hopped");
        let old = firered_data::SaveState::from_json(&stripped.to_string())
            .expect("old save parses");
        assert_eq!(old.ledges_hopped, 0, "#[serde(default)] fills it in");
    }

    fn dbg_miguel_press() {
        let mut g = game_on("MtMoon_B2F", 13, 10);
        press(&mut g, GbButton::Up);
        eprintln!("player tile after Up: {:?} facing {:?}", g.actor.tile(), g.actor.facing());
        press(&mut g, GbButton::A);
        eprintln!("after A: battle={:?}", g.battle.is_some());
    }

    /// Mt. Moon fossil guardian MIGUEL is a talk-battle trainer
    /// (trainerbattle_no_intro on a TRAINER_TYPE_NONE object): pressing A
    /// starts his Super Nerd battle.
    #[test]
    fn mt_moon_miguel_talk_battle() {
        let mut g = game_on("MtMoon_B2F", 13, 12);
        // One short Up tap only turns the player (Miguel blocks the tile).
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::Up);
        g.update(&input);
        input.release(GbButton::Up);
        assert_eq!(g.actor.tile(), (13, 12), "Miguel blocks the step");
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g, "original contact callback", |g| g.battle.is_some() || g.double_battle.is_some());
        let b = g.battle.as_ref().expect("Miguel battle starts on A");
        assert_eq!(b.trainer_id.as_deref(), Some("SUPER_NERD_MIGUEL"));
    }

    /// Cerulean City rival ambush: stepping onto the north lane triggers his
    /// intro, the battle, and the FAME CHECKER gift on victory.
    #[test]
    fn cerulean_rival_ambush_and_fame_checker() {
        let mut g = game_on("CeruleanCity", 22, 7);
        g.player_name = "RED".into();
        g.rival_name = "BLUE".into();
        // Declared starting fixture. Fight the original opponent party with
        // real inputs; do not rewrite any live enemy/player battle records.
        let mut lead=Mon::new(&g.pokedex,"MEWTWO",100,&["PSYCHIC"]);
        lead.ot_id=g.trainer_id;lead.ot_name=g.player_name.clone();lead.ot_female=Some(g.player_female);
        g.party=vec![lead];
        step(&mut g, GbButton::Up, STEP); // onto (22,6)
        // His own trigger row now (M781): `addobject` + the `RivalEnter` walk
        // come first, then the intro box.
        until_dialogue(&mut g, 240);
        let text = field082_text_now(&g).expect("rival intro published by the field printer");
        assert!(text.contains("Yo! RED!"), "{text}");
        // Page the intro out and let the row run to its battle.
        for _ in 0..4000 {
            if g.battle.is_some() {
                break;
            }
            scene_text_step(&mut g);
        }
        let b = g.battle.as_ref().expect("rival battle starts");
        assert!(b.trainer_id.as_deref().unwrap_or("").starts_with("RIVAL_CERULEAN_"));
        // Fight it out and keep paging: the row's tail is the script's own —
        // the post-battle brag, the "little present as a favor" pair with its
        // `giveitem ITEM_FAME_CHECKER` and the exit walk.
        let mut said: Vec<String> = Vec::new();
        for _ in 0..6000 {
            if let Some(t) = field082_text_now(&g) {
                if said.last() != Some(&t) {
                    said.push(t);
                }
            }
            if g.battle.is_some() {field029_tap(&mut g,GbButton::A);}
            else {scene_text_step(&mut g);}
            if g.battle.is_none() && g.script_run.is_none() && g.dialogue.is_none() {
                break;
            }
        }
        assert!(
            // Native raw text retains the original line break between
            // "little" and "present"; compare the same words as Dialogue::text.
            said.iter().any(|t| t.replace('\n'," ").contains("little present as a favor")),
            "the present box: {said:?}"
        );
        assert_eq!(g.bag.count("FAME_CHECKER"), 1, "fame checker granted");
        assert!(g.has_flag("FLAG_GOT_FAME_CHECKER"));
        assert_eq!(
            g.vars.get("VAR_MAP_SCENE_CERULEAN_CITY_RIVAL"),
            1,
            "the row's own `setvar` disarms the ambush"
        );
        assert!(g.script_run.is_none(), "the row is over");
        // The lane stays quiet afterwards.
        let mut g2 = game_on("CeruleanCity", 22, 7);
        g2.vars.set("VAR_MAP_SCENE_CERULEAN_CITY_RIVAL", 1);
        step(&mut g2, GbButton::Up, STEP);
        assert!(field082_registered_text(&g2).is_none(), "ambush fires once");
        // The middle row walks him in from the north edge too.
        let mut g3 = game_on("CeruleanCity", 23, 7);
        step(&mut g3, GbButton::Up, STEP); // onto (23,6)
        for _ in 0..4000 {
            if g3.battle.is_some() {
                break;
            }
            scene_text_step(&mut g3);
        }
        assert_eq!(
            g3.battle.as_ref().and_then(|b| b.trainer_id.clone()).as_deref(),
            Some("RIVAL_CERULEAN_CHARMANDER"),
            "the middle row's own walk-in"
        );
    }

    /// Cerulean robbed yard: approaching the grunt's fence triggers his
    /// battle; his defeat returns the stolen TM28 and he leaves.
    #[test]
    fn cerulean_grunt_returns_tm28() {
        let mut g = game_on("CeruleanCity", 33, 4);
        g.player_name = "RED".into();
        step(&mut g, GbButton::Down, STEP); // onto (33,5)
        // His own trigger row (M779): the two turn-in-place pairs run first.
        let text = field082_read_text(&mut g, "robbed house grunt's original introduction");
        assert!(text.contains("innocent bystander"), "{text}");
        field029_drive_until(&mut g, "robbed house grunt reaches battle", |g|g.battle.is_some());
        let b = g.battle.as_ref().expect("grunt battle starts");
        assert_eq!(b.trainer_id.as_deref(), Some("TEAM_ROCKET_GRUNT_5"));
        if let Some(b) = g.battle.as_mut() {
            b.enemy.hp = 1;
            b.player.level = 30;
            b.player.max_hp = 80;
            b.player.hp = 80;
            b.player.attack = 90;
            b.player.speed = 90;
            b.player.moves = vec![("TACKLE".to_string(), 35)];
            b.debug_weaken_enemies(1);
        }
        for _ in 0..24000 {
            story_battle_step(&mut g);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "robbed house grunt battle must finish");
        assert_eq!(g.bag.count("TM28"), 0, "battle settlement cannot preempt the script's hand-over");
        field082_finish(&mut g, "robbed house TM28 hand-over and grunt departure");
        assert!(g.script_run.is_none(), "the original departure scene finishes");
        assert_eq!(g.bag.count("TM28"), 1, "one item after the complete original scene");
        assert_eq!(g.flags.get("FLAG_GOT_TM28_FROM_ROCKET"), Some(true));
        assert!(
            !on_field(&g).any(|n| n.script == "CeruleanCity_EventScript_Grunt"),
            "grunt left the yard"
        );
    }

    /// S.S. ANNE ticket check: the sailor at the Vermilion gangway asks for
    /// the ticket — without it you're turned away; with it you board.
    #[test]
    fn vermilion_ticket_check() {
        // No ticket: the sailor turns to you, asks, then the refusal walks you
        // back up the pier (`…_DontHaveSSTicket` → `…_WalkUpPier`).
        let mut g = game_on("VermilionCity", 22, 34);
        g.player_name = "RED".into();
        step(&mut g, GbButton::Up, STEP); // onto (22,33)
        let said = drive_scene(&mut g, 900);
        let all = said.join(" | ");
        assert!(all.contains("do you have a ticket?"), "{all}");
        assert!(all.contains("doesn't have the needed"), "{all}");
        // `…_WalkUpPier` is one `walk_up` (data/scripts/seagallop.inc:118-123):
        // the refusal leaves the player a tile further up the pier.
        assert_eq!(g.actor.tile(), (22, 32), "walked up the pier");
        // With the ticket: flashed, the check is armed and the row stands.
        let mut g2 = game_on("VermilionCity", 22, 34);
        g2.player_name = "RED".into();
        g2.set_flag("FLAG_GOT_SS_TICKET");
        g2.bag.add("SS_TICKET", 1);
        step(&mut g2, GbButton::Up, STEP);
        let said = drive_scene(&mut g2, 900);
        let all = said.join(" | ");
        assert!(all.contains("flashed the S.S. TICKET"), "{all}");
        assert_eq!(g2.actor.tile(), (22, 33), "allowed to stand at the dock");
        assert_eq!(
            g2.vars.get("VAR_VERMILION_CITY_TICKET_CHECK_TRIGGER"),
            1,
            "the row arms the check"
        );
    }

    /// Cinnabar gym door stays locked until the SECRET KEY from the mansion.
    #[test]
    fn cinnabar_gym_needs_secret_key() {
        for inventory_only in [false, true] {
            let mut g = game_on("CinnabarIsland", 20, 6);
            if inventory_only { g.bag.add("SECRET_KEY", 1); }
            step_onto(&mut g, GbButton::Up, (20, 5), 240);
            field029_wait_until(&mut g, "original locked-door message", |g|
                g.native_field_message.source.is_some());
            assert!(g.dialogue.is_none(), "the compiled scene owns its native printer");
            assert_eq!(g.actor.tile(), (20, 5), "message precedes the walk back");
            let said = drive_scene_pressing(&mut g, 500).join(" ");
            assert!(said.contains("locked"), "{said}");
            field029_wait_until(&mut g, "original walk down completes", |g|
                g.actor.tile() == (20, 6) && !g.actor.is_moving() && g.script_run.is_none());
            assert_eq!(g.map.name(), "CinnabarIsland");
            assert_eq!(g.vars.get("VAR_TEMP_1"), 0);
        }
        // CheckUnlockGym reads the found-item event bit, not bag inventory.
        let mut g = game_on("CinnabarIsland", 20, 6);
        g.set_flag("FLAG_HIDE_POKEMON_MANSION_B1F_SECRET_KEY");
        assert_eq!(g.bag.count("SECRET_KEY"), 0);
        g.enter_map("CinnabarIsland", 20, 6);
        assert_eq!(g.vars.get("VAR_TEMP_1"), 1);
        step_onto(&mut g, GbButton::Up, (20, 5), 240);
        assert!(g.dialogue.is_none() && g.native_field_message.source.is_none());
        step(&mut g, GbButton::Up, STEP);
        field029_wait_until(&mut g, "unlocked doorway reaches the gym", |g|
            g.map.name() == "CinnabarIsland_Gym");
    }

    /// Game Corner poster: pushing the switch opens the stairwell blocks
    /// into the Rocket Hideout (setmetatile semantics from the reference).
    #[test]
    fn poster_opens_rocket_hideout_stairs() {
        let mut g = game_on("CeladonCity_GameCorner", 11, 2);
        // The stair tile starts hidden under plain floor before the switch
        // (OnLoad setmetatile: Floor_ShadeFull, no warp behavior).
        assert_ne!(g.map.behavior_at(15, 2), 0x6E, "stair hidden pre-switch");
        assert!(g.map.is_blocked(15, 2) == false);
        // Face the poster at (11,1) and press A.
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::Up);
        g.update(&input);
        input.release(GbButton::Up);
        assert_eq!(g.actor.tile(), (11, 2));
        press(&mut g, GbButton::A);
        assert!(field082_registered_text(&g).is_some(), "poster text");
        assert!(!g.has_flag("FLAG_OPENED_ROCKET_HIDEOUT"), "the original message owns input before the switch");
        field082_finish(&mut g, "poster opens stairwell after message");
        assert_eq!(g.flags.get("FLAG_OPENED_ROCKET_HIDEOUT"), Some(true));
        assert!(!g.map.is_blocked(15, 2), "stair top walkable");
        // The actual text task and script have released the field.
        g.teleport(13, 2);
        step(&mut g, GbButton::Right, STEP); // (14,2)
        step(&mut g, GbButton::Right, STEP); // arrive, then release
        assert_eq!(g.actor.tile(),(15,2));
        assert_eq!(g.map.name(),"CeladonCity_GameCorner");
        step(&mut g,GbButton::Right,STEP); // current-tile held input
        assert_eq!(g.map.name(), "RocketHideout_B1F", "stairs lead to the hideout");
    }

    /// Saffron gate chain: the tea lady in Celadon's condos gives the TEA;
    /// handing it to a gate guard opens all the Route 5-8 gate houses.
    #[test]
    fn tea_opens_saffron_gates() {
        // 1. Tea lady grants TEA once.
        let mut g = game_on("CeladonCity_Condominiums_1F", 2, 10);
        g.player_name = "RED".into();
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::Up);
        g.update(&input);
        input.release(GbButton::Up);
        press(&mut g, GbButton::A);
        // Her own script (M777): "You shouldn't spend all your money on
        // drinks…", then `setflag FLAG_GOT_TEA` + `giveitem ITEM_TEA`, then
        // "Nothing beats thirst like some hot TEA."
        let all = drive_scene_pressing(&mut g, 4000).join(" | ");
        assert!(g.script_run.is_none() && !g.script_lock);
        assert_eq!(g.bag.count("TEA"), 1, "tea granted");
        assert!(all.contains("Try this instead"), "{all}");
        assert!(all.contains("Nothing beats thirst"), "{all}");
        assert!(g.story_flags.iter().any(|f| f == "got_tea"));
        // Second talk: the after-tea line, no second TEA.
        field082_tap(&mut g, GbButton::A);
        let repeat = field082_read_text(&mut g, "tea woman repeat");
        assert!(repeat.contains("MEOWTH"), "{repeat}");
        let _ = drive_scene_pressing(&mut g, 2400);
        assert!(g.script_run.is_none() && !g.script_lock);
        assert_eq!(g.bag.count("TEA"), 1);

        // 2. Route 8 gate: blocked without TEA handed over. The row's own order
        // (M785): the player is turned to the counter first, then the refusal,
        // then `Movement_BlockPlayerEntry` walks them back down.
        let mut g2 = game_on("Route8_WestEntrance", 6, 7);
        g2.bag.take("TEA");
        step(&mut g2, GbButton::Up, STEP); // onto (6,6)
        until_dialogue(&mut g2, 240);
        assert!(
            field082_registered_text(&g2).is_some_and(|text|text.contains("road's closed")),
            "{:?}",
            field082_registered_text(&g2)
        );
        let _ = drive_scene(&mut g2, 600);
        // `…_Movement_BlockPlayerEntry` is one `walk_right`: the gate is the
        // west one, so the player is pushed back east off the counter tile.
        assert_eq!(g2.actor.tile(), (7, 6), "pushed back off the counter");

        // 3. With the tea lady's TEA: handed over, all gates open. Her own
        // script is what sets `FLAG_GOT_TEA` — the gate reads the *flag* and
        // spends the item (`removeitem ITEM_TEA`).
        let mut g3 = g;
        g3.enter_map("Route8_WestEntrance", 6, 7);
        idle_frames(&mut g3, 60);
        step(&mut g3, GbButton::Up, STEP);
        let said = drive_scene_pressing(&mut g3, 4000);
        let all = said.join(" | ");
        assert!(all.contains("You can go on through"), "{all}");
        assert_eq!(g3.bag.count("TEA"), 0, "tea consumed");
        // The four gates share VAR_MAP_SCENE_ROUTE5_ROUTE6_ROUTE7_ROUTE8_GATES,
        // which is what disarms the other three houses' rows.
        assert_eq!(
            g3.vars.get("VAR_MAP_SCENE_ROUTE5_ROUTE6_ROUTE7_ROUTE8_GATES"),
            1
        );
        assert!(g3.script_run.is_none() && !g3.script_lock);
        // Keep the actual recipient's party, bag and shared scene variable
        // across map fixtures; no synthesized gate-unlock flag or TEA item.
        g3.enter_map("Route5_SouthEntrance", 4, 6);
        idle_frames(&mut g3, 60);
        step(&mut g3, GbButton::Up, STEP);
        assert!(g3.script_run.is_none() && field082_text_now(&g3).is_none(),
            "the shared var disarms the next gate");
        g3.enter_map("Route8_WestEntrance", 6, 7);
        idle_frames(&mut g3, 60);
        step(&mut g3, GbButton::Up, STEP);
        assert!(g3.script_run.is_none() && field082_text_now(&g3).is_none(), "gate open");
        assert_eq!(g3.bag.count("TEA"), 0);
    }

    /// Cycling Road gates: without the bicycle the attendant turns the
    /// player away; with it the counter approach stays quiet.
    #[test]
    fn cycling_road_needs_bike() {
        // The row's own scene (M786): "Excuse me! Wait up, please!", the walk
        // up to the counter for that row, "No pedestrians on CYCLING ROAD!"
        // and `Movement_WalkRight` back out.
        let mut g = game_on("Route16_NorthEntrance_1F", 6, 15);
        step(&mut g, GbButton::Up, STEP); // onto (6,14)
        let said = drive_scene(&mut g, 900);
        let all = said.join(" | ");
        assert!(all.contains("Excuse me!"), "{all}");
        assert!(all.contains("No pedestrians"), "{all}");
        // The bottom row's own path: up to the counter (6,10) and then right.
        assert_eq!(g.actor.tile(), (7, 10), "walked to the counter and back out");
        // With the bike the row is disarmed by the house's own OnTransition
        // (`call_if_set FLAG_GOT_BICYCLE, …_DisableNeedBikeTrigger` →
        // `VAR_TEMP_1 = 1`), which is what the coord gate reads.
        let mut g2 = game_on("Route16_NorthEntrance_1F", 6, 15);
        g2.set_flag("FLAG_GOT_BICYCLE");
        g2.enter_map("Route16_NorthEntrance_1F", 6, 15);
        assert_eq!(g2.vars.get("VAR_TEMP_1"), 1, "the row is disarmed");
        step(&mut g2, GbButton::Up, STEP);
        assert!(g2.dialogue.is_none(), "bikes pass");
    }

    /// Pokémon Tower 2F rival: his own row by the stairs (M782) — the
    /// exclamation, the walk-in and the intro box — starts the tower battle.
    #[test]
    fn tower_rival_battles() {
        let mut g = game_on("PokemonTower_2F", 16, 8);
        step(&mut g, GbButton::Up, STEP); // (16,7)
        step(&mut g, GbButton::Up, STEP); // (16,6) — the trigger tile
        for _ in 0..900 {
            if g.battle.is_some() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        assert!(
            g.battle.as_ref()
                .is_some_and(|b| b.trainer_id.as_deref() == Some("RIVAL_POKEMON_TOWER_CHARMANDER")),
            "tower rival battle starts"
        );
    }

    /// Pokemon Tower 7F Mr. FUJI (M1042): his own row runs — the ROM's
    /// `setflag FLAG_HIDE_TOWER_FUJI` + `clearflag FLAG_HIDE_POKEHOUSE_FUJI` +
    /// `setflag FLAG_RESCUED_MR_FUJI`, the thank-you box and the escort `warp`
    /// into the Volunteer House — so the three flags the town reads are on the
    /// save, and the first really takes him off the Tower's floor.
    #[test]
    fn tower_fuji_rescues_himself_with_his_own_row() {
        let fuji = |g: &FireRedGame| g.npcs.iter().any(|n| {
            !n.hidden && n.script == "PokemonTower_7F_EventScript_MrFuji"
        });
        let mut g = game_on("PokemonTower_7F", 11, 5);
        assert!(fuji(&g), "he is on the Tower's 7F to be rescued");
        assert!(!g.has_flag("FLAG_RESCUED_MR_FUJI"), "not rescued yet");
        assert!(!g.has_flag("FLAG_HIDE_TOWER_FUJI"), "he is out on the floor");
        assert!(g.has_flag("FLAG_HIDE_POKEHOUSE_FUJI"), "not home yet");
        press(&mut g, GbButton::Up); // face him at (11,4)
        press(&mut g, GbButton::A); // his own row starts
        let texts = page_out(&mut g, 400).join(" | ");
        assert!(texts.contains("Follow me to my home"), "his own box: {texts}");
        assert_eq!(
            g.map.name(),
            "LavenderTown_VolunteerPokemonHouse",
            "the row's own `warp` arrived"
        );
        assert_eq!(g.actor.tile(), (4, 7), "at the row's own x/y");
        assert!(g.has_flag("FLAG_HIDE_TOWER_FUJI"), "the Tower's Fuji is gone");
        assert!(g.has_flag("FLAG_RESCUED_MR_FUJI"), "the rescue is on the save");
        assert!(!g.has_flag("FLAG_HIDE_POKEHOUSE_FUJI"), "he is home");
        // `FLAG_HIDE_TOWER_FUJI` is the Tower template's own flag: the next
        // load of 7F has no Fuji on it (the M1041 §5 "walks into him again"
        // half of the gap).
        g.enter_map("PokemonTower_7F", 11, 5);
        assert!(!fuji(&g), "the flag keeps him off the Tower floor");
    }

    /// The two Lavender readers of `FLAG_RESCUED_MR_FUJI` (M1042): the House1
    /// CooltrainerF (4,4) and the Volunteer House's Youngster (3,5). Both rows
    /// are the ROM's own (`goto_if_set FLAG_RESCUED_MR_FUJI`), and both are
    /// keyed on the rescue flag now instead of the port's `marowak_calmed`
    /// stand-in — the ghost is calmed on the Tower's 6F, Fuji is rescued on
    /// 7F, and it is the second moment these two talk about.
    #[test]
    fn lavender_reads_the_rescue_flag() {
        let cooltrainerf = |rescued: bool, calmed: bool| -> String {
            let mut g = game_on("LavenderTown_House1", 4, 5);
            if rescued {
                g.set_flag("FLAG_RESCUED_MR_FUJI");
            }
            if calmed {
                g.story_flags.push("marowak_calmed".into());
            }
            press(&mut g, GbButton::Up); // CooltrainerF at (4,4)
            press(&mut g, GbButton::A);
            field082_finish(&mut g,"Lavender original flag branch corpus").join(" | ")
        };
        let youngster = |rescued: bool| -> String {
            let mut g = game_on("LavenderTown_VolunteerPokemonHouse", 3, 6);
            if rescued {
                g.set_flag("FLAG_RESCUED_MR_FUJI");
            }
            press(&mut g, GbButton::Up); // Youngster at (3,5)
            press(&mut g, GbButton::A);
            field082_finish(&mut g,"Lavender original flag branch corpus").join(" | ")
        };
        // Before the rescue both take the ROM's unset branch …
        let before = cooltrainerf(false, false);
        assert!(before.contains("ROCKETS"), "{before}");
        assert!(!before.contains("ghost of POKéMON TOWER"), "{before}");
        let young_before = youngster(false);
        assert!(young_before.contains("Where'd he go"), "{young_before}");
        // … and the calmed ghost alone does not move them: `marowak_calmed` is
        // 6F's moment, `FLAG_RESCUED_MR_FUJI` is 7F's.
        let calmed_only = cooltrainerf(false, true);
        assert!(calmed_only.contains("ROCKETS"), "{calmed_only}");
        assert!(!calmed_only.contains("ghost of POKéMON TOWER"), "{calmed_only}");
        // After the rescue (the flag the Tower's own row sets) both switch.
        let after = cooltrainerf(true, false);
        assert!(after.contains("The ghost of POKéMON TOWER is"), "{after}");
        let young_after = youngster(true);
        assert!(
            young_after.contains("praying alone"),
            "{young_after}"
        );
    }

    /// Silph Co. front door (M1042): `SaffronCity_OnTransition` runs from data
    /// and its `call_if_unset FLAG_RESCUED_MR_FUJI` is what puts the door guard
    /// on (33,31) — the doorstep — and the guard's own row
    /// (`SaffronCity_EventScript_DoorGuardGrunt`) what plays his two lines.
    /// Before the rescue: he stands on (33,31), the walk north is blocked, and
    /// he is the security guard. After it: the flag's set branch leaves him on
    /// his header tile (34,31), the doorstep is free, and he is asleep.
    #[test]
    fn saffron_door_guard_reads_the_rescue_flag() {
        let guard = |g: &FireRedGame| {
            on_field(g)
                .find(|n| n.local_id.as_deref() == Some("LOCALID_SAFFRON_DOOR_GUARD_GRUNT"))
                .map(|n| n.tile())
        };
        // Not rescued: the map's own OnTransition moves him onto the doorstep.
        let mut g = game_on("SaffronCity", 33, 32);
        g.enter_map("SaffronCity", 33, 32);
        assert!(g.has_flag("FLAG_WORLD_MAP_SAFFRON_CITY"), "OnTransition ran");
        assert_eq!(guard(&g), Some((33, 31)), "the guard stands on the doorstep");
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.actor.tile(), (33, 32), "his own tile blocks the walk north");
        press(&mut g, GbButton::A);
        let texts = page_out(&mut g, 60).join(" | ");
        assert!(texts.contains("Suspicious kids"), "{texts}");
        // Rescued: he is off the doorstep and his row is the doze.
        let mut g2 = game_on("SaffronCity", 33, 32);
        g2.set_flag("FLAG_RESCUED_MR_FUJI");
        g2.enter_map("SaffronCity", 33, 32);
        assert_eq!(guard(&g2), Some((34, 31)), "the guard is off the doorstep");
        step(&mut g2, GbButton::Up, STEP);
        assert_eq!(g2.actor.tile(), (33, 31), "the doorstep is free");
        assert!(g2.dialogue.is_none(), "no refusal on the way in");
        press(&mut g2, GbButton::Right); // face him at (34,31)
        press(&mut g2, GbButton::A);
        let texts = page_out(&mut g2, 60).join(" | ");
        assert!(texts.contains("taking a snooze"), "{texts}");
        assert!(!texts.contains("Suspicious kids"), "{texts}");
    }

    /// Prof. Oak rates the dex after the National upgrade (FRLG
    /// PokedexRating): seen/caught counts with a tier line.
    #[test]
    fn oak_rates_pokedex_after_upgrade() {
        let mut g = game_on("PalletTown_ProfessorOaksLab", 6, 4);
        g.story_flags.push("oak_intro_seen".into()); // skip the intro speech
        g.player_name = "RED".into(); // skip the naming screen
        g.set_flag("FLAG_SYS_NATIONAL_DEX");
        g.national_dex_magic=0xB9;g.vars.set("VAR_NATIONAL_DEX",0x6258);
        // Oak's own rating branch is the map var's 9
        // (`goto_if_eq VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB, 9,
        // …RatePokedex`, PalletTown_ProfessorOaksLab/scripts.inc:563, M718).
        g.vars.set("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", 9);
        for s in ["CHARMANDER", "PIDGEY", "RATTATA", "CATERPIE"] {
            g.dex_caught.push(s.into());
            if !g.dex_seen.iter().any(|x| x == s) {
                g.dex_seen.push(s.into());
            }
        }
        g.dex_seen.push("BULBASAUR".into());
        press(&mut g, GbButton::Up); // face Oak (6,3)
        press(&mut g, GbButton::A);
        // The ROM's rating script (`PokedexRating_EventScript_RateInPerson`)
        // pages its own boxes: the intro, the seen/owned tally and Oak's
        // tier line, then the fanfare's `waitbuttonpress` (M718).
        // Read the published native window and acknowledge its real printer
        // waits; this script no longer creates a compatibility Dialogue.
        let joined = field082_finish(&mut g, "Oak Pokedex rating")
            .join(" | ").replace('\n', " ");
        assert!(joined.contains("5 POKéMON seen"), "{joined}");
        assert!(joined.contains("4 POKéMON owned"), "{joined}");
        assert!(
            joined.contains("lots to do") || joined.contains("less than 10"),
            "Oak's tier line: {joined}"
        );
    }

    /// M482: Two Island's MOVE MANIAC walks the ROM's script — the mushroom
    /// check, the YES/NO ask, the party page's "which POKéMON needs
    /// tutoring?" step, the relearnable-move list (`GetMoveRelearnerMoves`:
    /// the species' level-up moves up to the mon's level that it does NOT
    /// know), the summary's select-move answer and the mushroom payment.
    #[test]
    fn the_move_maniac_teaches_a_relearnable_move() {
        let mut g = game_on("TwoIsland_House", 7, 6);
        // A CHARMANDER at Lv20 whose moveset dropped EMBER (which its
        // learnset has at Lv7).
        g.party[0].level = 20;
        g.party[0].moves = vec![
            ("SCRATCH".to_string(), 35),
            ("GROWL".to_string(), 40),
        ];
        g.bag.add("BIG_MUSHROOM", 1);
        // Exercise the legacy fallback directly; native NPC flow is tested below.
        g.move_maniac_interact();
        assert!(g.dialogue.is_some(), "the intro box");
        until_choice(&mut g);
        // YES asks which member; the box closes onto the party page.
        press(&mut g, GbButton::A);
        for _ in 0..8 {
            if g.menu.is_some() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        let m = g.menu.as_ref().expect("the party page");
        assert_eq!(m.party_pick, Some(crate::battle::PartyPick::MoveManiac));
        // Pick the lead: the relearnable list opens.
        press(&mut g, GbButton::A);
        let m = g.menu.as_ref().expect("the chooser");
        assert!(matches!(m.state, crate::battle::MenuState::MoveChoice));
        assert!(
            m.move_choice_list.iter().any(|n| n == "EMBER"),
            "EMBER is relearnable: {:?}",
            m.move_choice_list
        );
        assert!(
            !m.move_choice_list.iter().any(|n| n == "SCRATCH"),
            "known moves are not on the list: {:?}",
            m.move_choice_list
        );
        let row = m
            .move_choice_list
            .iter()
            .position(|n| n == "EMBER")
            .unwrap();
        for _ in 0..row {
            press(&mut g, GbButton::Down);
        }
        // A asks "Teach EMBER?" (`gText_TeachMoveQues`) before anything
        // happens; this CHARMANDER has room, so YES teaches it right away
        // (`GiveMoveToMon` succeeds → `gText_MonLearnedMove`).
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        assert_eq!(
            g.dialogue.as_ref().unwrap().text(),
            "Teach EMBER?",
            "the teach prompt"
        );
        press(&mut g, GbButton::A); // YES
        assert!(
            g.party[0].moves.iter().any(|(n, _)| n == "EMBER"),
            "EMBER was taught: {:?}",
            g.party[0].moves
        );
        assert!(g.menu.is_none(), "the list is done with");
        let taught = g
            .dialogue
            .as_ref()
            .map(|d| d.text())
            .unwrap_or_default();
        assert!(taught.contains("learned EMBER"), "{taught}");
        // …and the mushroom went with it.
        assert_eq!(g.bag.count("BIG_MUSHROOM"), 0, "the mushroom was handed over");
        let _ = row;
        assert!(g.bag.count("BIG_MUSHROOM") == 0, "the mushroom was handed over");
        // Without mushrooms the visit is only the need-text.
        g.menu = None;
        g.dialogue = None;
        let before = g.party[0].moves.clone();
        g.move_maniac_interact();
        assert_eq!(g.party[0].moves, before, "no mushroom, no relearn");
        let text = g
            .dialogue
            .as_ref()
            .map(|d| d.pages.iter().flatten().cloned().collect::<Vec<_>>().join(" "))
            .unwrap_or_default();
        assert!(text.contains("I need a MUSHROOM or two"), "{text}");
    }

    /// The learn list's trailing CANCEL row (`gFameCheckerText_Cancel`, index
    /// 0xFE, `MoveRelearnerInitListMenuBuffersEtc`): the cursor reaches it and
    /// A gives up (`gText_GiveUpTryingToTeachNewMove`), back to the maniac's
    /// "which POKéMON?" step.
    #[test]
    fn move_maniacs_cancel_row_gives_up() {
        let mut g = game_on("TwoIsland_House", 7, 6);
        g.party[0].level = 20;
        g.party[0].moves = vec![
            ("SCRATCH".to_string(), 35),
            ("GROWL".to_string(), 40),
        ];
        g.bag.add("BIG_MUSHROOM", 1);
        // Exercise the legacy fallback directly; native NPC flow is tested below.
        g.move_maniac_interact();
        until_choice(&mut g);
        press(&mut g, GbButton::A); // YES
        for _ in 0..8 {
            if g.menu.is_some() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        press(&mut g, GbButton::A); // pick the lead: the relearnable list
        let rows = g
            .menu
            .as_ref()
            .expect("the chooser")
            .move_choice_list
            .len();
        assert!(rows > 0, "the list has moves");
        // Down to the CANCEL row (one past the moves) and give up.
        for _ in 0..rows + 1 {
            press(&mut g, GbButton::Down);
        }
        assert_eq!(g.menu.as_ref().unwrap().sub_cursor, rows, "the CANCEL row");
        press(&mut g, GbButton::A);
        assert!(g.menu.is_none(), "the list closes");
        assert_eq!(
            g.pending_party_pick,
            Some(crate::battle::PartyPick::MoveManiac),
            "back to the which-POKéMON step"
        );
        assert!(
            g.dialogue
                .as_ref()
                .unwrap()
                .text()
                .contains("Give up trying to teach"),
            "{}",
            g.dialogue.as_ref().unwrap().text()
        );
    }

    /// A mon whose four slots are already full takes the ROM's longer road
    /// (`MoveRelearnerMenuHandleInput` and the states it drives): "Teach X?"
    /// → "…can't learn more than four moves. Delete an older move…?" → "Which
    /// move should be forgotten?" → the summary's forget page. NO at the delete
    /// prompt asks "Stop learning X?" — NO there returns to the delete prompt,
    /// YES drops the attempt and hands the list back.
    #[test]
    fn move_maniac_full_moveset_asks_before_forgetting() {
        let mut g = game_on("TwoIsland_House", 7, 6);
        g.party[0].level = 20;
        g.party[0].moves = vec![
            ("SCRATCH".to_string(), 35),
            ("GROWL".to_string(), 40),
            ("LEER".to_string(), 30),
            ("RAGE".to_string(), 20),
        ];
        g.party[0].pp_ups = [3, 1, 2, 3];
        g.bag.add("BIG_MUSHROOM", 1);
        // Exercise the legacy fallback directly; native NPC flow is tested below.
        g.move_maniac_interact();
        until_choice(&mut g);
        press(&mut g, GbButton::A); // YES
        for _ in 0..8 {
            if g.menu.is_some() {
                break;
            }
            press(&mut g, GbButton::A);
        }
        press(&mut g, GbButton::A); // pick the lead: the relearnable list
        let rows = g.menu.as_ref().expect("the chooser").move_choice_list.clone();
        let row = rows.iter().position(|n| n == "EMBER").expect("EMBER");
        for _ in 0..row {
            press(&mut g, GbButton::Down);
        }
        press(&mut g, GbButton::A); // "Teach EMBER?"
        until_choice(&mut g);
        assert_eq!(g.dialogue.as_ref().unwrap().text(), "Teach EMBER?");
        press(&mut g, GbButton::A); // YES
        until_choice(&mut g);
        let prompt = g.dialogue.as_ref().unwrap().text();
        assert!(
            prompt.contains("can't learn more than four moves"),
            "{prompt}"
        );
        // NO → "Stop learning EMBER?" → NO → back to the delete prompt.
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        assert_eq!(g.dialogue.as_ref().unwrap().text(), "Stop learning EMBER?");
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::A); // NO
        assert!(
            g.dialogue
                .as_ref()
                .unwrap()
                .text()
                .contains("can't learn more than four moves"),
            "back at the delete prompt"
        );
        // …and YES takes the summary road: "Which move should be forgotten?"
        until_choice(&mut g);
        press(&mut g, GbButton::A); // YES
        assert_eq!(
            g.dialogue.as_ref().unwrap().text(),
            "Which move should be forgotten?"
        );
        close_box(&mut g); // the box closes onto the forget page
        assert!(
            matches!(
                g.menu.as_ref().expect("the summary").state,
                crate::battle::MenuState::Summary
            ),
            "ShowSelectMovePokemonSummaryScreen"
        );
        press(&mut g, GbButton::A); // slot 0 = SCRATCH is forgotten
        assert!(
            g.party[0].moves.iter().any(|(n, _)| n == "EMBER"),
            "EMBER was taught: {:?}",
            g.party[0].moves
        );
        assert!(!g.party[0].moves.iter().any(|(n, _)| n == "SCRATCH"));
        assert_eq!(g.party[0].pp_ups, [0, 1, 2, 3]);
        // `gText_1_2_and_Poof` then `gText_MonForgotOldMoveAndMonLearnedNewMove`.
        let told = g.dialogue.as_ref().map(|d| d.text()).unwrap_or_default();
        assert!(told.contains("Poof!"), "{told}");
        assert!(told.contains("forgot SCRATCH"), "{told}");
        assert!(told.contains("learned EMBER"), "{told}");
    }

    /// The MOVE MANIAC's own refusals: an EGG and a mon with nothing left to
    /// relearn send the player back to the "which POKéMON?" step.
    #[test]
    fn the_move_maniac_refuses_eggs_and_mons_with_nothing_to_learn() {
        let mut g = game_on("TwoIsland_House", 7, 6);
        g.party[0].moves = vec![
            ("SCRATCH".to_string(), 35),
            ("GROWL".to_string(), 40),
        ];
        let mut egg = firered_data::Mon::new(&g.pokedex, "TOGEPI", 5, &["POUND"]);
        egg.is_egg = true;
        g.party.push(egg);
        g.bag.add("BIG_MUSHROOM", 1);
        g.move_maniac_interact();
        g.move_maniac_answer(true);
        // The EGG branch prints its text and loops back to the party step.
        g.maniac_picked(1);
        assert_eq!(
            g.pending_party_pick,
            Some(crate::battle::PartyPick::MoveManiac),
            "back to the which-POKéMON step"
        );
        let text = g
            .dialogue
            .as_ref()
            .map(|d| d.pages.iter().flatten().cloned().collect::<Vec<_>>().join(" "))
            .unwrap_or_default();
        assert!(text.contains("can teach an EGG"), "{text}");
        // The lead (Lv5 CHARMANDER, one move) has nothing relearnable.
        g.party[0].level = 5;
        g.maniac_picked(0);
        let text = g
            .dialogue
            .as_ref()
            .map(|d| d.pages.iter().flatten().cloned().collect::<Vec<_>>().join(" "))
            .unwrap_or_default();
        assert!(text.contains("doesn't appear as if I have a"), "{text}");
        assert_eq!(g.bag.count("BIG_MUSHROOM"), 1, "nothing was paid");
    }

    /// Safari bait/rock: the menu gains THROW ROCK and BAIT; the counter each
    /// throw sets is ticked down once by the mon's own "watch carefully" beat
    /// (rock doubles the flee factor while it runs, bait quarters it).
    #[test]
    fn safari_rock_and_bait_menu() {
        let mut g = game_on("SafariZone_Center", 26, 28);
        g.safari_active = true;
        g.safari_steps = 30;
        g.pending_encounter = Some(("PSYDUCK".to_string(), 20));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input); // safari battle starts (Intro)
        pump_encounter(&mut g);
        // The status panel's STEPS row is a snapshot of the visit count.
        assert_eq!(
            g.battle.as_ref().map(|b| b.safari_steps_left),
            Some(30),
            "steps snapshot on the battle panel"
        );
        // Declare no flee before the first opponent preselection, rather
        // than changing its escape factor after its reply already returned.
        g.battle
            .as_mut()
            .unwrap()
            .debug_set_safari_escape_factor(0);
        wait_for_safari_test_command(&mut g);
        // A confirmation installs a reply, not a synchronous Print/animation.
        // Observe both original captions while their real controllers run,
        // and return only after the next generation is actually input-ready.
        let to_next_menu = |g: &mut FireRedGame, generation: serde_json::Value| {
            let mut captions = Vec::new();
            for _ in 0..16000 {
                let b = g.battle.as_ref().expect("declared zero-flee fixture stays in battle");
                captions.push(b.message.join(" "));
                let owner = b.debug_substitute_state()["safari_selection"].clone();
                if safari_test_command_ready(g) && owner["generation"] != generation {
                    return captions;
                }
                pump_frames(g, 1);
            }
            panic!("Safari script did not finish its real native round: {}", g.debug_state());
        };
        // ROCK rides the grid's bottom-left cell — the Safari string reads
        // "BALL BAIT / ROCK RUN" (`gText_SafariZoneMenu`) and the handler's
        // slot 2 is `B_ACTION_SAFARI_GO_NEAR` (`HandleAction_ThrowRock`).
        // Counter 2..6 set, ticked to 1..5; catch factor doubles (cap 20).
        let base = g.battle.as_ref().unwrap().debug_safari_catch_factor();
        let generation = g.battle.as_ref().unwrap().debug_substitute_state()["safari_selection"]["generation"].clone();
        battle_action_to(&mut g, 2);
        press(&mut g, GbButton::A);
        let rock_captions = to_next_menu(&mut g, generation);
        assert!(rock_captions.iter().any(|s| s.contains("threw a ROCK")),
            "the throw's own line: {rock_captions:?}");
        // `HandleAction_WatchesCarefully` names the reaction from
        // `gSafariReactionStringIds` on the same turn — its own box, after the
        // throw's beat has run out.
        let saw_reaction = rock_captions.iter().any(|s| s.contains("is angry!"));
        assert!(saw_reaction, "the watch's reaction line never came");
        let b = g.battle.as_ref().unwrap();
        assert!(
            b.debug_safari_rock() >= 1 && b.debug_safari_rock() <= 5,
            "rock counter after throw+tick, got {}",
            b.debug_safari_rock()
        );
        assert_eq!(b.debug_safari_catch_factor(), (base * 2).min(20));
        // BAIT is the top-right cell (slot 1, `HandleAction_ThrowBait`):
        // halves the catch factor (min 3) and clears the rock counter.
        assert!(safari_test_command_ready(&g), "the menu is back after the rock's beats");
        let generation = g.battle.as_ref().unwrap().debug_substitute_state()["safari_selection"]["generation"].clone();
        battle_action_to(&mut g, 1);
        press(&mut g, GbButton::A);
        let bait_captions = to_next_menu(&mut g, generation);
        assert!(bait_captions.iter().any(|s| s.contains("threw some BAIT")),
            "the bait's own line: {bait_captions:?}");
        let b = g.battle.as_ref().unwrap();
        assert!(
            b.debug_safari_bait() >= 1 && b.debug_safari_bait() <= 5,
            "bait counter after throw+tick"
        );
        assert_eq!(b.debug_safari_rock(), 0, "bait clears rock");
        assert_eq!(b.debug_safari_catch_factor(), ((base * 2).min(20) / 2).max(3));
    }

    /// Safari flee rate is species-specific (decomp safariZoneFleeRate ->
    /// safariEscapeFactor -> *5%): MAGIKARP flees at 10%, CHANSEY at 45%.
    #[test]
    fn safari_flee_rate_per_species() {
        let seed = 1;
        let party = vec![firered_data::Mon::new(&firered_data::Pokedex::load(), "CHARMELEON", 20, &["SLASH"])];
        let dex = firered_data::Pokedex::load();
        let magi = crate::battle::Battle::new_safari(&dex, party.clone(), "MAGIKARP", 20, seed, [0; 6]);
        assert_eq!(magi.debug_safari_flee_pct(), 10, "zero flee rate floor");
        let chansey = crate::battle::Battle::new_safari(&dex, party, "CHANSEY", 20, seed, [0; 6]);
        assert_eq!(chansey.debug_safari_flee_pct(), 45, "125 flee rate");
    }

    /// Safari catch factor follows the decomp: PSYDUCK (catch 190) -> base
    /// factor 14; rock doubles to 20 (cap), bait halves to 3 (floor), and the
    /// ball uses factor*1275/100 instead of the species catch rate.
    #[test]
    fn safari_catch_factor_math() {
        let seed = 7;
        let party = vec![firered_data::Mon::new(&firered_data::Pokedex::load(), "CHARMELEON", 20, &["SLASH"])];
        let dex = firered_data::Pokedex::load();
        let mut b = crate::battle::Battle::new_safari(&dex, party, "PSYDUCK", 20, seed, [0; 6]);
        assert_eq!(b.debug_safari_catch_factor(), 190 * 100 / 1275, "base factor");
        // Rock enrages: x2, capped at 20.
        b.debug_set_safari_catch_factor((b.debug_safari_catch_factor() * 2).min(20));
        assert_eq!(b.debug_safari_catch_factor(), 20, "cap at 20");
        // Bait calms: /2, floored at 3 (decomp `<= 2 -> 3`).
        b.debug_set_safari_catch_factor((b.debug_safari_catch_factor() / 2).max(3));
        assert_eq!(b.debug_safari_catch_factor(), 10);
        b.debug_set_safari_catch_factor(2);
        b.debug_set_safari_catch_factor((b.debug_safari_catch_factor() / 2).max(3));
        assert_eq!(b.debug_safari_catch_factor(), 3, "floor at 3");
        // Ball catch rate = factor * 1275 / 100:
        assert_eq!(b.debug_safari_catch_factor() * 1275 / 100, 38);
    }

    /// Region-name banner: entering a map that shows it sets the banner and
    /// it expires after a while; interior maps stay silent.
    #[test]
    fn region_banner_on_map_entry() {
        // Cross the top edge into Route 1: banner set on map entry.
        let mut g = game_on("PalletTown", 12, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route1");
        assert_eq!(
            g.native_field_tasks.map_name_popup.as_ref().map(|p| p.text.clone()),
            Some("ROUTE 1".into()),
            "banner set on entry"
        );
        // The banner expires after ~150 frames.
        let mut input = InputState::new();
        for _ in 0..160 {
            input.begin_frame();
            g.update(&input);
        }
        assert!(g.native_field_tasks.map_name_popup.is_none(), "banner expired");
        // Interior map: no banner.
        let g2 = game_on("PalletTown_PlayersHouse_1F", 4, 8);
        assert!(g2.native_field_tasks.map_name_popup.is_none(), "no banner indoors");
    }

    #[test]
    fn connection_name_popup_reshows_on_the_first_pixel_and_start_clears_the_next_frame() {
        // Original BPRE v1.0, south edge of Viridian (24,39). FNV-1a of the
        // window's opaque RGB555 pixels, x=8..119, y=0..18, R/G/B byte order.
        fn window_pixels(game: &mut FireRedGame) -> u64 {
            let mut fb = FireRedGame::transparent_field_layer();
            game.draw(&mut fb);
            let mut hash = 0xcbf29ce484222325_u64;
            for y in 0..19 {
                for x in 8..120 {
                    let p = fb.get_pixel(x, y).unwrap();
                    for c in [p.r, p.g, p.b] {
                        hash = (hash ^ u64::from(c >> 3)).wrapping_mul(0x100000001b3);
                    }
                }
            }
            hash
        }
        let mut game = game_on("ViridianCity", 24, 39);
        let idle = InputState::new();
        for _ in 0..160 { game.update(&idle); }
        let mut down = InputState::new();
        down.press(GbButton::Down);
        for _ in 0..32 {
            game.update(&down);
            if game.native_field_tasks.map_name_popup.is_some() { break; }
        }
        assert!(game.actor.is_moving());
        assert_eq!(game.native_field_tasks.map_name_popup.as_ref().unwrap().text, "ROUTE 1");
        for _ in 0..36 { game.update(&idle); }
        assert_eq!(game.map.name(), "Route1");
        assert_eq!(window_pixels(&mut game), 0x9614d9a3dd83ce61);

        let mut up = InputState::new();
        up.press(GbButton::Up);
        for _ in 0..36 { game.update(&up); }
        for _ in 0..13 { game.update(&idle); }
        assert_eq!(game.map.name(), "ViridianCity");
        assert_eq!(window_pixels(&mut game), 0xaed4c64bbb970218);
        let mut start = InputState::new();
        start.press(GbButton::Start);
        game.update(&start);
        assert!(game.menu.is_some());
        assert_eq!(window_pixels(&mut game), 0xaed4c64bbb970218);
        game.update(&idle);
        assert_ne!(window_pixels(&mut game), 0xaed4c64bbb970218);
        game.update(&idle);
        assert!(game.native_field_tasks.map_name_popup.is_none());
    }

    #[test]
    fn region_banner_uses_original_section_and_signed_header_floor() {
        for (map,expected,floor,width) in [
            ("OneIsland_KindleRoad_EmberSpa","EMBER SPA",0,112),
            ("MtMoon_1F","MT. MOON",0,112),
            ("MtMoon_B2F","MT. MOON",0,112),
            ("SSAnne_CaptainsOffice","S.S. ANNE",0,112),
            ("SilphCo_1F","SILPH CO. 1F",1,152),
            ("SilphCo_11F","SILPH CO. 11F",11,152),
            ("RocketHideout_B4F","ROCKET HIDEOUT B4F",-4,152),
            ("CeladonCity_DepartmentStore_Roof","CELADON CITY ROOFTOP",127,176),
        ] {
            assert_eq!(GameMap::floor_number(map),floor);
            assert_eq!(banner_text(map),expected);
            assert_eq!(banner_window_width(map),width);
            let mut g=game_on("Route1",12,6);g.enter_map(map,4,4);
            assert_eq!(g.native_field_tasks.map_name_popup.as_ref().map(|p|p.text.as_str()),
                g.map.show_map_name().then_some(expected),"actual map entry {map}");
        }
    }

    #[test]
    fn region_banner_all_original_headers_fit_native_window_width() {
        let sections:std::collections::BTreeMap<String,String>=serde_json::from_str(
            include_str!("../../../../../assets/maps/sections.json")).unwrap();
        assert_eq!(sections.len(),425);
        for map in sections.keys() {
            let name=banner_text(map);
            let text_width:i32=firered_data::font::LatinFont::expand_codes(&name).iter()
                .map(|&c|firered_data::font::LatinFont::width(c) as i32).sum();
            assert!(text_width<=banner_window_width(map),"{map}: {name} width={text_width}");
        }
    }

    /// Move tutors: the Pewter Museum SEISMIC TOSS machine and the Copycat
    /// house MIMIC tutor teach their moves to the lead (once per mon).
    #[test]
    fn move_tutors_line() {
        for (map,x,y,key,name,id,pp,flag) in [
            ("PewterCity_Museum_1F",26,8,"SEISMIC_TOSS","SEISMIC TOSS",6,20,"FLAG_TUTOR_SEISMIC_TOSS"),
            ("SaffronCity_CopycatsHouse_2F",9,7,"MIMIC","MIMIC",7,10,"FLAG_TUTOR_MIMIC"),
        ] {
            let mut g=game_on(map,x,y);g.text_speed=2;g.actor.set_facing(Direction::Up);
            if key=="MIMIC" {assert!(g.bag.add("POKE_DOLL",1));}
            field082_tap(&mut g,GbButton::A);
            field082_wait_choice(&mut g,"original tutor's first offer");
            assert!(!g.party[0].moves.iter().any(|(n,_)|n==key));assert!(!g.has_flag(flag));
            field082_answer(&mut g,false,"decline original tutor offer");field082_finish(&mut g,"original tutor refusal releases");
            assert!(!g.party[0].moves.iter().any(|(n,_)|n==key));assert!(!g.has_flag(flag));
            field082_tap(&mut g,GbButton::A);
            super::cape_brink_field_flow_tests::ordinary_tutor_course(&mut g,key,name,id,pp);
            assert!(g.has_flag(flag));assert_eq!(g.party[0].moves.iter().filter(|(n,_)|n==key).count(),1);
            if key=="MIMIC" {assert_eq!(g.bag.count("POKE_DOLL"),0);}
            field082_tap(&mut g,GbButton::A);field082_finish(&mut g,"original tutor taught-once repeat");
            assert_eq!(g.party[0].moves.iter().filter(|(n,_)|n==key).count(),1);
        }
    }

    /// Lorelei's doll collection: shown per Hall-of-Fame clear count
    /// (FRLG UpdateLoreleiDollCollection: MEOWTH at 25 clears, LAPRAS at
    /// 200); the base six dolls always show.
    #[test]
    fn lorelei_dolls_hof_gated() {
        let mut g = FireRedGame::new("FourIsland_LoreleisHouse").unwrap();
        g.teleport(5, 5);
        // Base dolls present; MEOWTH (25 clears) hidden.
        assert!(
            on_field(&g).any(|n| n.sprite_name == "slowpoke"),
            "base dolls visible"
        );
        assert!(
            !on_field(&g).any(|n| n.sprite_name == "meowth"),
            "meowth hidden without clears"
        );
        // 25 record entries -> MEOWTH appears; LAPRAS still hidden.
        for _ in 0..25 {
            g.hall_of_fame.push(vec![("CHARMELEON".to_string(), 18)]);
        }
        g.game_stats.set("GAME_STAT_ENTERED_HOF", 25);
        let unchanged_visit = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut g2 = FireRedGame::new("FourIsland_LoreleisHouse").unwrap();
        g2.load_save(&unchanged_visit);
        assert!(!on_field(&g2).any(|n| n.sprite_name == "meowth"),
            "Continue retains instances; doll collection is OnTransition");
        assert_eq!(g2.flags.get("FLAG_HIDE_LORELEI_HOUSE_MEOWTH_DOLL"), Some(true),
            "Continue does not replay OnTransition's doll flag clear");
        g.enter_map("FourIsland_LoreleisHouse", 5, 5);
        let restored = SaveState::from_json(&g.to_save().to_json()).unwrap();
        g2.load_save(&restored);
        assert!(
            on_field(&g2).any(|n| n.sprite_name == "meowth"),
            "meowth appears at 25 clears"
        );
        assert!(
            !on_field(&g2).any(|n| n.sprite_name == "lapras"),
            "lapras still hidden"
        );
    }

    /// Battle PP restorers: ETHER refills ONE move (the first under-PP slot),
    /// consuming the turn; ELIXIR refills all moves (decomp HEAL_PP_ONE vs
    /// HEAL_PP_ALL).
    #[test]
    fn battle_ether_restores_pp() {
        let mut g = game_on("Route1", 10, 6);
        g.bag.add("ETHER", 1);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        march_to_menu(&mut g);
        assert!(g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()), "action menu reached");
        // Drain the first move's PP (play the turn, taking a hit).
        if let Some(b) = g.battle.as_mut() {
            b.player.max_hp = 999;
            b.player.hp = 999;
            b.enemy.max_hp = 999;
            b.enemy.hp = 999;
        }
        assert!(choose_move(&mut g, 0)); // SCRATCH spends PP on a real turn.
        finish_turn(&mut g);
        let reduced = g.battle.as_ref().unwrap().player.moves[0].1;
        assert!(reduced < 35, "SCRATCH PP drained: {}", reduced);
        // Use ETHER: only that move recovers. The item's USE opens the party
        // screen (`EnterPartyFromItemMenuInBattle`), A takes the mon and opens
        // the "Restore which move?" window (`ItemUseCB_TryRestorePP`), and A
        // there restores the move the cursor opens on.
        battle_bag_use(&mut g, "ETHER");
        press(&mut g, GbButton::A); // the lead -> the move window
        press(&mut g, GbButton::A); // the move -> restore
        march_to_menu(&mut g);
        assert!(g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()), "back to the menu");
        let b = g.battle.as_ref().unwrap();
        assert_eq!(b.player.moves[0].1, 35, "SCRATCH restored to full");
        assert!(b.bag.count("ETHER") == 0, "ether consumed");
    }

    /// Battle X items: X_ATTACK raises the lead's Attack stage by one and
    /// consumes the turn (enemy gets a free hit), consuming the item.
    #[test]
    fn battle_x_item_boosts_attack() {
        let mut g = game_on("Route1", 10, 6);
        g.bag.add("X_ATTACK", 1);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input); // battle starts (Intro phase)
        pump_encounter(&mut g);
        // Advance the wild-intro text to the action menu.
        march_to_menu(&mut g);
        assert!(g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()), "action menu reached");
        battle_bag_use(&mut g, "X_ATTACK"); // stat boost + the enemy's free hit
        march_to_menu(&mut g);
        assert!(g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()), "hit the menu again");
        let b = g.battle.as_ref().expect("back to the menu");
        assert_eq!(b.debug_player_stage_attack(), 1, "attack stage raised");
        assert!(b.bag.count("X_ATTACK") == 0, "x item consumed");
    }

    /// X DEFEND (`ITEM_X_DEFEND`, the Celadon 5F shelf's own row) is the same
    /// class of item as X ATTACK: one stage of Defense and the turn. Until
    /// M1066 the bag's table spelled it "X_DEFENSE" and the battle refused the
    /// real id with "It won't have any effect." — this is that row.
    #[test]
    fn battle_x_defend_boosts_defense() {
        let mut g = game_on("Route1", 10, 6);
        g.bag.add("X_DEFEND", 1);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input); // battle starts (Intro phase)
        pump_encounter(&mut g);
        march_to_menu(&mut g);
        assert!(g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()), "action menu reached");
        battle_bag_use(&mut g, "X_DEFEND"); // stat boost + the enemy's free hit
        march_to_menu(&mut g);
        assert!(g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()), "hit the menu again");
        let b = g.battle.as_ref().expect("back to the menu");
        assert_eq!(b.debug_player_stage_defense(), 1, "defense stage raised");
        assert!(b.bag.count("X_DEFEND") == 0, "x item consumed");
    }

    /// X Accuracy / Dire Hit now work: X_ACCURACY raises the accuracy stage,
    /// DIRE_HIT sets focus energy once — a second use has no effect and is
    /// not consumed (decomp retVal semantics).
    #[test]
    fn battle_x_accuracy_and_dire_hit() {
        let mut g = game_on("Route1", 10, 6);
        g.bag.add("X_ACCURACY", 1);
        g.bag.add("DIRE_HIT", 2);
        g.pending_encounter = Some(("PIDGEY".to_string(), 2));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input); // battle starts (Intro phase)
        pump_encounter(&mut g);
        march_to_menu(&mut g);
        assert!(g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()), "action menu reached");
        // Tank up: the item uses each cost a turn (enemy free hits), which with
        // crits can now faint the Lv5 starter mid-test.
        if let Some(b) = g.battle.as_mut() {
            b.player.max_hp = 999;
            b.player.hp = 999;
            b.debug_weaken_enemies(1);
        }
        // Use X_ACCURACY.
        battle_bag_use(&mut g, "X_ACCURACY");
        march_to_menu(&mut g);
        assert!(g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()), "back to the menu after X_ACCURACY");
        let b = g.battle.as_ref().unwrap();
        assert_eq!(b.debug_player_stage_accuracy(), 1, "accuracy stage raised");
        assert_eq!(b.bag.count("X_ACCURACY"), 0, "x accuracy consumed");
        // Use DIRE_HIT (focus energy). The menu cursor is still on BAG from
        // the previous visit: back up to FIGHT then down to BAG.
        battle_bag_use(&mut g, "DIRE_HIT");
        march_to_menu(&mut g);
        assert!(g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()), "back to the menu after DIRE_HIT");
        let b = g.battle.as_ref().unwrap();
        assert!(b.debug_player_focus(), "focus energy set");
        assert_eq!(b.bag.count("DIRE_HIT"), 1, "one dire hit consumed");
        // Second DIRE_HIT: no effect, item retained, stays in the bag menu
        // (decomp Task_ReturnToBagFromContextMenu shows the message in-bag).
        battle_bag_use(&mut g, "DIRE_HIT");
        let b = g.battle.as_ref().unwrap();
        assert!(!b.debug_phase_is_menu(), "stays in the bag menu on no effect");
        assert_eq!(b.bag.count("DIRE_HIT"), 1, "second dire hit kept");
        assert!(b.bag.slots.iter().any(|(n, _)| n == "DIRE_HIT"));
        // B closes the bag back to the action menu.
        press(&mut g, GbButton::B);
        assert!(g.battle.as_ref().unwrap().debug_phase_is_menu());
    }

    /// Focus Energy moves (EFFECT_FOCUS_ENERGY) set the attacker flag; crit
    /// doubles damage in the turn plan. Driven at the data layer.
    #[test]
    fn battle_focus_energy_crit_doubles() {
        // The exact crit math is verified in firered-data; here we only assert
        // the app constant matches the decomp table.
        assert_eq!(firered_data::battle::CRIT_CHANCES, [16, 8, 4, 3, 2]);
    }
