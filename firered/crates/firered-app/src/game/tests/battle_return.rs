#[test]
fn battle_exit_runs_cb2_until_free_reset_then_returns_on_the_next_callback() {
    let mut g = caught_capture_game(false, false, false, false);
    caught_naming_wait_for_choice(&mut g);
    capture060_key(&mut g, GbButton::B);
    caught_naming_wait(&mut g, |g| g.battle_exit_fade.is_some());
    let start = g.battle.as_ref().unwrap().native_sendout_debug().unwrap();
    assert!(!start["sprites"].as_array().unwrap().is_empty());
    let message = g.battle.as_ref().unwrap().message.clone();
    let field_result = g.battle_outcome;
    let retained_task = g
        .native_field_tasks
        .pool
        .create(crate::field_tasks::Function::Dummy, 15);
    g.native_field_tasks.pool.slots[usize::from(retained_task)].data[0] = 123;
    let config = dotzuki_engine::render_config::RenderConfig::new(240, 160);
    let mut last_message = FrameBuffer::new(config, Rgba::BLACK);
    g.battle.as_mut().unwrap().draw(&mut last_message);
    let mut cleaned = false;
    for _ in 0..100 {
        let before = g.battle.as_ref().unwrap().native_sendout_debug().unwrap();
        let rng = g.rng.calls();
        let mut input = InputState::new();
        for key in [GbButton::A, GbButton::B, GbButton::Start, GbButton::Right] {
            input.press(key);
        }
        g.update(&input);
        let b = g
            .battle
            .as_ref()
            .expect("cleanup cannot also return to the field");
        let scene = b.native_sendout_debug().unwrap();
        assert_eq!(
            scene["task_passes"].as_u64().unwrap(),
            before["task_passes"].as_u64().unwrap() + 1,
            "BattleMainCB2 continues RunTasks throughout the exit fade"
        );
        assert_eq!(g.rng.calls(), rng + 1);
        assert_eq!(b.message, message, "exit input does not run the script");
        assert_eq!(g.battle_outcome, field_result);
        if g.battle_exit_fade.as_ref().unwrap().ready_to_return {
            assert!(scene["sprites"].as_array().unwrap().is_empty());
            assert_eq!(scene["image_bytes"], 0);
            assert_eq!(scene["queued_oam"], 0);
            assert!(
                scene["published_oam"].as_u64().unwrap() > 0,
                "ResetSpriteData does not overwrite the previous VBlank's OAM"
            );
            assert_eq!(b.native_text_debug().unwrap()["window_allocated"], false);
            let task = &g.native_field_tasks.pool.slots[usize::from(retained_task)];
            assert!(task.active, "FreeResetData does not call ResetTasks");
            assert_eq!(task.data[0], 123);
            let mut published = FrameBuffer::new(config, Rgba::BLACK);
            g.battle.as_mut().unwrap().draw(&mut published);
            assert_eq!(
                &published.data[120 * 240 * 4..],
                &last_message.data[120 * 240 * 4..],
                "freeing the CPU window must retain its published pixels"
            );
            g.draw(&mut published);
            assert!(
                published
                    .data
                    .chunks_exact(4)
                    .all(|pixel| pixel[..3] == [0, 0, 0]),
                "the cleanup callback is still fully faded to black"
            );
            cleaned = true;
            break;
        }
        assert!(!scene["sprites"].as_array().unwrap().is_empty());
        assert!(scene["image_bytes"].as_u64().unwrap() > 0);
        assert_eq!(b.native_text_debug().unwrap()["window_allocated"], true);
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
        assert_eq!(g.rng.calls(), rng + 1);
    }
    assert!(cleaned, "FreeResetData must observe the inactive palette");
    g.update(&InputState::new());
    assert!(g.battle.is_none());
    assert!(g.battle_exit_fade.is_none());
    assert_eq!(g.battle_outcome, 7);
    assert_eq!(g.vars.get("VAR_RESULT"), 7);
    assert_eq!(g.map.name(), "Route1");
    assert_eq!(g.field_fade_in, Some(0));
}
