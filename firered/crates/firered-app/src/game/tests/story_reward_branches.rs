// Original story rewards, driven through the field script and its text owner.
#[test]
fn cerulean_news_man_reads_the_saved_news_and_consumes_unclaimed_full_pouch_rewards() {
    use firered_data::mystery_gift_native::{MysteryGiftSave876, calc_crc16};
    let mut bank = MysteryGiftSave876::cleared();
    bank.0[4] = 1;
    let crc = u32::from(calc_crc16(&bank.0[4..0x1c0]));
    bank.0[..4].copy_from_slice(&crc.to_le_bytes());
    for (metadata, before, quantity, phrase) in [
        (0, 0, 0, "shame"), (1, 0, 1, "young age"),
        (2, 0, 4, "incredible piece"), (3, 0, 1, "worthwhile"),
        (3 | (3 << 2), 0, 4, "Magnificent"), (5 << 5, 0, 0, "satisfied"),
        (2, 997, 0, "POUCH is full"),
    ] {
        let mut g = game_on("CeruleanCity_House4", 4, 3);
        g.set_player_facing(Direction::Right);
        g.set_flag("FLAG_SYS_MYSTERY_GIFT_ENABLED");
        let mut gift = bank.clone();
        gift.0[0x340] = metadata;
        gift.0[0x341] = 16;
        g.mystery_gift = Some(gift);
        if before > 0 { assert!(g.bag.add("RAZZ_BERRY", before)); }
        field029_tap(&mut g, GbButton::A);
        let lines = field029_scene_done(&mut g, "the news man's field scene finishes").join(" ");
        assert!(lines.contains(phrase), "{lines}");
        assert_eq!(g.bag.count("RAZZ_BERRY"), before + quantity);
        let mut loaded = FireRedGame::new("CeruleanCity_House4").unwrap();
        loaded.load_save(&g.to_save());
        assert_eq!(loaded.mystery_gift, g.mystery_gift);
        field029_tap(&mut loaded, GbButton::A);
        let again = field029_scene_done(&mut loaded, "repeat after loading").join(" ");
        assert!(again.contains(if metadata >> 5 == 5 { "satisfied" } else { "shame" }), "{again}");
        assert_eq!(loaded.bag.count("RAZZ_BERRY"), before + quantity);
    }
}

#[test]
fn a_full_size_reward_stack_keeps_the_record_and_only_a_larger_mon_can_earn_another_ball() {
    fn measure(g: &mut FireRedGame) -> String {
        field029_tap(g, GbButton::A);
        field029_drive_until(g, "the keeper opens the party picker", |g|
            g.native_party_choose.as_ref().is_some_and(|h| h.debug()["ready"] == true));
        field029_tap(g, GbButton::A);
        field029_scene_done(g, "the measurement and reward finish").join(" ")
    }

    for (map, x, keeper, flag, refusal) in [
        ("Route12_FishingHouse", 4, firered_data::size_record::MAGIKARP_KEEPER,
         "FLAG_GOT_RECORD_SETTING_MAGIKARP", "no room"),
        ("SixIsland_WaterPath_House1", 3, firered_data::size_record::HERACROSS_KEEPER,
         "FLAG_GOT_NEST_BALL_FROM_WATER_PATH_HOUSE_1", "BAG is full"),
    ] {
        let ball = keeper.reward;
        let mut g = game_on(map, x, 5);
        g.set_flag("FLAG_GOT_SUPER_ROD");
        g.set_player_facing(Direction::Up);
        g.party[0] = firered_data::Mon::new(&g.pokedex, keeper.species, 20, &["TACKLE"]);
        g.party[0].personality = 0x1234;
        g.party[0].ivs = [15; 6];
        assert!(g.bag.add(ball, 999));
        let text = measure(&mut g);
        assert!(text.contains(refusal), "{map}: {text}");
        let record = g.vars.get(keeper.record_var);
        assert_eq!(record, 0x3412);
        assert!(g.has_flag(flag));
        assert_eq!(g.bag.count(ball), 999);

        let mut loaded = FireRedGame::new(map).unwrap();
        loaded.load_save(&g.to_save());
        assert!(loaded.bag.take(ball));
        let tie = measure(&mut loaded);
        assert!(tie.to_lowercase().contains("same"), "{map}: {tie}");
        assert_eq!(loaded.bag.count(ball), 998);
        assert_eq!(loaded.vars.get(keeper.record_var), record);

        // Same IVs and a different PID give a genuinely larger measurement.
        loaded.party[0].personality = 0x12BC;
        measure(&mut loaded);
        assert_eq!(loaded.bag.count(ball), 999);
        assert_eq!(loaded.vars.get(keeper.record_var), 0xBC12);
    }
}

