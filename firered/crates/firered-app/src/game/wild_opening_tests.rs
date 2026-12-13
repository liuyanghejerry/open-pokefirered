//! Actual wild admission and Game callbacks; no window, output device or save.
use super::*;

#[test]
fn wild_held_items_are_assigned_once_at_init_video_after_the_vblank_draw() {
    for (seed, safari, legendary, expected) in [
        (0, false, false, "TINY_MUSHROOM"),
        (58, false, false, "BIG_MUSHROOM"),
        (7, false, false, "LEFTOVERS"),
        (0, true, false, "TINY_MUSHROOM"),
        (0, false, true, "LEFTOVERS"),
    ] {
        let mut g = fixture("PARAS", false);
        g.prepared_enemy_mon.as_mut().unwrap().held_item = Some("LEFTOVERS".into());
        g.safari_active = safari;
        if safari { g.bag.add("SAFARI_BALL", 30); }
        g.legendary_battle = legendary;
        g.start_wild_battle("PARAS", 5);
        assert_eq!(g.battle.as_ref().unwrap().enemy.held_item.as_deref(), Some("LEFTOVERS"));
        g.rng = firered_data::encounters::EncounterRng::from_native_state(seed);
        let mut expected_rng = g.rng.clone();
        expected_rng.next(0x1_0000); // The first Game frame's VBlank.
        if !legendary { expected_rng.next(0x1_0000); }
        g.update(&InputState::new());
        let b = g.battle.as_ref().unwrap();
        assert_eq!(b.single_opening_debug().unwrap()["stage"], "StartBattle");
        assert_eq!(b.enemy.held_item.as_deref(), Some(expected));
        assert_eq!((g.rng.state(), g.rng.calls()), (expected_rng.state(), expected_rng.calls()));
        capture(&mut g, "held_item_init"); // Drawing cannot reassign or advance RNG.
        for _ in 0..4 {
            expected_rng.next(0x1_0000);
            g.update(&InputState::new());
            assert_eq!(g.battle.as_ref().unwrap().enemy.held_item.as_deref(), Some(expected));
            assert_eq!((g.rng.state(), g.rng.calls()), (expected_rng.state(), expected_rng.calls()));
        }
    }
}

#[test]
fn old_man_opening_consumes_the_none_item_draw_once() {
    let mut g = fixture("WEEDLE", false);
    g.tutorial_battle = true;
    g.prepared_enemy_mon.as_mut().unwrap().held_item = Some("LEFTOVERS".into());
    g.start_wild_battle("WEEDLE", 5);
    g.rng = firered_data::encounters::EncounterRng::from_native_state(0);
    let mut expected = g.rng.clone();
    expected.next(0x1_0000);
    for frame in 0..5 {
        expected.next(0x1_0000); // VBlankIntr
        if frame > 0 { expected.next(0x1_0000); } // VBlankCB_Battle after InitVideo
        g.update(&InputState::new());
        assert!(g.battle.as_ref().unwrap().enemy.held_item.is_none());
        assert_eq!((g.rng.state(), g.rng.calls()), (expected.state(), expected.calls()));
    }
}

#[test]
fn ordinary_thief_and_run_keep_the_assigned_mushroom_through_save_loading() {
    fn press(g: &mut FireRedGame, key: GbButton) {
        g.update(&InputState::new());
        let mut input = InputState::new(); input.press(key); g.update(&input);
    }
    fn advance(g: &mut FireRedGame, done: impl Fn(&FireRedGame) -> bool) {
        for frame in 0..6000 {
            if done(g) { return; }
            let mut input = InputState::new();
            if frame % 2 == 0 { input.press(GbButton::A); }
            g.update(&input);
        }
        panic!("wild item route did not finish: {}", g.debug_server_state());
    }
    let mut g = fixture("PARAS", false);
    g.party = vec![Mon::new(&g.pokedex, "KRABBY", 13, &["THIEF"])];
    g.start_wild_battle("PARAS", 5);
    g.rng = firered_data::encounters::EncounterRng::from_native_state(0);
    advance(&mut g, |g| g.battle.as_ref().unwrap().debug_phase() == "menu");
    assert_eq!(g.battle.as_ref().unwrap().enemy.held_item.as_deref(), Some("TINY_MUSHROOM"));
    press(&mut g, GbButton::A); // FIGHT
    press(&mut g, GbButton::A); // THIEF
    advance(&mut g, |g| g.battle.as_ref().unwrap().debug_phase() == "menu");
    let b = g.battle.as_ref().unwrap();
    assert_eq!(b.player.held_item.as_deref(), Some("TINY_MUSHROOM"));
    assert!(b.enemy.held_item.is_none());
    assert_eq!(b.player.moves[0].1, 9);
    assert!(g.party[0].held_item.is_none(), "field party waits for the battle return");
    press(&mut g, GbButton::Right); press(&mut g, GbButton::Down); press(&mut g, GbButton::A);
    advance(&mut g, |g| g.battle.is_none());
    assert_eq!(g.battle_outcome, 4);
    assert_eq!(g.party[0].held_item.as_deref(), Some("TINY_MUSHROOM"));
    let saved = firered_data::SaveState::from_json(&g.to_save().to_json()).unwrap();
    g.load_save(&saved);
    assert_eq!(g.party[0].held_item.as_deref(), Some("TINY_MUSHROOM"));
    assert_eq!(g.party[0].moves[0].1, 9);
}

