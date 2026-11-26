//! Actual Continue owner checks against the verbatim original transition chain.
use super::*;

fn seed() -> SaveState {
    SaveState::from_json(include_str!("../../../../../../assets/recreation-storage-items/runtime/native-002/workflow/actual-start-save.json")).unwrap()
}

fn continued(save: &SaveState, old_paused: bool) -> FireRedGame {
    let mut game = FireRedGame::new(&save.map).unwrap();
    // A newly allocated return Sprite discards any prior visual state. Never
    // deserialize a Sprite clock to make a screenshot happen to look correct.
    game.player_animation.number = 19;
    game.player_animation.command = 5;
    game.player_animation.delay = 11;
    game.player_animation.image = 8;
    game.player_animation.paused = old_paused;
    game.load_save(save);
    game
}

#[test]
fn field_return_continue_matches_original_complete_avatar_turn_seek_chain() {
    let base = seed();
    let mut game: Option<FireRedGame> = None;
    let mut last_case = usize::MAX;
    let mut last_tick = 0;
    let mut rows = 0;
    for line in include_str!("../../../../../../assets/recreation-storage-roundtrip/oracle/field-return-004/trace.csv").lines().skip(1) {
        let v: Vec<usize> = line.split(',').map(|s| s.parse().unwrap()).collect();
        if v[0] != last_case {
            let mut saved = base.clone();
            saved.player_female = v[1] >= 7;
            saved.facing = v[2] as u8;
            let aux = saved.auxiliary_objects.as_mut().unwrap();
            aux.player_graphics_id = Some(v[1] as u8);
            aux.player_movement_direction = Some(v[3] as u8);
            aux.player_facing_locked = v[4] != 0;
            // Original ObjectEventSetGraphicsId restores the graphics default.
            aux.player_inanimate = Some(true);
            let saved = SaveState::from_json(&saved.to_json()).unwrap();
            let actual = continued(&saved, v[5] != 0);
            assert_eq!(actual.party, saved.party, "party {line}");
            assert_eq!(actual.bag, saved.bag, "bag {line}");
            assert_eq!(actual.pc_boxes, saved.pc_boxes, "storage {line}");
            assert_eq!(actual.actor.tile(), (saved.x, saved.y), "coords {line}");
            assert_eq!((&actual.player_name, actual.trainer_id), (&saved.player_name, saved.trainer_id));
            game = Some(actual);
            last_case = v[0];
            last_tick = 0;
        }
        let g = game.as_mut().unwrap();
        while last_tick < v[6] { g.advance_player_animation(); last_tick += 1; }
        let a = g.player_animation;
        assert_eq!(g.player_female, v[7] != 0, "avatar gender {line}");
        assert_eq!(usize::from(g.player_graphics_id()), v[8], "graphics {line}");
        assert_eq!(g.bike_riding, v[9] & 2 != 0, "bike {line}");
        assert_eq!(g.surfing, v[9] & 8 != 0, "surf {line}");
        assert_eq!(g.player_riding, g.surfing);
        assert_eq!(usize::from(FireRedGame::saved_direction(g.actor.facing())), v[10], "facing {line}");
        assert_eq!(usize::from(FireRedGame::saved_direction(g.actor.movement_direction())), v[11], "movement {line}");
        assert_eq!([usize::from(a.number), usize::from(a.command), usize::from(a.delay), usize::from(a.loop_counter),
            usize::from(a.beginning), usize::from(a.ended), usize::from(a.paused), usize::from(a.image),
            usize::from(a.h_flip), usize::from(a.v_flip)], v[12..22], "fresh Sprite at tick{}: {line}",v[6]);
        assert!(!g.player_inanimate);
        assert!(g.player_animation_error.is_none(), "{line}");
        assert_eq!(g.surf_blob.is_some(), g.surfing, "source surf effect {line}");
        assert_eq!(g.to_save().auxiliary_objects.as_ref().unwrap().player_graphics_id, Some(v[8] as u8));
        rows += 1;
    }
    assert_eq!(last_case + 1, 384);
    assert_eq!(rows, 1152);
}

