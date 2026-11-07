use super::super::*;

fn field(map: &str, tile: (i32, i32), facing: Direction) -> FireRedGame {
    // Initial map/position fixture, before any game callback or save load.
    let mut game = FireRedGame::new_internal(map, false).unwrap();
    game.teleport(tile.0, tile.1);
    game.actor.set_facing(facing);
    for flag in ["oak_intro_seen", "pika_intro_seen", "starter_chosen"] {
        game.story_flags.push(flag.into());
    }
    game.set_flag("FLAG_SYS_POKEMON_GET");
    game
}

#[test]
fn walking_into_a_background_sign_admits_its_complete_original_script() {
    let mut g = field("PalletTown", (4, 8), Direction::Up);
    assert_eq!(g.map.behavior_at(4, 7), 0x84);
    let label = g.events.bg_at(4, 7).unwrap().script.clone();
    let mut up = InputState::new();
    up.press(GbButton::Up);
    g.update(&up);
    assert_eq!(
        g.script_run.as_ref().map(|r| r.label.as_str()),
        Some(label.as_str())
    );
    assert!(
        g.dialogue.is_none(),
        "the actual script owns the raw field printer"
    );
    assert!(g.msgbox_cancelable && g.msg_signpost);
    assert_eq!(
        g.walkaway_inhibit, 6,
        "CB1 setup follows this frame's inhibit pass"
    );
    assert_eq!(g.vars.get("VAR_FACING"), 2);
    assert_eq!(g.actor.tile(), (4, 8));
}

#[test]
fn walking_into_a_metatile_sign_uses_its_script_instead_of_flattened_text() {
    let mut g = field("ViridianCity", (34, 20), Direction::Up);
    assert_eq!(g.map.behavior_at(34, 19), 0x88);
    let mut up = InputState::new();
    up.press(GbButton::Up);
    g.update(&up);
    assert_eq!(
        g.script_run.as_ref().map(|r| r.label.as_str()),
        Some("EventScript_PokemartSign")
    );
    assert!(g.dialogue.is_none());
    assert!(g.msgbox_cancelable && g.msg_signpost);
    assert_eq!(g.actor.tile(), (34, 20));
}

#[test]
fn all_four_metatile_boards_use_original_scripts_for_walk_and_a_interactions() {
    for (map, behavior, label) in [
        ("ViridianCity", 0x87, "EventScript_PokecenterSign"),
        ("ViridianCity", 0x88, "EventScript_PokemartSign"),
        (
            "IndigoPlateau_Exterior",
            0x91,
            "EventScript_Indigo_UltimateGoal",
        ),
        (
            "IndigoPlateau_Exterior",
            0x92,
            "EventScript_Indigo_HighestAuthority",
        ),
    ] {
        let map_fixture = FireRedGame::new_internal(map, false).unwrap();
        let tile = (0..map_fixture.map.map_height() as i32)
            .find_map(|y| {
                (0..map_fixture.map.map_width() as i32)
                    .find(|x| map_fixture.map.behavior_at(*x, y) == behavior)
                    .map(|x| (x, y + 1))
            })
            .expect("original map carries the declared sign metatile");
        for key in [GbButton::Up, GbButton::A] {
            let mut g = field(map, tile, Direction::Up);
            let mut input = InputState::new();
            input.press(key);
            g.update(&input);
            assert_eq!(
                g.script_run.as_ref().map(|r| r.label.as_str()),
                Some(label),
                "{map} {key:?}"
            );
            assert_eq!(g.msgbox_cancelable, key == GbButton::Up);
            assert!(g.msg_signpost && g.dialogue.is_none());
            assert_eq!(g.actor.tile(), tile);
        }
    }
}

#[test]
fn sign_admission_reads_facing_before_turn_and_rejects_physical_horizontal_keys() {
    let mut g = field("PalletTown", (4, 8), Direction::Down);
    let mut up = InputState::new();
    up.press(GbButton::Up);
    g.update(&up);
    assert!(
        g.script_run.is_none(),
        "turn callback is not a facing-sign read"
    );
    up.begin_frame();
    g.update(&up);
    assert!(
        g.script_run.is_some(),
        "next CB1 reads the new facing during its turn beat"
    );

    for (tile, facing, keys) in [
        ((3, 7), Direction::Right, vec![GbButton::Right]),
        ((4, 8), Direction::Up, vec![GbButton::Up, GbButton::Left]),
    ] {
        let mut g = field("PalletTown", tile, facing);
        let mut input = InputState::new();
        for key in keys {
            input.press(key);
        }
        g.update(&input);
        assert!(g.script_run.is_none() && !g.msgbox_cancelable);
    }
}

#[test]
fn completed_step_checks_the_sign_even_after_the_direction_was_released() {
    let mut g = field("PalletTown", (4, 9), Direction::Up);
    let steps = g.total_steps;
    let mut up = InputState::new();
    up.press(GbButton::Up);
    g.update(&up);
    assert!(g.actor.is_moving());
    for _ in 0..40 {
        if !g.actor.is_moving() {
            break;
        }
        g.update(&InputState::new());
    }
    assert_eq!(g.actor.tile(), (4, 8));
    assert_eq!(g.total_steps, steps + 1);
    let run = g
        .script_run
        .as_ref()
        .expect("landing checks the board before wild encounter");
    assert_eq!(run.label, "PalletTown_EventScript_PlayersHouseSign");
    assert_eq!(
        run.frames.last().unwrap().1,
        0,
        "arrival must not execute a second ScriptContext pass"
    );
    assert!(g.msgbox_cancelable && g.msg_signpost);
}
