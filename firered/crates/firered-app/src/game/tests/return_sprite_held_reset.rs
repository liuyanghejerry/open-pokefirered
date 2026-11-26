use super::*;

fn fixture() -> (FireRedGame, Vec<ObjectSlotOwner>) {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    g.script_run = None;
    g.dialogue = None;
    g.script_lock = true;
    g.script_lock_all = true;
    let npc = g.npcs.iter().position(|n| n.active).unwrap();
    g.spawn_camera_object();
    let camera = g.camera_event.unwrap();
    let owners = vec![ObjectSlotOwner::Player, ObjectSlotOwner::Npc(npc), ObjectSlotOwner::Camera(camera)];
    for &owner in &owners {
        let slot = g.object_slot_for(owner).unwrap();
        assert!(!g.native_set_held_action(slot, firered_data::movement_native::Action::from_id(0).unwrap()));
        assert_eq!(g.object_held[slot], Some(HeldMovement::Running));
        assert!(g.native_held_actions[slot].is_some());
    }
    (g, owners)
}

#[test]
fn returning_sprites_clear_running_and_finished_canonical_held_actions() {
    for finished in [false, true] {
        let (mut g, owners) = fixture();
        if finished {
            for _ in 0..8 {
                if owners.iter().all(|&owner| g.held_state(owner) == Some(HeldMovement::Finished)) { break; }
                g.update(&InputState::new());
            }
            for &owner in &owners { assert_eq!(g.held_state(owner), Some(HeldMovement::Finished)); }
        }
        let epoch = g.object_pool_epoch;
        let generations = g.object_slot_generation;
        let rng = (g.rng.state(), g.rng.calls());
        g.rebuild_field_sprites();
        for &owner in &owners {
            let slot = g.object_slot_for(owner).unwrap();
            assert!(g.object_sprite_id(owner).is_some());
            assert_eq!(g.object_held[slot], None);
            assert!(g.native_held_actions[slot].is_none(),
                "successful original SpawnObjectEventOnReturnToField must clear the real action: {owner:?}, finished={finished}");
        }
        assert_eq!(g.object_pool_epoch, epoch, "same-map sprite reload retains ObjectEvent identity");
        assert_eq!(g.object_slot_generation, generations);
        assert_eq!((g.rng.state(), g.rng.calls()), rng, "sprite reload does not execute NPC AI");
        let snapshot = g.native_player_action_snapshot().unwrap();
        assert!(!snapshot.held_active && !snapshot.held_finished);
        assert_eq!(snapshot.action, 255);
        g.update(&InputState::new());
        for &owner in &owners {
            let slot = g.object_slot_for(owner).unwrap();
            assert!(g.native_held_actions[slot].is_none(), "old executor must not reappear after a real update");
        }
        assert_eq!(g.native_script.error, None);
    }
}

