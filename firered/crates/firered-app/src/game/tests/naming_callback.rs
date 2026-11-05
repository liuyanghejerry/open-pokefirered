/// Reach NAME through the field PC and the original box-title menu.
pub(crate) fn pc_naming_loading_game() -> FireRedGame {
    init_keys();
    let mut g = game_on("Route4_PokemonCenter_1F", 11, 2);
    enter_pc_option(&mut g, 2);
    pc_nav(&mut g, GbButton::Start);
    assert_eq!(pc_state(&g)["area"], 2);
    press(&mut g, GbButton::A);
    pc_wait_until(&mut g, "box title menu", |g| {
        pc_state(g)["task"] == "BoxMenu(1)" || pc_state(g)["task"] == "BoxMenu(2)"
    });
    press(&mut g, GbButton::Down);
    press(&mut g, GbButton::Down);
    press(&mut g, GbButton::A);
    pc_wait_until(&mut g, "box naming loader", |g| {
        !pc_state(g)["naming"].is_null()
    });
    assert_eq!(pc_state(&g)["naming"]["phase"], "Load(0)");
    g
}

pub(crate) fn pc_naming_ready_game() -> FireRedGame {
    let mut g = pc_naming_loading_game();
    pc_wait_until(&mut g, "box naming input", |g| {
        pc_state(g)["naming"]["ready"] == true
    });
    g.update(&InputState::new());
    g
}

#[test]
fn pc_naming_callback_preserves_unsampled_keys_and_returns_to_storage() {
    let mut g = pc_naming_ready_game();
    let party = g.party.clone();
    let mut select = InputState::new();
    select.press(GbButton::Select);
    g.update(&select);
    pc_wait_until(&mut g, "synchronous keyboard redraw", |g| {
        g.pc_menu
            .as_ref()
            .unwrap()
            .storage
            .as_ref()
            .unwrap()
            .naming_callback_in_progress()
    });
    let keys = input_keys_snapshot();
    let play_time = g.play_frames;
    let mut held = InputState::new();
    held.press(GbButton::A);
    let mut resumed = false;
    for _ in 0..3 {
        let rng_calls = g.rng.calls();
        let sound_frame = g.sfx.frame();
        g.update(&held);
        assert_eq!(
            input_keys_snapshot(),
            keys,
            "the unfinished CB2 does not ReadKeys"
        );
        assert_eq!(g.rng.calls(), rng_calls + 1);
        assert_eq!(g.sfx.frame(), sound_frame + 1);
        assert_eq!(pc_state(&g)["naming"]["name"], "");
        if pc_state(&g)["naming"]["ready"] == true {
            resumed = true;
            break;
        }
        assert_eq!(g.play_frames, play_time);
    }
    assert!(resumed);
    assert_eq!(
        g.play_frames,
        play_time + 1,
        "one completed main-loop iteration"
    );
    g.update(&held);
    assert_eq!(
        pc_state(&g)["naming"]["name"],
        "a",
        "held A is first sampled after CB2 returns"
    );
    g.update(&held);
    assert_eq!(pc_state(&g)["naming"]["name"], "a");
    press(&mut g, GbButton::Start);
    press(&mut g, GbButton::A);
    pc_wait_task(&mut g, "Main");
    assert_eq!(g.pc_boxes[g.pc_box_cursor].name, "a");
    assert_eq!(g.party, party);
    assert_eq!(pc_state(&g)["area"], 2);
}
