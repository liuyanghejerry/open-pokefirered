fn hatch_until_animation(g: &mut FireRedGame) {
    for _ in 0..4000 {
        if g.egg_hatch
            .as_ref()
            .is_some_and(|s| matches!(s.flow, super::egg_hatch_flow::Flow::Animation))
        {
            return;
        }
        assert_eq!(g.native_script.error, None);
        field082_text_step(g);
    }
    panic!("hatch loader did not finish: {}", field082_diagnostic(g));
}

fn hatch_finish_without_nickname(g: &mut FireRedGame) {
    for _ in 0..6000 {
        if g.egg_hatch.is_none() && g.script_run.is_none() && !g.script_lock {
            return;
        }
        if g.egg_hatch.as_ref().is_some_and(|s| {
            matches!(s.flow, super::egg_hatch_flow::Flow::Animation) && s.phase == 10
        }) {
            field082_tap(g, GbButton::B);
        } else {
            g.update(&InputState::new());
        }
    }
    panic!(
        "hatch did not release the field: {}",
        field082_diagnostic(g)
    );
}

fn hatch_flow_capture(g: &mut FireRedGame, name: &str) {
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    let before = (
        g.party.clone(),
        g.rng.state(),
        g.rng.calls(),
        g.game_stats.get("GAME_STAT_HATCHED_EGGS"),
    );
    g.draw(&mut fb);
    let pixels = fb.data.clone();
    g.draw(&mut fb);
    assert!(pixels == fb.data, "drawing cannot advance the hatch owner");
    assert_eq!(
        (
            g.party.clone(),
            g.rng.state(),
            g.rng.calls(),
            g.game_stats.get("GAME_STAT_HATCHED_EGGS")
        ),
        before
    );
    if let Ok(dir) = std::env::var("FIRERED_HATCH_CAPTURE") {
        fb.save_png(&std::path::Path::new(&dir).join(format!("{name}.png")))
            .unwrap();
    }
}

fn hatch_ready_game(species: &str) -> FireRedGame {
    let mut g = game_on("Route1", 10, 6);
    g.run_giveegg(&format!("SPECIES_{species}"));
    g.party.last_mut().unwrap().egg_steps = 0;
    g.daycare_breeding.step_counter = 254;
    assert!(g.daycare_step_tick());
    hatch_until_animation(&mut g);
    g
}

/// Producer for tools/compare/verify_egg_hatch_rom.py. The verifier supplies
/// its temporary directory; normal regression runs do not retain frames.
#[test]
#[ignore = "full ROM image comparison producer; requires FIRERED_HATCH_ROM_CAPTURE"]
fn egg_hatch_rom_frame_capture() {
    use std::io::Write;
    let dir = std::path::PathBuf::from(std::env::var("FIRERED_HATCH_ROM_CAPTURE").unwrap());
    let species = std::env::var("FIRERED_HATCH_ROM_SPECIES").unwrap_or("PIKACHU".into());
    let seed = std::env::var("FIRERED_HATCH_ROM_SEED")
        .unwrap_or("1".into())
        .parse()
        .unwrap();
    let mut g = hatch_ready_game(&species);
    assert!(!g.party.last().unwrap().shiny, "normal-palette capture");
    g.rng = EncounterRng::from_native_state(seed);
    let mut trace = std::fs::File::create(dir.join("app-trace.csv")).unwrap();
    writeln!(
        trace,
        "frame,phase,counter,egg_cb,egg_data0,egg_x2,mon_y,mon_y2,mon_t,rng"
    )
    .unwrap();
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    let mut ready = 0;
    for frame in 1..=1200 {
        g.update(&InputState::new());
        let sc = g.egg_hatch.as_ref().unwrap();
        writeln!(
            trace,
            "{frame},{},{},{},{},{},{},{},{},{}",
            sc.phase,
            sc.t,
            sc.egg.cb,
            sc.egg.data0,
            sc.egg.x2,
            sc.mon_y,
            sc.mon_y2,
            sc.mon_t,
            g.rng.state()
        )
        .unwrap();
        if sc.phase == 10 {
            ready += 1;
        }
        g.draw(&mut fb);
        fb.save_png(&dir.join(format!("app-{frame:04}.png")))
            .unwrap();
        if ready == 3 {
            return;
        }
    }
    panic!("hatch never reached nickname menu");
}

