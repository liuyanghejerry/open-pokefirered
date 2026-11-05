/// A held A/B cannot accelerate printing or answer a later paragraph prompt.
/// This exercises the real field callback, VBlank, window and healer handoff.
#[test]
fn whiteout_native_paragraph_requires_new_ab_for_both_destinations_and_all_text_options() {
    for home in [false, true] {
        for option in 0..=2 {
            let mut g = game_on("Route4", 12, 6);
            if !home {
                step(&mut g, GbButton::Up, STEP);
            }
            g.text_speed = option;
            g.party[0].hp = 0;
            whiteout_now(&mut g);
            let tile = g.actor.tile();
            let money = g.money;
            let button = if option == 1 {
                GbButton::B
            } else {
                GbButton::A
            };
            let mut input = InputState::new();
            input.begin_frame();
            input.press(button);
            g.update(&input);
            for _ in 0..300 {
                input.begin_frame();
                g.update(&input);
            }
            let debug = g
                .whiteout_text
                .as_ref()
                .expect("held pad cannot answer")
                .debug();
            assert_eq!(debug["route"], if home { "Home" } else { "Center" });
            assert_eq!(debug["printer"]["waiting_new_ab"], true);
            assert_eq!(
                debug["printer"]["speed"], 0,
                "literal speed1 ignores OPTIONS"
            );
            assert_eq!(debug["printer"]["sped_up"], false);
            assert_eq!(
                debug["printer"]["pen"][1], 36,
                "three lines, 14 pixels apart"
            );
            assert!(!g.native_text_flags().can_ab_speed_up);
            assert!(g.script_lock && g.script_run.is_none());
            assert!(g.whiteout_recovery_fade.is_none());
            assert_eq!(g.money, money, "recovery does not charge a second penalty");
            let mut fb = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(240, 160),
                Rgba::BLACK,
            );
            g.draw(&mut fb);
            assert!(fb.data[..40 * 240 * 4]
                .chunks_exact(4)
                .all(|p| p == [0, 0, 0, 255]));
            assert!(fb.data[40 * 240 * 4..128 * 240 * 4]
                .chunks_exact(4)
                .any(|p| p != [0, 0, 0, 255]));
            assert!(fb.data[128 * 240 * 4..]
                .chunks_exact(4)
                .all(|p| p == [0, 0, 0, 255]));
            input.begin_frame();
            input.press(GbButton::Right);
            input.press(GbButton::Start);
            g.update(&input);
            assert_eq!(g.actor.tile(), tile);
            assert!(g.menu.is_none(), "recovery owns movement and START");
            input.begin_frame();
            input.release(button);
            input.release(GbButton::Right);
            input.release(GbButton::Start);
            g.update(&input);
            press(&mut g, button);
            assert!(
                g.whiteout_text.is_some(),
                "paragraph acknowledgement does not execute EOS"
            );
            idle_frames(&mut g, 1);
            assert!(
                g.whiteout_text.is_some(),
                "EOS turns north before the separate remove/fade pass"
            );
            idle_frames(&mut g, 1);
            assert!(g.whiteout_text.is_none());
            assert!(g.whiteout_recovery_fade.is_some());
            assert!(g.script_run.is_none(), "no healer while the map is fading");
            for _ in 0..64 {
                if g.whiteout_recovery_fade.is_none() {
                    break;
                }
                idle_frames(&mut g, 1);
            }
            let label = if home {
                "EventScript_AfterWhiteOutMomHeal"
            } else {
                "EventScript_AfterWhiteOutHeal"
            };
            assert_eq!(
                g.script_run.as_ref().map(|run| run.label.as_str()),
                Some(label)
            );
            assert!(
                g.native_field_message.hidden(),
                "RunTasks installs the script; next ScriptContext prints"
            );
            field082_finish(&mut g, label);
            assert!(
                g.exploration_menu_available(),
                "healer returns field controls"
            );
            assert_eq!(g.party[0].hp, g.party[0].max_hp);
        }
    }
}

#[test]
fn whiteout_home_recovery_uses_native_warp_identity_not_the_interior_name() {
    for byte in [None, Some(2), Some(3), Some(4), Some(6)] {
        let mut g = game_on("PalletTown", 6, 8);
        if let Some(byte) = byte {
            g.last_heal_warp.0[byte] ^= 1;
        }
        whiteout_now(&mut g);
        assert_eq!(g.map.name(), "PalletTown_PlayersHouse_1F");
        let home = byte.is_none() || byte == Some(3); // alignment is not a location field
        let debug = g.whiteout_text.as_ref().unwrap().debug();
        assert_eq!(
            debug["route"],
            if home { "Home" } else { "Center" },
            "byte {byte:?}"
        );
        assert_eq!(
            g.whiteout_text.as_ref().unwrap().text.contains("back home"),
            home
        );
    }
}
