    use super::*;
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/recreation-navel-rock/drafts/field-root-remaining-courses-001/held_observers.rs"));
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/recreation-navel-rock/drafts/field-root-phase-courses-001/movement_test_support.rs"));

    mod navel_rock_original_event {
        include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/recreation-navel-rock/drafts/field-root-movement-observers-001/game_hooh_seen_revision004.rs"));
    }
    mod strength_cb1_original {
        include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/recreation-navel-rock/drafts/field-root-remaining-courses-001/game_strength_cb1_002.rs"));
    }
    mod continue_elevation_original {
        include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/recreation-navel-rock/tests/game_continue_elevation_002.rs"));
    }
    mod native_sendout_actual {
        include!("../../../../../../assets/recreation-navel-rock/drafts/sendout-root-compile-fix-001/game_original_tests.rs");
    }
    mod native_intro_go_actual {
        include!("../../../../../../assets/recreation-navel-rock/drafts/battle-sendout-go-native-next-001/go_game_original_tests.rs");
    }
    mod roamer_capture_original {
        include!("../../../../../../assets/recreation-navel-rock/tests/game_roamer_capture_001.rs");
    }
    mod roamer_outcome_retail_original {
        include!("../../../../../../assets/recreation-navel-rock/tests/game_roamer_outcome_retail_001.rs");
    }

    mod renewable_native_original {
        include!("../../../../../../assets/recreation-navel-rock/tests/renewable_game_original_001.rs");
    }

    // The shared stream advances in VBlank even when an effect is waiting.
    // These field-task assertions count additional business draws, while
    // retaining the real VBlank evolution of the stream under test.
    fn rng_clock_checkpoint(g: &FireRedGame) -> (u64, u32) {
        (g.rng.calls(), g.sfx.frame())
    }
    fn rng_action_draws(g: &FireRedGame, before: (u64, u32)) -> u64 {
        g.rng.calls() - before.0 - u64::from(g.sfx.frame().wrapping_sub(before.1))
    }

    #[test]
    fn user_report_pallet_stair_round_trip_without_walking_away() {
        let mut g = game_on("PalletTown_PlayersHouse_1F", 10, 2);
        climb_current_stair(&mut g);
        pump_warp(&mut g);
        assert_eq!(g.map.name(), "PalletTown_PlayersHouse_2F");
        assert_eq!(g.actor.tile(), (10, 2));
        let button = match g.map.behavior_at(10, 2) {
            MB_UP_RIGHT_STAIR_WARP | MB_DOWN_RIGHT_STAIR_WARP => GbButton::Right,
            MB_UP_LEFT_STAIR_WARP | MB_DOWN_LEFT_STAIR_WARP => GbButton::Left,
            b => panic!("arrival stair behavior {b:#x}"),
        };
        step(&mut g, button, 40);
        pump_warp(&mut g);
        assert_eq!(g.map.name(), "PalletTown_PlayersHouse_1F", "{}", g.debug_state());
        assert_eq!(g.actor.tile(), (10, 2));
    }

    #[test]
    fn user_report_pallet_exit_finishes_one_tile_below_door() {
        let mut g = game_on("PalletTown_PlayersHouse_1F", 4, 7);
        step(&mut g, GbButton::Down, 16);
        pump_warp(&mut g);
        assert_eq!(g.map.name(), "PalletTown");
        let door = g.events.warps.iter().find(|w| w.dest_map_name.as_deref() == Some("PalletTown_PlayersHouse_1F")).unwrap();
        assert_eq!(g.actor.tile(), (door.x, door.y + 1));
        assert!(!g.actor.is_moving());
    }

    #[test]
    fn intro_confirmation_menu_waits_for_eos_timer_and_creation_callback() {
        for (speed, gap) in [(0, 34), (1, 30), (2, 27)] {
            let mut scene = IntroScene::new(); let n = IntroScene::page_texts().len();
            scene.page = n; scene.revealed = usize::MAX;
            let (mut player, mut rival) = ("RED".into(), String::new());
            let mut rng = EncounterRng::new(0);
            for frame in 1..=gap {
                let mut input = InputState::new(); input.begin_frame();
                if frame == gap { input.press(GbButton::A); }
                scene.update(&input, speed, &mut crate::sfx::SfxBus::default(), &mut player, &mut rival, &mut rng);
                assert_eq!(scene.page, n, "early A cannot confirm on frame {frame}");
                assert_eq!(scene.name_confirm_open, frame == gap);
            }
            let mut input = InputState::new(); input.begin_frame(); input.press(GbButton::A);
            scene.update(&input, speed, &mut crate::sfx::SfxBus::default(), &mut player, &mut rival, &mut rng);
            assert_eq!(scene.page, n, "the following callback accepts YES without skipping its fade");
            assert_eq!(scene.player_rival_transition, Some(0));
        }
    }

    #[test]
    fn intro_oak_speech_pages_accelerate_glyphs_and_wait_for_a_new_paragraph_press() {
        for button in [GbButton::A, GbButton::B] {
            for page in [IntroScene::oak_speech_start(), IntroScene::oak_speech_start() + 4, IntroScene::page_texts().len() + 1] {
                let mut scene = IntroScene::new(); scene.page = page; scene.revealed = 1;
                let (mut player, mut rival) = ("LEAF".into(), "GREEN".into()); let mut rng = EncounterRng::new(0);
                let mut input = InputState::new(); input.begin_frame(); input.press(button);
                scene.update(&input, 1, &mut crate::sfx::SfxBus::default(), &mut player, &mut rival, &mut rng);
                assert_eq!(scene.revealed, 1, "new key clears the pending delay, not the paragraph");
                for _ in 0..4 {
                    input.begin_frame(); let before = scene.revealed;
                    scene.update(&input, 1, &mut crate::sfx::SfxBus::default(), &mut player, &mut rival, &mut rng);
                    assert_eq!(scene.revealed, before + 1);
                }
                for _ in 0..200 {
                    input.begin_frame();
                    scene.update(&input, 1, &mut crate::sfx::SfxBus::default(), &mut player, &mut rival, &mut rng);
                }
                assert_eq!(scene.page, page, "holding cannot turn a completed paragraph");
                assert_eq!(scene.sub, 0);
                if page == IntroScene::page_texts().len() + 1 {
                    input.begin_frame(); input.release(button);
                    scene.update(&input, 1, &mut crate::sfx::SfxBus::default(), &mut player, &mut rival, &mut rng);
                    input.begin_frame(); input.press(GbButton::A);
                    scene.update(&input, 1, &mut crate::sfx::SfxBus::default(), &mut player, &mut rival, &mut rng);
                    for _ in 0..3 {
                        input.begin_frame();
                        scene.update(&input, 1, &mut crate::sfx::SfxBus::default(), &mut player, &mut rival, &mut rng);
                    }
                    assert_eq!(scene.sub, 1, "a fresh A resumes the grandson's next paragraph");
                    assert!(scene.printer_sped_up, "same text printer retains acceleration across paragraphs");
                }
            }
        }
    }

    #[test]
    fn intro_confirmation_held_ab_accelerates_glyphs_without_skipping_or_answering() {
        for button in [GbButton::A, GbButton::B] {
            let mut scene = IntroScene::new(); scene.page = IntroScene::page_texts().len();
            scene.revealed = 1;
            let (mut player, mut rival) = ("RED".into(), String::new()); let mut rng = EncounterRng::new(0);
            let mut input = InputState::new(); input.begin_frame(); input.press(button);
            scene.update(&input, 1, &mut crate::sfx::SfxBus::default(), &mut player, &mut rival, &mut rng);
            assert_eq!(scene.revealed, 1, "initial A/B clears the delay rather than skipping the paragraph");
            assert!(scene.printer_sped_up);
            for _ in 0..4 {
                input.begin_frame(); let before = scene.revealed;
                scene.update(&input, 1, &mut crate::sfx::SfxBus::default(), &mut player, &mut rival, &mut rng);
                assert_eq!(scene.revealed, before + 1, "held A/B prints one glyph each callback");
            }
            scene.revealed = usize::MAX;
            for frame in 1..=27 {
                input.begin_frame();
                scene.update(&input, 1, &mut crate::sfx::SfxBus::default(), &mut player, &mut rival, &mut rng);
                assert_eq!(scene.name_confirm_open, frame == 27);
            }
            input.begin_frame();
            scene.update(&input, 1, &mut crate::sfx::SfxBus::default(), &mut player, &mut rival, &mut rng);
            assert_eq!(scene.page, IntroScene::page_texts().len(), "held key cannot answer the new menu");
        }
    }

    #[test]
    fn intro_default_names_use_original_tables_one_draw_and_preserve_empty_input() {
        let oracle: Vec<Vec<String>> = serde_json::from_str(include_str!(
            "../../../../../../assets/recreation-intro-default-names/original_names.json")).unwrap();
        for female in [false, true] {
            let mut selected = std::collections::BTreeSet::new();
            for seed in 0..512 {
                let mut scene = IntroScene::new(); scene.player_female = female;
                let mut rng = EncounterRng::new(seed);
                let expected_state = rng.state().wrapping_mul(0x41C64E6D).wrapping_add(0x6073);
                let mut player = String::new();
                scene.begin_player_naming(&mut player, &mut rng);
                assert_eq!(rng.state(), expected_state);
                assert_eq!(rng.calls(), 1);
                assert_eq!(player, oracle[usize::from(female)][((expected_state >> 16) % 19) as usize]);
                selected.insert(player.clone());
                let entry = scene.name_entry.as_mut().unwrap();
                assert!(entry.name.is_empty(), "random destination is not prefilled into the keyboard");
                entry.name = "   ".into(); entry.x = entry.column_count(); entry.y = BUTTON_OK;
                let mut input = InputState::new(); input.begin_frame(); input.press(GbButton::A);
                let expected_name = player.clone(); let mut rival = String::new();
                scene.update(&input, 2, &mut crate::sfx::SfxBus::default(), &mut player, &mut rival, &mut rng);
                assert_eq!(player, expected_name, "all-space input retains the preselected destination");
                assert_eq!(rng.calls(), 1, "confirmation does not draw again");
                for _ in 0..100 {
                    scene.update(&InputState::default(), 2, &mut crate::sfx::SfxBus::default(), &mut player, &mut rival, &mut rng);
                    if scene.naming_transition.is_none() { break; }
                }
                assert!(scene.name_entry.is_none());
                scene.page = IntroScene::page_texts().len(); scene.revealed = usize::MAX; scene.name_confirm_wait = 0; scene.name_confirm_open = true;
                input.begin_frame(); input.release(GbButton::A); input.press(GbButton::B);
                scene.update(&input, 2, &mut crate::sfx::SfxBus::default(), &mut player, &mut rival, &mut rng);
                assert_eq!(rng.calls(), 1, "NO waits for the fade before drawing another default");
                for _ in 0..100 {
                    scene.update(&InputState::default(), 2, &mut crate::sfx::SfxBus::default(), &mut player, &mut rival, &mut rng);
                    if scene.name_entry.is_some() { break; }
                }
                assert_eq!(rng.calls(), 2, "DoNamingScreen performs one fresh default-name draw");
                assert!(scene.name_entry.is_some());
            }
            assert_eq!(selected.len(), 19);
        }
    }

    #[test]
    fn oak_name_confirmation_retries_and_rival_presets_follow_original() {
        fn tick(scene: &mut IntroScene, key: Option<GbButton>, player: &mut String, rival: &mut String) {
            let mut input = InputState::new();
            input.begin_frame();
            if let Some(key) = key { input.press(key); }
            scene.update(&input, 2, &mut crate::sfx::SfxBus::default(), player, rival, &mut EncounterRng::new(0));
        }
        fn finish_entry_fade(scene: &mut IntroScene, player: &mut String, rival: &mut String) {
            for _ in 0..120 {
                tick(scene, None, player, rival);
                if scene.naming_transition.is_none() { return; }
            }
            panic!("naming loader did not release input");
        }
        let n = IntroScene::page_texts().len();
        let (mut player, mut rival) = ("LEAF".into(), String::new());
        let mut scene = IntroScene::new();
        scene.page = n;
        scene.player_female = true;
        scene.revealed = usize::MAX;
        tick(&mut scene, Some(GbButton::A), &mut player, &mut rival);
        assert!(!scene.name_confirm_open, "EOS callback does not create a menu");
        for remaining in (0..25).rev() {
            tick(&mut scene, Some(GbButton::A), &mut player, &mut rival);
            assert_eq!(scene.page, n, "early A cannot bypass the confirmation delay");
            assert_eq!(scene.name_confirm_wait, remaining);
        }
        tick(&mut scene, Some(GbButton::A), &mut player, &mut rival);
        assert!(scene.name_confirm_open);
        assert_eq!(scene.page, n, "menu creation cannot also accept its A press");
        tick(&mut scene, Some(GbButton::Down), &mut player, &mut rival);
        tick(&mut scene, Some(GbButton::Down), &mut player, &mut rival);
        assert_eq!(scene.name_confirm_cursor, 1, "confirmation does not wrap");
        tick(&mut scene, Some(GbButton::A), &mut player, &mut rival);
        assert!(scene.name_entry.is_none(), "NO first fades the introduction");
        finish_entry_fade(&mut scene, &mut player, &mut rival);
        assert!(scene.name_entry.as_ref().is_some_and(|e| e.player_female && !e.is_rival()));
        scene.name_entry = None;
        scene.page = n;
        scene.revealed = usize::MAX;
        scene.name_confirm_cursor = 0; scene.name_confirm_open = true;
        tick(&mut scene, Some(GbButton::B), &mut player, &mut rival);
        finish_entry_fade(&mut scene, &mut player, &mut rival);
        assert!(scene.name_entry.is_some(), "B also means NO");
        scene.name_entry = None;
        scene.revealed = usize::MAX;
        scene.name_confirm_open = true;
        tick(&mut scene, Some(GbButton::A), &mut player, &mut rival);
        assert_eq!(scene.page, n, "YES starts the portrait transition");
        for _ in 0..117 { tick(&mut scene, None, &mut player, &mut rival); }
        assert_eq!(scene.page, n + 1);
        scene.sub = 2;
        scene.revealed = usize::MAX;
        for _ in 0..30 {
            tick(&mut scene, None, &mut player, &mut rival);
            assert!(scene.rival_choices.is_none());
        }
        assert_eq!(scene.rival_shift, 60);
        tick(&mut scene, None, &mut player, &mut rival);
        assert_eq!(scene.rival_choices, Some(0));
        tick(&mut scene, Some(GbButton::B), &mut player, &mut rival);
        assert_eq!(scene.rival_choices, Some(0), "B cannot dismiss rival presets");
        tick(&mut scene, Some(GbButton::Up), &mut player, &mut rival);
        assert_eq!(scene.rival_choices, Some(4), "five-row menu wraps");
        tick(&mut scene, Some(GbButton::A), &mut player, &mut rival);
        assert_eq!(rival, "TORU");
        assert_eq!(scene.page, n + 2);
        scene.revealed = usize::MAX;
        scene.name_confirm_wait = 0; scene.name_confirm_open = true;
        tick(&mut scene, Some(GbButton::B), &mut player, &mut rival);
        assert_eq!(scene.rival_choices, Some(0));
        assert_eq!(scene.current_text(&IntroScene::page_texts(), &player, &rival).unwrap(), "Your rival's name, what was it now?$");
        scene.revealed = usize::MAX;
        tick(&mut scene, Some(GbButton::A), &mut player, &mut rival);
        finish_entry_fade(&mut scene, &mut player, &mut rival);
        assert!(scene.name_entry.as_ref().is_some_and(NameEntry::is_rival));
        assert_eq!(rival, "GREEN", "NEW NAME resets the original rival default destination");
        assert!(scene.name_entry.as_ref().unwrap().name.is_empty());
        scene.name_entry = None;
        scene.page = n + 2;
        scene.revealed = usize::MAX;
        scene.name_confirm_cursor = 0;
        tick(&mut scene, Some(GbButton::A), &mut player, &mut rival);
        assert_eq!(scene.page, n + 3);
        let text = scene.current_text(&IntroScene::page_texts(), &player, &rival).unwrap();
        assert!(text.contains("His name is GREEN!"));
        assert!(!text.contains("legend"), "sendoff is a separate player portrait stage");
    }

    #[test]
    fn naming_avatars_remain_visible_through_entire_walk_cycle() {
        for mut entry in [NameEntry::new_player(false), NameEntry::new_player(true), NameEntry::new(true)] {
            let mut poses = std::collections::BTreeSet::new();
            for frame in 0..81 {
                entry.frames = frame;
                let pose: Vec<_> = (0..32).flat_map(|y| (0..16).map(move |x| (x,y)))
                    .map(|(x,y)| { let p = entry.naming_avatar_pixel(x,y); [p.r,p.g,p.b,p.a] }).collect();
                assert!(pose.iter().filter(|p| p[3] != 0).count() > 100, "avatar vanished at {frame}");
                poses.insert(pose);
            }
            assert_eq!(poses.len(), 3, "walk cycle has standing and two stepping poses");
        }
    }

    #[test]
    fn user_report_female_naming_and_grandson_pages_are_visible() {
        let mut intro = IntroScene::new();
        let n = IntroScene::page_texts().len();
        intro.page = n;
        intro.player_female = true;
        let mut entry = NameEntry::new_player(true);
        assert_eq!(entry.default_name(), "LEAF");
        let male = NameEntry::new_player(false);
        assert!((0..32).any(|y| (0..16).any(|x|
            entry.naming_avatar().pixel(0, x, y) != male.naming_avatar().pixel(0, x, y))));
        entry.name = "LEAF".into();
        entry.x = entry.column_count(); entry.y = BUTTON_OK;
        intro.name_entry = Some(entry);
        let mut input = InputState::new(); input.begin_frame(); input.press(GbButton::A);
        let (mut player, mut rival) = (String::new(), String::new());
        intro.update(&input, 2, &mut crate::sfx::SfxBus::default(), &mut player, &mut rival, &mut EncounterRng::new(0));
        assert_eq!(player, "LEAF");
        assert_eq!(intro.page, n, "name confirmation comes before the grandson");
        let mut seen = Vec::new();
        for _ in 0..400 {
            let text = intro.current_text(&IntroScene::page_texts(), &player, &rival).unwrap();
            if seen.last() != Some(&text) { seen.push(text); }
            input.begin_frame(); input.release(GbButton::A);
            intro.update(&input, 2, &mut crate::sfx::SfxBus::default(), &mut player, &mut rival, &mut EncounterRng::new(0));
            input.begin_frame(); input.press(GbButton::A);
            intro.update(&input, 2, &mut crate::sfx::SfxBus::default(), &mut player, &mut rival, &mut EncounterRng::new(0));
            if intro.name_entry.as_ref().is_some_and(NameEntry::is_rival) { break; }
        }
        assert!(seen.iter().any(|t| t.contains("This is my grandson")));
        assert!(intro.name_entry.as_ref().is_some_and(NameEntry::is_rival));
    }

    pub(super) fn game_on(map: &str, x: i32, y: i32) -> FireRedGame {
        let mut g = FireRedGame::new(map).unwrap();
        // Skip the new-game intros (Oak speech + naming + pika pages) unless a
        // test drives them explicitly — most tests exercise the overworld.
        g.story_flags.push("oak_intro_seen".into());
        g.story_flags.push("pika_intro_seen".into());
        g.story_flags.push("starter_chosen".into());
        g.player_name = "RED".into();
        g.rival_name = "BLUE".into();
        // Match the native starter unlock in these post-starter fixtures.
        g.set_flag("FLAG_SYS_POKEMON_GET");
        // The overworld tests play post-starter: give the standard lead
        // (CHARMANDER Lv5, decomp givemon for the starter scene).
        let dex = firered_data::Pokedex::load();
        g.party.push(firered_data::Mon::new(&dex, "CHARMANDER", 5, &["SCRATCH", "GROWL"]));
        g.bag = firered_data::Bag::starter();
        g.teleport(x, y);
        g
    }

    #[test]
    fn wide_biker_frames_render_complete_and_centered() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route16", 10, 10);
        let sheet = SpriteSheet::native_npc("biker").unwrap();
        assert_eq!(sheet.frame_size(), (32, 32));
        assert_eq!(sheet.frames(), 10);
        let raw = include_bytes!("../../../../../assets/sprites/biker.bin");
        let background = Rgba::rgb(1, 2, 3);
        // All native poses, both facing transforms, and camera offsets. The
        // expected pixels come directly from the unsliced 320px source strip.
        for frame in 0..10 {
            for flip in [false, true] {
                let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), background);
                g.draw_actor(&mut fb, &sheet, frame, flip, 96.0, 80.0, 16, 8);
                for y in 0..160 {
                    for x in 0..240 {
                        let expected = if (72..104).contains(&x) && (56..88).contains(&y) {
                            let fx = if flip { 31 - (x - 72) } else { x - 72 };
                            let offset = ((y - 56) * 320 + frame * 32 + fx) * 4;
                            if raw[offset + 3] == 0 { background }
                            else { Rgba::rgb(raw[offset], raw[offset + 1], raw[offset + 2]) }
                        } else { background };
                        let got = fb.get_pixel(x as u32, y as u32).unwrap();
                        assert_eq!((got.r, got.g, got.b), (expected.r, expected.g, expected.b),
                            "frame {frame}, flip {flip}, pixel {x},{y}");
                    }
                }
            }
        }
        assert_eq!(SpriteSheet::native_npc("woman_1").unwrap().frame_size(), (16, 32));
        if let Ok(path) = std::env::var("FIRERED_BIKER_CAPTURE") {
            let npc = g.npcs.iter().find(|n| n.sprite_name == "biker").unwrap();
            g.teleport(npc.px as i32 / MT, npc.py as i32 / MT + 2);
            let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), background);
            g.draw(&mut fb);
            fb.save_png(std::path::Path::new(&path)).unwrap();
        }

    }

    #[test]
    fn field_summary_owns_select_before_registered_target_item_dispatch() {
        let mut g = game_on("Route1", 12, 6);
        g.party[0].hp = 1;
        g.bag.slots.push(("POTION".into(), 1));
        g.registered_item = Some("POTION".into());
        let before_party = serde_json::to_value(&g.party).unwrap();
        let before_bag = g.bag.slots.clone();
        let mut menu = crate::battle::StartMenu::new(2, true);
        menu.state = crate::battle::MenuState::MonMenu;
        g.menu = Some(menu);
        let mut input = InputState::new(); input.press(GbButton::A);
        g.update(&input);
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..200 {
            let menu = g.menu.as_ref().unwrap();
            if let Some(flow) = menu.field_summary_flow { seen.insert(flow.name()); }
            else { break; }
            let mut input = InputState::new(); input.press(GbButton::Select);
            g.update(&input);
            assert!(g.menu.as_ref().unwrap().party_pick.is_none(), "registered target item must not replace the active menu");
        }
        let menu = g.menu.as_ref().unwrap();
        assert!(menu.field_summary_flow.is_none());
        assert_eq!(menu.state, crate::battle::MenuState::Summary);
        assert_eq!(seen, ["party_to_summary", "summary_loading", "summary_enter"].into_iter().collect());
        assert_eq!(serde_json::to_value(&g.party).unwrap(), before_party);
        assert_eq!(g.bag.slots, before_bag);
        // Even idle SUMMARY owns SELECT, including the no-registration OSD path.
        g.registered_item = None;
        let debug = g.show_debug;
        let mut input = InputState::new(); input.press(GbButton::Select);
        g.update(&input);
        assert_eq!(g.show_debug, debug);
        assert_eq!(g.menu.as_ref().unwrap().state, crate::battle::MenuState::Summary);
    }

    #[test]
    fn summary_shiny_party_member_reaches_field_menu_portrait_and_star() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route1",12,6);
        g.party[0] = firered_data::Mon::new(&g.pokedex,"SPINDA",40,&["TACKLE"]);
        g.party[0].apply_personality(0x12345678,&g.pokedex); g.party[0].shiny = true;
        press(&mut g,GbButton::Start);
        { let m = g.menu.as_mut().unwrap(); m.state = crate::battle::MenuState::Summary;
          m.party_cursor = 0; m.summary_page = crate::summary::Page::Info; }
        let mut fb = FrameBuffer::new(RenderConfig::new(GBA_SCREEN_WIDTH,GBA_SCREEN_HEIGHT),Rgba::BLACK);
        g.draw(&mut fb);
        assert_eq!(fb.get_pixel(105,36),Some(Rgba::rgb(255,214,82)));
        let icons = firered_data::IconDb::shared();
        let normal = icons.front_for("SPINDA",0x12345678).unwrap();
        let mut spots = 0;
        for y in 0..64usize { for x in 0..64usize {
            let i=(y*64+x)*4;
            if normal[i..i+4] == [222,139,74,255] {
                // SPINDA has gSpeciesInfo.noFlip = TRUE.
                let p=((y+33)*240+28+x)*4;
                assert_eq!(&fb.data[p..p+4],&[180,197,90,255]); spots += 1;
            }
        } }
        assert!(spots > 20);
        g.party[0].shiny = false; g.draw(&mut fb);
        assert_ne!(fb.get_pixel(105,36),Some(Rgba::rgb(255,214,82)));
    }

    #[test]
    fn dex_personality_first_seen_first_caught_and_save_are_preserved() {
        let mut g = game_on("Route1",10,3);
        for species in ["UNOWN","SPINDA"] {
            g.dex_see_with_personality(species,1);
            g.dex_see_with_personality(species,2);
            assert_eq!(g.dex_personalities.get(species),1);
            g.dex_catch_with_personality(species,3);
            assert_eq!(g.dex_personalities.get(species),3);
            g.dex_catch_with_personality(species,0);
            assert_eq!(g.dex_personalities.get(species),3);
        }
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut restored = game_on("Route1",10,3); restored.load_save(&saved);
        assert_eq!(restored.dex_personalities,g.dex_personalities);
        let mut legacy: serde_json::Value = serde_json::from_str(&saved.to_json()).unwrap();
        legacy.as_object_mut().unwrap().remove("dex_personalities");
        let old = SaveState::from_json(&legacy.to_string()).unwrap();
        assert_eq!(old.dex_personalities,firered_data::save::DexPersonalities::default());
    }

    #[test]
    fn dex_personality_unown_detail_uses_saved_letter_pixels() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route1",12,6);
        g.set_flag("FLAG_SYS_POKEDEX_GET");
        g.dex_catch_with_personality("UNOWN",1);
        g.national_dex_magic = 0xB9;
        g.vars.set("VAR_NATIONAL_DEX", 0x6258);
        g.set_flag("FLAG_SYS_NATIONAL_DEX");
        dex_ui_open(&mut g);
        dex_ui_numerical_detail(&mut g, "UNOWN");
        let mut fb = FrameBuffer::new(RenderConfig::new(GBA_SCREEN_WIDTH,GBA_SCREEN_HEIGHT),Rgba::rgb(0,0,0));
        g.draw(&mut fb);
        let b = firered_data::icons::IconDb::unown_front(1).unwrap();
        let a = firered_data::icons::IconDb::unown_front(0).unwrap();
        // Original indexed palette is RGB555. The older RGBA cache contains
        // 29 grey pixels at164; the source5-bit20 expands to165 on PLTT.
        let expand5 = |v: u8| ((v >> 3) << 3) | (v >> 5);
        let mut differing = 0;
        for y in 0..64usize { for x in 0..64usize {
            let i = (y*64+x)*4;
            if b[i+3] != 0 {
                let p = ((y+24)*GBA_SCREEN_WIDTH as usize+x+152)*4;
                assert_eq!(&fb.data[p..p+4], &[expand5(b[i]), expand5(b[i+1]), expand5(b[i+2]), b[i+3]]);
                if &a[i..i+4] != &b[i..i+4] { differing += 1; }
            }
        } }
        assert!(differing > 20,"must distinguish B from default A");
    }

    #[test]
    fn dex_personality_catch_registration_uses_caught_letter_before_field_return() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route1",12,6);
        g.dex_see_with_personality("UNOWN",0);
        let mut b = crate::battle::Battle::new(&g.pokedex,g.party.clone(),"UNOWN",40,0);
        b.enemy.apply_personality(1,&g.pokedex);
        b.caught = Some(b.enemy.clone()); b.caught_new_dex = true;
        b.dex_info = crate::battle::DexInfo::for_species("UNOWN");
        b.dex_info.as_mut().unwrap().screen.t = 200;
        g.battle = Some(b);
        let mut fb = FrameBuffer::new(RenderConfig::new(GBA_SCREEN_WIDTH,GBA_SCREEN_HEIGHT),Rgba::rgb(0,0,0));
        g.draw(&mut fb);
        let art = firered_data::icons::IconDb::unown_front(1).unwrap();
        for y in 0..64usize { for x in 0..64usize {
            let i = (y*64+x)*4;
            if art[i+3] != 0 {
                let p = ((y+24)*GBA_SCREEN_WIDTH as usize+x+152)*4;
                assert_eq!(&fb.data[p..p+4],&art[i..i+4]);
            }
        } }
        // Registration supplies full caught data even though the field's
        // caught list is only reconciled after the battle ends.
        let entries = firered_data::DexEntries::load();
        let mut expected = FrameBuffer::new(RenderConfig::new(GBA_SCREEN_WIDTH,GBA_SCREEN_HEIGHT),Rgba::rgb(0,0,0));
        crate::battle::draw_dex_mon_page(&mut expected,"UNOWN",201,true,entries.get("UNOWN"),
            g.footprints.get("UNOWN"),Some(art),"RUINS POKéMON",true);
        for y in 48..88usize { for x in 16..120usize {
            let p = (y*GBA_SCREEN_WIDTH as usize+x)*4;
            assert_eq!(&fb.data[p..p+4],&expected.data[p..p+4],"caught metadata at {x},{y}");
        } }
    }

    #[test]
    fn native_wild_creation_setwildbattle_creates_before_battle_setup() {
        const LABEL: &str = "PowerPlant_EventScript_Electrode1";
        let mut g = game_on("PowerPlant", 30, 39);
        let script = firered_data::object_scripts::get(LABEL).unwrap();
        let pc = script.stmts[LABEL].iter().position(|s| s.cmd == "setwildbattle").unwrap();
        let mut run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: LABEL.into(), owner: None, frames: vec![(LABEL.into(), pc)],
            last_trainer: None, text_pointer: None, wait: ScriptWait::None, delay: 0,
        };
        g.rng = firered_data::encounters::EncounterRng::new(0x12345678);
        g.step_script(&mut run);
        let created = g.prepared_enemy_mon.as_ref().expect("setwildbattle builds now").clone();
        assert_eq!((created.species.as_str(), created.level), ("ELECTRODE", 34));
        assert_eq!(created.personality, 0x80a16e37);
        assert_eq!(created.ivs, [6, 3, 22, 0, 30, 0]);
        assert!(!created.modern_fateful_encounter);
        assert_eq!(g.rng.calls(), 4);
        let state = g.rng.state();
        g.start_wild_battle("ELECTRODE", 34);
        let enemy = &g.battle.as_ref().unwrap().enemy;
        assert_eq!(enemy.personality, created.personality);
        assert_eq!(enemy.moves, created.moves);
        assert_eq!(enemy.ivs, created.ivs);
        assert_eq!((g.rng.calls(), g.rng.state()), (4, state));
    }

    #[test]
    fn native_wild_creation_draws_nature_pid_then_packed_ivs() {
        let mut g = game_on("Route1", 12, 6);
        g.rng = firered_data::encounters::EncounterRng::new(0x12345678);
        g.start_wild_battle("RATTATA", 5);
        let mon = &g.battle.as_ref().unwrap().enemy;
        // Independent LCG replay of GenerateWildMon/CreateMonWithNature/
        // CreateBoxMon, including rejected PID candidates.
        assert_eq!(mon.personality, 0x1644bec8);
        assert_eq!(mon.ivs, [26, 3, 15, 29, 20, 16]);
        assert_eq!(g.rng.calls(), 107);
        assert_eq!(g.rng.state(), 0xc29d1e4a);
    }

    #[test]
    fn native_wild_creation_keeps_precreated_event_mon_without_rng_draws() {
        let mut g = game_on("BirthIsland_Exterior", 10, 10);
        let mut mon = firered_data::Mon::new_with_ivs(
            &g.pokedex, "DEOXYS", 30, &["PSYCHIC", "TELEPORT"], [1, 2, 3, 4, 5, 6],
        );
        mon.apply_personality(0x12345678, &g.pokedex);
        mon.ot_id = 0xdeadbeef;
        mon.modern_fateful_encounter = true;
        mon.held_item = Some("SITRUS_BERRY".into());
        let expected = mon.clone();
        g.prepared_enemy_mon = Some(mon);
        let calls = g.rng.calls();
        let state = g.rng.state();
        g.start_wild_battle("DEOXYS", 30);
        let actual = &g.battle.as_ref().unwrap().enemy;
        assert_eq!(actual.personality, expected.personality);
        assert_eq!(actual.ivs, expected.ivs);
        assert_eq!(actual.moves, expected.moves);
        assert_eq!(actual.ot_id, expected.ot_id);
        assert_eq!(actual.shiny, expected.shiny);
        assert_eq!(actual.held_item, expected.held_item);
        assert!(actual.modern_fateful_encounter);
        assert_eq!((g.rng.calls(), g.rng.state()), (calls, state));
    }

    #[test]
    fn capture_dex_snapshot_is_wired_for_wild_safari_and_unown() {
        for (map,species,safari) in [("Route1","DITTO",false),
            ("SafariZone_Center","RHYHORN",true),
            ("SevenIsland_TanobyRuins_MoneanChamber","UNOWN",false)] {
            let mut g = game_on(map,10,3);
            g.dex_caught = vec!["DITTO".into(),"MAGIKARP".into()];
            // Valid FLAG_GET_CAUGHT requires matching Seen mirrors.
            g.dex_seen = g.dex_caught.clone();
            g.safari_active = safari;
            g.start_wild_battle(species,40);
            if species == "UNOWN" {
                assert_eq!(g.dex_personalities.unown,0,"Seen is not written at encounter allocation");
            }
            march_to_menu(&mut g); // native opening's Seen write and capture snapshot refresh
            let b = g.battle.as_ref().unwrap();
            assert_eq!(b.caught_species,vec!["DITTO".to_string(),"MAGIKARP".to_string()]);
            assert_eq!(b.caught_new_dex,species != "DITTO");
            if species == "UNOWN" { assert_eq!(g.dex_personalities.unown,b.enemy.personality); }
            g.dex_caught.clear();
            assert_eq!(g.battle.as_ref().unwrap().caught_species.len(),2);
        }
    }

    #[test]
    fn icefall_thin_ice_cracks_then_falls_by_normal_walking() {
        let mut g = game_on("FourIsland_IcefallCave_1F", 8, 4);
        g.party.clear(); // no incidental encounters during the field puzzle
        let mut input = InputState::new();
        g.update(&input); // callback state 0 snapshots the standing tile
        assert!(g.ice_step.is_some(), "OnResume installed the callback");
        assert_eq!(g.map.behavior_at(8, 3), MB_THIN_ICE);
        step(&mut g, GbButton::Up, 16);
        assert_eq!(g.actor.tile(), (8, 3));
        assert_eq!(g.map.behavior_at(8, 3), MB_CRACKED_ICE);
        assert_eq!(g.flags.get("1"), Some(true));
        assert_eq!(g.vars.get("VAR_TEMP_1"), 0);
        step(&mut g, GbButton::Down, 16);
        step(&mut g, GbButton::Up, 16);
        assert_eq!(g.map.block_at(8, 3) & 0x3FF, 0x35B);
        assert_eq!(g.vars.get("VAR_TEMP_1"), 1);
        assert!(g.script_run.is_some(), "OnFrame owns the fall scene");
        for _ in 0..30 { input.begin_frame(); g.update(&input); }
        assert_eq!(g.map.name(), "FourIsland_IcefallCave_1F", "the fall delay precedes the warp");
        assert!(g.player_script_hidden, "the movement hides the player during the fall");
        let mut arrival_phases = std::collections::BTreeSet::new();
        for _ in 0..130 {
            input.begin_frame(); g.update(&input);
            if let Some(task) = &g.fall_arrival { arrival_phases.insert(task.data[0]); }
        }
        assert_eq!(arrival_phases, [1,2,3,4,5,6].into_iter().collect(), "warphole shares the arrival task");
        assert_eq!(g.map.name(), "FourIsland_IcefallCave_B1F");
        assert_eq!(g.actor.tile(), (8, 3), "warphole preserves coordinates");
        assert!(!g.player_script_hidden);
        assert!(g.warp_anim.is_none() && g.script_run.is_none());
        assert!(!g.script_lock && !g.script_lock_all);
    }

    #[test]
    fn icefall_cracked_ice_flags_are_visit_scoped() {
        let mut g = game_on("FourIsland_IcefallCave_1F", 8, 4);
        g.flags.set("1");
        assert!(g.run_map_script_now("FourIsland_IcefallCave_1F", "on_load"));
        assert_eq!(g.map.behavior_at(8, 3), MB_CRACKED_ICE);
        assert_eq!(g.map.behavior_at(10, 5), MB_THIN_ICE);
        g.enter_map("FourIsland_IcefallCave_B1F", 8, 3);
        assert!(g.ice_step.is_none());
        g.enter_map("FourIsland_IcefallCave_1F", 8, 4);
        assert_eq!(g.flags.get("1"), Some(false));
        for &(x, y) in &ICEFALL_ICE_COORDS {
            assert_eq!(g.map.behavior_at(x, y), MB_THIN_ICE);
        }
    }

    #[test]
    fn icefall_lorelei_scene_unlocks_only_after_battle_and_departure() {
        let mut g = game_on("FourIsland_IcefallCave_Back", 12, 19);
        g.party = vec![Mon::new(&g.pokedex, "MEWTWO", 80, &["PSYCHIC"])];
        step(&mut g, GbButton::Up, 16);
        assert!(g.script_run.is_some(), "walking onto the coordinate starts the original scene");
        field029_drive_until(&mut g, "Lorelei confrontation before battle", |g| {
            assert!(!g.has_flag("FLAG_HIDE_RUIN_VALLEY_SCIENTIST"));
            assert!(g.has_flag("FLAG_HIDE_LORELEI_IN_HER_HOUSE"));
            g.battle.is_some()
        });
        assert_eq!(g.battle.as_ref().and_then(|b| b.trainer_id.as_deref()), Some("TEAM_ROCKET_GRUNT_45"));
        win_current_battle(&mut g);
        assert!(g.has_flag("FLAG_HIDE_RUIN_VALLEY_SCIENTIST"));
        assert!(!g.has_flag("FLAG_HIDE_LORELEI_IN_HER_HOUSE"));
        assert!(g.has_flag("FLAG_HIDE_ICEFALL_CAVE_ROCKETS"));
        assert_eq!(g.vars.get("VAR_MAP_SCENE_ICEFALL_CAVE_BACK"), 1);
        assert!(g.script_run.is_none() && !g.script_lock_all);
        g.enter_map("FourIsland_LoreleisHouse", 7, 5);
        assert!(g.npcs.iter().any(|n| !n.hidden && n.script == "FourIsland_LoreleisHouse_EventScript_Lorelei"));
        g.enter_map("FourIsland_IcefallCave_Back", 12, 19);
        assert!(g.has_flag("FLAG_HIDE_ICEFALL_CAVE_LORELEI"), "OnTransition clears the completed scene");
    }

    /// A pristine new game at `(x, y)` — no intro flags, empty names — for
    /// tests that drive the opening sequence itself.
    fn fresh_game(map: &str, x: i32, y: i32) -> FireRedGame {
        let mut g = FireRedGame::new(map).unwrap();
        g.teleport(x, y);
        g
    }

    /// Frames per completed walking step at walk speed (16px at 1px/frame —
    /// the decomp MOVE_SPEED_NORMAL: 16 frames per metatile, M266).
    const STEP: u32 = 16;

    /// Run the door-warp cutscene to completion (80 frames; M268). A no-op
    /// — not even one frame — when no cutscene is running, so timing
    /// assertions on other mechanics stay exact.
    fn pump_warp(g: &mut FireRedGame) {
        if g.warp_anim.is_none() {
            return;
        }
        let mut input = InputState::new();
        for _ in 0..600 {
            input.begin_frame();
            g.update(&input);
            if g.warp_anim.is_none() {
                break;
            }
        }
        assert!(g.fade_level == 0.0, "fade cleared: map={} warp={:?} dialogue={:?} script={:?}",
            g.map.name(), g.warp_anim.as_ref().map(|w|(w.stage,w.frame)),
            g.dialogue.as_ref().map(|d|d.text()), g.script_run.as_ref().map(|r|(&r.label,r.frames.last())));
    }

    /// Idle out the wild-battle opening — `Task_Intro`'s 32 blink frames plus
    /// the body the map's row picked (the SLICE's own push, the cave wipe's 38
    /// frames) — until the battle screen exists. Zero frames when no intro is
    /// running.
    fn pump_encounter(g: &mut FireRedGame) {
        if g.encounter_intro.is_none() && g.pending_encounter.is_none() {
            return;
        }
        let mut input = InputState::new();
        for _ in 0..150 {
            input.begin_frame();
            g.update(&input);
            if g.encounter_intro.is_none()
                && (g.battle.is_some() || g.pending_encounter.is_none())
            {
                break;
            }
        }
    }

    /// Idle out the trainer sight ritual (M562: 60-frame exclamation — the
    /// icon's own 4/4/52 animation — then 16 frames per tile walked) until the
    /// battle starts. Zero frames when no ritual is running.
    fn pump_sight(g: &mut FireRedGame) {
        if g.sight_anim.is_none() {
            return;
        }
        let mut input = InputState::new();
        for _ in 0..240 {
            input.begin_frame();
            g.update(&input);
            if g.sight_anim.is_none() {
                break;
            }
        }
        if g.script_run.as_ref().is_some_and(|r|g.trainer_common_active(r)) {
            field029_drive_until(g,"original sight intro acknowledgement",|g|
                g.battle.is_some()||g.double_battle.is_some()||g.script_run.is_none());
        }
        pump_trainer_intro(g);
    }

    /// Idle out a trainer battle's own opening (M728): `Task_Intro`'s 32 blink
    /// frames, the body (a recorded gap, so it is over at once) and its black
    /// frame, until the battle screen owns the frame. Zero frames when no
    /// intro is running.
    fn pump_trainer_intro(g: &mut FireRedGame) {
        if g.trainer_intro.is_none() {
            return;
        }
        let mut input = InputState::new();
        for _ in 0..120 {
            input.begin_frame();
            g.update(&input);
            if g.trainer_intro.is_none() {
                break;
            }
        }
    }

    /// Idle out the start-menu progressive draw (M269) if one just opened.
    fn pump_menu(g: &mut FireRedGame) {
        if !g.menu.as_ref().is_some_and(|m| m.root_locked()) {
            return;
        }
        let mut input = InputState::new();
        for _ in 0..64 {
            input.begin_frame();
            g.update(&input);
            if !g.menu.as_ref().is_some_and(|m| m.root_locked()) {
                break;
            }
        }
    }

    /// The PC storage screen's turn-on (M654): the ROM's own 54 frames from
    /// the A — 16 of `FadeScreen(FADE_TO_BLACK, 0)`, 28 of the loaders' black
    /// and the ten-frame CRT sweep — with no input landing until the box page
    /// and its cursor are both up (docs/regression-m653).
    #[test]
    fn the_pc_storage_screen_turns_on_over_fifty_four_frames() {
        use dotzuki_engine::render_config::RenderConfig;
        init_keys();
        let mut g = game_on("Route4_PokemonCenter_1F", 11, 2);
        // M891's chain to the boxes: the boot line, the selector, its row 0,
        // `Accessed Someone's PC.`, `POKéMON Storage System opened.`, and then
        // the root menu's own WITHDRAW row — the one that starts the turn-on.
        press(&mut g, GbButton::Up); // face the PC desk
        press(&mut g, GbButton::A);
        pc_script_until(&mut g,|g|g.multichoice.is_some());
        press(&mut g,GbButton::A);
        pc_script_until(&mut g,|g|g.field_pc.owns(pc_field::Service::Storage));
        press(&mut g,GbButton::A);
        let enter = |g: &FireRedGame| g.pc_menu.as_ref().and_then(|p| p.enter);
        assert!(enter(&g).is_some(), "the turn-on starts");
        let mut input = InputState::new();
        let (mut fade, mut load) = (0, 0);
        let mut crt = Vec::new();
        while let Some(phase) = enter(&g) {
            match phase {
                PcEnter::FadeOut(_) => fade += 1,
                PcEnter::Load(_) => load += 1,
                PcEnter::Crt(k) => crt.push(k),
            }
            // B is swallowed throughout: the screen is not up yet.
            input.begin_frame();
            input.press(GbButton::B);
            g.update(&input);
            assert!(g.pc_menu.is_some(), "the terminal stays up");
        }
        assert_eq!(
            (fade, load, crt.len()),
            (16, 28, 10),
            "the ROM's own split ({fade} + {load} + {})",
            crt.len()
        );
        assert_eq!(crt, (0..10).collect::<Vec<_>>(), "the sweep's own frames");
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 1, "the box page is up");
        // The sweep's geometry: five beam frames, one black, then the window
        // opening 20 rows a frame around row 80 (41, 81, 121, the whole
        // screen) — `Task_PCScreenEffect_TurnOn`.
        // Count the rows the sweep leaves visible at the centre column.
        let visible = |k: u32| {
            let mut f = FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::rgb(255, 255, 255),
            );
            pc_crt_window(&mut f, k);
            (0..SCREEN_H as u32)
                .filter(|y| {
                    f.get_pixel(SCREEN_W as u32 / 2, *y).map(|c| (c.r, c.g, c.b))
                        != Some((0, 0, 0))
                })
                .count()
        };
        assert_eq!([visible(6), visible(7), visible(8), visible(9)], [41, 81, 121, 160]);
        assert_eq!(visible(5), 0, "the palette-swap frame is black");
        assert_eq!(visible(0), 2, "the beam is the row-80 pair");
    }

    // UI tests enter through the real START callback and wait for native
    // task/palette input readiness. Old StartMenu Dex fields are not owners.
    fn dex_ui_state(g: &FireRedGame) -> serde_json::Value {
        g.pokedex_screen.as_ref().expect("native Pokédex owner").debug_state()
    }

    fn dex_ui_wait(g: &mut FireRedGame, main: &str, state: u8) {
        for _ in 0..1200 {
            if g.pokedex_screen.as_ref().is_some_and(|owner| {
                let s = owner.debug_state();
                owner.input_ready() && s["main"] == main && s["state"] == state
            }) {
                // The following VBlank publishes the last queued BG/OAM
                // writes before pixel assertions; no extra input is sent.
                idle_frames(g, 1);
                return;
            }
            idle_frames(g, 1);
        }
        panic!("native Pokédex did not become {main}/{state}: {}", g.debug_pokedex_screen());
    }

    fn dex_ui_open(g: &mut FireRedGame) {
        press(g, GbButton::Start);
        menu_cursor_to(g, "POKéDEX");
        press(g, GbButton::A);
        dex_ui_wait(g, "Top", 6);
    }

    fn dex_ui_key(g: &mut FireRedGame, key: GbButton, main: &str, state: u8) {
        press(g, key);
        dex_ui_wait(g, main, state);
    }

    fn dex_ui_toc_item(g: &mut FireRedGame, item: i32, main: &str, state: u8) {
        let rows = firered_data::pokedex_screen::toc(g.national_dex_enabled());
        let target = rows.iter().position(|row| row.id == item).expect("source TOC item");
        for _ in 0..rows.len() {
            let s = dex_ui_state(g);
            let current = (s["top_scroll"].as_u64().unwrap() + s["top_row"].as_u64().unwrap()) as usize;
            if current == target {
                dex_ui_key(g, GbButton::A, main, state);
                return;
            }
            dex_ui_key(g, if current < target { GbButton::Down } else { GbButton::Up }, "Top", 6);
        }
        panic!("source TOC item {item} unreachable: {}", dex_ui_state(g));
    }

    fn dex_ui_numerical_detail(g: &mut FireRedGame, species: &str) {
        let number = g.pokedex.national_no(species).expect("canonical species");
        dex_ui_toc_item(g, if number > 151 { 14 } else { 9 }, "Numerical", 6);
        for _ in 1..number { dex_ui_key(g, GbButton::Down, "Numerical", 6); }
        dex_ui_key(g, GbButton::A, "Mon", 5);
        assert_eq!(dex_ui_state(g)["species"], g.pokedex.native_species_id(species).unwrap());
    }

    fn dex_ui_wait_return(g: &mut FireRedGame) {
        for _ in 0..1200 {
            if g.pokedex_screen.is_none() && g.pokedex_return.is_none() {
                let menu = g.menu.as_ref().expect("START rebuilt on return");
                assert_eq!(menu.state, crate::battle::MenuState::Root);
                assert!(!menu.root_locked());
                return;
            }
            idle_frames(g, 1);
        }
        panic!("native Pokédex did not return: {}", g.debug_pokedex_screen());
    }

    /// The Pokédex's table of contents: the entry screen is the ROM's own —
    /// four solid-tile backgrounds, the list window, the counts window and the
    /// selection window's picture — and every element's pixels were matched
    /// against the ROM's own captured frame glyph by glyph
    /// (docs/regression-m659). This pins the ones a refactor could move: the
    /// bands and the blank fill (M658), the rows' lines, the ▶, and the two
    /// band texts' corners.
    #[test]
    fn the_pokedex_entry_draws_the_rom_chrome() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("PalletTown", 8, 9);
        g.set_flag("FLAG_SYS_POKEDEX_GET");
        for species in ["BULBASAUR", "IVYSAUR", "VENUSAUR", "CATERPIE", "WEEDLE",
            "PIDGEY", "RATTATA", "SPEAROW", "NIDORAN_F", "NIDORAN_M"] {
            g.dex_catch(species);
        }
        dex_ui_open(&mut g);
        assert_eq!(dex_ui_state(&g)["main"], "Top", "the entry is the contents");
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let px = |x: u32, y: u32| fb.get_pixel(x, y).map(|c| (c.r, c.g, c.b));
        // The bands (`FillBgTilemapBufferRect(0, 0x003, 0, 0, 32, 2, …)` and
        // its row-18 twin) and the blank fill between them.
        for (x, y) in [(2, 2), (2, 6), (237, 6), (2, 150), (120, 152)] {
            assert_eq!(px(x, y), Some((198, 181, 140)), "band at ({x},{y})");
        }
        assert_eq!(px(2, 80), Some((247, 247, 239)), "the blank fill");
        // The list's first line ("POKéMON LIST", the ROM's red heading) sits on
        // the frame's own rows: the list window's cell top is 18 + 14i
        // (`upText_Y = 2` on a window at tile y 2), so row 0's ink starts at 21
        // and row 1's at 35 (docs/regression-m659).
        let ink_at = |y0: u32, y1: u32| {
            (8..170u32)
                .flat_map(|x| (y0..y1).map(move |y| (x, y)))
                .filter(|(x, y)| px(*x, *y) != Some((247, 247, 239)))
                .count()
        };
        assert!(ink_at(21, 30) > 40, "the first list line drew");
        assert!(ink_at(35, 44) > 40, "the NUMERICAL MODE row drew");
        // The ▶ is on NUMERICAL MODE — the first *item* (row 0 is a heading) —
        // and its own pixels are the ROM glyph's.
        assert_eq!(px(13, 34), Some((0, 0, 0)), "the ▶ starts here");
        assert_eq!(px(13, 38), Some((0, 0, 0)), "…and widens to 5 px");
        assert_eq!(px(17, 38), Some((0, 0, 0)), "the ▶'s widest row");
        assert_eq!(px(18, 38), Some((231, 222, 198)), "the ▶'s shadow");
        // The selection window's picture: the numerical mode's own icon
        // (`cat_icon_numerical`), whose palette index 0 stays transparent — the
        // page's background lattice shows through it.
        assert_eq!(px(188, 108), Some((173, 247, 181)), "the icon's body");
        assert_eq!(px(168, 88), Some((255, 255, 255)), "index 0 is not drawn");
        // The counts window: the labels are the list font's own, the numbers
        // right-align to x 218 in the orange/red pair (colorIdx 2).
        assert_eq!(px(168, 29), Some((0, 0, 0)), "the Seen: label");
        assert_eq!(px(208, 40), Some((255, 140, 57)), "the seen count's ink");
        assert_eq!(px(168, 146), Some((198, 181, 140)), "the bottom band");
        // …and A on NUMERICAL MODE opens the list page.
        dex_ui_key(&mut g, GbButton::A, "Numerical", 6);
        assert_eq!(dex_ui_state(&g)["dex_order_id"], 0, "NUMERICAL MODE opens the Kanto list");
    }

    /// The table of contents' navigation: the ▶ walks *items* only — the
    /// POKéMON LIST / POKéMON HABITATS / SEARCH / OTHER rows are `LIST_HEADER`s
    /// and unreachable — the list scrolls once the cursor passes its ninth row,
    /// and CLOSE POKéDEX (`LIST_CANCEL`) leaves the page.
    #[test]
    fn dex_toc_cursor_walks_items_only() {
        let mut g = game_on("PalletTown", 8, 9);
        g.set_flag("FLAG_SYS_POKEDEX_GET");
        g.dex_see("PIKACHU"); // native START sanity check requires a real seen record
        dex_ui_open(&mut g);
        let cursor = |g: &FireRedGame| {
            let s = dex_ui_state(g);
            s["top_scroll"].as_u64().unwrap() + s["top_row"].as_u64().unwrap()
        };
        assert_eq!(cursor(&g), 1, "the entry lands on NUMERICAL MODE");
        // Down skips the POKéMON HABITATS heading (row 2).
        dex_ui_key(&mut g, GbButton::Down, "Top", 6);
        assert_eq!(cursor(&g), 3, "Grassland is the next item");
        // Up walks back over it too.
        dex_ui_key(&mut g, GbButton::Up, "Top", 6);
        assert_eq!(cursor(&g), 1);
        // The nine habitats, then the SEARCH heading's successor (A TO Z).
        for _ in 0..9 {
            dex_ui_key(&mut g, GbButton::Down, "Top", 6);
        }
        assert_eq!(cursor(&g), 11, "Rare POKéMON is the last habitat");
        dex_ui_key(&mut g, GbButton::Down, "Top", 6);
        assert_eq!(cursor(&g), 13, "A TO Z MODE (row 12 is SEARCH)");
        for _ in 0..3 {
            dex_ui_key(&mut g, GbButton::Down, "Top", 6);
        }
        assert_eq!(cursor(&g), 16, "SMALLEST MODE");
        dex_ui_key(&mut g, GbButton::Down, "Top", 6);
        assert_eq!(cursor(&g), 18, "CLOSE POKéDEX (row 17 is OTHER)");
        dex_ui_key(&mut g, GbButton::Down, "Top", 6);
        assert_eq!(cursor(&g), 18, "the list ends here");
        // CLOSE POKéDEX hands back to the START menu, as `LIST_CANCEL` does.
        press(&mut g, GbButton::A);
        dex_ui_wait_return(&mut g);
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::Root
        ));
        assert_eq!(g.menu.as_ref().unwrap().cursor, 0, "back on the POKéDEX row");
    }

    /// The TRAINER CARD's front (`MenuState::Player`): the ROM's own card —
    /// BG2's screen background, BG0's card body, the text window and the
    /// badge window with the trainer picture blitted into it. The asserted
    /// pixels are read off the reference capture (docs/regression-m661,
    /// `tools/mgba/card_probe.lua`), whose save carries AAAAAAA / 11291 /
    /// 3000 yen / 0:01 — the same fixture the harness uses, so the screen is
    /// 0-diff against it.
    #[test]
    fn native_photo_printer_charges_once_and_preserves_photo_when_declined_or_poor() {
        for choice in 0..6 {
            let mut g=game_on("CeladonCity_GameCorner",16,13);g.money=if choice==5 {49}else{100};
            g.party=vec![Mon::new(&g.pokedex,"PIKACHU",20,&["THUNDER_SHOCK"])];
            let previous=Some(vec![("BULBASAUR".into(),42,false)]);g.trainer_card_photo=previous.clone();
            g.actor.set_facing(Direction::Right);press(&mut g,GbButton::A);assert!(g.script_run.is_some(),"printer native trigger");
            let mut picked=false;let mut declined=false;let mut flashed=false;
            for _ in 0..2400 {
                if g.photo_flash.is_some() {flashed=true;}
                if g.script_run.is_none()&&g.dialogue.is_none(){break;}
                if choice==4&&!declined&&field082_choice_ready(&g) {
                    press(&mut g,GbButton::B);declined=true;
                } else if g.multichoice.is_some()&&!picked {
                    assert!(choice<4);
                    for _ in 0..choice {press(&mut g,GbButton::Down);}
                    press(&mut g,GbButton::B);assert!(g.multichoice.is_some(),"printer tint menu ignores B");
                    press(&mut g,GbButton::A);picked=true;
                } else if field082_choice_ready(&g) {
                    press(&mut g,GbButton::A);
                } else {field029_text_step(&mut g);}
            }
            assert!(g.script_run.is_none());assert!(!g.script_lock);assert!(g.screen_fade.is_none());assert_eq!(g.fade_level,0.0);
            if choice<4 {
                assert!(picked,"photo choice {choice}: engine={:?} trace={} native={} gaps={:?}",g.script_run.as_ref().map(|r|r.engine),g.script_trace_snapshot(),g.native_field_message.debug(),g.script_gaps);
                assert!(flashed);assert_eq!(g.money,50);
                assert_eq!(g.vars.get("VAR_TRAINER_CARD_MON_ICON_TINT_IDX"),choice);
                assert_eq!(g.trainer_card_photo.as_ref().unwrap()[0].0,"PIKACHU");
            }else{
                assert!(!picked);assert!(!flashed);assert_eq!(g.money,if choice==5 {49}else{100});
                assert_eq!(g.trainer_card_photo,previous);
            }
        }
    }

    #[test]
    fn photo_flash_uses_fast_white_fade_and_cleans_up() {
        let mut g=game_on("CeladonCity_GameCorner",16,13);assert!(g.run_field_effect("FLDEFF_PHOTO_FLASH"));
        assert_eq!(g.photo_flash.as_ref().unwrap().visual_coeffs(),(15,16));
        let mut previous=(15,16);
        for _ in 0..40 {
            idle_frames(&mut g,1);
            if let Some(flash)=&g.photo_flash {
                let current=flash.visual_coeffs();
                assert!(current.0<=previous.0&&current.1<=previous.1,"white fade decreases independently in each native palette bank");
                previous=current;
            } else {break;}
        }
        assert_eq!(previous,(0,0));
        assert!(g.photo_flash.is_none(),"priority90 retires after the palette fade completes");
        assert!(g.screen_fade.is_none());
    }

    #[test]
    fn trainer_card_photo_preserves_printed_party_forms_eggs_and_tint() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g=game_on("FourIsland_House2",4,5);
        let mut unown=Mon::new(&g.pokedex,"UNOWN",20,&["HIDDEN_POWER"]);unown.personality=0x03000000;
        let mut egg=Mon::new(&g.pokedex,"PIKACHU",5,&["GROWL"]);egg.is_egg=true;
        g.party=vec![Mon::new(&g.pokedex,"BULBASAUR",5,&["TACKLE"]),unown,egg];
        let mut images=Vec::new();
        for tint in 0..4 {
            g.vars.set("VAR_0x8004",tint);g.vars.set("VAR_RESULT",73);
            g.run_stmt_stub("special",vec!["UpdateTrainerCardPhotoIcons"]);
            assert_eq!(g.vars.get("VAR_RESULT"),73);assert_eq!(g.vars.get("VAR_TRAINER_CARD_MON_ICON_2"),30024);
            assert_eq!(g.vars.get("VAR_TRAINER_CARD_MON_ICON_4"),0);
            let saved=g.to_save();g.party.clear();g.load_save(&saved);let photo=g.trainer_card_photo.clone().unwrap();
            assert_eq!(photo.len(),3);assert!(photo[2].2);assert_eq!(photo[1].1,0x03000000);
            let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::rgb(0,0,0));
            crate::battle::draw_trainer_card_back(&mut fb,"RED",false,[1,2,4],&g.game_stats);
            crate::battle::draw_trainer_card_photo(&mut fb,&photo,tint,&g.icons);
            if let Ok(dir)=std::env::var("FIRERED_CARD_CAPTURE"){std::fs::create_dir_all(&dir).unwrap();fb.save_png(&std::path::Path::new(&dir).join(format!("photo-{tint}.png"))).unwrap();}
            images.push(fb.data);
        }
        for i in 0..4 {for j in i+1..4 {assert_ne!(images[i],images[j]);}}
        g.party.clear();g.run_stmt_stub("special",vec!["UpdateTrainerCardPhotoIcons"]);
        assert_eq!(g.trainer_card_photo,Some(vec![]));assert_eq!(g.vars.get("VAR_TRAINER_CARD_MON_ICON_1"),0);
        let mut legacy=serde_json::to_value(g.to_save()).unwrap();legacy.as_object_mut().unwrap().remove("trainer_card_photo");
        let legacy:SaveState=serde_json::from_value(legacy).unwrap();assert!(legacy.trainer_card_photo.is_none());
    }

    #[test]
    fn trainer_card_control_positions_move_only_selected_components() {
        use firered_data::trainer_card_gen as card;
        let unpack=|raw:&[u8]|raw.chunks_exact(2).map(|b|u16::from_le_bytes([b[0],b[1]])).collect::<Vec<_>>();
        let mut value=serde_json::json!({"enabled":true,"card_maps":{"background":unpack(card::CARD_BG),"front":unpack(card::CARD_FRONT),"back":unpack(card::CARD_BACK)},"card_positions":{"front_name":{"x":10,"y":20},"front_portrait":{"x":140,"y":50}}});
        let layout=crate::studio_ui::CardLayout::from_json(&value.to_string()).unwrap();
        let frame=||FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(0,0,0));let mut old=frame();let mut new=frame();
        crate::battle::draw_trainer_card(&mut old,"RED",123,3000,1,2,5,true,false,0,&[],0);
        crate::battle::draw_trainer_card_with_layout(&mut new,"RED",123,3000,1,2,5,true,false,0,&[],0,None,Some(&layout));
        let mut changed=0;
        for y in 0..160 {for x in 0..240 {if old.get_pixel(x,y)!=new.get_pixel(x,y){changed+=1;assert!([(28,37,120,16),(10,20,120,16),(165,44,64,64),(140,50,64,64)].iter().any(|&(xx,yy,w,h)|x>=xx&&x<xx+w&&y>=yy&&y<yy+h),"unrelated card pixel {x},{y}");}}}
        assert!(changed>100);
        for point in [serde_json::json!({"x":177,"y":0}),serde_json::json!({"x":0,"y":97}),serde_json::json!({"x":true,"y":0})]{value["card_positions"]["front_portrait"]=point;assert!(crate::studio_ui::CardLayout::from_json(&value.to_string()).is_err());}
    }

    #[test]
    fn trainer_card_layout_draft_changes_only_local_game_and_can_disable() {
        use firered_data::trainer_card_gen as card;
        let unpack=|raw:&[u8]|raw.chunks_exact(2).map(|b|u16::from_le_bytes([b[0],b[1]])).collect::<Vec<_>>();
        let mut value=serde_json::json!({"enabled":true,"card_maps":{"background":unpack(card::CARD_BG),"front":unpack(card::CARD_FRONT),"back":unpack(card::CARD_BACK)}});
        value["card_maps"]["front"][0]=serde_json::json!(1028);
        let mut g=game_on("PalletTown",8,9);
        press(&mut g,GbButton::Start);menu_cursor_to(&mut g,"PLAYER");press(&mut g,GbButton::A);
        assert!(g.trainer_card.as_ref().is_some_and(|card|card.input_ready()),"physical entry reaches the native card callback");
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(0,0,0));g.draw(&mut fb);let original=fb.data.clone();
        g.studio_card_layout=Some(std::sync::Arc::new(crate::studio_ui::CardLayout::from_json(&value.to_string()).unwrap()));g.draw(&mut fb);assert_ne!(fb.data,original);
        value["enabled"]=serde_json::json!(false);
        g.studio_card_layout=Some(std::sync::Arc::new(crate::studio_ui::CardLayout::from_json(&value.to_string()).unwrap()));g.draw(&mut fb);assert_eq!(fb.data,original);
        g.studio_card_layout=None;g.draw(&mut fb);assert_eq!(fb.data,original);
        for entry in [serde_json::json!(192),serde_json::json!(20480),serde_json::json!(-1),serde_json::json!(true)] {
            value["card_maps"]["front"][0]=entry;assert!(crate::studio_ui::CardLayout::from_json(&value.to_string()).is_err());
        }
    }

    #[test]
    fn physical_native_card_entry_uses_owned_art_and_removal_restores_native_page() {
        let mut g=game_on("PalletTown",8,9);
        press(&mut g,GbButton::Start);menu_cursor_to(&mut g,"PLAYER");press(&mut g,GbButton::A);
        assert!(g.trainer_card.as_ref().is_some_and(|card|card.input_ready()));
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        g.draw(&mut fb);let original=fb.data.clone();
        let palette=vec!["#000000","#173B59","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000"];
        let library=serde_json::json!({"tilesets":[{"id":"physical-native-card","palette":palette,
            "sprites":[{"id":"body","width":128,"height":96,"frames":[vec![1u8;128*96]],
                "resource":{"kind":"trainer_card_tiles","target":"BLUE_0"}}]}]});
        g.studio_card_assets=Some(std::sync::Arc::new(firered_data::studio_graphics::PreviewSprites::from_json(&library.to_string()).unwrap()));
        let controller=g.trainer_card.as_ref().unwrap().debug_state();
        g.draw(&mut fb);
        assert!(fb.data.chunks_exact(4).filter(|p|*p==[16,57,90,255]).count()>100,"owned colors appear through native RGB555 palette rendering");
        assert_ne!(fb.data,original);
        assert_eq!(g.trainer_card.as_ref().unwrap().debug_state(),controller,"rendering custom pixels never advances native callbacks");
        g.studio_card_assets=None;g.draw(&mut fb);assert_eq!(fb.data,original);
    }

    #[test]
    fn trainer_card_tiles_preserve_native_palettes_and_flips() {
        use firered_data::trainer_card_gen as card;
        let pixels:Vec<u8>=(0..128*96).map(|i|{let x=i%128;let y=i/128;let tile=y/8*16+x/8;let byte=card::CARD_TILES[tile*32+y%8*4+x%8/2];if x%2==0 {byte>>4}else{byte&15}}).collect();
        let mut bundles=Vec::new();
        for (variant,name) in ["BLUE","GREEN","BRONZE","SILVER","GOLD","FEMALE"].iter().enumerate() {
            for bank in 0..3 {
                if variant==5&&bank!=1 {continue;}
                let offset=if variant==5 {240}else{variant*48+bank*16};
                let palette:Vec<String>=card::CARD_PALETTES[offset..offset+16].iter().map(|c|format!("#{:02X}{:02X}{:02X}",c[0],c[1],c[2])).collect();
                bundles.push(serde_json::json!({"id":format!("card_{variant}_{bank}"),"palette":palette,"sprites":[{"id":"tiles","width":128,"height":96,"frames":[pixels],"resource":{"kind":"trainer_card_tiles","target":format!("{name}_{bank}")}}]}));
            }
        }
        let library=serde_json::json!({"tilesets":bundles});
        let assets=firered_data::studio_graphics::PreviewSprites::from_json(&library.to_string()).unwrap();
        let frame=||FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(23,34,45));
        for female in [false,true] {for stars in 0..5 {
            let mut original=frame();let mut edited=frame();
            crate::battle::draw_trainer_card(&mut original,"RED",123,500,1,2,5,true,female,stars,&[],0);
            crate::battle::draw_trainer_card_with_assets(&mut edited,"RED",123,500,1,2,5,true,female,stars,&[],0,Some(&assets));
            assert_eq!(original.data,edited.data,"native sheet copy {female} {stars}");
        }}
        for female in [false,true] {
            let mut original=frame();let mut edited=frame();let stats=firered_data::game_stats::GameStats::default();
            crate::battle::draw_trainer_card_back(&mut original,"RED",female,[0;3],&stats);
            crate::battle::draw_trainer_card_back_with_assets(&mut edited,"RED",female,[0;3],&stats,Some(&assets));
            assert_eq!(original.data,edited.data,"native back sheet copy");
        }
        let mut changed=library.clone();changed["tilesets"][0]["palette"]=serde_json::json!(["#000000","#FF00FF","#FF00FF","#FF00FF","#FF00FF","#FF00FF","#FF00FF","#FF00FF","#FF00FF","#FF00FF","#FF00FF","#FF00FF","#FF00FF","#FF00FF","#FF00FF","#FF00FF"]);
        let changed=firered_data::studio_graphics::PreviewSprites::from_json(&changed.to_string()).unwrap();
        let mut original=frame();let mut edited=frame();
        crate::battle::draw_trainer_card(&mut original,"RED",123,500,1,2,5,true,false,0,&[],0);
        crate::battle::draw_trainer_card_with_assets(&mut edited,"RED",123,500,1,2,5,true,false,0,&[],0,Some(&changed));
        assert_ne!(original.data,edited.data,"bound palette edits change real card chrome");
    }

    #[test]
    fn trainer_card_sticker_draft_replaces_only_earned_slot_and_removal_restores_original() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g=game_on("FourIsland_House2",4,5);g.vars.set("VAR_HOF_BRAG_STATE",1);g.vars.set("VAR_EGG_BRAG_STATE",2);
        press(&mut g,GbButton::Start);menu_cursor_to(&mut g,"PLAYER");press(&mut g,GbButton::A);press(&mut g,GbButton::A);
        let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::rgb(0,0,0));g.draw(&mut fb);let original=fb.data.clone();
        let value=serde_json::json!({"tilesets":[{"id":"card","palette":["#000000","#FF00FF","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000"],"sprites":[{"id":"sticker","width":16,"height":16,"resource":{"kind":"trainer_card_sticker","target":"HOF_1"},"frames":[vec![1;256]]}]}]});
        let make=|v:&serde_json::Value|std::sync::Arc::new(firered_data::studio_graphics::PreviewSprites::from_json(&v.to_string()).unwrap());
        g.studio_card_assets=Some(make(&value));g.draw(&mut fb);assert_eq!(fb.get_pixel(16,16),Some(Rgba::rgb(255,0,255)));
        for y in 0..160 {for x in 0..240 {if !(16..32).contains(&x)||!(16..32).contains(&y){let o=(y*240+x)*4;assert_eq!(&fb.data[o..o+4],&original[o..o+4]);}}}
        g.studio_card_assets=Some(make(&serde_json::json!({"tilesets":[]})));g.draw(&mut fb);assert_eq!(fb.data,original);
        let mut invalid=value.clone();invalid["tilesets"][0]["sprites"][0]["resource"]["target"]=serde_json::json!("HOF_5");assert!(firered_data::studio_graphics::PreviewSprites::from_json(&invalid.to_string()).is_err());
        assert!(firered_data::studio_graphics::image("trainer_card_sticker","HOF_1",0).is_none());
    }

    #[test]
    fn trainer_card_preview_empty_name_matches_front_default() {
        use dotzuki_engine::render_config::RenderConfig;
        let stats=firered_data::game_stats::GameStats::new();
        let render=|name:&str| {
            let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::rgb(0,0,0));
            crate::battle::draw_trainer_card_back(&mut fb,name,false,[1,2,4],&stats);fb.data
        };
        assert_eq!(render(""),render("RED"));assert_ne!(render("BLUE"),render("RED"));
    }

    #[test]
    fn trainer_card_back_flips_and_renders_saved_sticker_tiers() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g=game_on("FourIsland_House2",4,5);g.player_name="RED".into();
        g.game_stats.set("GAME_STAT_FIRST_HOF_PLAY_TIME",(23<<16)|(45<<8)|12);
        g.game_stats.set("GAME_STAT_LINK_BATTLE_WINS",12);g.game_stats.set("GAME_STAT_LINK_BATTLE_LOSSES",3);
        g.game_stats.set("GAME_STAT_POKEMON_TRADES",25);g.game_stats.set("GAME_STAT_BERRY_CRUSH_POINTS",120);
        g.game_stats.set("GAME_STAT_NUM_UNION_ROOM_BATTLES",7);
        for tier in 0..=4 {
            for id in ["VAR_HOF_BRAG_STATE","VAR_EGG_BRAG_STATE","VAR_LINK_WIN_BRAG_STATE"] {g.vars.set(id,tier);}
            let saved=g.to_save();g.load_save(&saved);
            press(&mut g,GbButton::Start);menu_cursor_to(&mut g,"PLAYER");press(&mut g,GbButton::A);
            assert!(!g.trainer_card.as_ref().is_some_and(|card|card.on_back()));
            press(&mut g,GbButton::A);assert!(g.trainer_card.as_ref().is_some_and(|card|card.on_back()));
            let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::rgb(0,0,0));g.draw(&mut fb);
            if tier>0 {
                let palette=firered_data::trainer_card_gen::CARD_STICKER_PALETTES[(tier-1) as usize];
                // All three original motifs must contribute opaque palette pixels.
                for kind in 0..3 {
                    let mut found=0;
                    for y in 0..16 {for x in 0..16 {
                        let tile=kind*4+(y/8)*2+x/8;let b=firered_data::trainer_card_gen::CARD_STICKERS[tile*32+(y%8)*4+(x%8)/2];
                        let color=if x%2==0 {b>>4}else{b&15};if color==0 {continue;}
                        let c=fb.get_pixel((16+kind*24+x) as u32,(16+y) as u32).unwrap();let o=color as usize*3;
                        assert_eq!((c.r,c.g,c.b),(palette[o],palette[o+1],palette[o+2]));found+=1;
                    }}
                    assert!(found>0);
                }
            }
            if let Ok(dir)=std::env::var("FIRERED_CARD_CAPTURE"){std::fs::create_dir_all(&dir).unwrap();fb.save_png(&std::path::Path::new(&dir).join(format!("back-{tier}.png"))).unwrap();}
            press(&mut g,GbButton::B);assert!(!g.trainer_card.as_ref().is_some_and(|card|card.on_back()));
            press(&mut g,GbButton::A);press(&mut g,GbButton::A);
            assert!(matches!(g.menu.as_ref().unwrap().state,crate::battle::MenuState::Root));assert!(!g.trainer_card.as_ref().is_some_and(|card|card.on_back()));
            press(&mut g,GbButton::B);
        }
    }

    #[test]
    fn the_trainer_card_draws_the_rom_chrome() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("PalletTown", 8, 9);
        g.player_name = "AAAAAAA".into();
        g.trainer_id = 11291;
        g.money = 3000;
        g.play_frames = 60 * 60; // 0:01
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "PLAYER");
        press(&mut g, GbButton::A);
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::Player
        ));
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let px = |x: u32, y: u32| fb.get_pixel(x, y).map(|c| (c.r, c.g, c.b));
        for (x, y, want) in [
            (2, 2, (49, 156, 148)),     // BG2's dark teal corner
            (120, 4, (82, 206, 181)),   // …and its lighter band
            (8, 152, (82, 206, 181)),   // below the card
            (120, 80, (255, 255, 255)), // the card's own field
            (30, 20, (247, 214, 140)),  // the title band
            (28, 40, (99, 99, 99)),     // "NAME:" ink
            (30, 104, (99, 99, 99)),    // "TIME" ink
            (40, 128, (214, 231, 247)), // a badge box's edge
            (195, 60, (214, 214, 222)), // the trainer picture
            (205, 80, (206, 148, 115)), // …and its jacket
        ] {
            assert_eq!(px(x, y), Some(want), "card pixel ({x},{y})");
        }
    }

    /// The Pokédex's NUMERICAL MODE list (M667): the Kanto dex in numerical
    /// order, each row the ROM's own — `{NO}` + the three-digit number, the
    /// caught ball and the two type chips only for a registered species, and
    /// `-----` for one nobody has seen. The asserted pixels are read off the
    /// reference capture (docs/regression-m667, `tools/mgba/dex_list_probe.lua`).
    #[test]
    fn the_dex_numerical_list_draws_the_rom_rows() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("PalletTown", 8, 9);
        g.set_flag("FLAG_SYS_POKEDEX_GET");
        // The probe's own fixture: 1, 2, 3, 10, 13, 16, 19, 21, 29, 32 seen and
        // caught — BULBASAUR, IVYSAUR, VENUSAUR, CATERPIE, WEEDLE, PIDGEY,
        // RATTATA, SPEAROW, NIDORAN_F, NIDORAN_M.
        for sp in [
            "BULBASAUR",
            "IVYSAUR",
            "VENUSAUR",
            "CATERPIE",
            "WEEDLE",
            "PIDGEY",
            "RATTATA",
            "SPEAROW",
            "NIDORAN_F",
            "NIDORAN_M",
        ] {
            g.dex_catch(sp);
        }
        dex_ui_open(&mut g);
        dex_ui_key(&mut g, GbButton::A, "Numerical", 6);
        assert_eq!(dex_ui_state(&g)["ordered_count"], 32, "the numerical list ends at the last seen number");
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let px = |x: u32, y: u32| fb.get_pixel(x, y).map(|c| (c.r, c.g, c.b));
        for (x, y, want, what) in [
            (28, 22, (0, 0, 0), "the row's {NO} ink"),
            (29, 22, (231, 222, 198), "…and its shadow"),
            (38, 22, (0, 0, 0), "the first digit of No001"),
            (60, 20, (239, 49, 0), "the caught ball's red"),
            (72, 22, (0, 0, 0), "BULBASAUR's name"),
            (140, 20, (123, 206, 82), "its GRASS chip"),
            (206, 18, (247, 247, 239), "the blank fill"),
            (200, 4, (198, 181, 140), "the top band"),
            (120, 148, (198, 181, 140), "the bottom band"),
        ] {
            assert_eq!(px(x, y), Some(want), "{what} at ({x},{y})");
        }
        // No004 (CHARMANDER) is unseen in this fixture: its name is the five
        // dashes and it carries no ball, so the mark's slot keeps the list
        // window's own dithered fill. Scan the whole slot rather than one
        // pixel — the fill alternates between two whitish tones per frame.
        for gy in 60..72 {
            for gx in 56..68 {
                assert_ne!(
                    px(gx, gy),
                    Some((239, 49, 0)),
                    "a ball in No004's slot at ({gx},{gy})"
                );
            }
        }
        assert_eq!(px(30, 66), Some((231, 222, 198)), "No004's shadow");
        assert_eq!(px(72, 66), Some((0, 0, 0)), "the first of the five dashes");
    }

    /// The Pokédex's mon page (M668) — what that list's A opens. The asserted
    /// pixels are read off the reference capture (docs/regression-m668,
    /// `tools/mgba/dex_mon_probe.lua`): BG3's panel (`4/5/6/1` above its
    /// divider at rows 11, `7/8` the divider itself and `9/2/10/11` below),
    /// the two bands, the mon's front pic at (152,24) and the dex text.
    #[test]
    fn the_dex_mon_page_draws_the_rom_layout() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("PalletTown", 8, 9);
        g.set_flag("FLAG_SYS_POKEDEX_GET");
        for sp in [
            "BULBASAUR",
            "IVYSAUR",
            "VENUSAUR",
            "CATERPIE",
            "WEEDLE",
            "PIDGEY",
            "RATTATA",
            "SPEAROW",
            "NIDORAN_F",
            "NIDORAN_M",
        ] {
            g.dex_catch(sp);
        }
        dex_ui_open(&mut g);
        dex_ui_numerical_detail(&mut g, "BULBASAUR");
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let px = |x: u32, y: u32| fb.get_pixel(x, y).map(|c| (c.r, c.g, c.b));
        for (x, y, want, what) in [
            // The panel's rounded corner, its upper white body and the
            // cream body below the divider.
            (0, 20, (231, 222, 198), "the panel's top-left corner"),
            (100, 20, (255, 255, 255), "the panel's white upper body"),
            (0, 60, (231, 222, 198), "its left border"),
            (120, 96, (231, 222, 198), "the cream lower body"),
            (0, 140, (231, 222, 198), "…down to the bottom edge"),
            // The divider's own four pixels: cream, light, dark, dark.
            (0, 89, (231, 222, 198), "the divider row's left edge"),
            (1, 89, (198, 181, 140), "…its light border"),
            (3, 89, (123, 99, 57), "…the dark line"),
            (236, 89, (123, 99, 57), "…out to the right"),
            // Both bands, the list's own header and the mon page's controls.
            (60, 4, (198, 181, 140), "the header band"),
            (120, 150, (198, 181, 140), "the control band"),
            // The stats window's two rows of ink (the HT/WT values) and the
            // dex text's first line.
            (120, 120, (0, 0, 0), "the dex text"),
            // The front pic's own 64x64 window at tile (19,3).
            (152, 24, (255, 255, 255), "the pic window's transparent corner"),
            (216, 152, (255, 255, 255), "…and its far corner"),
        ] {
            assert_eq!(px(x, y), Some(want), "{what} at ({x},{y})");
        }
        // The mon's own art inside that window (BULBASAUR's green body).
        let mut green = 0u32;
        for y in 24..88 {
            for x in 152..216 {
                if let Some((r, g, b)) = px(x, y) {
                    if g > r && g > b {
                        green += 1;
                    }
                }
            }
        }
        assert!(green > 200, "the front pic's own colours ({green} px)");
        // The footprint's ink at window (88,40) — screen (104,64) — and the
        // `HT`/`WT` values' own ink to its left.
        let black = |x: u32, y: u32| px(x, y) == Some((0, 0, 0));
        let ink_in = |x0: u32, x1: u32, y0: u32, y1: u32| -> usize {
            (y0..y1)
                .flat_map(|y| (x0..x1).map(move |x| (x, y)))
                .filter(|(x, y)| black(*x, *y))
                .count()
        };
        assert!(ink_in(104, 120, 64, 80) > 0, "the footprint");
        assert!(ink_in(16, 40, 60, 68) > 0, "the HT label");
        assert!(ink_in(46, 90, 72, 80) > 0, "the WT value");
        // The height prints with the charmap's own foot and inch marks: the
        // value's ink runs from x 46 (two spaces in) out past the apostrophe.
        assert!(ink_in(44, 140, 32, 44) > 0, "the species name");
    }

    /// The dex's four characteristic lists (M670): the table of contents'
    /// A TO Z / TYPE / LIGHTEST / SMALLEST rows list the same rows as
    /// NUMERICAL MODE but picked and sorted by their own key, with `SEARCH`
    /// in the header band.
    #[test]
    fn the_dex_characteristic_lists_follow_their_own_orders() {
        use crate::battle::MenuState;
        let mut g = game_on("PalletTown", 8, 9);
        g.set_flag("FLAG_SYS_POKEDEX_GET");
        for sp in [
            "BULBASAUR",
            "IVYSAUR",
            "VENUSAUR",
            "CATERPIE",
            "WEEDLE",
            "PIDGEY",
            "RATTATA",
            "SPEAROW",
            "NIDORAN_F",
            "NIDORAN_M",
        ] {
            g.dex_catch(sp);
        }
        // Each row opens its own list: the ▶ walks down from NUMERICAL MODE
        // (the toc's own first *item*), skipping the headings.
        for (label, item, want_first, want_len) in [
            ("A TO Z MODE", 10, "BULBASAUR", 10usize),
            ("TYPE MODE", 11, "RATTATA", 10),
            ("LIGHTEST MODE", 12, "PIDGEY", 10),
            ("SMALLEST MODE", 13, "WEEDLE", 10),
        ] {
            dex_ui_open(&mut g);
            dex_ui_toc_item(&mut g, item, "Characteristic", 6);
            let s = dex_ui_state(&g);
            assert_eq!(s["ordered_count"], want_len, "{label}'s row count");
            assert_eq!(s["dex_order_id"], item - 9, "{label}'s source SEARCH order");
            // And the row count is the toc's own item ids: 10 = A TO Z,
            // 11 = TYPE, 12 = LIGHTEST, 13 = SMALLEST.
            let source_item = firered_data::pokedex_screen::TOC_KANTO
                .iter()
                .find(|row| row.label == label)
                .map(|row| row.id)
                .expect("the row");
            assert_eq!(source_item, item);
            assert!((10..=13).contains(&item), "{label} is one of the four");
            // Original characteristic A opens the species' habitat, with
            // this list as its parent. Read the real selected slot there.
            dex_ui_key(&mut g, GbButton::A, "Category", 5);
            let selected = dex_ui_state(&g);
            let slot = selected["category_slot"].as_u64().unwrap() as usize;
            assert_eq!(selected["page_species"][slot], g.pokedex.native_species_id(want_first).unwrap(), "{label}'s first row");
            assert_eq!(selected["parent"], 1);
            dex_ui_key(&mut g, GbButton::B, "Characteristic", 6);
            // B leaves the list for the table of contents.
            dex_ui_key(&mut g, GbButton::B, "Top", 6);
            assert_eq!(dex_ui_state(&g)["main"], "Top", "{label}: back on the table of contents");
            // …and its own B closes the dex (the toc's parent is the START
            // menu, so the menu closes on the next frame).
            press(&mut g, GbButton::B);
            dex_ui_wait_return(&mut g);
            assert_eq!(
                g.menu.as_ref().map(|m| m.state),
                Some(MenuState::Root),
                "{label}: B backs out of the dex"
            );
            press(&mut g, GbButton::B);
            assert!(g.menu.is_none(), "{label}: and out of the menu");
        }
    }

    /// The dex's habitat pages (M671): the table of contents' nine habitat
    /// rows open a category page — the category's first unlocked page, its
    /// species on their plates, `PAGE n/ m` in the header band.
    #[test]
    fn the_dex_habitat_page_shows_the_categories_own_pages() {
        let mut g = game_on("PalletTown", 8, 9);
        g.set_flag("FLAG_SYS_POKEDEX_GET");
        for sp in [
            "BULBASAUR",
            "IVYSAUR",
            "VENUSAUR",
            "CATERPIE",
            "WEEDLE",
            "PIDGEY",
            "RATTATA",
            "SPEAROW",
            "NIDORAN_F",
            "NIDORAN_M",
        ] {
            g.dex_catch(sp);
        }
        dex_ui_open(&mut g);
        // The ▶ starts on NUMERICAL MODE; one DOWN reaches the first habitat
        // row (the headings are skipped).
        dex_ui_key(&mut g, GbButton::Down, "Top", 6);
        dex_ui_key(&mut g, GbButton::A, "Category", 5);
        {
            let s = dex_ui_state(&g);
            assert_eq!(s["main"], "Category", "the habitat page");
            assert_eq!(s["category"], 0, "GRASSLAND is the first category");
            assert_eq!(s["page"], 0, "its first page");
        }
        // The page's own slots: GRASSLAND POKéMON's first page lists RATTATA,
        // RATICATE, SENTRET and FURRET — only RATTATA is in the fixture, so
        // the page carries one plate (`DexScreen_CreateCategoryPageSpecies
        // List` fills from the seen).
        let flags = firered_data::pokedex_screen::DexFlags::from_names(&g.dex_seen, &g.dex_caught);
        let slots = firered_data::pokedex_screen::visible_species(0, 0, &flags, false);
        assert_eq!(slots.len(), 1, "{slots:?}");
        assert_eq!(slots[0], 19);
        assert!(flags.is_caught(slots[0]), "and it has been caught");
        assert_eq!(dex_ui_state(&g)["page_species"][0], slots[0], "actual committed page's first slot");
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let px = |x: u32, y: u32| fb.get_pixel(x, y).map(|c| (c.r, c.g, c.b));
        // The cream field with the bands over its two ends, the plate's own
        // rounded shape (its palette's pulsing fill at slot 0) and the name
        // plate's white card under the species.
        assert_eq!(px(4, 20), Some((231, 222, 198)), "the field");
        assert_eq!(px(4, 4), Some((198, 181, 140)), "the header band");
        assert_eq!(px(4, 150), Some((198, 181, 140)), "the control band");
        // The single slot's plate carries the cursor palette's own colour
        // (the pulsing pair for the selected slot) around the species' own
        // picture.
        let cursors = firered_data::pokedex_gen::CURSOR_PALS;
        let pairs: Vec<(u8, u8, u8)> = (0..12)
            .step_by(2)
            .map(|i| (cursors[i * 3], cursors[i * 3 + 1], cursors[i * 3 + 2]))
            .collect();
        let mut plate = 0usize;
        for y in 24..88u32 {
            for x in 88..152u32 {
                if px(x, y).is_some_and(|c| pairs.contains(&c)) {
                    plate += 1;
                }
            }
        }
        assert!(plate > 100, "the plate's own rounded shape ({plate} px)");
        // The header carries the category's own name and the page counter.
        let band_ink = |x: u32, y: u32| px(x, y) == Some((255, 255, 255));
        let ink_in = |x0: u32, x1: u32, y0: u32, y1: u32| -> usize {
            (y0..y1)
                .flat_map(|y| (x0..x1).map(move |x| (x, y)))
                .filter(|(x, y)| band_ink(*x, *y))
                .count()
        };
        assert!(ink_in(8, 90, 2, 14) > 20, "the category name");
        assert!(ink_in(180, 236, 2, 14) > 20, "the PAGE counter");
        // And the name plate prints `{NO}` + the number and the name.
        let ink = |x: u32, y: u32| px(x, y) == Some((0, 0, 0));
        let dark_in = |x0: u32, x1: u32, y0: u32, y1: u32| -> usize {
            (y0..y1)
                .flat_map(|y| (x0..x1).map(move |x| (x, y)))
                .filter(|(x, y)| ink(*x, *y))
                .count()
        };
        assert!(dark_in(96, 152, 88, 128) > 40, "the plate's own text");
    }

    /// The habitat page's flip (M672): the two directions' own timelines —
    /// left fades out, draws and reveals; right collapses the page it is
    /// leaving, jumps the fade and fades back in over the new page.
    #[test]
    fn the_dex_habitat_flip_follows_the_roms_two_timelines() {
        let mut g = game_on("PalletTown", 8, 9);
        g.set_flag("FLAG_SYS_POKEDEX_GET");
        for sp in [
            "BULBASAUR",
            "IVYSAUR",
            "VENUSAUR",
            "CATERPIE",
            "WEEDLE",
            "PIDGEY",
            "RATTATA",
            "SPEAROW",
            "NIDORAN_F",
            "NIDORAN_M",
        ] {
            g.dex_catch(sp);
        }
        dex_ui_open(&mut g);
        dex_ui_toc_item(&mut g, 1, "Category", 5); // FOREST POKéMON
        assert_eq!(dex_ui_state(&g)["page"], 0, "FOREST's first page");
        // Observe the original task's data[0]/data[1], not the removed
        // aggregate DexFlip mask/hold. Source pokedex_screen.c:2504 runs
        // columns9 through1 and the non-BUGFIX column7 on separate callbacks.
        press(&mut g, GbButton::Right);
        let mut rows = Vec::new();
        let mut fades = Vec::new();
        let mut faded_field = 0usize;
        for _ in 0..240 {
            let s = dex_ui_state(&g);
            let state = s["state"].as_u64().unwrap();
            let data0 = s["data"][0].as_u64().unwrap();
            let data1 = s["data"][1].as_u64().unwrap();
            let fade = s["palette_y"].as_u64().unwrap() as u8;
            if state == 5 && s["input_ready"] == true { break; }
            if state == 11 && data0 == 7 {
                rows.push(if data1 != 0 { data1 } else { 7 });
                assert_eq!(fade, 0, "no fade before the column callback");
            }
            fades.push(fade);
            if fade > 0 {
                // The palette fade's own field, with the bands (palette bank
                // 15, outside the ROM's `0x7FFF` mask) left bright.
                let mut fb = FrameBuffer::new(
                    dotzuki_engine::render_config::RenderConfig::new(
                        SCREEN_W as u32,
                        SCREEN_H as u32,
                    ),
                    Rgba::rgb(0, 0, 0),
                );
                g.draw(&mut fb);
                let px = |x: u32, y: u32| fb.get_pixel(x, y).map(|c| (c.r, c.g, c.b));
                if data0 == 9 {
                    assert_eq!(px(60, 40), Some((165, 148, 99)), "the faded field");
                } else {
                    // The fade-in blends the field back toward the page; the
                    // last frames are a shade away from the cream.
                    let field = px(60, 40).unwrap();
                    assert!(field.1 <= 222, "the field is on its way back ({field:?})");
                }
                assert_eq!(px(4, 4), Some((198, 181, 140)), "the band stays bright");
                faded_field += 1;
            }
            idle_frames(&mut g, 1);
        }
        assert!(faded_field > 10, "the fade's own frames ({faded_field})");
        assert_eq!(rows, [9,8,7,6,5,4,3,2,1,7], "all original column calls, including the vanilla glitch row");
        let jump = fades.iter().position(|v| *v == 16).expect("source target jump");
        let ramp: Vec<u8> = fades[jump..].iter().copied().collect();
        assert!(
            ramp.windows(2).all(|w| w[0] >= w[1]) && *ramp.last().unwrap() <= 2,
            "then ramps back down: {ramp:?}"
        );
        assert!(g.pokedex_screen.as_ref().unwrap().input_ready(), "and ends");
        assert_eq!(dex_ui_state(&g)["state"], 5);
        assert_ne!(dex_ui_state(&g)["page"], 0, "the new page is in place");
    }

    /// The habitat page (M669) — the mon page's A. The asserted pixels are
    /// read off the reference captures (docs/regression-m669): the panel's
    /// own double frame, the SIZE box, the Kanto map window with PIDGEY's
    /// marker blend, and the two silhouette sprites.
    #[test]
    fn the_dex_area_page_draws_the_rom_layout() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("PalletTown", 8, 9);
        g.set_flag("FLAG_SYS_POKEDEX_GET");
        for sp in [
            "BULBASAUR",
            "IVYSAUR",
            "VENUSAUR",
            "CATERPIE",
            "WEEDLE",
            "PIDGEY",
            "RATTATA",
            "SPEAROW",
            "NIDORAN_F",
            "NIDORAN_M",
        ] {
            g.dex_catch(sp);
        }
        dex_ui_open(&mut g);
        dex_ui_numerical_detail(&mut g, "BULBASAUR");
        dex_ui_key(&mut g, GbButton::A, "Mon", 9);
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let px = |x: u32, y: u32| fb.get_pixel(x, y).map(|c| (c.r, c.g, c.b));
        for (x, y, want, what) in [
            // The panel (no divider, its bottom edge V-flipped) and the SIZE
            // box's own frame on BG0.
            (0, 20, (231, 222, 198), "the panel's top-left corner"),
            (100, 20, (255, 255, 255), "its white body"),
            (3, 89, (255, 255, 255), "no divider this time"),
            // The SIZE box's own frame on BG0: its top edge runs from x 10.
            (10, 73, (231, 222, 198), "the SIZE box's top-left corner"),
            (24, 73, (198, 181, 140), "…and its top edge run"),
            // The Kanto map window at (136,64), its art's own brown and tan.
            (150, 110, (123, 99, 57), "the map window's art"),
            (220, 120, (165, 148, 99), "…and its lighter tone"),
            // The wide ellipse behind "AREA UNKNOWN" (BULBASAUR has no wild
            // areas at all) and the band's own line.
            (150, 92, (255, 255, 255), "the ellipse's body"),
            (120, 150, (198, 181, 140), "the control band"),
        ] {
            assert_eq!(px(x, y), Some(want), "{what} at ({x},{y})");
        }
        // The AREA UNKNOWN line's own ink, centred in the map window.
        let black = |x: u32, y: u32| px(x, y) == Some((0, 0, 0));
        let ink_in = |x0: u32, x1: u32, y0: u32, y1: u32| -> usize {
            (y0..y1)
                .flat_map(|y| (x0..x1).map(move |x| (x, y)))
                .filter(|(x, y)| black(*x, *y))
                .count()
        };
        assert!(ink_in(154, 222, 96, 106) > 40, "the AREA UNKNOWN line");
        // The mon icon window at (8,16) and the two type chips at (40,41).
        let non_white = |x0: u32, x1: u32, y0: u32, y1: u32| -> usize {
            (y0..y1)
                .flat_map(|y| (x0..x1).map(move |x| (x, y)))
                .filter(|(x, y)| px(*x, *y).is_some_and(|c| c != (255, 255, 255)))
                .count()
        };
        assert!(non_white(8, 40, 16, 48) > 200, "the mini icon");
        assert!(non_white(40, 104, 41, 53) > 400, "the type chips");
        assert!(ink_in(150, 200, 52, 60) > 0, "the AREA label's own ink");
        // The silhouette is the mon's own pic at 256/356 of its size, flat
        // grey (82,82,82): BULBASAUR's ink lands at x 28..51, y 108..131.
        let mut grey = 0usize;
        for y in 108..132u32 {
            for x in 28..52u32 {
                if px(x, y) == Some((82, 82, 82)) {
                    grey += 1;
                }
            }
        }
        assert!(grey > 300, "the mon's silhouette ({grey} px)");
        // And the trainer's own, at the entry's 256/256 (one to one): the
        // reference frame's is at x 76..105, y 78..132.
        let mut trainer = 0usize;
        for y in 78..133u32 {
            for x in 76..106u32 {
                if px(x, y) == Some((82, 82, 82)) {
                    trainer += 1;
                }
            }
        }
        assert!(trainer > 500, "the trainer's silhouette ({trainer} px)");
        // A species with wild areas lights up the map instead: PIDGEY's
        // marker blend covers its own routes (the reference frame's red).
        dex_ui_key(&mut g, GbButton::B, "Mon", 5);
        dex_ui_key(&mut g, GbButton::B, "Numerical", 6);
        for _ in 0..15 { dex_ui_key(&mut g, GbButton::Down, "Numerical", 6); }
        dex_ui_key(&mut g, GbButton::A, "Mon", 5);
        assert_eq!(dex_ui_state(&g)["species"], 16, "real numerical row selects PIDGEY");
        dex_ui_key(&mut g, GbButton::A, "Mon", 9);
        let markers = firered_data::pokedex_area::markers_for(16, &firered_data::pokedex_area::AreaContext::default());
        assert!(markers.len() >= 4, "PIDGEY's markers: {markers:?}");
        let mut fb2 = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb2);
        // The blend of the palette's own red (206,66,57) at 12/8 over the
        // map: the marker at ROUTE_2's own spot is neither the pure red nor
        // the map's brown.
        let mut blended = 0usize;
        for y in 64..140u32 {
            for x in 136..232u32 {
                let i = (y * GBA_SCREEN_WIDTH + x) as usize * 4;
                let c = &fb2.data[i..i + 4];
                if c[0] > 200 && c[1] < 200 && c[2] < 190 {
                    blended += 1;
                }
            }
        }
        assert!(blended > 200, "the marker blend ({blended} px)");
    }

    /// `lock`/`lockall` freeze objects too (`LockObjectEvent`): a wandering
    /// NPC's AI pauses (its scripted `applymovement` would not), which is the
    /// other half M656 left open.
    #[test]
    fn lock_freezes_other_objects_midstep_and_waits_for_the_selected_step() {
        let mut g = game_on("PalletTown", 10, 10);
        let selected = g.live_scene_object("1").unwrap();
        let other = g.npcs.iter().enumerate().find(|(i,n)| n.active && *i != selected).unwrap().0;
        g.select_object_event(selected);
        for i in [selected, other] {
            let tile = g.npcs[i].tile();
            g.npcs[i].movement = NpcMovement::Fixed;
            g.npcs[i].walking_to = Some((tile.0 + 1, tile.1));
        }
        let before = (g.npcs[other].px, g.npcs[other].py);
        let pose = g.npc_frame(&g.npcs[other]);
        let mut run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,label: "BirthIsland_Harbor_EventScript_Sailor".into(), owner: Some(other),
            frames: vec![("EventScript_ReleaseEnd".into(),0)],last_trainer:None, text_pointer: None,wait:ScriptWait::None,delay:0};
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {cmd:"lock",args:vec![]});
        assert!(matches!(g.step_script(&mut run), ScriptFlow::Wait));
        assert_eq!(g.script_lock_owner, Some(selected), "global selected slot wins over script owner");
        assert!(g.npcs[other].frozen_frame.is_some());
        assert!(g.npcs[selected].frozen_frame.is_none());
        g.script_run = Some(run);
        g.tick_script_run_budget(0);
        assert!(matches!(g.script_run.as_ref().unwrap().wait,ScriptWait::Freeze {..}));
        for _ in 0..MT {
            g.tick_npcs();
            g.tick_native_field_tasks();
            g.tick_field_movement_sprite_callbacks();
            g.tick_script_run_budget(0);
            assert_eq!((g.npcs[other].px,g.npcs[other].py),before, "other single movement is paused, not finished");
            assert_eq!(g.npc_frame(&g.npcs[other]),pose);
        }
        assert!(g.npcs[selected].walking_to.is_none());
        assert!(g.npcs[selected].frozen_frame.is_some());
        assert_eq!(g.script_run.as_ref().unwrap().wait,ScriptWait::None);
        let mut run = g.script_run.take().unwrap();
        run.frames = vec![("EventScript_ReleaseEnd".into(),0)];
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {cmd:"release",args:vec![]});
        g.step_script(&mut run);
        assert!(g.npcs.iter().all(|n| n.frozen_frame.is_none()));
        g.tick_npcs();
        assert!(g.npcs[other].px > before.0, "release resumes the interrupted single movement");
    }

    #[test]
    fn successful_legacy_movement_callback_defers_the_next_opcode() {
        use firered_data::movement::Instruction;
        for moving in [false, true] {
            let mut g = game_on("PalletTown",10,10);
            let owner = g.live_scene_object("1").unwrap();
            for i in 0..g.npcs.len() {g.freeze_npc(i);}
            if moving {
                assert!(g.queue_script_movement(MovementTask::new(Some(owner),vec![
                    Instruction::Delay(4),Instruction::StepEnd])));
            }
            let mut run = ScriptRun {ram:Default::default(),engine:ScriptEngine::Legacy,
                label:"BirthIsland_Harbor_EventScript_Sailor".into(),owner:Some(owner),
                frames:vec![("EventScript_ReleaseEnd".into(),0)],last_trainer:None,
                text_pointer:None,wait:ScriptWait::None,delay:0};
            g.stub_stmt=Some(firered_data::object_scripts::Stmt {cmd:"waitmovement",args:vec!["1"]});
            assert!(matches!(g.step_script(&mut run),ScriptFlow::Wait));
            assert_eq!(run.wait,ScriptWait::Movement {map:"PalletTown".into(),local_id:1});
            assert_eq!(g.object_movement_pending("PalletTown",1),moving);
            g.stub_stmt=Some(firered_data::object_scripts::Stmt {cmd:"setvar",args:vec!["VAR_0x8006","123"]});
            g.script_run=Some(run);
            let mut successful_poll=false;
            for _ in 0..32 {
                idle_frames(&mut g,1);
                assert_eq!(g.vars.get("VAR_0x8006"),0,"predicate poll cannot execute next bytecode");
                assert!(g.stub_stmt.is_some(),"next opcode remains unfetched during native polling");
                if g.script_run.as_ref().is_some_and(|r|r.wait==ScriptWait::None) {
                    successful_poll=true;break;
                }
            }
            assert!(successful_poll,"actual Task50 finishes before native predicate success");
            assert!(!g.object_movement_pending("PalletTown",1));
            assert!(g.script_lock,"running context retains field control across the boundary");
            idle_frames(&mut g,1);
            assert_eq!(g.vars.get("VAR_0x8006"),123,"following callback executes the opcode");
            assert!(g.stub_stmt.is_none());
        }
    }

    #[test]
    fn successful_legacy_freeze_callback_defers_the_next_opcode() {
        for selected in [false, true] {
            let mut g = game_on("PalletTown", 10, 10);
            let owner = g.live_scene_object("1").unwrap();
            g.select_object_event(owner);
            g.npcs[owner].walking_to = None;
            g.npcs[owner].walk_in_place = false;
            let mut run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
                label:"BirthIsland_Harbor_EventScript_Sailor".into(),owner:Some(owner),
                frames:vec![("EventScript_ReleaseEnd".into(),0)],last_trainer:None,
                text_pointer:None,wait:ScriptWait::None,delay:0};
            g.begin_object_freeze(&mut run, selected);
            g.script_run = Some(run);
            g.stub_stmt = Some(firered_data::object_scripts::Stmt {
                cmd:"setvar",args:vec!["VAR_0x8006","123"]});
            g.tick_legacy_script_run_budget(1);
            assert!(matches!(g.script_run.as_ref().unwrap().wait,ScriptWait::Freeze {..}),
                "stationary actors still wait for the real Task80 pass");
            assert_eq!(g.vars.get("VAR_0x8006"),0);
            g.tick_native_field_tasks();
            g.tick_field_movement_sprite_callbacks();
            g.tick_legacy_script_run_budget(1);
            assert_eq!(g.script_run.as_ref().unwrap().wait,ScriptWait::None);
            assert_eq!(g.vars.get("VAR_0x8006"),0,"successful native callback cannot execute bytecode");
            assert!(g.stub_stmt.is_some(),"the next opcode has not been fetched");
            assert!(g.script_lock,"controls stay owned between callbacks");
            g.tick_legacy_script_run_budget(1);
            assert_eq!(g.vars.get("VAR_0x8006"),123,"next callback executes bytecode");
            assert!(g.stub_stmt.is_none());
        }
    }

    #[test]
    fn lock_waits_for_the_players_current_tile_transition_before_the_next_command() {
        let mut g = game_on("Route1",10,10);
        g.actor.set_facing(Direction::Down);
        let mut pad = InputState::new();
        pad.press(GbButton::Down); pad.begin_frame();
        g.update(&pad);
        assert!(g.actor.is_moving());
        let mut run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,label:"BirthIsland_Harbor_EventScript_Sailor".into(),owner:None,
            frames:vec![("EventScript_ReleaseEnd".into(),0)],last_trainer:None, text_pointer: None,wait:ScriptWait::None,delay:0};
        g.begin_object_freeze(&mut run,false);
        g.script_run = Some(run);
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {cmd:"setvar",args:vec!["VAR_0x8006","123"]});
        idle_frames(&mut g,1);
        assert!(g.actor.is_moving());
        assert_eq!(g.vars.get("VAR_0x8006"),0,"native callback still waits for the player");
        idle_frames(&mut g,MT as u32 + 2);
        assert!(!g.actor.is_moving());
        assert_eq!(g.actor.tile(),(10,11),"locking did not abort the tile transition");
        assert_eq!(g.vars.get("VAR_0x8006"),123,"next script command resumes after stopping");
    }

    // These tests observe canonical Task50 channels and the actual held leaf.
    // MovementTask Vec is only the explicit legacy/nonregistered engine path.
    fn native_observer_held(g: &FireRedGame, owner: ObjectSlotOwner) -> Option<&MovementTask> {
        g.native_held_executors().find(|executor| executor.owner() == owner)
    }

    fn native_observer_registration_count(g: &FireRedGame) -> usize {
        let Some(task) = g.native_field_tasks.pool.slots.iter().find(|task|
            task.active && task.function == crate::field_tasks::Function::ScriptMovement) else { return 0; };
        (0..16).filter(|&index| {
            let packed = task.data[1 + index / 2] as u16;
            ((packed >> ((index % 2) * 8)) as u8) != 0xff
        }).count()
    }

    fn native_observer_channel_by_id(g: &FireRedGame, map: &str, local_id: u16) -> Option<usize> {
        let owner = g.movement_object_owner(map, local_id)?;
        g.native_movement_channel(g.object_slot_for(owner)?)
    }

    #[test]
    fn frozen_objects_unfreeze_for_script_actions_and_new_objects_start_free() {
        use firered_data::movement::{Instruction,Dir};
        let mut g = game_on("PalletTown",10,10);
        let selected = g.live_scene_object("1").unwrap();
        let mut run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,label:"BirthIsland_Harbor_EventScript_Sailor".into(),owner:Some(selected),
            frames:vec![("EventScript_ReleaseEnd".into(),0)],last_trainer:None, text_pointer: None,wait:ScriptWait::None,delay:0};
        g.begin_object_freeze(&mut run,false);
        assert!(g.npcs[selected].frozen_frame.is_some());
        let mut newcomer = g.npcs[selected].clone();
        newcomer.local_id_num = 99;
        newcomer.frozen_frame = None; // fresh template initialization
        let newcomer = g.spawn_runtime_npc(newcomer).unwrap();
        assert!(g.npcs[newcomer].frozen_frame.is_none(), "freezeall is an operation on current objects");
        assert!(g.queue_script_movement(MovementTask::new(Some(selected),vec![
            Instruction::Delay(4),Instruction::Face(Dir::Right),Instruction::StepEnd])));
        let slot = g.object_slot_for(ObjectSlotOwner::Npc(selected)).unwrap();
        let channel = g.native_movement_channel(slot).unwrap();
        idle_frames(&mut g, 1);
        assert_eq!(g.object_held[slot], Some(HeldMovement::Running));
        assert!(g.npcs[selected].frozen_frame.is_none(), "issuing held movement unfreezes its object");
        for _ in 0..16 {
            if g.native_movement_channel_finished(channel) { break; }
            idle_frames(&mut g, 1);
        }
        assert!(g.native_movement_channel_finished(channel), "real Task50 observed StepEnd");
        assert_eq!(g.npcs[selected].facing,Direction::Right);
        assert!(g.npcs[selected].frozen_frame.is_some(), "finished script movement freezes its object");
        // Even an already stationary lock must yield to its native callback.
        assert!(matches!(run.wait,ScriptWait::Freeze {..}));
        g.script_run = Some(run);
        g.tick_script_run_budget(0);
        assert_eq!(g.script_run.as_ref().unwrap().wait,ScriptWait::None);
    }

    #[test]
    fn locked_objects_stop_wandering() {
        let mut g = game_on("ViridianCity_PokemonCenter_1F", 7, 4);
        let wanderer = g
            .npcs
            .iter()
            .position(|n| n.movement == NpcMovement::WanderAround)
            .expect("the lobby's wandering youngster");
        let tile = |g: &FireRedGame| g.npcs[wanderer].tile();
        let mut input = InputState::new();
        // Free run: it moves within its range — twice, so the walk we then
        // freeze is a fresh one (the AI's own pace is a few hundred frames).
        let start = tile(&g);
        let mut moves = 0;
        for _ in 0..1200 {
            input.begin_frame();
            g.update(&input);
            if tile(&g) != start {
                moves += 1;
                if moves >= 2 {
                    break;
                }
            }
        }
        assert!(moves >= 2, "the wanderer walks when nothing holds it ({moves})");
        // `lockall` freezes it where it stands.
        g.script_lock_all = true;
        g.freeze_npc(wanderer);
        let held = tile(&g);
        for _ in 0..300 {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(tile(&g), held, "a locked object stays put");
        // …and releasing lets it walk again.
        g.script_lock_all = false;
        g.unfreeze_npcs();
        let after = tile(&g);
        let mut again = false;
        for _ in 0..600 {
            input.begin_frame();
            g.update(&input);
            if tile(&g) != after {
                again = true;
                break;
            }
        }
        assert!(again, "and walks once the script releases");
    }

    /// Original script.c326-345 locks the running global context before
    /// RunScriptCommand, even when the current bytecode has no explicit lock.
    /// Completion unlocks it. RunScriptImmediately is a separate context; it
    /// must not be confused with a global script paused on a native delay.
    #[test]
    fn global_context_holds_player_during_delay_and_unlocks_on_end() {
        let mut g = game_on("PalletTown", 8, 9);
        let x0 = g.actor.tile().0;
        g.script_lock = true;
        let mut input = InputState::new();
        for _ in 0..8 {
            input.begin_frame();
            input.press(GbButton::Right);
            g.update(&input);
        }
        assert_eq!(g.actor.tile().0, x0, "a locked script holds the player");
        assert!(g.debug_server_state()["locked"].as_bool().unwrap());
        g.script_lock = false;
        input.begin_frame();
        input.press(GbButton::Right);
        g.update(&input);
        for _ in 0..20 {
            input.begin_frame();
            g.update(&input);
        }
        assert!(g.actor.tile().0 > x0, "and the release hands the field back");
        // Finish the previous physical step before declaring the isolated
        // delay/end entry; locking controls does not teleport a moving actor.
        idle_frames(&mut g,20);
        assert!(!g.actor.is_moving());
        // Controlled entry at the real corpus END, after a 30-callback delay.
        // Use a resolvable program, not an absent-label completion or a stub.
        // No state writes occur after this entry fixture is installed.
        let entry="PalletTown_EventScript_FatMan";
        let program=firered_data::object_scripts::get(entry).unwrap();
        let end_pc=program.stmts[entry].iter().position(|stmt|stmt.cmd=="end").unwrap();
        g.script_run = Some(ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,
            label: entry.to_string(),
            owner: None,
            frames: vec![(entry.to_string(), end_pc)],
            last_trainer: None, text_pointer: None,
            wait: ScriptWait::None,
            delay: 30,
        });
        let x1 = g.actor.tile().0;
        input.begin_frame();
        input.press(GbButton::Right);
        g.update(&input);
        for _ in 0..20 {
            input.begin_frame();
            input.press(GbButton::Right);
            g.update(&input);
        }
        assert_eq!(g.actor.tile().0,x1,"the running global context owns field controls");
        assert!(g.script_lock);
        assert_eq!(g.script_run.as_ref().unwrap().delay,9);
        idle_frames(&mut g,9);
        assert_eq!(g.script_run.as_ref().unwrap().delay,0);
        assert!(g.script_lock,"native-success callback has not run END bytecode");
        idle_frames(&mut g,1);
        assert!(g.script_run.is_none()&&!g.script_lock,"END actually releases the global context");
        assert!(g.script_gaps.is_empty(),"no missing-label completion: {:?}",g.script_gaps);
        input.begin_frame();input.press(GbButton::Right);g.update(&input);
        for _ in 0..20 {input.begin_frame();g.update(&input);}
        assert!(g.actor.tile().0>x1,"ordinary movement resumes after actual END");
    }

    /// OPTION retains its measured loader. Pokédex and Trainer Card use
    /// independently tested native callback owners. The remaining measured
    /// START-menu rows use their previous load walks.
    /// Trainer Card initialization is tested separately against original CB2
    /// callbacks instead of the former aggregate 53-frame black hold. The
    /// Pokédex row's own fade is a no-op (28 frames of black and then the page,
    /// `startY == targetY == 0`, docs/regression-m653 §5).
    #[test]
    fn the_other_menu_rows_fade_through_their_own_loads() {
        let mut g = game_on("PalletTown", 8, 9);
        g.set_flag("FLAG_SYS_POKEDEX_GET");
        for (row, page, load) in [
            ("OPTION", crate::battle::EntryPage::Option, 34u32),
        ] {
            let mut g = game_on("PalletTown", 8, 9);
            if row == "POKéDEX" {
                g.set_flag("FLAG_SYS_POKEDEX_GET");
            }
            press(&mut g, GbButton::Start);
            menu_cursor_to(&mut g, row);
            // The A has to be raw: `press` waits the entry out.
            let mut input = InputState::new();
            input.begin_frame();
            input.press(GbButton::A);
            g.update(&input);
            input.release(GbButton::A);
            let (mut fade_out, mut black, mut fade_in) = (0, 0, 0);
            let entry = |g: &FireRedGame| g.menu.as_ref().and_then(|m| m.menu_entry);
            while let Some(phase) = entry(&g) {
                let y = g.menu.as_ref().unwrap().fade_y();
                match phase {
                    crate::battle::MenuEntry::FadeOut(_) => fade_out += 1,
                    crate::battle::MenuEntry::Load(_, _) => {
                        black += 1;
                        assert_eq!(y, 16, "{row}: the loaders' hold is black");
                    }
                    crate::battle::MenuEntry::FadeIn(_) => fade_in += 1,
                    crate::battle::MenuEntry::ReturnToRoot(_) => panic!("entry test unexpectedly returning"),
                }
                input.begin_frame();
                input.press(GbButton::B); // swallowed for the whole entry
                g.update(&input);
            }
            // The phases' own frames include the boundary that lands them, so
            // the counted spans are the probes' numbers plus one (the A's own
            // frame for the fade-out, the last ladder frame for the fade-in);
            // the black hold is exact.
            assert_eq!(fade_out, 17, "{row}: the START menu's own fade-out");
            assert_eq!(black, load, "{row}: its own loaders");
            let expect_fade_in = if page == crate::battle::EntryPage::Pokedex { 1 } else { 17 };
            assert_eq!(fade_in, expect_fade_in, "{row}: its own fade-in");
            assert_eq!(
                g.menu.as_ref().map(|m| m.state),
                Some(page.state()),
                "{row}: landed on the right page"
            );
        }
    }

    /// Leaving the storage page (M654): `Task_OnBPressed`'s 「Continue BOX?」
    /// (**YES keeps the boxes up, NO leaves**), then the CRT turn-off — the
    /// window closing 20 rows a side for four frames, the beam closing 20 px a
    /// side for seven, 26 frames of black while the field reloads, and the PC
    /// root menu fading back in over 16. The ROM's own 87 frames carry a
    /// 35-frame stall in the middle of that fade which the report says not to
    /// copy (docs/regression-m653 §2); the landing is the root menu, not the
    /// field (`FieldTask_ReturnToPcMenu`).
    #[test]
    fn leaving_the_pc_storage_runs_the_turn_off() {
        use dotzuki_engine::render_config::RenderConfig;
        init_keys();
        let mut g = game_on("Route4_PokemonCenter_1F", 11, 2);
        enter_pc_boxes(&mut g);
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 1, "in the boxes");
        // CreateYesNoMenu starts on NO; choose YES explicitly to stay.
        press(&mut g, GbButton::B);
        pc_wait_task(&mut g, "Exit(false, 2)");
        assert_eq!(pc_state(&g)["choice"].as_u64(), Some(1), "NO is the original prompt default");
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        pc_wait_task(&mut g, "Main");
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 1, "YES stays in the boxes");
        assert!(pc_state(&g)["message"].as_str().unwrap().is_empty(), "and the prompt closes");
        // NO runs the chain, after the original prompt setup callback.
        press(&mut g, GbButton::B);
        pc_wait_task(&mut g, "Exit(false, 2)");
        assert_eq!(pc_state(&g)["choice"].as_u64(), Some(1), "second prompt starts on NO again");
        press(&mut g, GbButton::A);
        pc_wait_until(&mut g, "CRT turn-off starts", |g| {
            g.pc_menu.as_ref().is_some_and(|p| p.exit.is_some())
        });
        let exit = |g: &FireRedGame| g.pc_menu.as_ref().and_then(|p| p.exit);
        assert!(exit(&g).is_some(), "the turn-off starts");
        let mut input = InputState::new();
        let (mut v, mut h, mut load, mut fade) = (0, 0, 0, 0);
        while let Some(phase) = exit(&g) {
            match phase {
                PcExit::TurnOffV(_) => v += 1,
                PcExit::TurnOffH(_) => h += 1,
                PcExit::Load(_) => load += 1,
                PcExit::Fade(_) => fade += 1,
            }
            input.begin_frame();
            input.press(GbButton::B); // swallowed while the screen turns off
            g.update(&input);
            assert!(g.pc_menu.is_some(), "the terminal stays up");
        }
        assert_eq!((v, h, load, fade), (4, 7, 26, 16), "the turn-off's own split");
        let pc = g.pc_menu.as_ref().unwrap();
        assert_eq!(pc.page, 0, "back on the PC root menu, not the field");
        assert_eq!(pc.cursor, 0, "its cursor is back on the storage row");
        // The two sweeps' geometry: 121, 81, 41 and 1 row left, then a beam
        // closing 20 px a side from 100 to nothing.
        let rows_visible = |half: i32| {
            let mut f = FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::rgb(255, 255, 255),
            );
            pc_black_outside_rows(&mut f, half);
            (0..SCREEN_H as u32)
                .filter(|y| {
                    f.get_pixel(SCREEN_W as u32 / 2, *y).map(|c| (c.r, c.g, c.b))
                        != Some((0, 0, 0))
                })
                .count()
        };
        assert_eq!(
            [rows_visible(60), rows_visible(40), rows_visible(20), rows_visible(0)],
            [121, 81, 41, 1]
        );
        let beam_px = |half: i32| {
            let mut f = FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::rgb(255, 255, 255),
            );
            pc_crt_beam(&mut f, half);
            (0..SCREEN_H as u32)
                .flat_map(|y| (0..SCREEN_W as u32).map(move |x| (x, y)))
                .filter(|(x, y)| {
                    f.get_pixel(*x, *y).map(|c| (c.r, c.g, c.b)) != Some((0, 0, 0))
                })
                .count()
        };
        assert_eq!([beam_px(100), beam_px(20), beam_px(-20)], [400, 80, 0]);
    }

    /// Leaving the storage page (`Task_OnBPressed`'s 「Continue BOX?」, NO) and
    /// waiting out the CRT turn-off (M654).
    fn leave_pc_storage(g: &mut FireRedGame) {
        pc_wait_task(g, "Exit(false, 2)");
        press(g, GbButton::Down); // NO; YES would keep the boxes up
        press(g, GbButton::A);
        pc_wait_until(g, "storage hands back to the CRT task", |g| {
            g.pc_menu.as_ref().is_some_and(|p| p.exit.is_some())
        });
        while g.pc_menu.as_ref().is_some_and(|p| p.exit.is_some()) {
            pump_frames(g, 1);
        }
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 0, "back at the PC root");
    }

    /// These waits advance the production task callbacks; none installs a
    /// controller state or bypasses storage's input ownership.
    fn pc_wait_until(g: &mut FireRedGame, why: &str, ready: impl Fn(&FireRedGame) -> bool) {
        for _ in 0..1000 {
            if ready(g) { return; }
            pump_frames(g, 1);
        }
        panic!("{why}: PC callbacks did not finish: {:?}",
            g.pc_menu.as_ref().and_then(|p| p.storage.as_ref()).map(|s| s.debug()));
    }

    fn pc_state(g: &FireRedGame) -> serde_json::Value {
        g.pc_menu.as_ref().expect("PC is open").storage.as_ref()
            .expect("the actual storage controller is present").debug()
    }

    fn pc_wait_task(g: &mut FireRedGame, task: &str) {
        pc_wait_until(g, task, |g| {
            g.pc_menu.as_ref().and_then(|p| p.storage.as_ref())
                .is_some_and(|s| s.debug()["task"].as_str() == Some(task))
        });
    }

    fn pc_nav(g: &mut FireRedGame, key: GbButton) {
        pc_wait_task(g, "Main");
        press(g, key);
        pc_wait_task(g, "Main");
    }

    /// Select an original action-popup row by its source enum id. Normal A
    /// opens the popup, and its two setup callbacks run before row input.
    fn pc_choose_action(g: &mut FireRedGame, action: u64) {
        pc_wait_task(g, "Main");
        press(g, GbButton::A);
        pc_wait_task(g, "Selected(2)");
        let popup = pc_state(g)["popup"].clone();
        let rows = popup["rows"].as_array().expect("source action popup rows");
        let row = rows.iter().position(|id| id.as_u64() == Some(action))
            .expect("requested original row is reachable");
        for _ in 0..row { press(g, GbButton::Down); }
        assert_eq!(pc_state(g)["popup"]["cursor"].as_u64(), Some(row as u64));
        press(g, GbButton::A);
    }

    fn pc_open_root_option(g: &mut FireRedGame, option: usize) {
        let pc = g.pc_menu.as_ref().unwrap();
        assert_eq!(pc.page, 0);
        assert!(!pc.selecting && pc.msgs.is_empty());
        let current = pc.cursor;
        for _ in option..current { press(g, GbButton::Up); }
        for _ in current..option { press(g, GbButton::Down); }
        press(g, GbButton::A);
        pump_pc_entry(g);
        pc_wait_task(g, "Main");
    }

    fn enter_pc_option(g: &mut FireRedGame, option: usize) {
        if !g.pc_menu.as_ref().is_some_and(|p|p.kind==PcKind::Field&&!p.selecting&&p.page==0) {
            press(g,GbButton::Up);press(g,GbButton::A);
            pc_script_until(g,|g|g.multichoice.is_some());
            press(g,GbButton::A);
            pc_script_until(g,|g|g.field_pc.owns(pc_field::Service::Storage));
        }
        pc_open_root_option(g, option);
    }

    fn pc_change_box(g: &mut FireRedGame, box_index: usize) {
        pc_wait_task(g, "Main");
        if pc_state(g)["area"].as_u64() != Some(2) { pc_nav(g, GbButton::Start); }
        assert_eq!(pc_state(g)["area"].as_u64(), Some(2), "the original box title owns box scrolling");
        for _ in 0..g.pc_boxes.len() {
            if g.pc_box_cursor == box_index { return; }
            pc_nav(g, GbButton::Right);
        }
        panic!("the title did not scroll to box {box_index}");
    }

    fn pc_choose_deposit_box(g: &mut FireRedGame, box_index: usize) {
        pc_wait_task(g, "Deposit(1)");
        for _ in 0..g.pc_boxes.len() {
            if pc_state(g)["deposit_box"].as_u64() == Some(box_index as u64) { return; }
            press(g, GbButton::Right);
        }
        panic!("ChooseBox did not reach box {box_index}");
    }

    /// Declarative render data only: use physical cells and keep the save's
    /// unique Mon owner plus slot map paired on every fixture mutation.
    fn pc_box_fixture(g: &mut FireRedGame, box_index: usize, mons: Vec<(usize, firered_data::Mon)>) {
        let occupied: Vec<_> = g.pc_boxes[box_index].occupied_slots().map(|(slot, _)| slot).collect();
        for slot in occupied { g.pc_boxes[box_index].remove_slot(slot).unwrap(); }
        for (slot, mon) in mons { assert!(g.pc_boxes[box_index].insert_slot(slot, mon).unwrap().is_none()); }
    }

    fn pc_render_cursor(g: &mut FireRedGame, area: crate::storage_cursor::Area, slot: u8) {
        g.pc_menu.as_mut().unwrap().storage.as_mut().unwrap().fixture_cursor(area, slot);
    }
    /// Older backdrop PNGs use approximate expanded colors. ReadGbaPalette
    /// expands the underlying RGB555 channels with integer c*255/31; the
    /// independent storage palette C fixture checks that conversion exactly.
    fn pc_source_rgb(rgb: [u8; 3]) -> [u8; 3] {
        rgb.map(|channel| (u16::from(channel >> 3) * 255 / 31) as u8)
    }

    /// The PC storage screen's own turn-on (M654): the fade, the loaders'
    /// black and the CRT sweep. A fixture that opens the storage page waits
    /// it out here — the tests that *measure* it drive the frames themselves.
    fn pump_pc_entry(g: &mut FireRedGame) {
        let mut input = InputState::new();
        while g
            .pc_menu
            .as_ref()
            .is_some_and(|p| p.enter.is_some())
        {
            input.begin_frame();
            g.update(&input);
        }
    }

    /// A page's own entry (the party page's `ShowPartyMenu` M650, the bag's
    /// `CB2_OpenBagMenu` M651): the START menu's fade-out, the page's loaders'
    /// black hold and its fade-in. Nothing else can run until it lands, so a
    /// fixture that opens such a page steps through it here — the tests that
    /// *measure* one drive the frames themselves.
    fn pump_menu_entry(g: &mut FireRedGame) {
        let mut input = InputState::new();
        for _ in 0..1000 {
            let loading = g.menu.as_ref().is_some_and(|m| m.menu_entry.is_some())
                || g.native_party_choose.as_ref().is_some_and(|host| {
                    let state = host.debug();
                    matches!(state["scene"].as_str(), Some("FieldEntry" | "Party"))
                        && state["ready"] != true
                })
                || g.trainer_card_entry.is_some() || g.trainer_card_return.is_some()
                || g.trainer_card.as_ref().is_some_and(|card| !card.input_ready());
            if !loading { return; }
            input.begin_frame();
            g.update(&input);
        }
        panic!("page callback did not become ready");
    }

    /// Idle `frames` frames with nothing pressed — lets a running animation
    /// (a ball throw, a move script) tick out on its own clock.
    fn pump_frames(g: &mut FireRedGame, frames: u32) {
        let mut input = InputState::new();
        for _ in 0..frames {
            input.begin_frame();
            g.update(&input);
        }
    }

    /// See a strength push's own scene out (`Task_BumpBoulder`, M810): the
    /// boulder's step runs 24 frames and the landing (`DoBoulderFinish`) lands
    /// the frame after — a test that only holds the direction sees the boulder
    /// still in place.
    fn wait_for_the_push(g: &mut FireRedGame) {
        for _ in 0..80 {
            if g.boulder_push.is_none() {
                return;
            }
            pump_frames(g, 1);
        }
        panic!("the push never landed");
    }

    /// M592 探针：地图边缘之外的动态 tile 动吗？
    ///
    /// 站在 Route 19 的左缘，屏幕左侧几列画的是**邻居图 Route 20** 的 tile
    /// （`tile_source` 走连接），右侧是 Route 19 自己的水。相隔一个水动画周期
    /// 渲染两帧：自家那片必须变（对照），邻居那片**也应该变**——原作里两边是
    /// 同一套已载入的 tileset，动画只会写到 tileset 的 tile 数据上。
    #[test]
    fn tiles_beyond_the_map_edge_animate_too() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route19", 2, 20);
        let mut input = InputState::new();
        let shot = |g: &mut FireRedGame| {
            let mut fb = FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::rgb(0, 0, 0),
            );
            g.draw(&mut fb);
            fb
        };
        let a = shot(&mut g);
        for _ in 0..20 {
            input.begin_frame();
            g.update(&input);
        }
        let b = shot(&mut g);
        let band = |fb: &FrameBuffer, x0: i32, x1: i32| -> Vec<[u8; 4]> {
            let mut v = Vec::new();
            for y in 0..SCREEN_H {
                for x in x0..x1 {
                    let i = (y as usize * SCREEN_W as usize + x as usize) * 4;
                    v.push([fb.data[i], fb.data[i + 1], fb.data[i + 2], fb.data[i + 3]]);
                }
            }
            v
        };
        let (own_a, own_b) = (band(&a, 96, 160), band(&b, 96, 160));
        let (nb_a, nb_b) = (band(&a, 0, 64), band(&b, 0, 64));
        let changed = |x: &[[u8; 4]], y: &[[u8; 4]]| x.iter().zip(y).filter(|(p, q)| p != q).count();
        let own = changed(&own_a, &own_b);
        let nb = changed(&nb_a, &nb_b);
        assert!(own > 0, "the control band (own water) is static");
        assert!(
            nb > 0,
            "the band beyond the edge (Route 20's water across the connection) is static: own changed {own}px"
        );
    }

    /// M592 探针（border 版）：**没有连接**的那一侧画的是地图自己的 border
    /// 块（`block_at` 环绕）。Route 19 是 24 宽、连接只有 up/left，所以在右缘
    /// (22,20) 时屏幕右侧那一带就是 border。它同样应当是动态水。
    #[test]
    fn border_band_beyond_the_edge_animates_too() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route19", 22, 20);
        let mut input = InputState::new();
        let shot = |g: &mut FireRedGame| {
            let mut fb = FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::rgb(0, 0, 0),
            );
            g.draw(&mut fb);
            fb
        };
        let a = shot(&mut g);
        for _ in 0..20 {
            input.begin_frame();
            g.update(&input);
        }
        let b = shot(&mut g);
        let band = |fb: &FrameBuffer, x0: i32, x1: i32| -> Vec<[u8; 4]> {
            let mut v = Vec::new();
            for y in 0..SCREEN_H {
                for x in x0..x1 {
                    let i = (y as usize * SCREEN_W as usize + x as usize) * 4;
                    v.push([fb.data[i], fb.data[i + 1], fb.data[i + 2], fb.data[i + 3]]);
                }
            }
            v
        };
        let changed = |x: &[[u8; 4]], y: &[[u8; 4]]| x.iter().zip(y).filter(|(p, q)| p != q).count();
        // Control: the middle of the screen is Route 19's own water.
        let own = changed(&band(&a, 96, 160), &band(&b, 96, 160));
        // The border band on the right edge. Camera = px + 8 - 120, so with the
        // player at (22,20) the map ends at screen x = 24*16 - 240 = 144.
        let border = changed(&band(&a, 152, SCREEN_W), &band(&b, 152, SCREEN_W));
        assert!(own > 0, "the control band (own water) is static");
        assert!(
            border > 0,
            "the border band past the map edge is static: own changed {own}px"
        );
    }

    /// 用户报的现象：**Pallet Town 最底部看下面的水，只有一部分 tile 在动**。
    ///
    /// 下面那一带画的是南邻 Route 21 的 tile（`tile_source` 走连接），而两张图
    /// 用的是同一套 tileset、端口却各解码一份——动画只写当前图那一份时，邻居那
    /// 份就永远是静止的。这条测试站到 (12,19)（最后一行），比较屏幕最下方那一带
    /// 相隔 20 帧的两帧。
    #[test]
    fn the_water_below_pallet_town_animates() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("PalletTown", 12, 19);
        let mut input = InputState::new();
        let shot = |g: &mut FireRedGame| {
            let mut fb = FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::rgb(0, 0, 0),
            );
            g.draw(&mut fb);
            fb
        };
        let a = shot(&mut g);
        for _ in 0..20 {
            input.begin_frame();
            g.update(&input);
        }
        let b = shot(&mut g);
        // The neighbour's rows start at screen y = (20 * 16) - cam_y; the
        // camera centres the player, so the last ~40 rows are Route 21.
        let band = |fb: &FrameBuffer, y0: i32| -> Vec<[u8; 4]> {
            let mut v = Vec::new();
            for y in y0..SCREEN_H {
                for x in 0..SCREEN_W {
                    let i = (y as usize * SCREEN_W as usize + x as usize) * 4;
                    v.push([fb.data[i], fb.data[i + 1], fb.data[i + 2], fb.data[i + 3]]);
                }
            }
            v
        };
        let changed = |x: &[[u8; 4]], y: &[[u8; 4]]| x.iter().zip(y).filter(|(p, q)| p != q).count();
        let below = changed(&band(&a, 152), &band(&b, 152));
        assert!(
            below > 0,
            "the water below Pallet Town's edge (Route 21's copy of the tileset) is static"
        );
    }

    /// Wait out a wall bump: the collide's walk-in-place is a held movement, so
    /// `TryInterruptObjectEventSpecialAnim` (src/field_player_avatar.c:147-172)
    /// swallows the pad for the beat's frames — a test that presses into an
    /// obstacle and then means to walk has to let it finish.
    fn settle_bump(g: &mut FireRedGame) {
        for _ in 0..BUMP_FRAMES {
            let mut input = InputState::new();
            input.begin_frame();
            g.update(&input);
            if g.bump_frames == 0 {
                break;
            }
        }
    }

    /// Hold `dir` for `frames` *walking* frames (one per pixel): the turn beat
    /// the press may cost first is run on top (M994 — `PlayerTurnInPlace`'s
    /// eight frames, exactly the condition the field's own dispatcher reads:
    /// from standing, facing elsewhere, not already a walker). Callers mean
    /// "walk this far"; the beat is not theirs to assert. A press into an
    /// obstacle still spends its frames on the spot (no movement, no beat).
    fn step(g: &mut FireRedGame, dir: GbButton, frames: u32) {
        let mut input = InputState::new();
        input.press(dir);
        let beat = !g.bike_riding
            && !g.actor.is_moving()
            && !g.walk_moving
            && match dir {
                GbButton::Up => Direction::Up,
                GbButton::Down => Direction::Down,
                GbButton::Left => Direction::Left,
                _ => Direction::Right,
            } != g.actor.facing();
        for _ in 0..frames + if beat { TURN_BEAT_FRAMES } else { 0 } {
            input.begin_frame();
            g.update(&input);
        }
        settle_script_opening(g);
        pump_warp(g); // complete a door cutscene started mid-hold (M268)
        pump_menu(g);
        pump_encounter(g);
        pump_sight(g);
        pump_trainer_intro(g);
    }

    /// Hold `dir` until the actor stands on `tile`, a script takes the field
    /// (the coord row's own scene) or `frames` run out — then release.  A
    /// fixed-length hold either stops short of the row or walks through it
    /// (M1064: the fence row and the gates' rows are one tile wide).
    pub(super) fn step_onto(g: &mut FireRedGame, dir: GbButton, tile: (i32, i32), frames: u32) {
        let mut input = InputState::new();
        input.press(dir);
        for _ in 0..frames {
            input.begin_frame();
            g.update(&input);
            if g.actor.tile() == tile || g.script_lock || g.dialogue.is_some() {
                break;
            }
        }
        for _ in 0..8 {
            input.begin_frame(); // the release frame
            g.update(&input);
        }
    }

    #[test]
    fn warp_into_players_house_and_back() {
        // Door warps: stand below the door (6,8), hold Up facing the warp-door
        // tile (6,7). The door tile is collision=1 (never stepped on) — the
        // game force-warps, so do we. Fires on the first stationary frame.
        let mut g = game_on("PalletTown", 6, 8);
        g.story_flags.push("pika_intro_seen".into()); // skip the pika intro
        step(&mut g, GbButton::Up, 1);
        pump_warp(&mut g); // door cutscene (M268: 80 frames)
        assert_eq!(g.map.name(), "PalletTown_PlayersHouse_1F");
        assert_eq!(g.actor.tile(), (4, 8)); // dest warp 1 = indoor exit mat

        // Exit mat is a SOUTH arrow warp: standing on it + holding Down warps out.
        step(&mut g, GbButton::Down, 1);
        assert_eq!(g.map.name(), "PalletTown");
        assert_eq!(g.actor.tile(), (6, 8)); // door warp plus Task_ExitDoor's walk down
    }
