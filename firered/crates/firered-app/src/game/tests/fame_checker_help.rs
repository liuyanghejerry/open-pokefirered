// Controlled HELP callback fixtures; genuine-save probes are recorded separately.
fn fame_help_step(g: &mut FireRedGame, pad: &mut InputState, raw: u16) {
    pad.begin_frame();
    pad.set_from_bitmask(raw);
    g.update(pad);
}
fn fame_help_state(g: &FireRedGame) -> serde_json::Value {
    g.native_fame_checker.as_ref().unwrap().debug()
}
fn fame_help_picture(g: &mut FireRedGame, underlying: bool) -> Vec<u8> {
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    if underlying {
        g.draw_game_frame(&mut fb);
    } else {
        g.draw(&mut fb);
    }
    fb.data
}

fn fame_help_pick_fixture() -> (FireRedGame, InputState) {
    let mut g = fame_field_fixture();
    g.help.enabled = 1;
    g.help.save_status = 1;
    g.set_flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO");
    init_keys();
    let mut pad = InputState::new();
    fame_help_step(&mut g, &mut pad, 4);
    for _ in 0..200 {
        if fame_field_task(&g) == "Top" {
            break;
        }
        fame_help_step(&mut g, &mut pad, 0);
    }
    assert_eq!(fame_field_task(&g), "Top");
    fame_help_step(&mut g, &mut pad, 8);
    for _ in 0..10 {
        fame_help_step(&mut g, &mut pad, 0);
    }
    (g, pad)
}

#[test]
fn fame_help_open_publishes_pending_video_before_suspending_menu_callbacks() {
    let (mut g, mut pad) = fame_help_pick_fixture();
    let before = fame_help_state(&g);
    assert_eq!(before["task"], "EnterPick");
    assert_eq!(before["bg1_x"], 100);
    assert_eq!(before["video"]["bg1_x"], 90);
    let old_picture = fame_help_picture(&mut g, false);
    fame_help_step(&mut g, &mut pad, 0x200);
    assert_eq!(g.help.video_state, 1);
    let opened = fame_help_state(&g);
    assert_eq!(
        opened["bg1_x"], before["bg1_x"],
        "HELP stops the main callback"
    );
    assert_eq!(
        opened["video"]["bg1_x"], before["bg1_x"],
        "the preceding VBlank still publishes the pending Fame registers"
    );
    let picture = fame_help_picture(&mut g, false);
    assert!(
        picture != old_picture,
        "HELP opens over the newly published frame"
    );
    assert!(picture == fame_help_picture(&mut g, true));
}

#[test]
fn fame_help_game_matches_original_interrupt_gpu_and_callback_resume_trace() {
    let oracle: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../assets/fame_checker_native/original/help-cases.json"
    ))
    .unwrap();
    let (mut g, mut pad) = fame_help_pick_fixture();
    let context = g.help.context;
    let bank = g.fame_checker_bank.clone();
    let play = g.play_frames;
    for (frame, row) in oracle.as_array().unwrap().iter().enumerate() {
        fame_help_step(&mut g, &mut pad, row["key"].as_u64().unwrap() as u16);
        let scene = fame_help_state(&g);
        assert_eq!(
            u64::from(g.help.video_state),
            row["state"].as_u64().unwrap(),
            "HELP frame{frame}"
        );
        assert_eq!(scene["bg1_x"], row["cpu_x"], "main callback frame{frame}");
        assert_eq!(
            scene["video"]["bg1_x"], row["display_x"],
            "buffered BG1 frame{frame}"
        );
        assert_eq!(
            scene["video"]["help_bg0"],
            row["help_bg0"] == 1,
            "BG0 frame{frame}"
        );
        assert_eq!(
            scene["video"]["help_backdrop"],
            row["blue"] == 1,
            "PLTT frame{frame}"
        );
        let mut display = 0u64;
        for bg in 0..4 {
            if scene["video"]["bg"][bg] == true {
                display |= 1 << (8 + bg);
            }
        }
        if scene["video"]["objects"] == true {
            display |= 0x1000;
        }
        assert_eq!(
            display,
            row["display"].as_u64().unwrap() & 0x1f00,
            "DISPCNT frame{frame}"
        );
        let actual = fame_help_picture(&mut g, false);
        if display == 256 && row["blue"] == 0 {
            let mut expected = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(240, 160),
                Rgba::BLACK,
            );
            g.help.renderer.draw_exact(&mut expected);
            assert!(actual == expected.data, "native HELP pixels frame{frame}");
        }
        if row["blue"] == 1 {
            let color = crate::help_render::HelpRender::blank_color();
            let expected = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(240, 160),
                color,
            );
            assert!(
                actual == expected.data,
                "palette remains HELP blue until resumed VBlank frame{frame}"
            );
        }
        assert_eq!(g.help.context, context);
        assert_eq!(g.fame_checker_bank, bank);
        assert_eq!(g.play_frames, play + frame as u64 + 1);
    }
    assert_eq!(g.help.video_state, 0);
    assert_eq!(g.sfx.bgm_volume(), 256);
}

