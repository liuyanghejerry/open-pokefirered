fn caught_naming_loading_game(full_party: bool, bills_pc: bool, full_box: bool) -> FireRedGame {
    let mut g = caught_capture_game(full_party, bills_pc, full_box, false);
    caught_naming_answer_yes(&mut g);
    g
}

fn caught_capture_game(
    full_party: bool,
    bills_pc: bool,
    full_box: bool,
    safari: bool,
) -> FireRedGame {
    let mut g = if safari {
        game_on("SafariZone_Center", 26, 31)
    } else {
        game_on("Route1", 10, 6)
    };
    // Native party records store STATUS1_NONE explicitly; retain that shape
    // so battle-end status synchronization is included in the exact comparison.
    g.party[0].status = Some(firered_data::StatusCondition::None);
    g.text_speed = 2;
    if bills_pc {
        g.set_flag("FLAG_SYS_NOT_SOMEONES_PC");
    }
    if full_party {
        while g.party.len() < 6 {
            let mut mon = g.party[0].clone();
            mon.nickname = format!("PARTY{}", g.party.len());
            g.party.push(mon);
        }
    }
    if full_box {
        let mut resident = g.party[0].clone();
        resident.nickname = "RESIDENT".into();
        pc_box_fixture(
            &mut g,
            0,
            (0..firered_data::save::PC_BOX_CAPACITY)
                .map(|slot| (slot, resident.clone()))
                .collect(),
        );
        pc_box_fixture(&mut g, 1, vec![(0, resident)]);
    }
    if safari {
        g.safari_active = true;
        g.safari_steps = 20;
        g.bag.add("SAFARI_BALL", 5);
        g.start_wild_battle("RATTATA", 2);
        let battle = g.battle.as_mut().unwrap();
        battle.enemy.hp = 1;
        battle.enemy.max_hp = 1000;
        battle.debug_set_safari_catch_factor(20);
        wait_for_safari_test_command(&mut g);
        capture060_key(&mut g, GbButton::A);
    } else {
        g.bag.add("MASTER_BALL", 1);
        g.pending_encounter = Some(("RATTATA".into(), 2));
        g.update(&InputState::new());
        pump_encounter(&mut g);
        battle_bag_use(&mut g, "MASTER_BALL");
    }
    g
}

fn caught_naming_answer_yes(g: &mut FireRedGame) {
    caught_naming_wait_for_choice(g);
    capture060_key(g, GbButton::A);
    caught_naming_wait(g, |g| g.script_overlay_kind() == Some("naming"));
}

fn caught_naming_wait_for_choice(g: &mut FireRedGame) {
    for _ in 0..10000 {
        if capture060_ack_paragraph(g) {
            continue;
        }
        let b = g
            .battle
            .as_ref()
            .expect("capture must remain active until naming");
        if b.dex_info
            .as_ref()
            .is_some_and(|d| d.close.is_none() && d.screen.ready())
        {
            field082_tap(g, GbButton::A);
        } else if b.debug_ball_phase() == "nickname_ask"
            && b.native_text_debug()
                .is_some_and(|p| p["input_ready"] == true)
        {
            return;
        } else {
            g.update(&InputState::new());
        }
    }
    panic!("actual capture never reached naming");
}

