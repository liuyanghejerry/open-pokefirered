//! Real ReadKeys and party callbacks, after a declared Baton Pass encounter.
use super::party_icons::{fixture, tap};
use super::*;

fn wait_for(g: &mut FireRedGame, phase: &str) {
    for _ in 0..400 {
        if g.double_battle.as_ref().unwrap().debug_phase() == phase {
            return;
        }
        g.update(&InputState::new());
    }
    panic!(
        "waiting for {phase}: {}",
        g.double_battle.as_ref().unwrap().debug_phase()
    );
}

fn chord(g: &mut FireRedGame, keys: &[GbButton]) {
    let mut input = InputState::new();
    for &key in keys {
        input.press(key);
    }
    g.update(&input);
    g.update(&InputState::new());
}

fn cursor(g: &FireRedGame) -> usize {
    g.double_battle.as_ref().unwrap().cursor
}

fn action_cursor(g: &FireRedGame) -> serde_json::Value {
    g.double_battle
        .as_ref()
        .unwrap()
        .required_party_debug()
        .unwrap()["action_cursor"]
        .clone()
}

#[test]
fn game_party_input_keeps_row_memory_obeys_button_priority_and_uses_readkeys_repeat() {
    let mut g = fixture();
    wait_for(&mut g, "party");
    assert_eq!(cursor(&g), 0);
    for _ in 0..3 {
        tap(&mut g, GbButton::Down);
    }
    for (left, right) in [(0, 3), (1, 5)] {
        if right == 5 {
            tap(&mut g, GbButton::Down);
            tap(&mut g, GbButton::Down);
        }
        assert_eq!(cursor(&g), right);
        tap(&mut g, GbButton::Left);
        assert_eq!(cursor(&g), left);
        tap(&mut g, GbButton::Right);
        assert_eq!(cursor(&g), right);
    }
    chord(&mut g, &[GbButton::A, GbButton::B]);
    assert_eq!(cursor(&g), 5);
    assert!(
        action_cursor(&g).is_null(),
        "picker ignores the raw A|B result"
    );
    chord(&mut g, &[GbButton::Up, GbButton::Down]);
    assert_eq!(cursor(&g), 5);
    tap(&mut g, GbButton::Left);
    chord(&mut g, &[GbButton::Start, GbButton::Right]);
    assert_eq!(cursor(&g), 1, "START suppresses movement");
    assert!(action_cursor(&g).is_null());

    // Whole-word direction decoding ignores A|RIGHT, then returns A.
    chord(&mut g, &[GbButton::A, GbButton::Right]);
    assert_eq!(cursor(&g), 1);
    assert_eq!(action_cursor(&g), 0);
    tap(&mut g, GbButton::Down);
    assert_eq!(action_cursor(&g), 1);
    chord(&mut g, &[GbButton::A, GbButton::B]);
    wait_for(&mut g, "summary"); // action menus give A priority over B
    tap(&mut g, GbButton::B);
    wait_for(&mut g, "party");
    assert_eq!(cursor(&g), 1);
    assert_eq!(action_cursor(&g), 0);
    tap(&mut g, GbButton::B);
    tap(&mut g, GbButton::Right);
    assert_eq!(cursor(&g), 4, "SUMMARY return starts a fresh party visit");

    g.button_mode = 1;
    tap(&mut g, GbButton::L);
    assert_eq!(cursor(&g), 3);
    tap(&mut g, GbButton::R);
    assert_eq!(cursor(&g), 4);
    let mut held = InputState::new();
    held.press(GbButton::Down);
    let mut moves = 0;
    for frame in 0..65 {
        let old = cursor(&g);
        g.update(&held);
        let keys = crate::game::input_keys_snapshot();
        assert_eq!(keys.new_keys, if frame == 0 { 0x80 } else { 0 });
        if keys.repeated == 0x80 {
            let expected = if old == 6 { 0 } else { old + 1 };
            assert_eq!(cursor(&g), expected, "held frame {frame}");
            moves += 1;
        } else {
            assert_eq!(cursor(&g), old, "no premature repeat at frame {frame}");
        }
        held.begin_frame();
    }
    assert!(moves > 1, "ReadKeys must repeat without new key edges");
    assert!(action_cursor(&g).is_null());
    assert_eq!(g.double_battle.as_ref().unwrap().debug_phase(), "party");
    assert!(g
        .double_battle
        .as_ref()
        .unwrap()
        .required_party_debug()
        .unwrap()["selected"]
        .is_null());
    assert_eq!(
        g.double_battle.as_ref().unwrap().player[0].mon.species,
        "SQUIRTLE"
    );
}