#[test]
fn failed_return_sprite_allocation_does_not_clear_the_retained_held_action() {
    let (mut g, owners) = fixture();
    let ObjectSlotOwner::Npc(npc) = owners[1] else { unreachable!() };
    let slot = g.object_slot_for(owners[1]).unwrap();
    g.clear_object_held_slot(slot);
    let walk = firered_data::movement_native::Action::from_instruction(
        firered_data::movement::Instruction::Walk {
            dir: firered_data::movement::Dir::Right,
            speed: firered_data::movement::Speed::Slow,
        }).unwrap();
    assert!(!g.native_set_held_action(slot, walk));
    let origin = (g.npcs[npc].px, g.npcs[npc].py);
    g.update(&InputState::new());
    let n = &g.npcs[npc];
    assert!(n.script_step, "the actual native held action must own an unfinished step");
    assert_ne!((n.px, n.py), origin, "the real Sprite callback must have advanced pixels");
    assert_eq!(g.object_held[slot], Some(HeldMovement::Running));
    let before_motion = (n.px, n.py, n.walking_to, n.slow_walk_elapsed,
        n.wander_needs_dock, n.walk_in_place, n.script_step, n.jump_z,
        n.cooldown, n.first_dock_pending, n.route_idx, n.walk_parity);
    let before_animation = (n.animation, n.animation_advanced,
        n.movement_animation_initialized, n.animation_pause_before_freeze,
        n.animation_error, n.frozen_frame, n.sprite_x2);
    let before_ids = g.object_sprite_ids;
    let before_arrow = g.warp_arrow_sprite;
    let before_held = g.object_held;
    let before_records = std::array::from_fn::<_,16,_>(|i| g.native_held_actions[i].is_some());
    let before_identity = (g.object_pool_epoch, g.object_slot_generation);
    let before_rng = (g.rng.state(), g.rng.calls());
    // Controlled full resource pool, using the real allocator. The original
    // CreateSprite==64 branch skips ALL Sprite/ObjectEvent success writes.
    // This is not a claim of complete dummy-Sprite or native RAM equivalence.
    while g.allocate_field_sprite(FieldSpriteOwner::CameraHelper, false).is_some() {}
    assert_eq!(g.field_sprite_slots.iter().filter(|slot| slot.is_some()).count(), 64);
    g.recreate_field_object_sprites();
    let n = &g.npcs[npc];
    let after_motion = (n.px, n.py, n.walking_to, n.slow_walk_elapsed,
        n.wander_needs_dock, n.walk_in_place, n.script_step, n.jump_z,
        n.cooldown, n.first_dock_pending, n.route_idx, n.walk_parity);
    let after_animation = (n.animation, n.animation_advanced,
        n.movement_animation_initialized, n.animation_pause_before_freeze,
        n.animation_error, n.frozen_frame, n.sprite_x2);
    assert_eq!((g.object_sprite_ids, after_motion, after_animation),
        (before_ids, before_motion, before_animation),
        "failed original CreateSprite retains old SpriteId and the moving NPC's pixels/animation");
    assert_eq!(g.warp_arrow_sprite, before_arrow,
        "a failed player CreateSprite never attempts CreateWarpArrowSprite");
    assert_eq!(g.object_held, before_held);
    assert_eq!(std::array::from_fn::<_,16,_>(|i| g.native_held_actions[i].is_some()), before_records);
    assert_eq!((g.object_pool_epoch, g.object_slot_generation), before_identity);
    assert_eq!((g.rng.state(), g.rng.calls()), before_rng);
    for owner in owners {
        let slot = g.object_slot_for(owner).unwrap();
        assert_eq!(g.object_sprite_id(owner), before_ids[slot]);
    }
}

#[test]
fn return_sprite_reset_preserves_script_wait_and_movement_program_pointers() {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    g.script_run = None;
    g.dialogue = None;
    g.script_lock = true;
    g.script_lock_all = true;
    let movement = MovementTask::new(None, vec![firered_data::movement::Instruction::Delay(16)]);
    assert!(!g.native_start_typed_movement(movement).unwrap());
    g.tick_native_field_tasks();
    assert!(g.native_held_actions.iter().any(Option::is_some));
    let pointers = g.native_movement_programs.pointers;
    assert!(pointers.iter().any(Option::is_some));
    g.native_script_stop();
    let status = g.native_script.status;
    let mode = g.native_script.primary.mode;
    // ResumeMap's actual ResetTasks precedes SpawnObjectEventsOnReturnToField.
    g.native_field_tasks.reset();
    g.rebuild_field_sprites();
    assert_eq!(g.native_movement_programs.pointers, pointers,
        "held-action reset is not a reset of persistent ScriptMovement EWRAM pointers");
    assert_eq!(g.native_script.status, status, "sprite recreation never enables a waiting script");
    assert_eq!(g.native_script.primary.mode, mode);
    assert!(g.script_lock && g.script_lock_all, "only the actual field callback may unlock");
    assert!(g.native_held_actions.iter().all(Option::is_none));
    assert_eq!(g.native_field_tasks.total_active_count(), 0);
}