#[test]
fn safari_caught_naming_returns_to_capture_then_resumes_the_visit() {
    for full_party in [false, true] {
        let mut g = game_on("SafariZone_Center", 26, 31);
        g.text_speed = 2;
        g.safari_active = true;
        g.safari_steps = 20;
        g.bag.add("SAFARI_BALL", 5);
        if full_party {
            while g.party.len() < 6 {
                g.party.push(g.party[0].clone());
            }
        }
        let names: Vec<_> = g.party.iter().map(|m| m.nickname.clone()).collect();
        let captures = g.game_stats.get("GAME_STAT_POKEMON_CAPTURES");
        g.start_wild_battle("RATTATA", 2);
        let battle = g.battle.as_mut().unwrap();
        // Same deterministic capture fixture as the ordinary Safari NO path.
        battle.enemy.hp = 1;
        battle.enemy.max_hp = 1000;
        battle.debug_set_safari_catch_factor(20);
        wait_for_safari_test_command(&mut g);
        capture060_key(&mut g, GbButton::A);
        caught_naming_answer_yes(&mut g);
        assert!(g.battle.as_ref().unwrap().caught_in_safari);
        type_caught_nickname(&mut g, "PARK");
        field082_tap(&mut g, GbButton::A);
        for _ in 0..2000 {
            if g.battle.is_none() {
                break;
            }
            let state = caught_naming_state(&g);
            if state["pc_message"]["waiting_new_ab"] == true {
                capture060_key(&mut g, GbButton::B);
            } else if state["phase"] == "PcMessage" && state["pc_message"]["active"] == false {
                capture060_key(&mut g, GbButton::A);
            } else {
                g.update(&InputState::new());
            }
            assert_eq!(g.game_stats.get("GAME_STAT_POKEMON_CAPTURES"), captures);
        }
        assert!(g.battle.is_none(), "Safari capture returns after naming");
        assert!(g.caught_naming.is_none());
        assert_eq!(g.script_overlay_kind(), None);
        assert!(g.safari_active);
        assert_eq!(g.safari_steps, 20);
        assert_eq!(g.bag.count("SAFARI_BALL"), 4);
        assert_eq!(
            g.party[..names.len()]
                .iter()
                .map(|m| m.nickname.clone())
                .collect::<Vec<_>>(),
            names
        );
        let caught = if full_party {
            g.pc_boxes[0].mons.last().unwrap()
        } else {
            g.party.last().unwrap()
        };
        assert_eq!(caught.nickname, "PARK");
        assert_eq!(caught.species, "RATTATA");
        assert_eq!(caught.capture_ball, "SAFARI_BALL");
        assert_eq!(g.party.len(), names.len() + usize::from(!full_party));
        assert_eq!(
            g.pc_boxes.iter().map(|b| b.mons.len()).sum::<usize>(),
            usize::from(full_party)
        );
    }
}

fn caught_naming_ready(g: &FireRedGame) -> bool {
    g.caught_naming
        .as_ref()
        .is_some_and(|h| h.screen.input_ready())
}

fn caught_naming_state(g: &FireRedGame) -> serde_json::Value {
    g.caught_naming
        .as_ref()
        .map(|h| h.screen.debug())
        .unwrap_or_default()
}

fn caught_naming_entry(g: &FireRedGame) -> &NameEntry {
    g.caught_naming
        .as_ref()
        .unwrap()
        .screen
        .entry_for_test()
        .unwrap()
}

fn caught_naming_wait(g: &mut FireRedGame, predicate: impl Fn(&FireRedGame) -> bool) {
    for _ in 0..2000 {
        if predicate(g) {
            return;
        }
        g.update(&InputState::new());
    }
    panic!("caught naming wait: {}", caught_naming_state(g));
}

fn type_caught_nickname(g: &mut FireRedGame, expected: &str) {
    caught_naming_wait(g, caught_naming_ready);
    assert_eq!(caught_naming_entry(g).page, 0);
    for ch in expected.chars() {
        let (row, column) = KB_PAGES[0]
            .iter()
            .enumerate()
            .find_map(|(row, line)| {
                line.chars()
                    .position(|key| key == ch)
                    .map(|column| (row as i32, column as i32))
            })
            .expect("uppercase keyboard character");
        while caught_naming_entry(g).x != column {
            let key = if caught_naming_entry(g).x < column {
                GbButton::Right
            } else {
                GbButton::Left
            };
            field082_tap(g, key);
        }
        while caught_naming_entry(g).y != row {
            let key = if caught_naming_entry(g).y < row {
                GbButton::Down
            } else {
                GbButton::Up
            };
            field082_tap(g, key);
        }
        field082_tap(g, GbButton::A);
        caught_naming_wait(g, caught_naming_ready);
    }
    assert_eq!(caught_naming_entry(g).name, expected);
    field082_tap(g, GbButton::Start);
}