#[test]
fn bill_original_gender_and_no_response_still_enter_the_teleporter() {
    for female in [false,true] {for agree in [false,true] {
        let mut g=game_on("Route25_SeaCottage",10,7);g.player_female=female;
        field029_tap(&mut g,GbButton::Up);field029_tap(&mut g,GbButton::A);
        let asked=field029_drive_until(&mut g,"Bill original gender ask",field082_choice_ready).join(" ");
        assert!(asked.contains(if female {"lady"}else{"pal"}),"{asked}");
        field029_tap(&mut g,if agree {GbButton::A}else{GbButton::B});
        // The original refusal only returns from its subroutine. It prints
        // the plea and continues into the separator agreement without asking
        // a second YES/NO question. This reader rejects any extra choice.
        let said=field082_finish(&mut g,"Bill original agreement/refusal branch").join(" ");
        if !agree {assert!(said.contains(if female {"beautiful"}else{"chief"}),"{said}");}
        assert!(g.has_flag("FLAG_TEMP_2"),"Bill enters the machine for either answer");
        assert!(!g.has_flag("FLAG_HELPED_BILL_IN_SEA_COTTAGE"));
        assert!(!g.has_flag("FLAG_GOT_SS_TICKET"));
        assert_eq!(g.bag.count("SS_TICKET"),0,"help agreement is not the ticket reward");
    }}
}

#[test]
fn bicycle_chairman_refusal_and_repeat_story_keep_original_reward_flags() {
    let mut g=game_on("VermilionCity_PokemonFanClub",4,4);
    field029_tap(&mut g,GbButton::Right);field029_tap(&mut g,GbButton::A);
    field029_choice(&mut g,"chairman asks before his story");
    field029_tap(&mut g,GbButton::B);
    field082_finish(&mut g,"chairman NO releases without voucher");
    assert!(!g.has_flag("FLAG_GOT_BIKE_VOUCHER"));assert_eq!(g.bag.count("BIKE_VOUCHER"),0);
    field029_tap(&mut g,GbButton::A);field029_choice(&mut g,"chairman can be asked again");
    field029_tap(&mut g,GbButton::A);
    field082_finish(&mut g,"chairman full original story and receipt");
    assert!(g.has_flag("FLAG_GOT_BIKE_VOUCHER"));assert_eq!(g.bag.count("BIKE_VOUCHER"),1);
    field029_tap(&mut g,GbButton::A);
    field082_finish(&mut g,"chairman already-heard branch has no second choice or gift");
    assert!(g.has_flag("FLAG_GOT_BIKE_VOUCHER"));assert_eq!(g.bag.count("BIKE_VOUCHER"),1);
}

