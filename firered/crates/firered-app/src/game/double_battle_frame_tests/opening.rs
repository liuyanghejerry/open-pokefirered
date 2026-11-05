use super::*;

fn capture(g: &mut FireRedGame, name: &str) {
    let before = g.double_battle.as_ref().unwrap().studio_snapshot();
    let rng = (g.rng.state(), g.rng.calls());
    let pixels = raster(g);
    assert_eq!(pixels, raster(g));
    assert_eq!(rng, (g.rng.state(), g.rng.calls()));
    assert_eq!(before, g.double_battle.as_ref().unwrap().studio_snapshot());
    if let Ok(dir) = std::env::var("FIRERED_OPENING_CAPTURE") {
        std::fs::write(
            std::path::Path::new(&dir).join(format!("{name}.rgba")),
            pixels,
        )
        .unwrap();
    }
}

#[test]
fn game_all_intro_terrains_expand_the_window_before_trainer_slide_and_release_dma() {
    for terrain in 0..10 {
        let mut g = super::fixture(false, false);
        let b = g.double_battle.as_mut().unwrap();
        b.terrain = terrain;
        b.configure_opening_terrain(terrain, terrain);
        let mut saw_closed = false;
        let mut saw_gate_release = false;
        let mut saw_sliding = false;
        let mut reached = false;
        for frame in 0..900 {
            g.update(&InputState::new());
            let o = g
                .double_battle
                .as_ref()
                .unwrap()
                .native_opening_debug()
                .unwrap();
            let bg = &o["background"];
            let capture_terrain = matches!(terrain, 0 | 4 | 8);
            if bg["gate"] == true {
                saw_closed = true;
                assert_eq!(bg["bg3_rows"], serde_json::json!([240, 240, -240, -240]));
                if o["trainers"][0]["in_use"] == true {
                    assert_eq!(o["trainers"][0]["x2"], 240);
                    assert_eq!(o["trainers"][1]["x2"], -240);
                }
                if bg["window"][1] == 0x4061 && capture_terrain {
                    capture(&mut g, &format!("entry_{terrain}_window"));
                }
            }
            if saw_closed && bg["gate"] == false && !saw_gate_release {
                saw_gate_release = true;
                assert_eq!(bg["window_pending"], 0x3071);
                assert_eq!(bg["window"][1], 0x3170,
                    "the next VBlank publishes this CB2's window change");
                assert_eq!(
                    o["trainers"][0]["x2"], 240,
                    "RunTasks opens the gate after this frame's Sprite callbacks"
                );
            }
            if o["trainers"][0]["x2"] == 120 && o["stage"] == "DrawSummary" {
                saw_sliding = true;
                assert_eq!(bg["window"][1], 0x00a1);
                assert_eq!(bg["bg3_rows"], serde_json::json!([122, 122, -122, -122]));
                if capture_terrain {
                    capture(&mut g, &format!("entry_{terrain}_slide"));
                }
            }
            if o["text"]["waiting_new_ab"] == true {
                assert_eq!(bg["scanline_state"], 0);
                assert!(bg["bg3_rows"].is_null());
                assert_eq!(bg["bg1_scroll"], serde_json::json!([0, 0]));
                assert_eq!(bg["blend"], serde_json::json!([0, 0, 0]));
                assert!(g.native_field_tasks.pool.slots.iter().all(|t| !t.active
                    || t.function
                        != crate::field_tasks::Function::Battle(
                            crate::battle_sendout::TaskFunction::IntroSlide
                        )));
                if capture_terrain {
                    capture(&mut g, &format!("entry_{terrain}_settled"));
                }
                reached = true;
                break;
            }
            assert!(frame < 899, "terrain {terrain}: {o}");
        }
        assert!(
            saw_closed && saw_gate_release && saw_sliding && reached,
            "terrain {terrain}"
        );
    }
}