fn hatch_frame_hash(fb: &FrameBuffer) -> u64 {
    fb.data
        .chunks_exact(4)
        .fold(0xcbf29ce484222325u64, |hash, pixel| {
            let rgb = u16::from(pixel[0] >> 3)
                | (u16::from(pixel[1] >> 3) << 5)
                | (u16::from(pixel[2] >> 3) << 10);
            (hash ^ u64::from(rgb)).wrapping_mul(0x100000001b3)
        })
}

#[test]
fn egg_hatch_naming_keyboard_swap_delete_and_return_use_actual_input() {
    for case in ["cursor", "swap", "pages", "held", "pulse"] {
        hatch_naming_input_case(case);
    }
}

fn hatch_naming_input_case(case: &str) {
    use std::io::Write;
    let graphics: Vec<_> = include_str!("../../../tests/fixtures/egg_hatch/naming.csv")
        .lines()
        .skip(1)
        .filter_map(|line| {
            let fields: Vec<_> = line.split(',').collect();
            (fields[0] == case).then(|| {
                (
                    fields[2].parse::<usize>().unwrap(),
                    u64::from_str_radix(fields[3], 16).unwrap(),
                )
            })
        })
        .collect();
    assert_eq!(graphics.len(), if case == "pages" { 236 } else { 146 });
    let mut graphics = graphics.into_iter();
    let provenance: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/egg_hatch/naming-provenance.json"
    )).unwrap();
    let timing = provenance["timings"].as_array().unwrap().iter()
        .find(|timing| timing["case"] == case).unwrap();
    let input_ready = timing["input_ready"].as_u64().unwrap() as usize;
    let load_pauses: Vec<usize> = timing["loader_input_pauses"].as_array().unwrap()
        .iter().map(|value| value.as_u64().unwrap() as usize).collect();
    let expected_name = if matches!(case, "held" | "pulse") {
        "a"
    } else {
        "A"
    };
    let mut g = hatch_ready_game("PIKACHU");
    let idx = g.egg_hatch.as_ref().unwrap().idx;
    // The naming icon/gender comes from the newborn, not the player avatar.
    g.party[idx].personality = 0;
    let mut menu_frames = 0;
    for _ in 0..2000 {
        g.update(&InputState::new());
        if g.egg_hatch.as_ref().unwrap().phase == 10 {
            menu_frames += 1;
        }
        if menu_frames == 3 {
            break;
        }
    }
    assert_eq!(menu_frames, 3);
    // Same physical input and frame origin as the retail probe, including
    // the complete loader. Never realign after entry to hide loading drift.
    let capture = std::env::var_os("FIRERED_HATCH_NAMING_CAPTURE")
        .map(|directory| std::path::PathBuf::from(directory).join(case));
    let mut trace = capture.as_ref().map(|dir| {
        std::fs::create_dir_all(dir).unwrap();
        std::fs::File::create(dir.join("app-naming-trace.jsonl")).unwrap()
    });
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    let mut ready_at = None;
    let mut saw_return_callback = false;
    let mut saw_commit = false;
    for frame in 0usize..320 {
        let naming = g.egg_hatch.as_ref().and_then(|s| s.naming.as_ref());
        if ready_at.is_none() && naming.is_some_and(|n| n.input_ready()) {
            ready_at = Some(frame);
            assert_eq!(frame, input_ready, "{case}: original input-ready frame");
        }
        let offset = frame.checked_sub(input_ready);
        let state = naming.map(|n| n.debug());
        if let Some(trace) = &mut trace {
            writeln!(
                trace,
                "{}",
                serde_json::json!({
                    "frame":frame,"offset":offset,"naming":state,
                    "destination":g.script_strings[2],"nickname":g.party[idx].nickname
                })
            )
            .unwrap();
        }
        let before = (g.rng.state(), g.rng.calls(), g.party.clone(), g.script_lock);
        g.draw(&mut fb);
        let pixels = fb.data.clone();
        g.draw(&mut fb);
        assert_eq!(pixels, fb.data, "redraw must not advance naming");
        assert_eq!(
            before,
            (g.rng.state(), g.rng.calls(), g.party.clone(), g.script_lock)
        );
        if let Some(dir) = &capture {
            fb.save_png(&dir.join(format!("app-naming-{frame:04}.png")))
                .unwrap();
        }
        // Every physical frame from the YES prompt through the completed
        // fade, including loading/deck redraws. No excluded frames or pixels.
        if let Some((expected_frame, hash)) = graphics.next() {
            assert_eq!(frame, expected_frame);
            assert_eq!(
                hatch_frame_hash(&fb),
                hash,
                "{case}: full RGB555 framebuffer at naming entry + {frame}"
            );
        }
        let expected_buffer = match (case, offset) {
            (_, Some(0..=14)) => Some(""),
            ("cursor" | "swap", Some(15 | 20 | 54 | 70 | 80)) => Some("A"),
            ("cursor", Some(64)) => Some(""),
            ("swap", Some(64)) | ("cursor", Some(65 | 69)) => Some("A"),
            ("swap", Some(65 | 69)) => Some("Aa"),
            ("pages", Some(15..=170)) => Some("A"),
            ("held", Some(15..=54)) | ("pulse", Some(15..=64)) => Some(""),
            ("held", Some(59..=80)) | ("pulse", Some(65..=80)) => Some("a"),
            _ => None,
        };
        if let Some(expected) = expected_buffer {
            assert_eq!(
                state.as_ref().unwrap()["name"],
                expected,
                "{case}: input at {offset:?}"
            );
        }
        if offset == Some(if case == "pages" { 171 } else { 81 }) {
            assert_eq!(g.script_strings[2], expected_name);
            assert_eq!(
                g.party[idx].nickname, "",
                "SaveInputText is not the party callback"
            );
        }
        if g.egg_hatch
            .as_ref()
            .is_some_and(|s| matches!(s.flow, super::egg_hatch_flow::Flow::NamingReturn))
        {
            saw_return_callback = true;
            assert_eq!(
                g.party[idx].nickname, "",
                "the scheduled callback has not run"
            );
        }
        if g.party[idx].nickname == expected_name {
            assert!(saw_return_callback);
            saw_commit = true;
        }
        if g.egg_hatch.is_none() && g.script_run.is_none() && !g.script_lock {
            assert!(saw_commit);
            assert!(
                graphics.next().is_none(),
                "all original frames were checked"
            );
            return;
        }
        let mut input = InputState::new();
        let key = match (case, offset) {
            (_, None | Some(0..=3)) => Some(GbButton::A),
            ("cursor" | "swap" | "pages", Some(14)) => Some(GbButton::A),
            ("cursor" | "swap" | "pulse", Some(64)) => Some(GbButton::A),
            ("cursor" | "swap" | "held" | "pulse", Some(79)) => Some(GbButton::A),
            ("pages", Some(169)) => Some(GbButton::A),
            ("swap" | "pages" | "held" | "pulse", Some(19)) => Some(GbButton::Select),
            ("pages", Some(69 | 119)) => Some(GbButton::Select),
            ("swap", Some(69)) | ("cursor", Some(54)) => Some(GbButton::B),
            ("held", Some(54..=58)) | ("pulse", Some(54)) => Some(GbButton::A),
            ("pages", Some(164)) => Some(GbButton::Start),
            (_, Some(74)) if case != "pages" => Some(GbButton::Start),
            _ => None,
        };
        if let Some(key) = key {
            input.press(key);
        }
        let busy = g
            .egg_hatch
            .as_ref()
            .and_then(|scene| scene.naming.as_ref())
            .is_some_and(|naming| naming.callback_in_progress());
        let keys = input_keys_snapshot();
        let (rng_calls, sound_frame) = (g.rng.calls(), g.sfx.frame());
        if frame + 1 < input_ready {
            assert_eq!(busy, load_pauses.contains(&(frame + 1)),
                "{case}: unfinished native loading callback at {}", frame + 1);
        }
        g.update(&input);
        if busy {
            assert_eq!(
                input_keys_snapshot(),
                keys,
                "unfinished CB2 must not ReadKeys"
            );
            assert_eq!(g.rng.calls(), rng_calls + 1, "VBlank Random still runs");
            assert_eq!(g.sfx.frame(), sound_frame + 1, "SoundMain still advances");
        }
    }
    panic!(
        "naming did not return to the field: {}",
        field082_diagnostic(&g)
    );
}

