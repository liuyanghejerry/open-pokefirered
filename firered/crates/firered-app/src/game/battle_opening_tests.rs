//! Real single-trainer admission, Game callbacks and ordinary input.
use super::*;

fn fixture() -> FireRedGame {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    for flag in ["oak_intro_seen", "pika_intro_seen", "starter_chosen"] {
        g.story_flags.push(flag.into());
    }
    g.set_flag("FLAG_SYS_POKEMON_GET");
    g.text_speed = 2;
    g.battle_anim = false;
    let mut mon = Mon::new(&g.pokedex, "GYARADOS", 50, &["SPLASH"]);
    mon.ot_id = g.trainer_id;
    g.party = vec![mon];
    g
}

#[test]
fn game_single_trainer_records_only_the_active_foe_at_draw_trainers() {
    let mut g = fixture();
    g.start_trainer_battle("BUG_CATCHER_RICK");
    let b = g.battle.as_ref().unwrap();
    let active = b.enemy.species.clone();
    let reserves: Vec<_> = b.enemy_queue.iter().map(|m| m.species.clone()).collect();
    assert!(!reserves.is_empty());
    assert!(
        !g.dex_seen.contains(&active),
        "admission precedes DrawTrainers"
    );
    assert!(reserves.iter().all(|s| !g.dex_seen.contains(s)));
    let mut reached = false;
    for frame in 0..1000 {
        let o = g.battle.as_ref().unwrap().trainer_opening_debug().unwrap();
        if o["stage"] == "DrawSummary" {
            assert!(g.dex_seen.contains(&active));
            assert!(reserves.iter().all(|s| !g.dex_seen.contains(s)));
            reached = true;
            break;
        }
        assert!(!g.dex_seen.contains(&active), "frame {frame}: {o}");
        g.update(&InputState::new());
    }
    assert!(reached);
}

#[test]
fn game_single_trainer_reserve_is_seen_only_after_it_enters_battle() {
    let mut g = fixture();
    let mut mon = Mon::new(&g.pokedex, "SNORLAX", 50, &["POUND"]);
    mon.ot_id = g.trainer_id;
    g.party = vec![mon];
    g.start_trainer_battle("BUG_CATCHER_RICK");
    let first = g.battle.as_ref().unwrap().enemy.species.clone();
    let reserve = g.battle.as_ref().unwrap().enemy_queue[0].species.clone();
    assert_ne!(first, reserve);
    let mut completed = false;
    for frame in 0..16000 {
        let b = g
            .battle
            .as_ref()
            .expect("reserve must enter before battle ends");
        assert!(b.debug_oak_page().is_none());
        if b.enemy.species == first {
            assert!(
                !g.dex_seen.contains(&reserve),
                "reserve was revealed before replacement"
            );
        } else if b.debug_phase() == "menu" {
            assert_eq!(b.enemy.species, reserve);
            assert!(g.dex_seen.contains(&first) && g.dex_seen.contains(&reserve));
            assert_eq!(b.player.moves[0].1 + 1, g.party[0].moves[0].1);
            completed = true;
            break;
        }
        let mut input = InputState::new();
        if frame % 2 == 0 {
            input.press(GbButton::A);
        }
        g.update(&input);
    }
    assert!(completed, "replacement did not return to the action menu");
}

fn capture(g: &mut FireRedGame, name: &str) {
    let before = g.battle.as_ref().unwrap().trainer_opening_debug();
    let rng = (g.rng.state(), g.rng.calls());
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    g.draw(&mut fb);
    let pixels = fb.data.clone();
    g.draw(&mut fb);
    assert_eq!(pixels, fb.data);
    assert_eq!(rng, (g.rng.state(), g.rng.calls()));
    assert_eq!(before, g.battle.as_ref().unwrap().trainer_opening_debug());
    if let Ok(dir) = std::env::var("FIRERED_SINGLE_OPENING_CAPTURE") {
        fb.save_png(&std::path::Path::new(&dir).join(format!("{name}.png")))
            .unwrap();
    }
}

#[test]
fn game_single_trainer_opening_waits_for_original_text_and_actual_controllers() {
    let original: Vec<_> = include_str!("../../tests/fixtures/double_opening/single.txt")
        .lines()
        .filter_map(|s| s.strip_prefix("D,"))
        .collect();
    for female in [false, true] {
        let mut g = fixture();
        g.player_female = female;
        g.start_trainer_battle("BUG_CATCHER_RICK");
        let initial_pp = g.battle.as_ref().unwrap().player.moves[0].1;
        let mut stages = Vec::new();
        let mut prompt_frames = 0;
        let mut pause_frames = 0;
        let mut slide_frames = 0;
        let mut opponent_only = false;
        let mut player_throw = false;
        let mut complete = false;
        for frame in 0..5000 {
            let b = g.battle.as_ref().unwrap();
            assert!(
                b.sendout_t.is_none() && b.foe_sendout_t.is_none(),
                "native completion does not synthesize timer endpoints"
            );
            assert!(b.debug_oak_page().is_none());
            assert!(!b.message.join(" ").contains("OAK"));
            assert_eq!(b.player.moves[0].1, initial_pp);
            let mut input = InputState::new();
            if let Some(o) = b.trainer_opening_debug() {
                let stage = o["stage"].as_str().unwrap().to_string();
                if !matches!(
                    stage.as_str(),
                    "InitVideo" | "StartBattle" | "Begin" | "GetMonData"
                ) && stages.last() != Some(&stage)
                {
                    stages.push(stage.clone());
                }
                if stage == "DrawSummary" {
                    slide_frames += 1;
                    assert_eq!(o["mon_count"], 0);
                    if frame % 2 == 0 {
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
                    if prompt_frames >= 100 {
                        input.press(GbButton::A);
                    }
                } else if stage == "OpponentThrow" && o["text"]["state"] == 6 {
                    pause_frames += 1;
                    assert_eq!(o["mon_count"], 0);
                    if frame % 2 == 0 {
                        input.press(GbButton::A);
                    }
                } else if stage == "RecordSeen"
                    && o["mon_count"] == 1
                    && o["mon_hidden"][1] == false
                {
                    assert_eq!(o["mon_hidden"][0], true);
                    if !opponent_only {
                        capture(&mut g, &format!("opponent_{}", u8::from(female)));
                        opponent_only = true;
                    }
                } else if stage == "Finish"
                    && !player_throw
                    && o["native"]["health"][0]["ball"] == true
                {
                    capture(&mut g, &format!("player_throw_{}", u8::from(female)));
                    player_throw = true;
                }
            } else if b.debug_phase() == "menu" {
                assert!(g.native_field_tasks.pool.slots.iter().all(|t| !t.active));
                capture(&mut g, &format!("settled_{}", u8::from(female)));
                complete = true;
                break;
            } else if frame % 2 == 0 {
                input.press(GbButton::A);
            }
            g.update(&input);
        }
        assert_eq!(stages, original);
        assert_eq!(slide_frames, 154);
        assert_eq!(
            prompt_frames, 100,
            "the original challenge waits for a fresh A/B"
        );
        assert_eq!(pause_frames, 60, "repeated A cannot skip PAUSE 60");
        assert!(opponent_only && player_throw && complete);
    }
}
