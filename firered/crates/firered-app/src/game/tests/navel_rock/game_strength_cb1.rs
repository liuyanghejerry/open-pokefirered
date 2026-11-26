// Actual Game input/update/draw coverage for the migrated Strength input/task
// boundary. Expected CBs come from independently executed original C, including
// Task_BumpBoulder + original task scheduler + original Slower pixel actions.
// This does not claim every field/NPC/ScriptMovement task shares that scheduler.
use super::*;

fn fixture() -> FireRedGame {
    let mut g = game_on("VictoryRoad_3F", 34, 18);
    g.set_flag("FLAG_SYS_USE_STRENGTH");
    g.actor.set_facing(Direction::Left);
    g
}
fn key(g: &mut FireRedGame, buttons: &[GbButton]) {
    let mut input = InputState::new();
    input.begin_frame();
    for button in buttons { input.press(*button); }
    g.update(&input);
}
fn original_cb(key: &str, leaf: Option<&str>) -> u32 {
    let result: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../assets/recreation-navel-rock/oracle/movement-task-order-original-001/attempt-002/result.json"
    ))).unwrap();
    let v = &result["summary"]["strength_CB1_original"][key];
    leaf.map_or_else(|| v.as_u64().unwrap(), |leaf| v[leaf].as_u64().unwrap()) as u32
}

#[test]
fn strength_cb1_original_first_pixel_finish_unlock_and_next_input() {
    let mut g = fixture();
    let index = g.npcs.iter().position(|n| n.active && n.sprite_name == "pushable_boulder"
        && n.tile() == (33, 18)).unwrap();
    let original_pixel_cb = original_cb("first_pixel", Some("frame"));
    let original_end_cb = original_cb("sprite_finished", Some("frame"));
    let original_unlock_cb = original_cb("unlock_after_start", Some("frame"));
    let original_pad_cb = original_cb("next_CB1_after_unlock", None);
    let (mut first_pixel, mut last_active, mut unlock, mut next_input) = (0, 0, 0, 0);
    for frame in 1..=original_pad_cb {
        key(&mut g, &[if frame < 4 { GbButton::Left } else { GbButton::Up }]);
        if first_pixel == 0 && g.npcs[index].px != 33.0 * MT as f32 { first_pixel = frame; }
        if g.boulder_push.is_some() { last_active = frame; } else if unlock == 0 { unlock = frame; }
        if next_input == 0 && g.actor.facing() == Direction::Up { next_input = frame; }
        if frame == 1 {
            assert!(g.boulder_push.as_ref().unwrap().started, "same CB1 Init -> task255 Dust");
            assert_eq!(g.npcs[index].px, 33.0 * MT as f32 - 1.0,
                "Slower's tDelay0 moves its first pixel in this callback's sprite pass");
            assert!(native_player_in_place(&g).is_some());
            assert_eq!(g.sfx.fired_on(g.sfx.frame()).iter().filter(|e|
                e.id == firered_data::sfx::SE_M_STRENGTH && e.source == crate::sfx::SfxSource::PlaySe).count(), 1);
            let before = (g.npcs[index].px, native_player_in_place(&g), g.sfx.frame(), native_held_timer(&g,ObjectSlotOwner::Npc(index)));
            let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::BLACK);
            g.draw(&mut fb); g.draw(&mut fb);
            assert_eq!((g.npcs[index].px, native_player_in_place(&g), g.sfx.frame(), native_held_timer(&g,ObjectSlotOwner::Npc(index))), before,
                "draw cannot advance a task, held movement or in-place counter");
        }
        if frame <= original_end_cb {
            assert!(g.boulder_push.is_some(), "Finish has not read this callback's sprite result");
            assert!(g.boulder_moves.is_empty(), "persist only at original DoBoulderFinish");
        }
        if frame == original_end_cb {
            assert_eq!(g.npcs[index].px, 32.0 * MT as f32);
            assert!((g.held_state(ObjectSlotOwner::Npc(index))==Some(HeldMovement::Finished)&&g.held_state(ObjectSlotOwner::Player)==Some(HeldMovement::Finished)), "sprite31 has completed the held step");
            assert_eq!(g.actor.facing(), Direction::Left);
        }
        if frame == original_pad_cb {
            assert!(g.actor.is_moving(), "MOVING survives the push: the next direction starts walking");
            assert_eq!(g.turn_beat, 0, "DoBoulderFinish does not add a second turn-in-place");
        }
        if frame == original_unlock_cb {
            assert!(g.boulder_push.is_none());
            assert_eq!(g.actor.facing(), Direction::Left, "CB1 read locked pad before tasks unlock");
            assert!(g.boulder_moves.iter().any(|p| (p.x, p.y, p.nx, p.ny) == (33,18,32,18)));
        }
    }
    assert_eq!((first_pixel, last_active, unlock, next_input),
        (original_pixel_cb, original_end_cb, original_unlock_cb, original_pad_cb));
}

