#[test]
fn ingame_trade_species_info_uses_original_printable_names_in_both_buffers() {
    // trade_scene.c:GetInGameTradeSpeciesInfo copies gSpeciesNames, whose
    // punctuation/gender bytes come from src/data/text/species_names.h.
    // These are FireRed's nine sInGameTrades entries, in native ID order.
    let names = [
        ("ABRA", "MR. MIME"), ("POLIWHIRL", "JYNX"),
        ("NIDORAN♂", "NIDORAN♀"), ("SPEAROW", "FARFETCH'D"),
        ("NIDORINO", "NIDORINA"), ("GOLDUCK", "LICKITUNG"),
        ("RAICHU", "ELECTRODE"), ("VENONAT", "TANGELA"),
        ("PONYTA", "SEEL"),
    ];
    let mut g = game_on("Route2_House", 5, 6);
    for (id, (requested, offered)) in names.into_iter().enumerate() {
        g.vars.set("VAR_0x8004", id as u16);
        g.script_strings[2] = "UNCHANGED".into();
        let species = g.value_special("GetInGameTradeSpeciesInfo").unwrap();
        let trade = firered_data::ingame_trades::TradeDb::load().get(id as u16).unwrap();
        assert_eq!(Some(species), g.pokedex.native_species_id(&trade.requested_species));
        assert_eq!(*g.script_strings, [requested, offered, "UNCHANGED"].map(str::to_owned), "trade {id}");
        let context = g.script_field_text_context().expect("native printable species names");
        assert_eq!(context.strings[0], firered_data::field_text_native::literal_buffer(requested).unwrap());
        assert_eq!(context.strings[1], firered_data::field_text_native::literal_buffer(offered).unwrap());
        let raw = firered_data::field_text_native::line("Trade_Text_LookingForMonWannaTradeForMon", &context).unwrap();
        assert!(crate::mail_message::MailMessage::admit_field_raw(&raw, 2, 2).is_ok());
        assert_eq!(g.vars.get("VAR_0x8004"), id as u16, "query leaves its argument intact");
    }
}

#[test]
fn ingame_trade_fixed_personality_sets_nature_stats_gender_and_explicit_ability() {
    // pokefirered 037335f4: sInGameTrades, gSpeciesInfo, GetNature and
    // CalculateMonStats. These are the nine FireRed recipients at level 13,
    // with the table's IVs, no EVs, and stats ordered HP/Atk/Def/Speed/SpA/SpD.
    // In particular CH'DING is Adamant, not the constructor's Hardy default.
    let cases: [(u16, &str, u8, Option<bool>, &str, [u16; 6]); 9] = [
        (0, "MR_MIME", 10, Some(false), "SOUNDPROOF", [36, 16, 24, 34, 33, 39]),
        (1, "JYNX", 16, Some(true), "OBLIVIOUS", [42, 20, 14, 32, 41, 32]),
        (2, "NIDORAN_F", 5, Some(true), "POISON_POINT", [40, 17, 23, 18, 17, 18]),
        (3, "FARFETCHD", 3, Some(false), "KEEN_EYE", [39, 27, 22, 23, 19, 23]),
        (4, "NIDORINA", 1, Some(true), "POISON_POINT", [44, 26, 21, 22, 22, 21]),
        (5, "LICKITUNG", 7, Some(false), "OWN_TEMPO", [49, 21, 29, 12, 23, 27]),
        (6, "ELECTRODE", 11, None, "STATIC", [41, 20, 22, 48, 29, 28]),
        (7, "TANGELA", 22, Some(false), "CHLOROPHYLL", [42, 21, 38, 19, 33, 19]),
        (8, "SEEL", 5, Some(false), "THICK_FAT", [43, 16, 24, 18, 19, 26]),
    ];
    let mut g = game_on("VermilionCity_House2", 4, 5);
    for (id, species, nature, female, ability, stats) in cases {
        let trade = firered_data::ingame_trades::TradeDb::load().get(id).unwrap();
        g.party[0] = Mon::new(&g.pokedex, &trade.requested_species, 13, &["TACKLE"]);
        let offered = g.party.clone();
        let mut expected_rng = g.rng.clone();
        // Original CreateBoxMon(USE_RANDOM_IVS) spends both IV words even
        // though CreateInGameTradePokemonInternal then replaces those IVs.
        expected_rng.next(65536);
        expected_rng.next(65536);
        g.create_in_game_trade_mon(id, 0);
        let mon = g.trade_mon.as_ref().unwrap();
        assert_eq!(mon.species, species);
        assert_eq!(mon.personality, trade.personality);
        assert_eq!(mon.nature, nature, "{species}: fixed personality determines nature");
        assert_eq!(mon.female, female, "{species}: fixed personality determines gender");
        // Farfetch'd and Electrode deliberately override personality's ability
        // bit with the trade table. Applying the PID after that would regress it.
        assert_eq!(mon.ability.as_deref(), Some(ability), "{species}: table ability");
        assert_eq!([mon.max_hp, mon.attack, mon.defense, mon.speed, mon.sp_atk, mon.sp_def],
                   stats, "{species}: original level-13 stats");
        assert_eq!(mon.hp, mon.max_hp);
        assert_eq!(mon.ivs.as_slice(), trade.ivs);
        assert_eq!(mon.nickname, trade.nickname);
        assert_eq!(mon.ot_id, trade.ot_id);
        assert_eq!(mon.ot_name, trade.ot_name);
        assert_eq!((mon.met_level, mon.met_location), (13, Some(254)));
        assert!(!mon.shiny, "the nine original fixed OT/PID pairs are not shiny");
        assert!(mon.traded);
        assert_eq!(g.party, offered, "creation only stages the recipient until the scene ends");
        assert_eq!((g.rng.state(), g.rng.calls()), (expected_rng.state(), expected_rng.calls()));
    }
}