#[test]
fn egg_hatch_callbacks_and_graphics_match_original() {
    let original: Vec<Vec<i64>> = include_str!("../../../tests/fixtures/egg_hatch/frames.csv")
        .lines()
        .map(|line| line.split(',').map(|v| v.parse().unwrap()).collect())
        .collect();
    let graphics: Vec<_> = include_str!("../../../tests/fixtures/egg_hatch/graphics.csv")
        .lines()
        .skip(1)
        .map(|line| {
            let fields: Vec<_> = line.split(',').collect();
            (
                fields[0].parse::<usize>().unwrap(),
                fields[1],
                fields[2].parse::<usize>().unwrap(),
                u64::from_str_radix(fields[3], 16).unwrap(),
            )
        })
        .collect();
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    let cases = [
        (0, "FEAROW"),
        (1, "PIKACHU"),
        (0x12345678, "SQUIRTLE"),
        (u32::MAX, "WINGULL"),
    ];
    for (case, (seed, species)) in cases.into_iter().enumerate() {
        let mut g = hatch_ready_game(species);
        g.rng = EncounterRng::from_native_state(seed);
        let mut pixels = graphics.iter().filter(|row| row.0 == case);
        for row in original.iter().filter(|row| row[0] == case as i64) {
            g.update(&InputState::new());
            let sc = g.egg_hatch.as_ref().unwrap();
            let mut hash = 2166136261u32;
            for shard in &sc.shards {
                for value in [shard.vx, shard.vy, shard.px, shard.py, shard.anim as i32] {
                    hash = (hash ^ u32::from(value as u16)).wrapping_mul(16777619);
                }
            }
            let se = g
                .sfx
                .recent()
                .iter()
                .rev()
                .find(|e| {
                    e.frame == g.sfx.frame()
                        && matches!(e.name.as_ref(), "SE_BALL" | "SE_EGG_HATCH")
                })
                .map_or(0, |e| e.id);
            let palette = sc.palette.as_ref().unwrap();
            let actual = vec![
                case as i64,
                row[1],
                i64::from(sc.phase),
                i64::from(sc.t),
                i64::from(sc.egg.cb),
                i64::from(sc.egg.data0),
                i64::from(sc.egg.data1),
                i64::from(sc.egg.data2),
                i64::from(sc.egg.x2),
                i64::from(sc.egg.anim),
                i64::from(!sc.egg_visible),
                sc.shard_vel as i64,
                i64::from(sc.mon_y),
                i64::from(sc.mon_y2),
                i64::from(sc.mon_visible),
                sc.shards.len() as i64,
                i64::from(hash),
                i64::from(palette.bg_coeff()),
                i64::from(palette.obj_coeff()),
                i64::from(g.sfx.current_bgm().unwrap_or(0)),
                i64::from(se),
                i64::from(g.rng.state()),
                i64::from(palette.active()),
            ];
            assert_eq!(&actual, row, "{species}, original callback {}", row[1]);
            assert_eq!(g.rng.calls(), row[1] as u64 + sc.shard_vel as u64);
            g.draw(&mut fb);
            let expected = pixels.next().unwrap();
            assert_eq!((expected.1, expected.2), ("animation", row[1] as usize));
            assert_eq!(
                hatch_frame_hash(&fb),
                expected.3,
                "{species}: full RGB555 framebuffer at ROM frame {}",
                row[1]
            );
            if case == 1 && matches!(row[1], 68 | 247 | 282 | 307) {
                hatch_flow_capture(&mut g, &format!("animation-{}", row[1]));
            }
        }
        assert_eq!(g.egg_hatch.as_ref().unwrap().phase, 4);
        // The native instant printer may span a hardware VBlank. Validate
        // its settled message/menu by phase, not an artificial fixed delay.
        let (mut message, mut choice) = (0, 0);
        for _ in 0..2000 {
            g.update(&InputState::new());
            match g.egg_hatch.as_ref().unwrap().phase {
                6 => message += 1,
                10 => choice += 1,
                _ => {}
            }
            let stage = if message == 3 && choice == 0 {
                Some("hatched")
            } else if choice == 3 {
                Some("nickname")
            } else {
                None
            };
            if let Some(stage) = stage {
                g.draw(&mut fb);
                let expected = pixels.next().unwrap();
                assert_eq!(expected.1, stage);
                assert_eq!(
                    hatch_frame_hash(&fb),
                    expected.3,
                    "{species}: full RGB555 {stage} window (ROM frame {})",
                    expected.2
                );
            }
            if choice == 3 {
                break;
            }
        }
        assert_eq!(choice, 3, "{species}: nickname menu did not settle");
        assert!(pixels.next().is_none());
    }
    assert_eq!(original.len(), 1228);
    assert_eq!(graphics.len(), 1236);
}

