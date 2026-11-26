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
        let mon = &g.trade_mon.as_ref().unwrap().mon;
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
    let received = g.trade_mon.as_ref().unwrap().mon.clone();
    let offered = g.party.clone();
    let dex_before = g.dex_caught.clone();
    g.help.disable();
    g.script_overlay = Some(ScriptOverlay::Trade(TradeScene::new(&g, 7, 1)));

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
    assert_eq!(g.trade_mon.as_ref().map(|trade| &trade.mon), Some(&received));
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
    assert!(matches!(&g.script_overlay, Some(ScriptOverlay::Trade(scene)) if scene.now.phase == trade_scene::Phase::EndFade));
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

        let mut scene = TradeScene::new(&g, id as u16, 0);
        assert!(g.finish_in_game_trade(id as u16, 0));
        assert_eq!(g.script_strings[1], "OUTGOING", "TradeMons precedes restoring the clerk's buffers");
        scene.now = trade_scene::Moment { phase: trade_scene::Phase::WaitEndFade, age: 21 };
        assert!(scene.tick(&mut g, &InputState::new()));

        assert_eq!(*g.script_strings, [trade.nickname.clone(), species.into(), trade.nickname.clone()],
                   "trade {id}: original return buffers");
        assert!(g.notice.is_none(), "the caller's original dialogue owns the thank-you text");
    }
}

#[test]
fn ingame_trade_jynx_mail_has_original_native_identity_and_survives_save() {
    use firered_data::native_mail::{NativeMailBank, NO_MAIL};
    let mut g = game_on("CeruleanCity_House3", 2, 3);
    g.party[0] = Mon::new(&g.pokedex, "POLIWHIRL", 28, &["WATER_GUN"]);
    // A genuinely old checkpoint can lack a native bank. Receiving a known
    // original letter is a new allocation, not inference from legacy words.
    g.native_mail = None;
    let offered = g.party.clone();
    g.create_in_game_trade_mon(1, 0);
    assert_eq!(g.party, offered);
    assert!(g.native_mail.is_none(), "partner mail is staged outside the player's bank");
    assert_eq!(g.trade_mon.as_ref().unwrap().mon.mail_id, Some(0), "gLinkPartnerMail[0]");
    assert!(g.finish_in_game_trade(1, 0));

    let mon = &g.party[0];
    assert_eq!(mon.mail_id, Some(0));
    assert_ne!(mon.mail_id, Some(NO_MAIL));
    assert_eq!(mon.held_item.as_deref(), Some("FAB_MAIL"));
    assert!(mon.mail.is_none(), "new original letters do not use unresolved legacy text");
    let bank = g.native_mail.as_ref().unwrap();
    let mail = bank.slot(0).unwrap();
    // Original EC macros, not a reverse lookup of ambiguous printed words.
    assert_eq!(mail.words(), [0x0e1d, 0x1020, 0x141b, 0x2a7c, 0x0c00,
                             0x1006, 0x143f, 0x102f, 0x1029]);
    assert_eq!(&mail.sender()[..7], &[0xbe, 0xc9, 0xc8, 0xce, 0xbb, 0xbf, 0xff]);
    // GetInGameTradeMail writes the fixed OT ID high byte first, unlike GIVE.
    assert_eq!(mail.trainer_id(), &[0, 0, 0x8f, 0x78]);
    assert_eq!((mail.species(), mail.item()), (124, 131));
    assert_eq!(&bank.0[1..], &NativeMailBank::cleared().0[1..]);
    let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
    let mut loaded = FireRedGame::new("CeruleanCity_House3").unwrap();
    loaded.load_save(&saved);
    assert_eq!(loaded.party[0], g.party[0]);
    assert_eq!(loaded.native_mail, g.native_mail);
    loaded.read_held_mail(0);
    assert!(loaded.native_mail_view.is_some(), "READ must use the native record and callback");
    assert!(loaded.mail_view.is_none());
}

#[test]
fn ingame_trade_clears_sent_native_mail_and_reuses_its_slot_for_received_mail() {
    use firered_data::native_mail::{NativeMail, NativeMailBank};
    // TradeMons clears the outgoing record in full before GiveMailToMon2.
    // Every other record, including all ten PC letters, retains its raw bytes.
    for outgoing in 0..6u8 {
        for trade_id in [0, 1] {
            let mut g = game_on("CeruleanCity_House3", 2, 3);
            let requested = if trade_id == 1 { "POLIWHIRL" } else { "ABRA" };
            g.party = (0..6).map(|id| {
                let mut mon = Mon::new(&g.pokedex, requested, 28, &["TACKLE"]);
                mon.mail_id = Some(id);
                mon.held_item = Some("ORANGE_MAIL".into());
                mon
            }).collect();
            let mut bank = NativeMailBank::cleared();
            for (id, record) in bank.0.iter_mut().enumerate() {
                record.0.fill(0x40 + id as u8);
                record.set_item(121);
            }
            g.native_mail = Some(bank.clone());
            let party_before = g.party.clone();
            g.create_in_game_trade_mon(trade_id, outgoing as usize);
            assert_eq!(g.native_mail.as_ref(), Some(&bank), "creation cannot clear sent mail");
            assert!(g.finish_in_game_trade(trade_id, outgoing as usize));
            for id in 0..16 {
                if id != usize::from(outgoing) {
                    assert_eq!(g.native_mail.as_ref().unwrap().0[id], bank.0[id]);
                }
            }
            for id in 0..6 {
                if id != usize::from(outgoing) { assert_eq!(g.party[id], party_before[id]); }
            }
            let received = &g.party[usize::from(outgoing)];
            if trade_id == 0 {
                assert_eq!(g.native_mail.as_ref().unwrap().0[usize::from(outgoing)], NativeMail::cleared());
                assert_eq!(received.mail_id, Some(0xff));
            } else {
                assert_eq!(received.mail_id, Some(outgoing), "the only free slot was the sent letter");
                assert_eq!(g.native_mail.as_ref().unwrap().slot(outgoing).unwrap().trainer_id(),
                           &[0, 0, 0x8f, 0x78]);
            }
        }
    }
}