#[test]
fn ingame_trade_requires_a_fresh_confirmation_and_swaps_on_the_next_callback() {
    // Declared unit fixture at the presentation boundary. trade_scene.c's
    // STATE_END_LINK_TRADE consumes JOY_NEW(A_BUTTON), and TradeMons belongs
    // to the following STATE_TRY_EVOLUTION callback, not that key's frame.
    let mut g = game_on("CinnabarIsland_PokemonLab_Lounge", 10, 6);
    g.party.push(Mon::new(&g.pokedex, "VENONAT", 22, &["TACKLE"]));
    g.create_in_game_trade_mon(7, 1);
    let received = g.trade_mon.clone().unwrap();
    let offered = g.party.clone();
    let dex_before = g.dex_caught.clone();
    g.help.disable();
    g.script_overlay = Some(ScriptOverlay::Trade {
        id: 7, slot: 1, frame: 0, stage: TradeStage::Animation,
    });

    let mut held_a = InputState::new();
    held_a.press(GbButton::A);
    for _ in 0..900 {
        g.update(&held_a);
        held_a.begin_frame();
    }
    assert_eq!(g.party, offered, "holding A through the animation must not confirm");
    idle_frames(&mut g, 900);
    assert_eq!(g.party, offered, "elapsed time must not confirm");
    for key in [GbButton::B, GbButton::Start] {
        field082_tap(&mut g, key);
        assert_eq!(g.party, offered, "{key:?} must not confirm or cancel the trade");
    }
    assert_eq!(g.dex_caught, dex_before);
    assert_eq!(g.trade_mon.as_ref(), Some(&received));
    assert!(g.script_overlay.is_some());

    let mut fresh_a = InputState::new();
    fresh_a.press(GbButton::A);
    g.update(&fresh_a);
    assert_eq!(g.party, offered, "the confirmation callback only advances the scene");
    assert_eq!(g.dex_caught, dex_before);
    let mut expected_rng = g.rng.clone();
    expected_rng.next(65536); // The next callback's shared VBlank, no trade RNG.
    g.update(&InputState::new());
    assert_eq!(g.party.len(), offered.len());
    assert_eq!(g.party[0], offered[0], "only the chosen, non-lead slot is exchanged");
    assert_eq!(g.party[1], received);
    assert!(g.dex_caught.iter().any(|species| species == "TANGELA"));
    assert!(g.trade_mon.is_none());
    assert!(g.script_overlay.is_none());
    assert_eq!((g.rng.state(), g.rng.calls()), (expected_rng.state(), expected_rng.calls()));
    idle_frames(&mut g, 60);
    assert_eq!(g.party[1], received, "returning to the field must not exchange twice");
}