/// Check published pixels against separate BG/OBJ RGB555 palette arithmetic,
/// including the translucent cursor. Drawing cannot publish the next callback.
fn assert_caught_naming_published_palette(g: &mut FireRedGame) {
    let video = g
        .caught_naming
        .as_ref()
        .unwrap()
        .screen
        .video_for_test()
        .map(|(entry, fade)| (entry.clone(), fade.cloned()));
    let state = caught_naming_state(g);
    let rng = (g.rng.state(), g.rng.calls());
    let mut actual = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    g.draw(&mut actual);
    let pixels = actual.data.clone();
    g.draw(&mut actual);
    assert_eq!(actual.data, pixels);
    assert_eq!(caught_naming_state(g), state);
    assert_eq!((g.rng.state(), g.rng.calls()), rng);
    let Some((entry, fade)) = video else {
        assert!(actual.data.chunks_exact(4).all(|p| p == [0, 0, 0, 255]));
        return;
    };
    let (bg, obj) = fade.map_or((0, 0), |f| (f.bg_coeff(), f.obj_coeff()));
    let faded = |c: Rgba, k: u8| {
        let channel = |v: u8| {
            if k == 0 {
                v
            } else {
                let n = (u32::from(v >> 3) * u32::from(16 - k)) >> 4;
                ((n << 3) | (n >> 2)) as u8
            }
        };
        Rgba::rgb(channel(c.r), channel(c.g), channel(c.b))
    };
    let mut base = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    entry.draw_base(&mut base, false);
    assert_eq!(
        actual.get_pixel(10, 20),
        Some(faded(base.get_pixel(10, 20).unwrap(), bg))
    );
    let (species, pid) = entry.mon_identity.as_ref().unwrap();
    let icon = firered_data::IconDb::shared()
        .icon_for(species, *pid)
        .unwrap();
    for (i, p) in icon.chunks_exact(4).enumerate().filter(|(_, p)| p[3] != 0) {
        assert_eq!(
            actual.get_pixel((40 + i % 32) as u32, (24 + i / 32) as u32),
            Some(faded(Rgba::rgb(p[0], p[1], p[2]), obj))
        );
    }
    if entry.x < entry.column_count() && entry.cursor_color == 0 && entry.cursor_anim.is_none() {
        let art = firered_data::naming_gen::CURSOR;
        let (i, p) = art
            .chunks_exact(4)
            .enumerate()
            .find(|(_, p)| p[3] != 0)
            .unwrap();
        let x = (30 + KB_PAGE_X[entry.page][entry.x as usize] + (i % 16) as i32) as u32;
        let y = (80 + entry.y * 16 + (i / 16) as i32) as u32;
        let under = faded(base.get_pixel(x, y).unwrap(), bg);
        let front = faded(Rgba::rgb(p[0], p[1], p[2]), obj);
        let mix = |a: u8, b: u8| ((u32::from(a) * 12 + u32::from(b) * 8) >> 4).min(255) as u8;
        assert_eq!(
            actual.get_pixel(x, y),
            Some(Rgba::rgb(
                mix(front.r, under.r),
                mix(front.g, under.g),
                mix(front.b, under.b)
            ))
        );
    }
    if state["pc_message"]["visible"] == true {
        assert_eq!(
            actual.get_pixel(220, 150),
            Some(faded(Rgba::rgb(255, 255, 255), bg))
        );
    }
}

#[test]
fn caught_naming_loader_keeps_vblank_running_inside_unfinished_callbacks() {
    let mut g = caught_naming_loading_game(false, false, false);
    let play = g.play_frames;
    let sound = g.sfx.frame();
    let rng = g.rng.calls();
    let party = g.party.clone();
    for _ in 0..100 {
        if caught_naming_ready(&g) {
            break;
        }
        g.update(&InputState::new());
    }
    assert!(caught_naming_ready(&g));
    let vblanks = u64::from(g.sfx.frame() - sound);
    assert_eq!(g.rng.calls() - rng, vblanks);
    assert_eq!(u64::from(g.play_frames - play), vblanks - 8,
        "NamingScreen_InitBGs and synchronous initial window drawing span 1+7 extra VBlanks, without returning through AgbMain");
    assert_eq!(g.party, party);
    assert!(!g.battle.as_ref().unwrap().caught_was_delivered());
}