#[test]
fn ingame_trade_invalid_imported_mail_bank_cannot_lose_mons_or_resume_the_script() {
    use firered_data::native_mail::NativeMailBank;
    for case in 0..4 {
        let mut g = game_on("CeruleanCity_House3", 2, 3);
        g.party[0] = Mon::new(&g.pokedex, "POLIWHIRL", 28, &["WATER_GUN"]);
        match case {
            0 => { // A referenced record was omitted from this imported save.
                g.party[0].mail_id = Some(0);
                g.native_mail = None;
            }
            1 => { // Raw imported references outside the original sixteen slots.
                g.party[0].mail_id = Some(16);
            }
            2 => { // An impossible full bank with no outgoing letter to release.
                let mut bank = NativeMailBank::cleared();
                for mail in &mut bank.0[..6] { mail.set_item(121); }
                g.native_mail = Some(bank);
            }
            _ => {} // A nonexistent party slot.
        }
        g.create_in_game_trade_mon(1, 0);
        let offered = g.party.clone();
        let bank = g.native_mail.clone();
        let dex = g.dex_caught.clone();
        let strings = g.script_strings.clone();
        let received = g.trade_mon.as_ref().unwrap().mon.clone();
        let slot = if case == 3 { g.party.len() } else { 0 };
        g.help.disable();
        let mut scene = TradeScene::new(&g, 1, slot);
        scene.now.phase = trade_scene::Phase::Commit;
        g.script_overlay = Some(ScriptOverlay::Trade(scene));
        assert!(g.tick_script_overlay(&InputState::new()));
        assert!(matches!(&g.script_overlay, Some(ScriptOverlay::Trade(scene)) if scene.now.phase == trade_scene::Phase::Commit));
        assert_eq!(g.party, offered);
        assert_eq!(g.native_mail, bank);
        assert_eq!(g.dex_caught, dex);
        assert_eq!(g.script_strings, strings);
        assert_eq!(g.trade_mon.as_ref().unwrap().mon, received);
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
        matches!(&g.script_overlay, Some(ScriptOverlay::Trade(scene)) if scene.now.phase == trade_scene::Phase::Confirmation));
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

#[test]
fn ingame_trade_entry_runs_field_fade_init_states_and_state_start_before_slide() {
    let mut g = game_on("VermilionCity_House2", 4, 5);
    g.party[0] = Mon::new(&g.pokedex, "SPEAROW", 13, &["PECK"]);
    g.party[0].nickname = "SPEARY".into();
    g.vars.set("VAR_0x8004", 3);
    g.vars.set("VAR_0x8005", 0);
    g.create_in_game_trade_mon(3, 0);
    for (i, s) in ["BEFORE0", "BEFORE1", "BEFORE2"].into_iter().enumerate() {
        g.script_strings[i] = s.into();
    }
    g.begin_in_game_trade(3, 0);
    assert!(g.trade_entry_field_coeffs().is_some());
    assert!(g.native_field_tasks.pool.slots.iter().any(|t| t.active && t.function == crate::field_tasks::Function::InGameTrade));

    // 22 active PaletteFade::begin(0, 0, 16) ticks + 1 destroy check in Task_InGameTrade = 23 VBlanks:
    for step in 0..23 {
        g.update(&InputState::new());
        if step < 22 {
            assert!(g.trade_entry_field_coeffs().is_some(), "fade step {step}");
        }
    }
    assert!(g.trade_entry_field_coeffs().is_none());
    assert!(g.trade_entry_owns_callback());
    assert!(!g.native_field_tasks.pool.slots.iter().any(|t| t.active && t.function == crate::field_tasks::Function::InGameTrade));
    assert_eq!(g.script_strings[0], "BEFORE0", "TradeBufferOTnameAndNicknames has not run before state 11");

    // CB2_InitInGameTrade: state 0 (1 callback + 2 VBlank decompression holds = 3 VBlanks)
    // + states 5..=12 (8 VBlanks) = 11 VBlanks total.
    let frames_before_init = g.play_frames;
    for step in 0..11 {
        g.update(&InputState::new());
        if step == 9 {
            // State 11 just ran TradeBufferOTnameAndNicknames.
            assert_eq!(*g.script_strings, ["ELYSSA", "SPEARY", "CH'DING"].map(str::to_owned));
        }
    }
    // Two VBlanks during state 0 decompression did not advance AgbMain's play_frames.
    assert_eq!(g.play_frames - frames_before_init, 9);
    assert!(g.trade_entry_owns_callback(), "STATE_START remains before Slide");

    // CB2_InGameTrade STATE_START -> queues MUS_EVOLUTION and transitions to Phase::Slide.
    g.update(&InputState::new());
    assert!(matches!(&g.script_overlay, Some(ScriptOverlay::Trade(scene)) if scene.now.phase == trade_scene::Phase::Slide && scene.now.age == 0));
    assert_eq!(g.sfx.current_bgm(), Some(firered_data::sfx::MUS_EVOLUTION));
}