#[test]
fn ingame_trade_return_restores_original_field_buffers_without_a_hud_notice() {
    // BufferInGameTradeMonName reads the received party member after TradeMons.
    // The presentation's OT/outgoing-nickname buffers must not reach the field.
    let names = ["MR. MIME", "JYNX", "NIDORAN♀", "FARFETCH'D", "NIDORINA",
                 "LICKITUNG", "ELECTRODE", "TANGELA", "SEEL"];
    let mut g = game_on("CinnabarIsland_PokemonLab_Lounge", 10, 6);
    for (id, species) in names.into_iter().enumerate() {
        let trade = firered_data::ingame_trades::TradeDb::load().get(id as u16).unwrap();
        g.party[0] = Mon::new(&g.pokedex, &trade.requested_species, 13, &["TACKLE"]);
        g.create_in_game_trade_mon(id as u16, 0);
        g.script_strings[0] = trade.ot_name.clone();
        g.script_strings[1] = "OUTGOING".into();
        g.script_strings[2] = trade.nickname.clone();
        g.notice = None;

        g.finish_in_game_trade(id as u16, 0);

        assert_eq!(*g.script_strings, [trade.nickname.clone(), species.into(), trade.nickname.clone()],
                   "trade {id}: original return buffers");
        assert!(g.notice.is_none(), "the caller's original dialogue owns the thank-you text");
    }
}

#[test]
fn ingame_trade_chding_keeps_original_identity_after_script_save_and_repeat() {
    let mut g = game_on("VermilionCity_House2", 4, 5);
    g.party[0] = Mon::new(&g.pokedex, "SPEAROW", 13, &["PECK", "GROWL", "LEER"]);
    g.actor.set_facing(Direction::Up);
    field082_tap(&mut g, GbButton::A);
    field082_wait_choice(&mut g, "Elyssa's original trade offer");
    field082_tap(&mut g, GbButton::A);
    field029_drive_until(&mut g, "trade Party picker", |g| g.menu.is_some());
    pump_menu_entry(&mut g);
    field082_tap(&mut g, GbButton::A);
    field029_wait_until(&mut g, "trade completion confirmation", |g|
        matches!(g.script_overlay, Some(ScriptOverlay::Trade { stage: TradeStage::Confirmation, .. })));
    field082_tap(&mut g, GbButton::A);
    field029_scene_done(&mut g, "trade animation and thank-you script");

    let mon = g.party[0].clone();
    assert_eq!(mon.species, "FARFETCHD");
    assert_eq!(mon.nickname, "CH'DING");
    assert_eq!((mon.ot_id, mon.personality, mon.nature), (8810, 0x151943d7, 3));
    assert_eq!((mon.attack, mon.sp_atk), (27, 19));
    assert_eq!((mon.met_level, mon.met_location), (13, Some(254)));
    assert_eq!(mon.held_item.as_deref(), Some("STICK"));
    assert_eq!(mon.ability.as_deref(), Some("KEEN_EYE"));
    assert_eq!(g.flags.get("FLAG_DID_CH_DING_TRADE"), Some(true));
    assert!(g.dex_caught.iter().any(|s| s == "FARFETCHD"));

    let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
    let mut loaded = FireRedGame::new("VermilionCity_House2").unwrap();
    loaded.load_save(&saved);
    assert_eq!(loaded.party[0], mon);
    field082_tap(&mut loaded, GbButton::A);
    let text = field029_scene_done(&mut loaded, "Elyssa's already-traded branch").join(" ");
    assert!(text.contains("How is my old FARFETCH"), "{text}");
    assert_eq!(loaded.party[0], mon, "repeat dialogue must not create another recipient");
    assert_eq!(loaded.party.len(), saved.party.len());
}