#[test]
fn field_return_legal_land_and_water_avatar_json_roundtrips_without_idle_reorientation() {
    for female in [false, true] {
        for state in 0..3 {
            for dir in [Direction::Down, Direction::Up, Direction::Left, Direction::Right] {
                let map = if state == 2 { "Route21_North" } else { "Route1" };
                let mut source = FireRedGame::new(map).unwrap();
                source.player_female = female;
                let tile = if state == 2 {
                    (0..source.map.map_height() as i32).flat_map(|y|
                        (0..source.map.map_width() as i32).map(move |x| (x, y)))
                        .find(|&(x, y)| firered_data::battle_bg::is_surfable(source.map.behavior_at(x, y))).unwrap()
                } else { (12, 6) };
                // Enter normally so the viewport and physical ObjectEvent
                // coordinate bank describe the same saved map position.
                source.enter_map(map, tile.0, tile.1);
                source.got_bike = state == 1;
                source.bike_riding = state == 1;
                source.surfing = state == 2;
                source.player_riding = state == 2;
                source.actor.set_facing(dir);
                let saved = SaveState::from_json(&source.to_save().to_json()).unwrap();
                let mut game = continued(&saved, true);
                assert_eq!((game.player_female, game.bike_riding, game.surfing), (female, state == 1, state == 2));
                let expected_frame = match dir { Direction::Down => (0, false), Direction::Up => (1, false),
                    Direction::Left => (2, false), Direction::Right => (2, true) };
                assert_eq!(game.player_frame(), expected_frame, "immediate {map}/{female}/{state}/{dir:?}");
                for _ in 0..8 { game.update(&InputState::default()); }
                assert_eq!(game.player_frame(), expected_frame, "idle {map}/{female}/{state}/{dir:?}");
                assert_eq!((game.player_female, game.bike_riding, game.surfing), (female, state == 1, state == 2));
                let again = game.to_save();
                assert_eq!((again.map.as_str(), again.x, again.y, again.facing), (map, tile.0, tile.1, FireRedGame::saved_direction(dir)));
                assert_eq!(again.auxiliary_objects.as_ref().unwrap().player_graphics_id,
                    saved.auxiliary_objects.as_ref().unwrap().player_graphics_id);
                assert_eq!((again.party, again.bag, again.pc_boxes), (saved.party, saved.bag, saved.pc_boxes));
            }
        }
    }
}

#[test]
fn field_return_legacy_save_keeps_identity_and_initial_up_picture_without_correcting_input() {
    for female in [false, true] {
        let mut value = serde_json::to_value(seed()).unwrap();
        value["player_female"] = serde_json::json!(female);
        value["facing"] = serde_json::json!(1);
        value["auxiliary_objects"]["player_movement_direction"] = serde_json::json!(1);
        value["auxiliary_objects"]["player_facing_locked"] = serde_json::json!(false);
        value["auxiliary_objects"].as_object_mut().unwrap().remove("player_graphics_id");
        let save = SaveState::from_json(&serde_json::to_string(&value).unwrap()).unwrap();
        assert!(save.auxiliary_objects.as_ref().unwrap().player_graphics_id.is_none());
        let game = continued(&save, true);
        assert_eq!(game.player_female, female);
        assert_eq!(game.actor.facing(), Direction::Up);
        assert_eq!(game.player_frame(), (1, false));
        assert_eq!((game.player_animation.command, game.player_animation.delay, game.player_animation.beginning), (0, 16, false));
    }
}

#[test]
fn field_return_unsupported_port_graphics_falls_back_on_foot_without_changing_trainer_identity() {
    for female in [false, true] {
        for unsupported in [3u8, 4, 5, 6, 10, 11, 12, 13, 239, 240, 255] {
            let mut saved = seed();
            saved.player_female = female;
            saved.facing = 3;
            let aux = saved.auxiliary_objects.as_mut().unwrap();
            aux.player_graphics_id = Some(unsupported);
            aux.player_facing_locked = false;
            aux.player_movement_direction = Some(3);
            let game = continued(&saved, false);
            assert_eq!(game.player_female, female, "unsupported {unsupported}");
            assert!(!game.bike_riding && !game.surfing && !game.player_riding);
            assert_eq!(game.player_frame(), (2, true));
            assert_eq!(game.player_graphics_id(), if female { 7 } else { 0 });
            assert_eq!((&game.player_name, game.trainer_id), (&saved.player_name, saved.trainer_id));
        }
    }
}

#[test]
fn field_return_legacy_logical_object_replaces_the_previous_live_facing_lock() {
    let mut saved = seed();
    saved.facing = 1;
    saved.auxiliary_objects = None;
    let mut game = FireRedGame::new(&saved.map).unwrap();
    game.actor.set_facing(Direction::Left);
    game.actor.set_facing_locked(true);
    game.player_facing_locked = true;
    game.load_save(&saved);
    assert!(!game.player_facing_locked);
    assert_eq!(game.actor.facing(), Direction::Up);
    assert_eq!(game.actor.movement_direction(), Direction::Up);
    assert_eq!(game.player_frame(), (1, false));
}