#[test]
fn egg_hatch_waits_for_sound_and_printer_and_uses_no_wrap_yes_no() {
    use super::egg_hatch_flow::Flow;
    for speed in [0, 2] {
        let mut g = hatch_ready_game("TOGEPI");
        g.text_speed = speed;
        for _ in 0..4000 {
            if g.egg_hatch.as_ref().unwrap().phase == 6 {
                break;
            }
            g.update(&InputState::new());
        }
        assert_eq!(g.egg_hatch.as_ref().unwrap().phase, 6);
        assert!(g.sfx.fanfare_task_active());
        g.update(&InputState::new()); // Publish the instant message's DMA copy.
        hatch_flow_capture(&mut g, "hatched-message");
        let mut waited = 0;
        while g.sfx.fanfare_task_active() {
            let mut pad = InputState::new();
            pad.press(GbButton::A);
            g.update(&pad);
            assert_eq!(g.egg_hatch.as_ref().unwrap().phase, 6);
            waited += 1;
            assert!(waited < 1000);
        }
        assert!(
            waited > 150,
            "the source fanfare task outlives the removed 150-frame timer"
        );
        g.update(&InputState::new());
        assert_eq!(g.egg_hatch.as_ref().unwrap().phase, 7);
        g.update(&InputState::new());
        assert_eq!(g.egg_hatch.as_ref().unwrap().phase, 8);
        g.update(&InputState::new());
        let printer = g
            .egg_hatch
            .as_ref()
            .unwrap()
            .message
            .as_ref()
            .unwrap()
            .debug_snapshot();
        assert_eq!(printer["glyph_font"], 3);
        assert_eq!(
            printer["speed"], 0,
            "literal speed 1 does not follow the Options setting"
        );
        assert_eq!(printer["painted"].as_array().unwrap().len(), 1);
        let mut print_frames = 0;
        while g.egg_hatch.as_ref().unwrap().phase == 9 {
            g.update(&InputState::new());
            print_frames += 1;
            assert!(
                print_frames < 100,
                "literal speed 1 must not take four frames per glyph"
            );
        }
        assert_eq!(g.egg_hatch.as_ref().unwrap().phase, 10);
        field082_tap(&mut g, GbButton::Up);
        assert_eq!(g.egg_hatch.as_ref().unwrap().choice_cursor, 0);
        field082_tap(&mut g, GbButton::Down);
        field082_tap(&mut g, GbButton::Down);
        assert_eq!(g.egg_hatch.as_ref().unwrap().choice_cursor, 1);
        field082_tap(&mut g, GbButton::Up);
        g.update(&InputState::new());
        let mut both = InputState::new();
        both.press(GbButton::A);
        both.press(GbButton::B);
        g.update(&both);
        assert!(
            matches!(g.egg_hatch.as_ref().unwrap().flow, Flow::Naming),
            "A has priority over B in Menu_ProcessInputNoWrapAround"
        );
    }
}

