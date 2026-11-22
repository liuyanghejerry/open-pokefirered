#[test]
fn disconnected_pokemon_center_desks_run_the_original_field_scripts() {
    for (x, script) in [
        (6, "Common_EventScript_UnionRoomAttendant"),
        (10, "Common_EventScript_DirectCornerAttendant"),
    ] {
        let mut g = game_on("ViridianCity_PokemonCenter_2F", x, 4);
        g.set_flag("FLAG_SYS_POKEDEX_GET");
        g.vars.set("VAR_MAP_SCENE_POKEMON_CENTER_TEALA", 2);
        g.set_player_facing(Direction::Up);
        field082_tap(&mut g, GbButton::A);
        assert_eq!(
            g.script_run.as_ref().map(|r| r.label.as_str()),
            Some(script)
        );
        if x == 6 {
            let texts = field082_finish(&mut g, "Union Room adapter check");
            assert!(
                texts.iter().any(|t| t.contains("not connected properly")),
                "{texts:?}"
            );
        } else {
            field029_multichoice(&mut g, "Cable Club service menu");
            assert_eq!(
                g.debug_server_state()["mchoice"]["items"],
                serde_json::json!(["TRADE CENTER", "COLOSSEUM", "EXIT"])
            );
            idle_frames(&mut g, 16);
            field082_tap(&mut g, GbButton::A);
            let texts = field082_finish(&mut g, "one-member trade party");
            assert!(
                texts.iter().any(|t| t.contains("least two POKéMON")),
                "{texts:?}"
            );
        }
        assert!(g.script_run.is_none() && !g.field_controls_locked());
    }
}

#[test]
fn disconnected_cable_link_wait_accepts_a_new_b_after_initialization() {
    use crate::field_tasks::Function;
    let mut g = game_on("ViridianCity_PokemonCenter_2F", 10, 4);
    let active = |g: &FireRedGame| {
        g.native_field_tasks
            .pool
            .slots
            .iter()
            .any(|task| task.active && task.function == Function::CableLinkup)
    };
    g.vars.set("VAR_RESULT", 71);
    g.start_cable_linkup(ScriptEngine::Legacy);
    assert!(!g.take_cable_linkup_wait(ScriptEngine::Native));
    assert!(g.take_cable_linkup_wait(ScriptEngine::Legacy));
    assert!(!g.take_cable_linkup_wait(ScriptEngine::Legacy));
    field082_tap(&mut g, GbButton::B);
    idle_frames(&mut g, 24);
    field082_tap(&mut g, GbButton::A);
    assert!(active(&g));
    assert_eq!(g.vars.get("VAR_RESULT"), 71);
    field082_tap(&mut g, GbButton::B);
    idle_frames(&mut g, 2);
    assert!(!active(&g));
    assert_eq!(g.vars.get("VAR_RESULT"), 5);
}