fn fixture(species: &str, shiny: bool) -> FireRedGame {
    fixture_at("PalletTown", species, shiny)
}

pub(super) fn fixture_at(map: &str, species: &str, shiny: bool) -> FireRedGame {
    let mut g = FireRedGame::new(map).unwrap();
    for flag in ["oak_intro_seen", "pika_intro_seen", "starter_chosen"] {
        g.story_flags.push(flag.into());
    }
    g.set_flag("FLAG_SYS_POKEMON_GET");
    g.trainer_id = 0x12345678;
    g.text_speed = 2;
    g.battle_anim = false;
    let mut player = Mon::new(&g.pokedex, "CHARMANDER", 20, &["SCRATCH"]);
    player.ot_id = g.trainer_id;
    player.ot_name = g.player_name.clone();
    player.personality = 10000;
    g.party = vec![player];
    let mut enemy = Mon::new(&g.pokedex, species, 5, &["TACKLE"]);
    enemy.ot_id = g.trainer_id;
    enemy.apply_personality(if shiny { 0x444c } else { 10000 }, &g.pokedex);
    enemy.shiny = enemy.shiny_value() < 8;
    assert_eq!(enemy.shiny, shiny);
    g.prepared_enemy_mon = Some(enemy);
    g
}

#[test]
fn concealed_ghost_opening_preserves_identity_prompts_and_controls_through_menu() {
    let original: Vec<_> = include_str!("../../tests/fixtures/double_opening/ghost_concealed.txt")
        .lines()
        .filter_map(|s| s.strip_prefix("D,"))
        .collect();
    let raw = include_bytes!("../../../../assets/battle_native_text/intro_ghost_concealed.bin");
    let prompts: Vec<_> = raw
        .iter()
        .enumerate()
        .filter_map(|(i, &b)| (b == 0xfb).then_some(i + 1))
        .collect();
    assert_eq!(prompts.len(), 2, "both original paragraph prompts");
    for (species, shiny, event) in [
        ("GASTLY", false, false),
        ("GASTLY", true, false),
        ("MAROWAK", false, true),
    ] {
        for animations in [false, true] {
            let mut g = fixture_at("PokemonTower_3F", species, shiny);
            g.battle_anim = animations;
            g.pending_marowak = event;
            g.start_wild_battle(species, 5);
            let pp = g.battle.as_ref().unwrap().player.moves.clone();
            let mut stages = Vec::new();
            let mut observe = |g: &FireRedGame| {
                assert!(!g.dex_seen.contains(&species.to_owned()));
                let b = g.battle.as_ref().unwrap();
                assert!(b.ghost_concealed && b.ghost_battle);
                assert_eq!(b.player.moves, pp);
                assert!(b.debug_oak_page().is_none());
                if let Some(o) = b.single_opening_debug() {
                    let stage = o["stage"].as_str().unwrap();
                    if !matches!(stage, "InitVideo" | "StartBattle" | "Begin" | "GetMonData")
                        && stages.last().is_none_or(|s: &String| s != stage)
                    {
                        stages.push(stage.to_owned());
                    }
                    let n = &o["native"];
                    for sprite in n["sprites"].as_array().unwrap() {
                        assert!(
                            !matches!(
                                sprite["callback"].as_str(),
                                Some("ShinyOrbit" | "ShinyDiagonal" | "EnemyShadow")
                            ),
                            "concealed identity must not expose the real species or shiny PID"
                        );
                        if sprite["id"] == n["mon_sprites"][1] {
                            assert_eq!(sprite["y"], 40);
                        }
                    }
                }
            };
            let idle = InputState::new();
            let mut ready = false;
            for _ in 0..3000 {
                observe(&g);
                if g.battle
                    .as_ref()
                    .unwrap()
                    .native_text_debug()
                    .is_some_and(|t| t["waiting_new_ab"] == true)
                {
                    ready = true;
                    break;
                }
                g.update(&idle);
            }
            assert!(ready, "ghost greeting must reach its first prompt");
            for _ in 0..90 {
                g.update(&idle);
                observe(&g);
            }
            let text = g.battle.as_ref().unwrap().native_text_debug().unwrap();
            assert_eq!(text["offset"], prompts[0]);
            assert_eq!(
                g.battle.as_ref().unwrap().single_opening_debug().unwrap()["mon_count"],
                1
            );
            capture(
                &mut g,
                &format!("ghost_first_{species}_{shiny}_{animations}"),
            );

            let mut held = InputState::new();
            held.press(GbButton::A);
            for _ in 0..240 {
                g.update(&held);
                observe(&g);
            }
            let text = g.battle.as_ref().unwrap().native_text_debug().unwrap();
            assert_eq!(text["offset"], prompts[1]);
            assert_eq!(
                text["waiting_new_ab"], true,
                "holding A cannot dismiss the second paragraph"
            );
            let greeting = capture(
                &mut g,
                &format!("ghost_unidentified_{species}_{shiny}_{animations}"),
            );
            g.update(&idle);
            let mut confirm = InputState::new();
            confirm.press(GbButton::B);
            g.update(&confirm);
            let mut menu = false;
            for _ in 0..3000 {
                observe(&g);
                if g.battle.as_ref().unwrap().debug_phase() == "menu" {
                    menu = true;
                    break;
                }
                g.update(&idle);
            }
            assert!(menu, "second fresh edge must release the real player throw");
            assert_eq!(stages, original);
            assert!(g.native_field_tasks.pool.slots.iter().all(|t| !t.active));
            let after = capture(
                &mut g,
                &format!("ghost_menu_{species}_{shiny}_{animations}"),
            );
            // The native opening and the subsequent battle renderer both keep
            // the original ghost art at (176,40), without a species offset.
            let art = include_bytes!("../../../../assets/battle_ghost.rgba");
            for (i, color) in art.chunks_exact(4).enumerate().filter(|(_, p)| p[3] != 0) {
                let (x, y) = (144 + (i % 64) as u32, 8 + (i / 64) as u32);
                for fb in [&greeting, &after] {
                    let pixel = fb.get_pixel(x, y).unwrap();
                    assert!(
                        [pixel.r, pixel.g, pixel.b]
                            .iter()
                            .zip(color)
                            .all(|(&a, &b)| a.abs_diff(b) <= 1),
                        "ghost art must survive controller handoff at {x},{y}"
                    );
                }
            }
            // Choose FIGHT and a move via normal Game keys; fear cancels the
            // action, preserving PP. Then RUN returns through the field owner.
            for _ in 0..2 {
                g.update(&idle);
                g.update(&held);
            }
            let mut scared = false;
            let mut get_out = false;
            let mut resolved = false;
            for frame in 0..4000 {
                let b = g.battle.as_ref().unwrap();
                scared |= b.message.iter().any(|s| s.contains("scared"));
                get_out |= b.message.iter().any(|s| s.contains("Get out"));
                assert_eq!(b.player.moves, pp);
                if scared && get_out && b.debug_phase() == "menu" {
                    resolved = true;
                    break;
                }
                g.update(if frame % 2 == 0 { &idle } else { &held });
            }
            assert!(resolved, "ghost turn returns without using the move");
            for button in [GbButton::Right, GbButton::Down, GbButton::A] {
                g.update(&idle);
                let mut input = InputState::new();
                input.press(button);
                g.update(&input);
            }
            for frame in 0..2000 {
                if g.battle.is_none() { break; }
                // GOTAWAYSAFELY is an original paragraph-confirmation page.
                g.update(if frame % 2 == 0 { &idle } else { &held });
            }
            assert!(g.battle.is_none());
            assert_eq!(g.battle_outcome, 4);
            assert!(!g.dex_seen.contains(&species.to_owned()));
        }
    }
}