#[test]
fn strength_cb1_original_stopped_turn_must_finish_before_collision() {
    let mut g = fixture();
    g.actor.set_facing(Direction::Right); // initial fixture only
    for _ in 0..TURN_BEAT_FRAMES {
        key(&mut g, &[GbButton::Left]);
        assert!(g.boulder_push.is_none(), "TURN_DIRECTION is not MOVING collision");
    }
    key(&mut g, &[GbButton::Left]);
    assert!(g.boulder_push.as_ref().is_some_and(|p| p.started));
}

#[test]
fn strength_cb1_original_modal_interaction_and_elevation_gates() {
    let mut dialogue = fixture();
    dialogue.dialogue = Some(Dialogue::new("A modal field message."));
    key(&mut dialogue, &[GbButton::Left]);
    assert!(dialogue.boulder_push.is_none());
    let mut menu = fixture();
    menu.menu = Some(menu.new_start_menu());
    key(&mut menu, &[GbButton::Left]);
    assert!(menu.boulder_push.is_none());
    let mut interaction = fixture();
    key(&mut interaction, &[GbButton::A, GbButton::Left]);
    assert!(interaction.boulder_push.is_none(), "ProcessPlayerFieldInput precedes player_step");
    let mut start = fixture();
    key(&mut start, &[GbButton::Start, GbButton::Left]);
    assert!(start.boulder_push.is_none());
    assert!(start.menu.is_some());
    let mut height = fixture();
    height.player_elevation.as_mut().unwrap().current = 2; // initial cached native elevation
    key(&mut height, &[GbButton::Left]);
    assert!(height.boulder_push.is_none(), "native terrain/elevation gate precedes object collision");
}

#[test]
fn strength_cb1_original_finish_only_waits_for_its_two_object_owners() {
    use firered_data::movement::Instruction;
    let mut g = fixture();
    let boulder = g.npcs.iter().position(|n| n.active && n.sprite_name == "pushable_boulder"
        && n.tile() == (33, 18)).unwrap();
    let other = g.npcs.iter().enumerate().find(|(i,n)| *i != boulder && n.active)
        .map(|(i,_)|i).expect("an unrelated active event");
    // Controlled entry/fixtures before the first update. This case proves the
    // real task/update owner filter, not CB1 admission with a preexisting NPC task.
    assert!(g.try_push_boulder(Direction::Left));
    g.movements.push(MovementTask::new(Some(other), vec![Instruction::Delay(60), Instruction::StepEnd]));
    let unlock = original_cb("unlock_after_start", Some("frame"));
    for _ in 0..unlock { key(&mut g, &[]); }
    assert!(g.boulder_push.is_none(), "an unrelated NPC cannot extend DoBoulderFinish");
    assert!(g.movements.iter().any(|t| t.target == Some(other)));
    assert_eq!(g.held_state(ObjectSlotOwner::Npc(boulder)), None, "Finish clears this held action");
    assert_eq!(g.held_state(ObjectSlotOwner::Player), None);
}

#[test]
fn strength_cb1_original_bike_collision_preserves_push_and_turn_priority() {
    let mut same = fixture();
    same.bike_riding = true; // valid Victory Road cycling fixture before first update
    key(&mut same, &[GbButton::Left]);
    assert!(same.boulder_push.as_ref().is_some_and(|p|p.started),
        "bike.c GetBikeCollision retains COLLISION_PUSHED_BOULDER");
    let boulder = same.boulder_push.as_ref().unwrap().npc;
    assert_eq!(same.npcs[boulder].px, 33.0 * MT as f32 - 1.0);
    let mut turn = fixture();
    turn.bike_riding = true;
    turn.actor.set_facing(Direction::Right);
    key(&mut turn, &[GbButton::Left]);
    assert!(turn.boulder_push.is_none(), "bike turn transition precedes collision");
    assert_eq!(turn.actor.facing(), Direction::Left);
    assert!(matches!(turn.bike_state, BikeState::Turning(_)));
}