#[test]
fn game_double_opening_keeps_original_order_prompt_pause_and_callback_barriers() {
    let original: Vec<_> = include_str!("../../../tests/fixtures/double_opening/expected.txt")
        .lines()
        .filter_map(|line| line.strip_prefix("D,"))
        .collect();
    for female in [false, true] {
        let mut g = super::fixture(false, false);
        g.double_battle = None;
        g.player_female = female;
        g.party = vec![
            Mon::new(&g.pokedex, "GYARADOS", 50, &["SPLASH"]),
            Mon::new(&g.pokedex, "MAGIKARP", 50, &["SPLASH"]),
        ];
        g.start_trainer_battle("YOUNG_COUPLE_LEA_JED");
        assert!(g
            .dex_seen
            .iter()
            .all(|s| s != "RAPIDASH" && s != "NINETALES"));
        let moves = g.party.iter().map(|m| m.moves.clone()).collect::<Vec<_>>();
        let mut stages = Vec::new();
        let mut prompt_frames = 0;
        let mut pause_frames = 0;
        let mut opponent_only = false;
        let mut player_throw = false;
        let mut live_after = false;
        let mut slide_frames = 0;
        for tick in 0..5000 {
            let b = g.double_battle.as_ref().unwrap();
            let mut input = InputState::new();
            if let Some(o) = b.native_opening_debug() {
                let stage = o["stage"].as_str().unwrap().to_owned();
                if !matches!(stage.as_str(), "StartBattle" | "Begin" | "GetMonData")
                    && stages.last() != Some(&stage) {
                    stages.push(stage.clone());
                }
                assert_eq!(b.turn, 0);
                for (slot, player) in b.player.iter().enumerate() {
                    assert_eq!(player.mon.moves, moves[slot]);
                }
                assert!(
                    b.enemy.iter().all(|p| p.stages.attack == 0),
                    "Intimidate ran before opening controllers completed"
                );
                assert_eq!(b.action_finished_projection()["completed"], 0);
                assert!(!b.box_text().unwrap_or_default().contains("OAK"));
                if stage == "DrawSummary" {
                    slide_frames += 1;
                    assert_eq!(o["mon_count"], 0);
                    // Pressing through the slide cannot acknowledge its controller.
                    if tick % 2 == 0 {
                        input.press(GbButton::A);
                    }
                }
                if o["text"]["waiting_new_ab"] == true {
                    prompt_frames += 1;
                    assert_eq!(stage, "OpponentText");
                    assert_eq!(o["mon_count"], 0);
                    assert_eq!(o["party_summary"]["bars"].as_array().unwrap().len(), 2);
                    if prompt_frames == 90 {
                        capture(&mut g, &format!("trainers_{}", u8::from(female)));
                    }
                    // Leave the original \p prompt idle to prove it never auto-advances.
                    if prompt_frames >= 100 {
                        input.press(GbButton::A);
                    }
                } else if stage == "OpponentThrow" && o["text"]["state"] == 6 {
                    pause_frames += 1;
                    assert_eq!(o["mon_count"], 0);
                    if tick % 2 == 0 {
                        input.press(GbButton::A);
                    }
                } else if stage == "RecordSeen"
                    && o["mon_count"] == 2
                    && o["mon_hidden"][1] == false
                    && o["mon_hidden"][3] == false
                {
                    assert_eq!(o["mon_hidden"][0], true);
                    assert_eq!(o["mon_hidden"][2], true);
                    if !opponent_only {
                        capture(&mut g, &format!("opponent_{}", u8::from(female)));
                        opponent_only = true;
                    }
                } else if stage == "Finish" && !player_throw && o["ball_active"][0] == true {
                    capture(&mut g, &format!("player_throw_{}", u8::from(female)));
                    player_throw = true;
                }
                if o["mon_count"] == 4
                    && o["mon_hidden"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .all(|v| v == false)
                {
                    live_after = true;
                }
            } else if matches!(b.phase, DPhase::Choose { .. }) {
                assert!(g.native_field_tasks.pool.slots.iter().all(|t| !t.active));
                assert!(b.enemy.iter().all(|p| p.stages.attack == -1));
                assert!(
                    b.sendout.iter().all(Option::is_none),
                    "native completion must not manufacture old timer endpoints"
                );
                capture(&mut g, &format!("settled_{}", u8::from(female)));
                break;
            } else if tick % 2 == 0 {
                input.press(GbButton::A);
            }
            g.update(&input);
        }
        assert_eq!(stages, original);
        assert_eq!(
            slide_frames, 154,
            "33 background-gated callbacks, 120 sprite callbacks, next CB1 acknowledgement"
        );
        assert_eq!(prompt_frames, 100);
        assert_eq!(
            pause_frames, 60,
            "PAUSE 60 waits for the counter, even with repeated A presses"
        );
        assert!(opponent_only && player_throw && live_after);
        let b = g.double_battle.as_ref().unwrap();
        assert!(
            matches!(b.phase, DPhase::Choose { slot: 0 }),
            "{}",
            b.studio_snapshot()
        );
        assert!(g.dex_seen.iter().any(|s| s == "RAPIDASH"));
        assert!(g.dex_seen.iter().any(|s| s == "NINETALES"));
    }
}

#[test]
fn game_opening_records_only_active_foes_and_tower_uses_native_facility_identity() {
    let mut g = super::fixture(false, false);
    for frame in 0..80 {
        g.update(&InputState::new());
        let stage=g.double_battle.as_ref().unwrap().native_opening_debug().unwrap()["stage"].clone();
        if stage=="DrawSummary"{break;}
        assert!(g.dex_seen.iter().all(|s|s != "STARMIE" && s != "BLISSEY"));
        assert!(frame<79,"{stage}");
    }
    assert!(g.dex_seen.iter().any(|s| s == "STARMIE"));
    assert!(g.dex_seen.iter().any(|s| s == "BLISSEY"));
    assert!(g.dex_seen.iter().all(|s| s != "GROUDON"));
    for mode in [1, 3] {
        for floor in 1..=8 {
            let set = firered_data::trainer_tower::floor_set(mode, floor).unwrap();
            if set.challenge != "DOUBLE" {
                continue;
            }
            let mut g = super::fixture(false, false);
            g.double_battle = None;
            let mut tower = firered_data::trainer_tower::TowerChallenge::start(mode);
            tower.floor = floor as u8;
            tower.floors_cleared = floor as u8 - 1;
            g.tower = Some(tower);
            g.start_tower_battle(0);
            let t = &set.trainers[0];
            let appearance = firered_data::trainer_tower::trainer_appearance(&t.class).unwrap();
            let b = g.double_battle.as_ref().unwrap();
            assert_eq!(b.trainer_pic.as_deref(), Some(appearance.picture.as_str()));
            assert_eq!(
                b.trainer_name,
                format!("{} {}", appearance.class_display, t.name)
            );
            assert_eq!(b.terrain, firered_data::BattleTerrain::Link.id());
            for _ in 0..80 {
                g.update(&InputState::new());
                if g.double_battle.as_ref().unwrap().native_opening_debug().unwrap()["stage"]=="DrawSummary"{break;}
            }
            let o = g
                .double_battle
                .as_ref()
                .unwrap()
                .native_opening_debug()
                .unwrap();
            assert_eq!(o["stage"], "DrawSummary");
            assert_eq!(o["trainers"][1]["in_use"], true);
        }
    }
}

#[test]
fn game_double_opening_waits_for_four_shiny_mons_and_releases_shared_tasks() {
    for animate in [false, true] {
        let mut g = super::fixture(false, animate);
        let b = g.double_battle.as_mut().unwrap();
        for (id, mon) in b.player.iter_mut().chain(b.enemy.iter_mut()).enumerate() {
            mon.mon.personality = 0;
            mon.mon.ot_id = 0;
            mon.mon.shiny = true;
            mon.mon.pokeball = [2, 3, 11, 12][id];
            mon.mon.hp = 1;
            mon.mon.ability = Some("NONE".into());
            mon.mon.status = None;
            mon.status = StatusCondition::None;
        }
        for slot in 0..2 {
            b.player_party[slot] = b.player[slot].mon.clone();
        }
        let mut shiny_wait = [0; 2];
        let mut first_visible = [None; 4];
        for frame in 0..6000 {
            let b = g.double_battle.as_ref().unwrap();
            if let Some(o) = b.native_opening_debug() {
                for id in 0..4 {
                    if o["mon_hidden"][id] == false {
                        first_visible[id].get_or_insert(frame);
                    }
                }
                for side in 0..2 {
                    if o["controllers"][side] == "WaitShinyHealthbox" {
                        shiny_wait[side] += 1;
                    }
                }
                assert_eq!(b.action_finished_projection()["completed"], 0);
            } else if matches!(b.phase, DPhase::Choose { .. }) {
                break;
            }
            let mut input = InputState::new();
            if frame % 2 == 0 {
                input.press(GbButton::A);
            }
            g.update(&input);
        }
        let b = g.double_battle.as_ref().unwrap();
        assert!(
            matches!(b.phase, DPhase::Choose { slot: 0 }),
            "{}",
            b.studio_snapshot()
        );
        assert!(shiny_wait.iter().all(|&frames| frames > 1));
        let visible = first_visible.map(Option::unwrap);
        assert!(visible[1] < visible[3] && visible[3] < visible[0] && visible[0] < visible[2]);
        assert!(g.native_field_tasks.pool.slots.iter().all(|t| !t.active));
    }
}