pub(super) fn capture(g: &mut FireRedGame, name: &str) -> FrameBuffer {
    let before = g.battle.as_ref().unwrap().single_opening_debug();
    let rng = (g.rng.state(), g.rng.calls());
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    g.draw(&mut fb);
    let pixels = fb.data.clone();
    g.draw(&mut fb);
    assert_eq!(pixels, fb.data);
    assert_eq!(before, g.battle.as_ref().unwrap().single_opening_debug());
    assert_eq!(rng, (g.rng.state(), g.rng.calls()));
    if let Ok(dir) = std::env::var("FIRERED_WILD_OPENING_CAPTURE") {
        fb.save_png(&std::path::Path::new(&dir).join(format!("{name}.png")))
            .unwrap();
    }
    fb
}

#[test]
fn game_wild_opening_follows_original_director_and_waits_for_real_callbacks_and_input() {
    let original: Vec<_> = include_str!("../../tests/fixtures/double_opening/wild.txt")
        .lines()
        .filter_map(|s| s.strip_prefix("D,"))
        .collect();
    for female in [false, true] {
        for shiny in [false, true] {
            let mut g = fixture("PIDGEY", shiny);
            g.player_female = female;
            g.start_wild_battle("PIDGEY", 5);
            assert!(
                !g.dex_seen.contains(&"PIDGEY".into()),
                "constructor precedes DrawTrainers"
            );
            let pp = g.battle.as_ref().unwrap().player.moves[0].1;
            let (mut prompt_frames, mut moves, mut stars, mut slide_capture, mut ball_capture) =
                (0, 0, false, false, false);
            let mut stages = Vec::new();
            let mut previous_x = -240;
            let mut finished = false;
            for frame in 0..5000 {
                let b = g.battle.as_ref().unwrap();
                assert_eq!(b.player.moves[0].1, pp, "opening cannot spend an action");
                assert!(b.debug_oak_page().is_none());
                let mut input = InputState::new();
                if let Some(o) = b.single_opening_debug() {
                    assert!(b.sendout_t.is_none() && b.foe_sendout_t.is_none());
                    let stage = o["stage"].as_str().unwrap().to_string();
                    if !matches!(
                        stage.as_str(),
                        "InitVideo" | "StartBattle" | "Begin" | "GetMonData"
                    ) && stages.last() != Some(&stage)
                    {
                        stages.push(stage.clone());
                    }
                    assert_eq!(
                        g.dex_seen.contains(&"PIDGEY".into()),
                        !matches!(
                            stage.as_str(),
                            "InitVideo"
                                | "StartBattle"
                                | "Begin"
                                | "GetMonData"
                                | "PrepareSlide"
                                | "DrawTrainers"
                        )
                    );
                    assert!(
                        o["party_summary"]["bars"].as_array().unwrap().is_empty(),
                        "wild battles have no party summary"
                    );
                    let n = &o["native"];
                    let enemy = n["mon_sprites"][1].as_u64().unwrap();
                    if let Some(sprite) = n["sprites"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|s| s["id"] == enemy)
                    {
                        let x = sprite["x2"].as_i64().unwrap();
                        if x != previous_x {
                            assert_eq!(x - previous_x, 2);
                            moves += 1;
                            previous_x = x;
                        }
                        stars |= n["sprites"].as_array().unwrap().iter().any(|s| {
                            matches!(s["callback"].as_str(), Some("ShinyOrbit" | "ShinyDiagonal"))
                        });
                        if x == -120 && !slide_capture {
                            capture(&mut g, &format!("slide_{}_{}", female as u8, shiny as u8));
                            slide_capture = true;
                        }
                    }
                    if o["text"]["waiting_new_ab"] == true {
                        prompt_frames += 1;
                        assert_eq!(stage, "PlayerText");
                        assert_eq!(o["mon_count"], 1);
                        assert_eq!(o["native"]["controllers"][1], "RunCommand");
                        if prompt_frames == 90 {
                            capture(
                                &mut g,
                                &format!("greeting_{}_{}", female as u8, shiny as u8),
                            );
                        }
                        if prompt_frames >= 100 {
                            input.press(GbButton::A);
                        }
                    } else if frame % 2 == 0 {
                        input.press(GbButton::A);
                    }
                    if stage == "Finish" && o["mon_count"] == 2 && !ball_capture {
                        capture(&mut g, &format!("release_{}_{}", female as u8, shiny as u8));
                        ball_capture = true;
                    }
                } else if b.debug_phase() == "menu" {
                    capture(&mut g, &format!("menu_{}_{}", female as u8, shiny as u8));
                    finished = true;
                    break;
                }
                g.update(&input);
            }
            assert!(
                finished && slide_capture && ball_capture,
                "native opening must finish"
            );
            assert_eq!(stages, original);
            assert_eq!(moves, 120);
            assert_eq!(stars, shiny);
            assert!(prompt_frames >= 100);
            assert!(g.native_field_tasks.pool.slots.iter().all(|t| !t.active));
        }
    }
}