#[test]
fn caught_naming_page_redraw_preserves_unsampled_keys_and_battle_state() {
    let mut g = caught_naming_loading_game(false, false, false);
    caught_naming_wait(&mut g, caught_naming_ready);
    let party = g.party.clone();
    let caught = g.battle.as_ref().unwrap().caught.clone();
    field082_tap(&mut g, GbButton::Select);
    caught_naming_wait(&mut g, |g| {
        g.caught_naming
            .as_ref()
            .unwrap()
            .screen
            .callback_in_progress()
    });
    let keys = input_keys_snapshot();
    let play = g.play_frames;
    let mut held = InputState::new();
    held.press(GbButton::A);
    let mut resumed = false;
    for _ in 0..3 {
        let rng = g.rng.calls();
        let sound = g.sfx.frame();
        g.update(&held);
        assert_eq!(input_keys_snapshot(), keys);
        assert_eq!(g.rng.calls(), rng + 1);
        assert_eq!(g.sfx.frame(), sound + 1);
        assert_eq!(caught_naming_entry(&g).name, "");
        assert_eq!(g.battle.as_ref().unwrap().caught, caught);
        assert_eq!(g.party, party);
        if caught_naming_ready(&g) {
            resumed = true;
            break;
        }
        assert_eq!(g.play_frames, play);
    }
    assert!(resumed);
    assert_eq!(g.play_frames, play + 1);
    g.update(&held);
    assert_eq!(caught_naming_entry(&g).name, "a");
    g.update(&held);
    assert_eq!(caught_naming_entry(&g).name, "a");
    field082_tap(&mut g, GbButton::Start);
    field082_tap(&mut g, GbButton::A);
    caught_naming_wait(&mut g, |g| g.battle.is_none());
    assert_eq!(g.party.len(), party.len() + 1);
    assert_eq!(g.party.last().unwrap().nickname, "a");
}

#[test]
fn caught_naming_return_retires_screen_before_next_battle_cb1_and_runs_cb2() {
    let mut g = caught_naming_loading_game(false, false, false);
    type_caught_nickname(&mut g, "NEW");
    let old_name = g
        .battle
        .as_ref()
        .unwrap()
        .caught
        .as_ref()
        .unwrap()
        .nickname
        .clone();
    let party = g.party.clone();
    field082_tap(&mut g, GbButton::A);
    caught_naming_wait(&mut g, |g| {
        let state = caught_naming_state(g);
        state["phase"] == "Exit" && state["fade_active"] == false
    });
    let task_passes = |g: &FireRedGame| {
        g.battle.as_ref().unwrap().native_sendout_debug().unwrap()["task_passes"]
            .as_u64()
            .unwrap()
    };
    let before_tail = task_passes(&g);
    let (rng, play, sound) = (g.rng.calls(), g.play_frames, g.sfx.frame());
    g.update(&InputState::new()); // Naming MainState_Exit installs BattleMainCB2.
    assert!(
        g.caught_naming.is_none(),
        "MainState_Exit frees the naming owner in this callback"
    );
    assert_eq!(g.script_overlay_kind(), None);
    assert_eq!(
        g.battle.as_ref().unwrap().caught.as_ref().unwrap().nickname,
        old_name
    );
    assert_eq!(g.party, party);
    assert_eq!(
        task_passes(&g),
        before_tail,
        "already-running naming CB2 finishes before the new CB2 can run"
    );
    assert_eq!(g.rng.calls(), rng + 1);
    assert_eq!(g.play_frames, play + 1);
    assert_eq!(g.sfx.frame(), sound + 1);
    g.update(&InputState::new()); // BattleMainCB1: trygivecaughtmonnick case 3.
    assert_eq!(
        g.battle.as_ref().unwrap().caught.as_ref().unwrap().nickname,
        "NEW"
    );
    assert!(!g.battle.as_ref().unwrap().awaiting_caught_naming());
    assert!(!g.battle.as_ref().unwrap().caught_was_delivered());
    assert_eq!(g.party, party);
    assert_eq!(
        task_passes(&g),
        before_tail + 1,
        "BattleMainCB2 must run after the commit CB1 in the same frame"
    );
    assert_eq!(g.rng.calls(), rng + 3);
    assert_eq!(g.play_frames, play + 2);
    assert_eq!(g.sfx.frame(), sound + 2);
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::rgb(255, 0, 0),
    );
    g.draw(&mut fb);
    assert!(
        fb.data.chunks_exact(4).all(|p| p == [0, 0, 0, 255]),
        "the return never reshows the old battle"
    );
    g.update(&InputState::new()); // The next script command is givecaughtmon.
    assert_eq!(g.party.len(), party.len() + 1);
    assert_eq!(g.party.last().unwrap().nickname, "NEW");
    assert_eq!(task_passes(&g), before_tail + 2);
    caught_naming_wait(&mut g, |g| g.battle.is_none());
    assert_eq!(g.party.len(), party.len() + 1);
}