#[test]
fn egg_hatch_field_message_loader_commit_and_return_follow_the_actual_script() {
    use super::egg_hatch_flow::Flow;
    let mut g = game_on("Route1", 10, 6);
    g.run_giveegg("SPECIES_TOGEPI");
    g.player_name = "LEAF".into();
    g.player_female = true;
    g.trainer_id = 0x87654321;
    let index = g.party.len() - 1;
    g.party[index].ot_name = "FOREIGN".into();
    g.party[index].ot_id = 1;
    g.party[index].ot_female = Some(false);
    g.party[index].met_game = 3;
    g.party[index].egg_steps = 0;
    g.party[index].markings = 0xb7;
    g.party[index].pokerus = 0x31;
    let before = g.party[index].clone();
    g.daycare_breeding.step_counter = 254;
    let stats = g.game_stats.get("GAME_STAT_HATCHED_EGGS");
    assert!(g.daycare_step_tick());
    assert_eq!(g.party[index], before);
    assert!(g.egg_hatch.is_none());
    assert_eq!(g.script_run.as_ref().unwrap().engine, ScriptEngine::Native);
    assert_eq!(g.game_stats.get("GAME_STAT_HATCHED_EGGS"), stats + 1);
    assert!(!g.dex_caught.iter().any(|s| s == "TOGEPI"));
    let mut huh = false;
    for _ in 0..4000 {
        if !huh
            && field082_text_now(&g).is_some_and(|s| s.contains("Huh?"))
            && g.native_field_message.debug()["printer"]["active"] == false
        {
            huh = true;
            hatch_flow_capture(&mut g, "huh");
        }
        if g.egg_hatch
            .as_ref()
            .is_some_and(|s| matches!(s.flow, Flow::Load(4)))
        {
            break;
        }
        assert_eq!(
            g.party[index], before,
            "only loader state 4 can rebuild the mon"
        );
        field082_text_step(&mut g);
    }
    assert!(
        huh,
        "the actual field script prints Huh? before starting its task"
    );
    assert!(g
        .egg_hatch
        .as_ref()
        .is_some_and(|s| matches!(s.flow, Flow::Load(4))));
    assert_eq!(g.party[index], before);
    let mut rng = g.rng.clone();
    for _ in 0..3 {
        rng.next(65536);
    } // VBlank plus CreateMon's two discarded IV words.
    g.update(&InputState::new());
    assert_eq!((g.rng.state(), g.rng.calls()), (rng.state(), rng.calls()));
    let newborn = &g.party[index];
    assert!(!newborn.is_egg);
    assert_eq!(
        (newborn.personality, newborn.ivs),
        (before.personality, before.ivs)
    );
    assert_eq!(
        (newborn.ot_id, newborn.ot_name.as_str(), newborn.ot_female),
        (g.trainer_id, "LEAF", Some(true))
    );
    assert_eq!(
        (newborn.met_game, newborn.markings, newborn.pokerus),
        (3, 0xb7, 0x31)
    );
    assert_eq!(newborn.shiny, newborn.shiny_value() < 8);
    assert_eq!(newborn.met_level, 0);
    assert_eq!(
        newborn.met_location,
        firered_data::quest_log::native_map_section("Route1").map(|n| n as u8)
    );
    assert!(g.dex_seen.iter().any(|s| s == "TOGEPI"));
    assert!(g.dex_caught.iter().any(|s| s == "TOGEPI"));
    assert_eq!(g.script_strings[0], "TOGEPI");
    hatch_until_animation(&mut g);
    for _ in 0..4000 {
        if g.egg_hatch.as_ref().is_some_and(|s| s.phase == 10) {
            break;
        }
        g.update(&InputState::new());
    }
    assert_eq!(g.egg_hatch.as_ref().unwrap().phase, 10);
    g.update(&InputState::new()); // Publish CreateYesNoMenu before capture.
    hatch_flow_capture(&mut g, "nickname");
    let tile = g.actor.tile();
    field082_tap(&mut g, GbButton::B);
    let mut saw_return = false;
    for _ in 0..300 {
        saw_return |= g
            .egg_hatch
            .as_ref()
            .is_some_and(|s| matches!(s.flow, Flow::Return(_)));
        if g.egg_hatch.is_none() {
            break;
        }
        let mut pad = InputState::new();
        pad.press(GbButton::Right);
        g.update(&pad);
        assert_eq!(
            g.actor.tile(),
            tile,
            "return callbacks still own the field pad"
        );
    }
    assert!(saw_return);
    field082_finish(&mut g, "releaseall after the hatch callback");
    assert!(g.egg_hatch.is_none());
    assert!(!g.script_lock);
    assert_eq!(g.game_stats.get("GAME_STAT_HATCHED_EGGS"), stats + 1);
    hatch_flow_capture(&mut g, "returned");
}
