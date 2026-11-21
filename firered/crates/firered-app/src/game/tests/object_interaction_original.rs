// pokefirered 037335f4: GetInFrontOfPlayerPosition and
// GetInteractedObjectEventScript (field_control_avatar.c), then
// GetObjectEventIdByPosition (event_object_movement.c). Interaction uses
// currentCoords, active physical slots and currentElevation, not Sprite pixels.
fn original_interaction_walking_worker(x: i32, y: i32) -> (FireRedGame, usize, usize) {
    let mut g = game_on("SilphCo_7F", x, y);
    let npc = g.npcs.iter().position(|n|
        n.script == "SilphCo_7F_EventScript_WorkerM2").unwrap();
    for _ in 0..4096 {
        if let Some(slot) = g.object_slot_for(ObjectSlotOwner::Npc(npc)) {
            let coords = g.object_coordinates[slot];
            if firered_data::object_coordinates::ObjectCoordinates::port(coords.current) == (9, 14)
                && firered_data::object_coordinates::ObjectCoordinates::port(coords.previous) == (8, 14)
                && g.npcs[npc].tile() == (8, 14)
                && g.npcs[npc].walking_to == Some((9, 14))
            {
                return (g, npc, slot);
            }
        }
        g.update(&InputState::new());
        assert!(g.script_run.is_none() && g.battle.is_none());
    }
    panic!("the original worker never walked right into (9,14)");
}

#[test]
fn original_object_interaction_talks_to_the_current_tile_of_a_walking_worker() {
    let (mut g, npc, slot) = original_interaction_walking_worker(10, 14);
    g.actor.set_facing(Direction::Left);
    let mut input = InputState::new();
    input.press(GbButton::A);
    g.update(&input);
    assert_eq!(g.script_run.as_ref().map(|r| r.label.as_str()),
        Some("SilphCo_7F_EventScript_WorkerM2"));
    assert_eq!(g.selected_object_slot, slot);
    assert_eq!(g.vars.get("VAR_LAST_TALKED"), g.npcs[npc].local_id_num);
    let text = field082_read_text(&mut g, "walking Silph worker interaction");
    assert!(text.contains("It would be bad if TEAM ROCKET"), "{text}");
    assert_eq!(g.npcs[npc].tile(), (9, 14), "lock lets the admitted step finish");
    assert_eq!(g.npcs[npc].facing, Direction::Right);
    field082_finish(&mut g, "worker releases the field and resumes walking");
    assert_eq!(g.actor.tile(), (10, 14));
}

#[test]
fn original_object_interaction_does_not_talk_to_a_vacated_sprite_tile() {
    let (mut g, _, _) = original_interaction_walking_worker(8, 15);
    g.actor.set_facing(Direction::Up);
    let mut input = InputState::new();
    input.press(GbButton::A);
    g.update(&input);
    assert!(g.script_run.is_none() && g.dialogue.is_none(),
        "the worker's previous tile is collision-reserved, but is not an interaction target");
    assert!(!g.script_lock);
}

#[test]
fn original_object_interaction_uses_player_previous_and_object_current_elevation() {
    for (player, object, ground_zero, expected) in [
        (3, 3, false, true), (3, 4, false, false),
        (0, 4, false, true), (3, 0, false, true),
        (3, 15, false, false), (15, 3, false, false), (15, 15, false, true),
        (3, 4, true, true),
    ] {
        let mut g = game_on("VermilionCity_House3", 7, 5);
        g.actor.set_facing(Direction::Up);
        let npc = g.npcs.iter().position(|n| n.script.ends_with("_Boy")).unwrap();
        // Controlled elevation fixture at the actual CB1 interaction boundary:
        // the player's current elevation must not replace previousElevation.
        g.player_elevation.as_mut().unwrap().current = 9;
        g.player_elevation.as_mut().unwrap().previous = player;
        g.npcs[npc].elevation.as_mut().unwrap().current = object;
        g.npcs[npc].elevation.as_mut().unwrap().previous = 9;
        if ground_zero {
            let block = g.map.block_at(7, 5);
            g.map.set_block(7, 5, block & 0x0fff);
        }
        let mut input = InputState::new();
        input.press(GbButton::A);
        g.process_a_field_interaction(&input);
        assert_eq!(g.script_run.is_some(), expected,
            "player previous={player}, object current={object}, ground_zero={ground_zero}");
    }
}

#[test]
fn original_object_interaction_counter_ignores_inactive_and_other_elevation_objects() {
    for (active, elevation, expected) in [
        (true, 4, "PewterCity_Mart_EventScript_Clerk"),
        (false, 3, "PewterCity_Mart_EventScript_Clerk"),
        (true, 3, "PewterCity_Mart_EventScript_Youngster"),
    ] {
        let mut g = game_on("PewterCity_Mart", 2, 5);
        g.actor.set_facing(Direction::Up);
        assert_eq!(g.map.behavior_at(2, 4), MB_COUNTER);
        let npc = g.npcs.iter().position(|n| n.script.ends_with("_Youngster")).unwrap();
        // A foreground object occupies the counter in this controlled fixture.
        g.npcs[npc].px = (2 * MT) as f32;
        g.npcs[npc].py = (4 * MT) as f32;
        g.npcs[npc].active = active;
        g.npcs[npc].elevation.as_mut().unwrap().current = elevation;
        g.reposition_object_coordinates(ObjectSlotOwner::Npc(npc), (2, 4));
        let mut input = InputState::new();
        input.press(GbButton::A);
        g.process_a_field_interaction(&input);
        assert_eq!(g.script_run.as_ref().map(|r| r.label.as_str()), Some(expected));
    }
}