#[test]
fn caught_ending_runs_each_selected_action_after_the_outcome_write() {
    for safari in [false, true] {
        for full_party in [false, true] {
            for named in [false, true] {
                let mut g = caught_capture_game(full_party, false, false, safari);
                let party = g.party.clone();
                let enemy_moves = g.battle.as_ref().unwrap().enemy.moves.clone();
                if named {
                    caught_naming_answer_yes(&mut g);
                    type_caught_nickname(&mut g, "NEW");
                    field082_tap(&mut g, GbButton::A);
                    for _ in 0..2000 {
                        if g.battle.as_ref().unwrap().caught_was_delivered() {
                            break;
                        }
                        let state = caught_naming_state(&g);
                        if state["pc_message"]["waiting_new_ab"] == true {
                            capture060_key(&mut g, GbButton::B);
                        } else if state["phase"] == "PcMessage"
                            && state["pc_message"]["active"] == false
                        {
                            capture060_key(&mut g, GbButton::A);
                        } else {
                            g.update(&InputState::new());
                        }
                    }
                } else {
                    caught_naming_wait_for_choice(&mut g);
                    capture060_key(&mut g, GbButton::B); // case1 writes state4.
                    assert!(!g.battle.as_ref().unwrap().caught_was_delivered());
                    assert_eq!(g.battle.as_ref().unwrap().outcome, None);
                    g.update(&InputState::new()); // case4 branches, without giving.
                    assert!(!g.battle.as_ref().unwrap().caught_was_delivered());
                    assert_eq!(g.battle.as_ref().unwrap().outcome, None);
                    g.update(&InputState::new()); // givecaughtmon.
                }
                assert!(g.battle.as_ref().unwrap().caught_was_delivered());
                assert_eq!(g.battle.as_ref().unwrap().outcome, None);
                if full_party && !named {
                    g.update(&InputState::new()); // printfromtable, after delivery.
                    for _ in 0..2000 {
                        let text = g.battle.as_ref().unwrap().native_text_debug().unwrap();
                        if text["controller_pending"] == false {
                            break;
                        }
                        assert_eq!(g.battle.as_ref().unwrap().outcome, None);
                        if text["waiting_new_ab"] == true {
                            capture060_key(&mut g, GbButton::B);
                        } else {
                            g.update(&InputState::new());
                        }
                    }
                    assert_eq!(
                        g.battle.as_ref().unwrap().native_text_debug().unwrap()
                            ["controller_pending"],
                        false
                    );
                    for _ in 0..64 {
                        // Cmd_waitmessage counts only after ACK.
                        g.update(&InputState::new());
                        assert_eq!(g.battle.as_ref().unwrap().outcome, None);
                    }
                    g.update(&InputState::new()); // goto CaughtPokemonDone.
                    assert_eq!(g.battle.as_ref().unwrap().outcome, None);
                }
                assert_capture_ending_callbacks(&mut g);
                assert_eq!(g.battle.as_ref().unwrap().enemy.moves, enemy_moves);
                caught_naming_wait(&mut g, |g| g.battle.is_none());
                assert_eq!(g.battle_outcome, 7);
                assert_eq!(g.vars.get("VAR_RESULT"), 7);
                assert_eq!(&g.party[..party.len()], party.as_slice());
                let caught = if full_party {
                    g.pc_boxes[0].mons.last().unwrap()
                } else {
                    g.party.last().unwrap()
                };
                assert_eq!(caught.species, "RATTATA");
                assert_eq!(caught.nickname, if named { "NEW" } else { "" });
                assert_eq!(g.party.len(), party.len() + usize::from(!full_party));
                assert_eq!(
                    g.pc_boxes.iter().map(|b| b.mons.len()).sum::<usize>(),
                    usize::from(full_party)
                );
                assert_eq!(
                    g.game_stats.get("GAME_STAT_POKEMON_CAPTURES"),
                    u32::from(!safari)
                );
                if safari {
                    assert!(g.safari_active);
                    assert_eq!(g.safari_steps, 20);
                    assert_eq!(g.bag.count("SAFARI_BALL"), 4);
                }
            }
        }
    }
}