#[test]
fn fame_help_preserves_loaders_printer_and_each_menu_transition() {
    fn cpu(mut state: serde_json::Value) -> serde_json::Value {
        state.as_object_mut().unwrap().remove("video");
        if let Some(printer) = state["printer"].as_object_mut() {
            printer.remove("visible");
            printer.remove("pending_copy");
        }
        state
    }
    for target in [
        "Load(0)",
        "Load(1)",
        "Load(2)",
        "Load(3)",
        "Load(4)",
        "Load(5)",
        "Load(6)",
        "Load(7)",
        "WaitFade",
        "Top",
        "Flavor",
        "EnterPick",
        "Pick",
        "SwitchPick",
        "ExitPick",
        "StartClose",
        "Closing",
    ] {
        let mut g = fame_field_fixture();
        g.help.enabled = 1;
        g.help.save_status = 1;
        g.set_flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO");
        g.help.set_context(9);
        let mut page = 0;
        g.fame_checker_bank.grant(0, &mut page);
        g.fame_checker_bank.update_pick(1, 2);
        g.begin_native_fame_checker_from_bag();
        init_keys();
        let mut pad = InputState::new();
        if target.starts_with("Load") || target == "WaitFade" {
            for _ in 0..30 {
                if fame_field_task(&g) == target {
                    break;
                }
                fame_help_step(&mut g, &mut pad, 0);
            }
        } else {
            for _ in 0..120 {
                if fame_field_task(&g) == "Top" {
                    break;
                }
                fame_help_step(&mut g, &mut pad, 0);
            }
            match target {
                "Flavor" => fame_help_step(&mut g, &mut pad, 1),
                "EnterPick" | "Pick" | "SwitchPick" | "ExitPick" => {
                    fame_help_step(&mut g, &mut pad, 8);
                    if target != "EnterPick" {
                        for _ in 0..40 {
                            if fame_field_task(&g) == "Top" {
                                break;
                            }
                            fame_help_step(&mut g, &mut pad, 0);
                        }
                        if target == "SwitchPick" {
                            fame_help_step(&mut g, &mut pad, 128);
                        }
                        if target == "ExitPick" {
                            fame_help_step(&mut g, &mut pad, 2);
                        }
                    }
                }
                "StartClose" | "Closing" => {
                    fame_help_step(&mut g, &mut pad, 2);
                    if target == "Closing" {
                        fame_help_step(&mut g, &mut pad, 0);
                    }
                }
                _ => (),
            }
        }
        assert_eq!(
            fame_field_task(&g),
            if target == "Pick" { "Top" } else { target }
        );
        let before = cpu(fame_help_state(&g));
        let bank = g.fame_checker_bank.clone();
        let bag = g.bag.slots.clone();
        fame_help_step(&mut g, &mut pad, 0x208);
        assert_eq!(g.help.video_state, 1);
        assert_eq!(cpu(fame_help_state(&g)), before, "open {target}");
        for _ in 0..12 {
            fame_help_step(&mut g, &mut pad, 0);
            assert_eq!(cpu(fame_help_state(&g)), before, "suspended {target}");
            assert_eq!(g.help.context, 9);
        }
        assert_eq!((g.help.video_state, g.help.menu_state), (5, 0));
        fame_help_step(&mut g, &mut pad, 2);
        for state in [7, 8] {
            fame_help_step(&mut g, &mut pad, 0);
            assert_eq!(g.help.video_state, state);
            assert_eq!(
                cpu(fame_help_state(&g)),
                before,
                "restore {target} state{state}"
            );
        }
        fame_help_step(&mut g, &mut pad, 0);
        assert_eq!(g.help.video_state, 0);
        for _ in 0..5 {
            fame_help_step(&mut g, &mut pad, 0);
        }
        assert!(fame_help_state(&g)["error"].is_null(), "resume {target}");
        assert_eq!(g.fame_checker_bank, bank);
        assert_eq!(g.bag.slots, bag);
        assert_eq!(g.help.context, 9);
        if target == "Flavor" {
            assert!(
                fame_help_state(&g)["printer"]["offset"].as_u64().unwrap()
                    > before["printer"]["offset"].as_u64().unwrap(),
                "printer resumes without resetting"
            );
        }
    }
}