#[test]
fn original_object_interaction_uses_physical_slot_order_after_slot_reuse() {
    let mut g = game_on("VermilionCity_House3", 7, 5);
    g.actor.set_facing(Direction::Up);
    let boy = g.npcs.iter().position(|n| n.script.ends_with("_Boy")).unwrap();
    let lass = g.npcs.iter().position(|n| n.script.ends_with("_Lass")).unwrap();
    let boy_slot = g.object_slot_for(ObjectSlotOwner::Npc(boy)).unwrap();
    let lass_slot = g.object_slot_for(ObjectSlotOwner::Npc(lass)).unwrap();
    assert!(boy < lass && boy_slot < lass_slot);
    // Overlapping active objects with the later template occupying the earlier
    // physical slot. This is a fixture for slot reuse, not an ordinary save.
    g.npcs[lass].px = (7 * MT) as f32;
    g.npcs[lass].py = (4 * MT) as f32;
    g.reposition_object_coordinates(ObjectSlotOwner::Npc(lass), (7, 4));
    g.object_slots.swap(boy_slot, lass_slot);
    let mut input = InputState::new();
    input.press(GbButton::A);
    g.process_a_field_interaction(&input);
    assert_eq!(g.selected_object_slot, boy_slot);
    assert_eq!(g.vars.get("VAR_LAST_TALKED"), g.npcs[lass].local_id_num);
    assert_eq!(g.script_run.as_ref().map(|r| r.label.as_str()),
        Some("VermilionCity_House3_EventScript_Lass"));
}

#[test]
fn original_object_interaction_nurse_cannot_bypass_counter_active_or_height_gates() {
    for gate in ["counter", "active", "elevation"] {
        let mut g = game_on("Route4_PokemonCenter_1F", 7, 4);
        g.actor.set_facing(Direction::Up);
        let npc = g.npcs.iter().position(|n| n.is_nurse).unwrap();
        assert_eq!(g.npcs[npc].tile(), (7, 2));
        assert_eq!(g.map.behavior_at(7, 3), MB_COUNTER);
        match gate {
            "counter" => g.map.set_block(7, 3, g.map.block_at(7, 4)),
            "active" => g.npcs[npc].active = false,
            _ => g.npcs[npc].elevation.as_mut().unwrap().current = 4,
        }
        g.party[0].hp = 1;
        let mut input = InputState::new();
        input.press(GbButton::A);
        g.process_a_field_interaction(&input);
        assert!(g.script_run.is_none() && g.dialogue.is_none(), "{gate}");
        assert_eq!(g.party[0].hp, 1);
    }
}

#[test]
fn original_object_interaction_counter_fallthrough_keeps_the_facing_background_tile() {
    let mut sign = game_on("VermilionCity_House3", 6, 3).events.bg_events[0].clone();
    let mut g = game_on("PewterCity_Mart", 2, 5);
    g.actor.set_facing(Direction::Up);
    let clerk = g.npcs.iter().position(|n| n.script.ends_with("_Clerk")).unwrap();
    g.npcs[clerk].active = false;
    sign.x = 2;
    sign.y = 4;
    g.events.bg_events.push(sign);
    let mut input = InputState::new();
    input.press(GbButton::A);
    g.process_a_field_interaction(&input);
    let text = field082_finish(&mut g, "background at the counter, not behind it").join(" ");
    assert!(text.contains("Dear PIPPI,"), "{text}");
}

#[test]
fn celadon_store_tv_requires_the_original_facing_and_background_elevation() {
    for (y, direction, event_height, previous, accepted) in [
        (9, Direction::Up, 0, 3, true),
        (7, Direction::Down, 0, 3, false),
        (9, Direction::Up, 3, 3, true),
        (9, Direction::Up, 4, 3, false),
    ] {
        let mut g = game_on("CeladonCity_DepartmentStore_3F", 2, y);
        g.set_player_facing(direction);
        let event = g.events.bg_events.iter_mut().find(|e| (e.x, e.y) == (2, 8)).unwrap();
        event.elevation = event_height;
        g.player_elevation.as_mut().unwrap().previous = previous;
        press(&mut g, GbButton::A);
        if accepted {
            let text = field082_read_text(&mut g, "the department store game's TV screen");
            assert!(!text.is_empty());
            assert_eq!(g.native_field_message.debug()["source"], "CeladonCity_DepartmentStore_3F_Text_AnRPG");
        } else {
            assert!(g.script_run.is_none() && g.dialogue.is_none());
        }
    }
}