#[test]
fn gym_leader_full_tm_stacks_preserve_badges_and_retry_once_after_continue() {
    let cases = [
        ("FuchsiaCity_Gym", (7, 14), "LEADER_KOGA", "FLAG_DEFEATED_KOGA",
         "FLAG_BADGE05_GET", "TM06", "FLAG_GOT_TM06_FROM_KOGA", "Make space for this"),
        ("CinnabarIsland_Gym", (5, 5), "LEADER_BLAINE", "FLAG_DEFEATED_BLAINE",
         "FLAG_BADGE07_GET", "TM38", "FLAG_GOT_TM38_FROM_BLAINE", "Make space for this"),
        ("ViridianCity_Gym", (2, 3), "LEADER_GIOVANNI", "FLAG_DEFEATED_LEADER_GIOVANNI",
         "FLAG_BADGE08_GET", "TM26", "FLAG_GOT_TM26_FROM_GIOVANNI", "You do not have space"),
    ];
    let max = firered_data::items::MAX_ITEM_QUANTITY;
    for (map, (x, y), leader, defeat, badge, tm, receipt, refusal) in cases {
        let mut game = game_on(map, x, y);
        game.text_speed = 2;
        game.battle_anim = false;
        let mut lead = Mon::new(&game.pokedex, "STARMIE", 100, &["SURF"]);
        lead.ot_id = game.trainer_id;
        game.party = vec![lead];
        // These three TMs are unique before the award in ordinary FireRed.
        // Seed only the capacity edge and fight the original trainer party.
        assert!(game.bag.add("TM_CASE", 1));
        assert!(game.bag.add(tm, max));
        game.actor.set_facing(Direction::Up);
        field082_tap(&mut game, GbButton::A);
        field029_drive_until(&mut game, "leader's original battle", |g| g.battle.is_some());
        assert_eq!(game.battle.as_ref().unwrap().trainer_id.as_deref(), Some(leader));
        tower_finish_battle(&mut game, 1);
        let text = field082_finish(&mut game, "victory with a full TM stack").join(" ");
        assert!(text.contains(refusal), "{leader}: {text}");
        assert!(game.has_flag(defeat) && game.has_flag(badge));
        assert!(!game.has_flag(receipt));
        assert_eq!(game.bag.count(tm), max);
        let money = game.money;

        let mut loaded = FireRedGame::new("PalletTown").unwrap();
        loaded.load_save(&game.to_save());
        field082_tap(&mut loaded, GbButton::A);
        let text = field082_finish(&mut loaded, "full stack after Continue").join(" ");
        assert!(text.contains(refusal), "{leader}: {text}");
        assert!(!loaded.has_flag(receipt));
        assert!(loaded.bag.take(tm));
        field082_tap(&mut loaded, GbButton::A);
        let text = field082_finish(&mut loaded, "retry the original award").join(" ");
        assert!(text.contains(tm), "{leader}: {text}");
        assert!(loaded.has_flag(receipt));
        assert_eq!(loaded.bag.count(tm), max);

        game.load_save(&loaded.to_save());
        assert!(game.bag.take(tm));
        field082_tap(&mut game, GbButton::A);
        let text = field082_finish(&mut game, "post-award conversation").join(" ");
        assert!(!text.is_empty() && !text.contains(refusal), "{leader}: {text}");
        assert_eq!(game.bag.count(tm), max - 1);
        assert!(game.has_flag(receipt) && game.has_flag(badge));
        assert_eq!(game.money, money, "retrying the prize cannot pay another battle purse");
        if leader == "LEADER_GIOVANNI" {
            assert!(game.has_flag("FLAG_HIDE_VIRIDIAN_GIOVANNI"), "Giovanni leaves after his final speech");
        }
    }
}

#[test]
fn soul_badge_guard_rejects_a_surfer_without_the_fifth_badge_after_continue() {
    // In normal play the fifth badge is already required to board SURF.
    // Start this boundary fixture on the water south of the original trigger.
    let mut g = game_on("PalletTown", 8, 10);
    for badge in 1..=4 {
        g.set_flag(&format!("FLAG_BADGE{badge:02}_GET"));
    }
    g.vars.set("VAR_MAP_SCENE_ROUTE23", 4);
    g.enter_map("Route23", 13, 113);
    let mut save = g.to_save();
    for _ in 0..2 {
        let mut loaded = FireRedGame::new("PalletTown").unwrap();
        loaded.load_save(&save);
        assert!(loaded.surfing && loaded.player_riding);
        loaded.set_player_facing(Direction::Up);
        step(&mut loaded, GbButton::Up, STEP);
        let text = field082_finish(&mut loaded, "Soul Badge water checkpoint").join(" ");
        assert!(text.contains("SOULBADGE") && text.contains("yet"), "{text}");
        field029_wait_until(&mut loaded, "the guard pushes the surfer south", |g|
            g.actor.tile() == (13, 113) && !g.actor.is_moving() && !g.field_controls_locked());
        assert_eq!(loaded.vars.get("VAR_MAP_SCENE_ROUTE23"), 4);
        assert!(!loaded.has_flag("FLAG_BADGE05_GET"));
        save = loaded.to_save();
    }
}