fn assert_capture_ending_callbacks(g: &mut FireRedGame) {
    let completed = |g: &FireRedGame| {
        g.battle.as_ref().unwrap().debug_substitute_state()["action_finished"]["completed"]
            .as_u64()
            .unwrap()
    };
    // Original givecaughtmon increments its instruction pointer only. The
    // following setbyte does not run until the next RunTurnActionsFunctions.
    assert_eq!(g.battle.as_ref().unwrap().outcome, None);
    assert!(g.battle_exit_fade.is_none());
    assert_eq!(completed(g), 0);
    g.update(&InputState::new());
    assert_eq!(
        g.battle.as_ref().unwrap().outcome,
        Some(crate::battle::BattleOutcome::Caught)
    );
    assert!(!g.battle.as_ref().unwrap().is_over());
    assert!(g.battle_exit_fade.is_none());
    assert_eq!(completed(g), 0);
    for slot in 0..2 {
        g.update(&InputState::new());
        let state = g.battle.as_ref().unwrap().debug_substitute_state();
        assert_eq!(completed(g), slot + 1);
        assert_eq!(state["action_finished"]["last"]["scheduled_actor"], slot);
        assert_eq!(state["action_finished"]["last"]["native_attacker"], 0);
        assert_eq!(state["action_finished"]["last"]["terminal"], "Outcome");
        assert!(!g.battle.as_ref().unwrap().is_over());
        assert!(g.battle_exit_fade.is_none());
    }
    // HandleEndTurn_FinishBattle dispatches finishturn before beginning its
    // fade on the following callback (original C capture-ending oracle).
    g.update(&InputState::new());
    assert!(g.battle_exit_fade.is_none());
    assert_eq!(completed(g), 2);
    g.update(&InputState::new());
    assert!(g.battle_exit_fade.is_some());
    assert_eq!(completed(g), 2);
}

#[test]
fn caught_naming_loader_releases_battle_sprites_at_native_reset_stage() {
    let mut g = caught_naming_loading_game(false, false, false);
    caught_naming_wait(&mut g, |g| caught_naming_state(g)["phase"] == "Load(3)");
    let before = g.battle.as_ref().unwrap().native_sendout_debug().unwrap();
    assert!(!before["sprites"].as_array().unwrap().is_empty());
    g.update(&InputState::new()); // ResetSpriteData; FreeAllSpritePalettes.
    assert_eq!(caught_naming_state(&g)["phase"], "Load(4)");
    let reset = g.battle.as_ref().unwrap().native_sendout_debug().unwrap();
    assert!(
        reset["sprites"].as_array().unwrap().is_empty(),
        "naming replaces the battle's CPU sprite pool"
    );
    assert_eq!(reset["queued_oam"], 0);
    assert_eq!(reset["palette_active"], false);
    type_caught_nickname(&mut g, "NEW");
    field082_tap(&mut g, GbButton::A);
    caught_naming_wait(&mut g, |g| g.caught_naming.is_none());
    g.update(&InputState::new());
    g.update(&InputState::new());
    let returned = g.battle.as_ref().unwrap().native_sendout_debug().unwrap();
    assert!(
        returned["sprites"].as_array().unwrap().is_empty(),
        "the black return cannot animate the disposed battle sprites"
    );
    assert_eq!(returned["queued_oam"], 0);
    assert_eq!(g.party.last().unwrap().nickname, "NEW");
}

