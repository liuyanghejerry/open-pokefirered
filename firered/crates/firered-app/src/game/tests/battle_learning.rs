// Drive only the result script; stop before the resumed battle's next CB1.
fn finish_live_battle_learn_result(g: &mut FireRedGame) {
    for _ in 0..4000 {
        if !g.battle_move_learning {
            return;
        }
        mash_frame(g, GbButton::A);
    }
    panic!("live result did not return: {}", live_learn_projection(g));
}

fn live_learn_projection(g: &FireRedGame) -> serde_json::Value {
    g.native_battle_learn
        .as_ref()
        .expect("live learning prompt")
        .projection()
}

#[test]
fn live_learning_keeps_battle_cb2_running_until_summary_owns_the_screen() {
    let mut g = game_on("Route1", 10, 6);
    let mut mon = Mon::new(
        &g.pokedex,
        "CHARMANDER",
        18,
        &["SCRATCH", "GROWL", "EMBER", "METAL_CLAW"],
    );
    mon.exp = firered_data::Growth::load().exp_for_level("CHARMANDER", 19) - 1;
    g.party = vec![mon];
    g.start_trainer_battle("BUG_CATCHER_RICK");
    g.update(&InputState::new());
    g.battle.as_mut().unwrap().debug_weaken_enemies(1);
    for _ in 0..8000 {
        if g.battle_move_learning {
            break;
        }
        mash_frame(&mut g, GbButton::A);
    }
    assert!(g.battle_move_learning);
    assert!(g.native_battle_learn.is_some());
    let battle_frame = g.battle.as_ref().unwrap().frame;
    let moves = g.party[0].moves.clone();
    for _ in 0..16 {
        let passes = g.battle.as_ref().unwrap().native_sendout_debug().unwrap()["task_passes"]
            .as_u64()
            .unwrap();
        let rng = g.rng.calls();
        g.update(&InputState::new());
        let battle = g.battle.as_ref().unwrap();
        assert_eq!(battle.native_sendout_debug().unwrap()["task_passes"].as_u64().unwrap(), passes + 1,
            "the learning script waits; BattleMainCB2 still runs sprites, printers, palettes and tasks");
        assert_eq!(
            battle.frame, battle_frame,
            "waiting for an answer cannot advance a move"
        );
        assert_eq!(g.party[0].moves, moves);
        assert_eq!(
            g.rng.calls(),
            rng + 2,
            "the shared stream retains VBlankIntr + VBlankCB_Battle"
        );
    }
    let scene = g.battle.as_ref().unwrap().native_sendout_debug().unwrap();
    let rng = g.rng.calls();
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    g.draw(&mut fb);
    let pixels = fb.data.clone();
    g.draw(&mut fb);
    assert_eq!(fb.data, pixels);
    assert_eq!(
        g.battle.as_ref().unwrap().native_sendout_debug().unwrap(),
        scene
    );
    assert_eq!(g.rng.calls(), rng);

    drive_live_battle_to_summary(&mut g);
    let passes = g.battle.as_ref().unwrap().native_sendout_debug().unwrap()["task_passes"].clone();
    idle_frames(&mut g, 16);
    assert_eq!(
        g.battle.as_ref().unwrap().native_sendout_debug().unwrap()["task_passes"],
        passes,
        "Summary owns CB2; the dormant battle must not animate underneath it"
    );
    assert_eq!(g.party[0].moves, moves);
    press(&mut g, GbButton::Down);
    press(&mut g, GbButton::A);
    finish_live_battle_summary_return(&mut g);
    assert_eq!(live_learn_projection(&g)["phase"], "Poof");
    finish_live_battle_learn_result(&mut g);
    assert_eq!(g.party[0].moves[1].0, "SMOKESCREEN");
}

