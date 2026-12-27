use super::*;

fn game() -> FireRedGame {
    crate::game::init_keys();
    FireRedGame::new("Route1").unwrap()
}

fn frame(game: &mut FireRedGame, names: &[&str]) -> serde_json::Value {
    let command = serde_json::from_value::<DebugCommand>(json!({
        "cmd": "input_frame", "buttons": names,
    })).unwrap();
    let response = game.handle_debug_command(command);
    assert!(response.ok, "{:?}", response.error);
    response.data.unwrap()
}

#[test]
fn input_platform_debug_reports_all_ten_physical_edges_before_mapping() {
    let mut game = game();
    let result = frame(&mut game, &["a", "b", "select", "start", "right", "left", "up", "down", "r", "l"]);
    assert_eq!(result["input"], json!({"previous":0,"current":1023,"new":1023,"released":0}));
    assert_eq!(crate::game::current_raw_keys(), 0x3ff);
    assert_eq!(game.debug_harness.last_input, 0x3ff);
    let result = frame(&mut game, &["l", "r", "r"]);
    assert_eq!(result["input"], json!({"previous":1023,"current":768,"new":0,"released":255}));
    let result = frame(&mut game, &[]);
    assert_eq!(result["input"], json!({"previous":768,"current":0,"new":0,"released":768}));
}

#[test]
fn input_platform_debug_inherits_real_held_a_and_reports_only_new_physical_l() {
    let mut game = game();
    game.button_mode = 2;
    let mut physical = InputState::new();
    physical.press(GbButton::A);
    game.update(&physical);
    let result = frame(&mut game, &["a", "l"]);
    assert_eq!(result["input"], json!({"previous":1,"current":513,"new":512,"released":0}));
    assert_eq!(crate::game::current_raw_keys(), 0x201);
    assert_eq!(game.debug_harness.last_input, 0x201);
}

#[test]
fn input_platform_debug_shoulder_queue_rejection_preserves_the_raw_callback() {
    let mut game = game();
    frame(&mut game, &["l", "r"]);
    let response = game.handle_debug_command(serde_json::from_value::<DebugCommand>(json!({
        "cmd":"press_frame", "buttons":["r", "l"],
    })).unwrap());
    assert!(response.ok);
    let before = game.debug_server_state();
    let queue = game.debug_harness.inputs.clone();
    let response = game.handle_debug_command(serde_json::from_value::<DebugCommand>(json!({
        "cmd":"input_frame", "buttons":[],
    })).unwrap());
    assert!(!response.ok);
    assert_eq!(game.debug_server_state(), before);
    assert_eq!(game.debug_harness.inputs, queue);
    assert_eq!(crate::game::current_raw_keys(), 0x300);
    assert_eq!(game.debug_harness.last_input, 0x300);
    for (name, expected) in [("l", GbButton::L), ("r", GbButton::R),
        ("left", GbButton::Left), ("right", GbButton::Right)] {
        assert_eq!(parse_button(name), Some(expected));
    }
}