#[test]
fn caught_naming_pc_templates_wait_for_fresh_a_before_return_and_delivery() {
    for bills_pc in [false, true] {
        for full_box in [false, true] {
            let mut g = caught_naming_loading_game(true, bills_pc, full_box);
            caught_naming_wait(&mut g, caught_naming_ready);
            let party = g.party.clone();
            let boxes = g.pc_boxes.clone();
            g.script_strings[2] = "PRESERVED".into();
            type_caught_nickname(&mut g, "NEW");
            if bills_pc && full_box {
                script_party_service_capture(&mut g, "caught-naming-keyboard");
            }
            capture060_key(&mut g, GbButton::A);
            assert_eq!(caught_naming_state(&g)["phase"], "PressedOk");
            g.update(&InputState::new());
            let state = caught_naming_state(&g);
            assert_eq!(state["phase"], "PcMessage");
            assert_eq!(state["pc_message"]["offset"], 0);
            let destination = if full_box { "BOX2" } else { "BOX1" };
            assert_eq!(
                state["pc_message"]["raw"],
                serde_json::json!(
                    crate::battle_text::pc_transfer_text(
                        destination,
                        "NEW",
                        "BOX1",
                        bills_pc,
                        full_box
                    )
                    .raw
                )
            );
            assert_eq!(g.script_strings[0], destination);
            assert_eq!(g.script_strings[1], "NEW");
            assert_eq!(
                g.script_strings[2],
                if full_box { "BOX1" } else { "PRESERVED" }
            );
            let mut prompts = 0;
            for _ in 0..2000 {
                let printer = &caught_naming_state(&g)["pc_message"];
                if printer["active"] == false {
                    break;
                }
                assert_eq!(g.party, party);
                assert_eq!(
                    g.pc_boxes, boxes,
                    "DisplaySentToPCMessage precedes givecaughtmon"
                );
                assert!(!g.battle.as_ref().unwrap().caught_was_delivered());
                if printer["waiting_new_ab"] == true {
                    prompts += 1;
                    for _ in 0..120 {
                        g.update(&InputState::new());
                    }
                    if bills_pc == full_box {
                        script_party_service_capture(
                            &mut g,
                            &format!("caught-pc-{bills_pc}-page1"),
                        );
                    }
                    assert_eq!(
                        caught_naming_state(&g)["pc_message"]["waiting_new_ab"],
                        true
                    );
                    capture060_key(&mut g, GbButton::B);
                    assert_eq!(
                        caught_naming_state(&g)["pc_message"]["waiting_new_ab"],
                        false
                    );
                    assert_eq!(
                        g.sfx
                            .names_on(g.sfx.frame())
                            .iter()
                            .filter(|s| **s == "SE_SELECT")
                            .count(),
                        1
                    );
                    continue;
                }
                g.update(&InputState::new());
            }
            assert_eq!(
                prompts, 1,
                "both transfer templates contain one paragraph break"
            );
            assert_eq!(caught_naming_state(&g)["pc_message"]["active"], false);
            assert_caught_naming_published_palette(&mut g);
            if bills_pc == full_box {
                script_party_service_capture(&mut g, &format!("caught-pc-{bills_pc}-page2"));
            }
            capture060_key(&mut g, GbButton::B);
            assert_eq!(caught_naming_state(&g)["phase"], "PcMessage");
            assert_eq!(g.pc_boxes, boxes);
            capture060_key(&mut g, GbButton::A);
            assert_eq!(caught_naming_state(&g)["phase"], "FadeOut");
            assert!(!g.sfx.names_on(g.sfx.frame()).contains(&"SE_SELECT"));
            caught_naming_wait(&mut g, |g| g.caught_naming.is_none());
            assert_ne!(
                g.battle.as_ref().unwrap().caught.as_ref().unwrap().nickname,
                "NEW"
            );
            g.update(&InputState::new()); // The saved battle callback commits the nickname.
            assert_eq!(
                g.battle.as_ref().unwrap().caught.as_ref().unwrap().nickname,
                "NEW"
            );
            assert_eq!(
                g.pc_boxes, boxes,
                "case 3 commits the name before the separate delivery command"
            );
            caught_naming_wait(&mut g, |g| g.battle.is_none());
            assert_eq!(g.party, party);
            let before: usize = boxes.iter().map(|b| b.mons.len()).sum();
            assert_eq!(
                g.pc_boxes.iter().map(|b| b.mons.len()).sum::<usize>(),
                before + 1
            );
            let box_id = usize::from(full_box);
            assert_eq!(g.pc_boxes[box_id].mons.last().unwrap().nickname, "NEW");
            assert_eq!(
                g.pc_boxes
                    .iter()
                    .flat_map(|b| b.mons.iter())
                    .filter(|m| m.nickname == "NEW")
                    .count(),
                1
            );
        }
    }
}