fn learning_transition_fixture(double: bool) -> FireRedGame {
    let mut g = game_on("Route1", 10, 6);
    g.text_speed = 2;
    g.vars.set("VAR_0x8005", 12345);
    let mut learner = Mon::new(
        &g.pokedex,
        "CHARMANDER",
        18,
        &["SCRATCH", "GROWL", "EMBER", "METAL_CLAW"],
    );
    learner.exp = firered_data::Growth::shared().exp_for_level("CHARMANDER", 19) - 1;
    learner.pp_ups = [1, 2, 3, 1];
    if double {
        let mut lead = Mon::new(&g.pokedex, "SNORLAX", 50, &["TACKLE"]);
        lead.speed = 500;
        lead.attack = 500;
        learner.speed = 400;
        g.party = vec![lead, learner];
        let mut foes = vec![
            Mon::new(&g.pokedex, "RATTATA", 5, &["TACKLE"]),
            Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]),
        ];
        for mon in &mut foes {
            mon.hp = 1;
        }
        g.double_battle = Some(Box::new(DoubleBattle::new_trainer_shared(
            &g.pokedex,
            &g.party,
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            foes,
            &mut g.rng,
        )));
    } else {
        g.party = vec![learner];
        g.start_trainer_battle("BUG_CATCHER_RICK");
        g.update(&InputState::new());
        g.battle.as_mut().unwrap().debug_weaken_enemies(1);
    }
    let mut numeric_hp = false;
    let mut faint_controller = false;
    for _ in 0..8000 {
        if g.battle_move_learning {
            break;
        }
        faint_controller |= g
            .double_battle
            .as_ref()
            .and_then(|b| b.debug_strike_controller())
            .is_some_and(|p| p["phase"] == "FaintController");
        if double
            && !numeric_hp
            && g.double_battle
                .as_ref()
                .is_some_and(|b| b.native_opening_debug().is_none() && b.debug_phase() == "choose0")
        {
            mash_frame(&mut g, GbButton::Start);
            let state = g.double_battle.as_ref().unwrap().learning_reshow_probe();
            assert_eq!(
                state["numeric_hp"],
                serde_json::json!([true, false, true, false])
            );
            numeric_hp = true;
        }
        mash_frame(&mut g, GbButton::A);
    }
    assert_eq!(numeric_hp, double);
    assert_eq!(
        faint_controller, double,
        "Game learning follows the real faint controller"
    );
    if double {
        assert_eq!(
            g.double_battle.as_ref().unwrap().learning_reshow_probe()["mon_sprites"][1],
            64,
            "the fainted opponent is freed before EXP and Summary, not by Summary's return"
        );
    }
    assert!(
        g.battle_move_learning,
        "real KO/EXP must enter the full-moveset script"
    );
    for _ in 0..2000 {
        if live_learn_projection(&g)["phase"] == "DeleteInput" {
            return g;
        }
        mash_frame(&mut g, GbButton::A);
    }
    panic!("native delete-move choice did not open");
}