#[test]
fn game_wild_opening_supports_forms_safari_legendary_and_roaming_encounters() {
    for scenario in [
        "UNOWN",
        "CASTFORM",
        "DEOXYS",
        "SPINDA",
        "legendary",
        "safari",
        "safari_leaf",
        "roamer",
    ] {
        let species = match scenario {
            "legendary" => "ARTICUNO",
            "safari" | "safari_leaf" | "roamer" => "PIDGEY",
            s => s,
        };
        let mut g = fixture(species, false);
        g.player_female = scenario == "safari_leaf";
        if scenario == "roamer" {
            g.init_roamer();
            g.start_roamer_battle();
        } else {
            if scenario.starts_with("safari") {
                g.safari_active = true;
                g.bag.add("SAFARI_BALL", 30);
            }
            if scenario == "legendary" {
                g.legendary_battle = true;
            }
            g.start_wild_battle(species, 5);
        }
        let enemy = g.battle.as_ref().unwrap().enemy.species.clone();
        // Original wild DrawTrainers checks the shared LEGENDARY/UNVEILED bit
        // before its exclusions, so this legendary encounter is also Seen.
        assert!(!g.dex_seen.contains(&enemy));
        assert!(
            g.battle.as_ref().unwrap().single_opening_debug().is_some(),
            "{scenario} must use actual initialization"
        );
        let mut finished = false;
        for frame in 0..10000 {
            let b = g.battle.as_ref().unwrap();
            if b.single_opening_debug().is_none() && b.debug_phase() == "menu" {
                let n = b.native_sendout_debug().unwrap();
                let count = n["sprites"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|s| {
                        n["mon_sprites"].as_array().unwrap()[..2]
                            .iter()
                            .any(|id| id == &s["id"])
                    })
                    .count();
                assert_eq!(
                    count, 2,
                    "Safari retains its trainer, other encounters retain both Pokémon"
                );
                assert!(g.dex_seen.contains(&enemy), "{scenario}");
                if scenario.starts_with("safari") {
                    assert!(!b.message.join(" ").contains("Go!"));
                }
                let fb = capture(&mut g, scenario);
                if scenario.starts_with("safari") {
                    let art = firered_data::battle_bg::trainer_back_pic_frame(
                        if g.player_female { "leaf" } else { "red" },
                        0,
                    )
                    .unwrap();
                    for (i, color) in art.chunks_exact(4).enumerate().filter(|(_, p)| p[3] != 0) {
                        let x = firered_data::battle_bg::TRAINER_BACK_PIC_X + (i % 64) as i32;
                        let y = firered_data::battle_bg::TRAINER_BACK_PIC_Y + (i / 64) as i32;
                        let pixel = fb.get_pixel(x as u32, y as u32).unwrap();
                        assert!([pixel.r, pixel.g, pixel.b].iter().zip(color).all(|(&a, &b)| a.abs_diff(b) <= 1),
                            "{scenario}: completed trainer slide must stay visible at menu pixel {x},{y}");
                    }
                }
                finished = true;
                break;
            }
            let mut input = InputState::new();
            if frame % 2 == 0 {
                input.press(GbButton::A);
            }
            g.update(&input);
        }
        assert!(
            finished,
            "{scenario}: {:?}",
            g.battle.as_ref().unwrap().single_opening_debug()
        );
    }
}

#[test]
fn game_wild_draw_seen_refreshes_owned_snapshot_before_capture_selection() {
    let mut g = fixture("PIDGEY", false);
    g.dex_caught.push("PIDGEY".into()); // old save with the Seen mirror missing
    g.start_wild_battle("PIDGEY", 5);
    assert!(g.battle.as_ref().unwrap().caught_new_dex);
    for _ in 0..1000 {
        g.update(&InputState::new());
        if g.dex_seen.contains(&"PIDGEY".into()) {
            let b = g.battle.as_ref().unwrap();
            assert_eq!(b.single_opening_debug().unwrap()["stage"], "DrawSummary");
            assert!(!b.caught_new_dex);
            assert!(b.caught_species.contains(&"PIDGEY".into()));
            return;
        }
    }
    panic!("wild DrawTrainers did not publish its Seen entry");
}