#[test]
fn selphy_names_the_requested_species_in_the_original_field_printer_after_continue() {
    let mut g = game_on("FiveIsland_ResortGorgeous_House", 4, 5);
    g.clear_flag("FLAG_HIDE_RESORT_GORGEOUS_INSIDE_SELPHY");
    g.set_flag("FLAG_HIDE_LOST_CAVE_SELPHY");
    g.vars.set("VAR_MAP_SCENE_FIVE_ISLAND_RESORT_GORGEOUS", 2);
    g.enter_map("FiveIsland_ResortGorgeous_House", 4, 5);
    g.set_player_facing(Direction::Up);
    for (key, display) in [
        ("MR_MIME", "MR. MIME"), ("NIDORAN_F", "NIDORAN♀"), ("NIDORAN_M", "NIDORAN♂"),
        ("FARFETCHD", "FARFETCH'D"), ("HO_OH", "HO-OH"),
    ] {
        let species = g.pokedex.native_species_id(key).unwrap();
        g.vars.set("VAR_RESORT_GORGEOUS_REQUESTED_MON", species);
        let mut loaded = FireRedGame::new("PalletTown").unwrap();
        loaded.load_save(&g.to_save());
        let text = field082_talk(&mut loaded, 2000).join(" ");
        assert!(text.replace('’', "'").contains(display), "{key}: {text}");
        assert_eq!(loaded.vars.get("VAR_RESORT_GORGEOUS_REQUESTED_MON"), species);
        let original = firered_data::pokedex::species_display_name(key);
        assert_eq!(loaded.script_field_text_context().unwrap().strings[0],
            firered_data::field_text_native::literal_buffer(original).unwrap());
    }
}

#[test]
fn each_starter_selects_the_original_rival_team_at_every_campaign_encounter() {
    use firered_data::TrainerDb;
    let trainers = TrainerDb::load();
    for (starter, suffix) in [(0, "CHARMANDER"), (1, "BULBASAUR"), (2, "SQUIRTLE")] {
        let validate = |g: &mut FireRedGame, team: &str| {
            let id = format!("{team}_{suffix}");
            field029_drive_until(g, &id, |g| g.battle.is_some());
            let battle = g.battle.as_ref().unwrap();
            assert_eq!(battle.trainer_id.as_deref(), Some(id.as_str()));
            let actual: Vec<_> = std::iter::once(&battle.enemy).chain(&battle.enemy_queue)
                .map(|mon| (mon.species.as_str(), mon.level)).collect();
            let expected: Vec<_> = trainers.get(&id).unwrap().party.iter()
                .map(|mon| (mon.species.as_str(), mon.level)).collect();
            assert_eq!(actual, expected, "{id}");
        };
        for (map, x, y, key, scene, stage, team) in [
            ("PalletTown_ProfessorOaksLab", 6, 7, GbButton::Down, "VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", 3, "RIVAL_OAKS_LAB"),
            ("Route22", 34, 5, GbButton::Left, "VAR_MAP_SCENE_ROUTE22", 1, "RIVAL_ROUTE22_EARLY"),
            ("CeruleanCity", 23, 7, GbButton::Up, "VAR_MAP_SCENE_CERULEAN_CITY_RIVAL", 0, "RIVAL_CERULEAN"),
            ("SSAnne_2F_Corridor", 31, 7, GbButton::Up, "VAR_MAP_SCENE_S_S_ANNE_2F_CORRIDOR", 0, "RIVAL_SS_ANNE"),
            ("PokemonTower_2F", 18, 5, GbButton::Left, "VAR_MAP_SCENE_POKEMON_TOWER_2F", 0, "RIVAL_POKEMON_TOWER"),
            ("SilphCo_7F", 3, 4, GbButton::Left, "VAR_MAP_SCENE_SILPH_CO_7F", 0, "RIVAL_SILPH"),
            ("Route22", 34, 5, GbButton::Left, "VAR_MAP_SCENE_ROUTE22", 3, "RIVAL_ROUTE22_LATE"),
        ] {
            let mut g = game_on(map, x, y);
            g.vars.set("VAR_STARTER_MON", starter);
            g.vars.set(scene, stage);
            step(&mut g, key, STEP);
            validate(&mut g, team);
        }
        for (rematch, team) in [(false, "CHAMPION_FIRST"), (true, "CHAMPION_REMATCH")] {
            let mut g = game_on("PalletTown", 8, 10);
            g.vars.set("VAR_STARTER_MON", starter);
            if rematch {
                g.set_flag("FLAG_SYS_GAME_CLEAR");
                g.set_flag("FLAG_SYS_CAN_LINK_WITH_RS");
            }
            g.enter_map("PokemonLeague_ChampionsRoom", 6, 19);
            validate(&mut g, team);
        }
    }
}