fn learning_transition_course(double: bool, cancel: bool) {
    let mut g = learning_transition_fixture(double);
    let who = usize::from(double);
    let old_moves = g.party[who].moves.clone();
    let old_bonus = g.party[who].pp_ups;
    let make_fb = || {
        FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160),
            Rgba::BLACK,
        )
    };
    idle_frames(&mut g, 1);
    let mut original = make_fb();
    g.draw(&mut original);
    let background = original.get_pixel(170, 145).unwrap();
    press(&mut g, GbButton::A);
    assert!(
        g.menu.is_none(),
        "YES begins the battle's own normal fade before installing Summary"
    );
    assert_eq!(live_learn_projection(&g)["phase"], "WaitSummaryFade");
    let mut black_while_active = false;
    let mut banks_differ = false;
    let mut opened = false;
    for _ in 0..100 {
        let (active, fade) = if let Some(b) = &g.battle {
            (
                b.learning_summary_palette_active(),
                b.learning_summary_published_fade(),
            )
        } else {
            let b = g.double_battle.as_ref().unwrap();
            (
                b.learning_summary_palette_active(),
                b.learning_summary_published_fade(),
            )
        };
        let fade = fade.expect("published original normal-fade pass");
        banks_differ |= fade.bg_coeff() != fade.obj_coeff();
        let mut fb = make_fb();
        let rng = g.rng.calls();
        g.draw(&mut fb);
        let pixels = fb.data.clone();
        g.draw(&mut fb);
        assert_eq!(fb.data, pixels);
        assert_eq!(g.rng.calls(), rng);
        assert_eq!(
            fb.get_pixel(170, 145),
            Some(crate::fade::blend_rgb(
                background,
                crate::fade::FadeColor::Black,
                fade.bg_coeff()
            )),
            "message pixels use published BG, not the next CPU bank"
        );
        if fade.bg_coeff() == 16 && fade.obj_coeff() == 16 {
            assert!(
                pixels.chunks_exact(4).all(|p| p[..3] == [0, 0, 0]),
                "both BG and OBJ must actually reach black"
            );
            black_while_active |= active;
        }
        if fade.bg_coeff() == 8 {
            if let Ok(path) = std::env::var("FIRERED_LEARNING_FADE_CAPTURE") {
                fb.save_png(&std::path::Path::new(&path).join(if double {
                    "double-out.png"
                } else {
                    "single-out.png"
                }))
                .unwrap();
            }
        }
        assert_eq!(g.party[who].moves, old_moves);
        assert_eq!(g.vars.get("VAR_0x8005"), 12345);
        // Repeated keys cannot select/cancel anything during the palette wait.
        mash_frame(&mut g, GbButton::A);
        if active {
            assert!(g.menu.is_none());
        } else {
            assert!(g.menu.is_some());
            opened = true;
            break;
        }
    }
    assert!(
        opened && banks_differ && black_while_active,
        "source alternates BG/OBJ and retains its finishing callbacks after black"
    );
    pump_summary_tasks(&mut g);
    assert_eq!(g.party[who].moves, old_moves);
    assert_eq!(
        g.vars.get("VAR_0x8005"),
        12345,
        "the entry key must not answer Summary"
    );
    if cancel {
        press(&mut g, GbButton::B);
    } else {
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::A);
    }
    assert_eq!(g.vars.get("VAR_0x8005"), if cancel { 4 } else { 1 });
    assert_eq!(g.party[who].moves, old_moves);
    for _ in 0..2000 {
        if g.native_battle_reshow.is_some() {
            break;
        }
        g.update(&InputState::new());
    }
    assert!(g.native_battle_reshow.is_some());
    let probe = |g: &FireRedGame| {
        g.battle.as_ref().map_or_else(
            || g.double_battle.as_ref().unwrap().learning_reshow_probe(),
            |b| b.native_reshow_probe(),
        )
    };
    let before = probe(&g);
    assert!(before["published_palette"]
        .as_array()
        .unwrap()
        .iter()
        .all(|v| v == 0));
    g.update(&InputState::new()); // state0 resets CPU sprites, not physical VRAM
    let reset = probe(&g);
    assert_eq!(reset["object_vram"], before["object_vram"]);
    assert_eq!(reset["sprites"], 0);
    g.update(&InputState::new()); // state1 windows and fade control
    assert_eq!(probe(&g)["windows"], 25);
    g.update(&InputState::new()); // state2 physical VRAM clear
    for key in ["object_vram", "bg_vram"] {
        assert!(probe(&g)[key].as_array().unwrap().iter().all(|v| v == 0));
    }
    for _ in 0..200 {
        if g.native_battle_reshow.as_ref().unwrap().returned_to_battle {
            break;
        }
        assert_eq!(g.party[who].moves, old_moves);
        g.update(&InputState::new());
    }
    assert_eq!(
        g.native_battle_reshow.as_ref().unwrap().owner.main_state,
        21
    );
    assert_eq!(probe(&g)["hardware"][1], 16);
    g.update(&InputState::new());
    let first = probe(&g);
    assert_eq!(first["bldy"], 16);
    assert_eq!(
        first["hardware"][1], 15,
        "CB2's next value is not published early"
    );
    if double {
        assert_eq!(first["party_indexes"], serde_json::json!([0, 0, 1, 1]));
        let ids = first["mon_sprites"].as_array().unwrap();
        assert_eq!(
            ids[1], 64,
            "the fainted foe must not reappear during Reshow"
        );
        assert!(ids[0] != 64 && ids[2] != 64 && ids[3] != 64);
    }
    let mut fb = make_fb();
    g.draw(&mut fb);
    assert!(fb.data.chunks_exact(4).all(|p| p[..3] == [0, 0, 0]));
    finish_live_battle_summary_return(&mut g);
    if cancel {
        assert_eq!(g.party[who].moves, old_moves);
        assert_eq!(g.party[who].pp_ups, old_bonus);
        assert_eq!(live_learn_projection(&g)["phase"], "Decline");
    } else {
        assert_eq!(g.party[who].moves[1], ("SMOKESCREEN".into(), 20));
        assert_eq!(g.party[who].pp_ups, [1, 0, 3, 1]);
        assert_eq!(live_learn_projection(&g)["phase"], "Poof");
        let mut pages = std::collections::BTreeSet::new();
        for _ in 0..4000 {
            if !g.battle_move_learning {
                break;
            }
            let prompt = live_learn_projection(&g);
            if prompt["text"]["waiting_new_ab"] == true {
                let id = prompt["text"]["string_id"].as_u64().unwrap();
                if pages.insert(id) {
                    let mut fb = make_fb();
                    let rng = g.rng.calls();
                    g.draw(&mut fb);
                    let pixels = fb.data.clone();
                    g.draw(&mut fb);
                    assert_eq!(fb.data, pixels);
                    assert_eq!(g.rng.calls(), rng);
                    assert_eq!(live_learn_projection(&g), prompt);
                    if let Ok(path) = std::env::var("FIRERED_LEARNING_RESULT_CAPTURE") {
                        fb.save_png(&std::path::Path::new(&path).join(format!(
                            "{}-{id}.png",
                            if double { "double" } else { "single" }
                        )))
                        .unwrap();
                    }
                }
            }
            assert_eq!(g.party[who].moves[1].0, "SMOKESCREEN");
            mash_frame(&mut g, GbButton::A);
        }
        assert_eq!(pages, [15, 19, 219, 220].into_iter().collect());
        assert!(!g.battle_move_learning);
    }
}

#[test]
fn live_single_learning_summary_waits_for_normal_fade_and_native_return() {
    learning_transition_course(false, false);
    learning_transition_course(false, true);
}

#[test]
fn live_double_learning_summary_rebuilds_four_slots_and_waits_for_both_fades() {
    learning_transition_course(true, false);
    learning_transition_course(true, true);
}
