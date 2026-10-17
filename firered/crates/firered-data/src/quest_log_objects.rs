//! QL_RecordObjects / QL_LoadObjects compressed object state. Live field
//! objects, sprite creation and the saved object-array copy belong to Game.

use crate::quest_log::{OBJECT_EVENT_BYTES, OBJECT_TEMPLATE_COUNT};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum ObjectFlag {
    Active = 1,
    TriggerGroundEffectsOnStop = 1 << 1,
    DisableCoveringGroundEffects = 1 << 2,
    LandingJump = 1 << 3,
    Frozen = 1 << 4,
    FacingDirectionLocked = 1 << 5,
    DisableAnim = 1 << 6,
    EnableAnim = 1 << 7,
    Inanimate = 1 << 8,
    Invisible = 1 << 9,
    OffScreen = 1 << 10,
    TrackedByCamera = 1 << 11,
    IsPlayer = 1 << 12,
    SpriteAnimPausedBackup = 1 << 13,
    SpriteAffineAnimPausedBackup = 1 << 14,
    DisableJumpLandingGroundEffect = 1 << 15,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ObjectState {
    pub flags: u16,
    pub fixed_priority: bool,
    pub facing_direction: u8,
    pub current_elevation: u8,
    pub previous_elevation: u8,
    pub graphics_id: u8,
    pub movement_type: u8,
    pub trainer_type: u8,
    pub local_id: u8,
    pub map_num: u8,
    pub map_group: u8,
    /// Live ObjectEvent currentCoords, including MAP_OFFSET, not template
    /// coordinates or interpolated sprite pixel positions.
    pub x: i16,
    pub y: i16,
    pub trainer_range_berry_tree_id: u8,
    pub previous_metatile_behavior: u8,
    pub direction_sequence_index: u8,
    /// Native playerCopyableMovement (not the sprite animation frame).
    pub anim_id: u8,
}
impl ObjectState {
    /// QL_RecordObjects reads every physical ObjectEvent, including inactive
    /// records. Native and Quest Log flag layouts differ; sprite image/action
    /// IDs and template coordinates are not substitutes for these fields.
    pub fn from_native(event: crate::object_events::ObjectEvent) -> Self {
        use crate::object_events::Flag;
        let mut flags = 0;
        for (native, saved) in [
            (Flag::Active, ObjectFlag::Active),
            (Flag::TriggerGroundEffectsOnStop, ObjectFlag::TriggerGroundEffectsOnStop),
            (Flag::DisableCoveringGroundEffects, ObjectFlag::DisableCoveringGroundEffects),
            (Flag::LandingJump, ObjectFlag::LandingJump),
            (Flag::Frozen, ObjectFlag::Frozen),
            (Flag::FacingDirectionLocked, ObjectFlag::FacingDirectionLocked),
            (Flag::DisableAnim, ObjectFlag::DisableAnim),
            (Flag::EnableAnim, ObjectFlag::EnableAnim),
            (Flag::Inanimate, ObjectFlag::Inanimate),
            (Flag::Invisible, ObjectFlag::Invisible),
            (Flag::OffScreen, ObjectFlag::OffScreen),
            (Flag::TrackedByCamera, ObjectFlag::TrackedByCamera),
            (Flag::IsPlayer, ObjectFlag::IsPlayer),
            (Flag::SpriteAnimPausedBackup, ObjectFlag::SpriteAnimPausedBackup),
            (Flag::SpriteAffineAnimPausedBackup, ObjectFlag::SpriteAffineAnimPausedBackup),
            (Flag::DisableJumpLandingGroundEffect, ObjectFlag::DisableJumpLandingGroundEffect),
        ] {
            if event.has_flag(native) { flags |= saved as u16; }
        }
        let (current_elevation, previous_elevation) = event.elevations();
        let (x, y) = event.current_coords();
        Self {
            flags,
            fixed_priority: event.has_flag(Flag::FixedPriority),
            facing_direction: event.directions().0,
            current_elevation, previous_elevation,
            graphics_id: event.graphics_id(), movement_type: event.movement_type(),
            trainer_type: event.trainer_type(), local_id: event.local_id(),
            map_num: event.map_num(), map_group: event.map_group(), x, y,
            trainer_range_berry_tree_id: event.trainer_range_berry_tree_id(),
            previous_metatile_behavior: event.previous_metatile_behavior(),
            direction_sequence_index: event.direction_sequence_index(),
            anim_id: event.player_copyable_movement(),
        }
    }
    pub fn flag(self, flag: ObjectFlag) -> bool {
        self.flags & flag as u16 != 0
    }
    pub fn set_flag(&mut self, flag: ObjectFlag, enabled: bool) {
        if enabled {
            self.flags |= flag as u16;
        } else {
            self.flags &= !(flag as u16);
        }
    }
}

/// Imported records retain the three unused bits and two alignment bytes.
/// Fresh captures follow ClearSavedScene and leave those bytes zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectRecord([u8; OBJECT_EVENT_BYTES]);
impl ObjectRecord {
    pub fn from_bytes(bytes: [u8; OBJECT_EVENT_BYTES]) -> Self {
        Self(bytes)
    }
    pub fn bytes(self) -> [u8; OBJECT_EVENT_BYTES] {
        self.0
    }
    pub fn capture(state: ObjectState) -> Self {
        let mut bytes = [0; OBJECT_EVENT_BYTES];
        bytes[..2].copy_from_slice(&state.flags.to_le_bytes());
        bytes[2] = u8::from(state.fixed_priority) | ((state.facing_direction & 15) << 1);
        bytes[3] = (state.current_elevation & 15) | ((state.previous_elevation & 15) << 4);
        bytes[4..10].copy_from_slice(&[
            state.graphics_id,
            state.movement_type,
            state.trainer_type,
            state.local_id,
            state.map_num,
            state.map_group,
        ]);
        bytes[10..12].copy_from_slice(&state.x.to_le_bytes());
        bytes[12..14].copy_from_slice(&state.y.to_le_bytes());
        bytes[14..18].copy_from_slice(&[
            state.trainer_range_berry_tree_id,
            state.previous_metatile_behavior,
            state.direction_sequence_index,
            state.anim_id,
        ]);
        Self(bytes)
    }
    pub fn state(self) -> ObjectState {
        let bytes = self.0;
        ObjectState {
            flags: u16::from_le_bytes([bytes[0], bytes[1]]),
            fixed_priority: bytes[2] & 1 != 0,
            facing_direction: (bytes[2] >> 1) & 15,
            current_elevation: bytes[3] & 15,
            previous_elevation: bytes[3] >> 4,
            graphics_id: bytes[4],
            movement_type: bytes[5],
            trainer_type: bytes[6],
            local_id: bytes[7],
            map_num: bytes[8],
            map_group: bytes[9],
            x: i16::from_le_bytes([bytes[10], bytes[11]]),
            y: i16::from_le_bytes([bytes[12], bytes[13]]),
            trainer_range_berry_tree_id: bytes[14],
            previous_metatile_behavior: bytes[15],
            direction_sequence_index: bytes[16],
            anim_id: bytes[17],
        }
    }
    /// Templates supply initialCoords and movement ranges that the compressed
    /// scene does not store. Call the grid reader with live padded coordinates.
    pub fn restore(
        self,
        templates: &[RestoreTemplate; OBJECT_TEMPLATE_COUNT],
        mut behavior_at: impl FnMut(i16, i16) -> u8,
    ) -> RestoredObject {
        let state = self.state();
        let mut initial = (0, 0);
        let mut range = (0, 0);
        // Native loops through all templates without breaking: last match wins.
        for template in templates {
            if template.local_id == state.local_id {
                initial = (template.x.wrapping_add(7), template.y.wrapping_add(7));
                range = (template.range_x & 15, template.range_y & 15);
            }
        }
        let current_metatile_behavior = behavior_at(state.x, state.y);
        let mut previous = (0, 0); // QL_LoadObjects clears gObjectEvents first.
        for (x, y) in [
            (state.x, state.y),
            (state.x.wrapping_sub(1), state.y),
            (state.x.wrapping_add(1), state.y),
            (state.x, state.y.wrapping_sub(1)),
            (state.x, state.y.wrapping_add(1)),
        ] {
            if behavior_at(x, y) == state.previous_metatile_behavior {
                previous = (x, y);
                break;
            }
        }
        RestoredObject {
            state,
            initial,
            range,
            previous,
            current_metatile_behavior,
        }
    }
}

/// Identity/range come from the map's full templates, while x/y should first
/// be restored from the scene's compressed ObjectTemplate coordinates.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RestoreTemplate {
    pub local_id: u8,
    pub x: i16,
    pub y: i16,
    pub range_x: u8,
    pub range_y: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RestoredObject {
    pub state: ObjectState,
    pub initial: (i16, i16),
    pub range: (u8, u8),
    pub previous: (i16, i16),
    pub current_metatile_behavior: u8,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quest_log::NativeScene;

    #[test]
    fn native_array_capture_matches_original_cpu_all_flag_bits_and_retired_slots() {
        use crate::object_events::{ObjectEvents, Flag};
        let fixture = include_bytes!("../../../docs/regression-quest-log-objects-rom/objects.bin");
        assert_eq!(fixture.len(), 35 * (576 + 320));
        for (case_id, case) in fixture.chunks_exact(896).enumerate() {
            let objects = ObjectEvents::from_bytes(&case[..576]).unwrap();
            let before = objects.bytes();
            let mut snapshot = NativeScene::from_bytes(&[0; crate::quest_log::SCENE_BYTES]).unwrap().snapshot();
            snapshot.start_type = 1;
            // Overwrite every slot, including inactive records.
            snapshot.objects = [[0xa5; 20]; 16];
            snapshot.flags = [0x5a; 288];
            snapshot.vars = [0x1357; 256];
            snapshot.capture_native_objects(&objects);
            let scene = NativeScene::capture(&snapshot);
            assert_eq!(scene.object_events(), &case[576..], "original CPU array {case_id}");
            assert_eq!(scene.flags(), &[0x5a; 288]);
            assert!(scene.vars().all(|v| v == 0x1357));
            assert_eq!(objects.bytes(), before, "capturing cannot mutate live native objects");
            for (slot, recorded) in scene.objects().enumerate() {
                assert_eq!(recorded.state().flag(ObjectFlag::Active),
                    objects.slots()[slot].has_flag(Flag::Active));
                assert_eq!(recorded.state().anim_id, objects.slots()[slot].player_copyable_movement());
            }
        }
    }

    #[test]
    fn object_records_capture_native_bitfields_and_signed_coordinates() {
        let state = ObjectState {
            flags: 0xffff,
            fixed_priority: true,
            facing_direction: 0xff,
            current_elevation: 0xfe,
            previous_elevation: 0xfd,
            graphics_id: 1,
            movement_type: 2,
            trainer_type: 3,
            local_id: 63,
            map_num: 4,
            map_group: 5,
            x: i16::MIN,
            y: i16::MAX,
            trainer_range_berry_tree_id: 6,
            previous_metatile_behavior: 7,
            direction_sequence_index: 8,
            anim_id: 9,
        };
        let record = ObjectRecord::capture(state);
        assert_eq!(
            record.bytes(),
            [255, 255, 31, 0xde, 1, 2, 3, 63, 4, 5, 0, 128, 255, 127, 6, 7, 8, 9, 0, 0]
        );
        let mut expected = state;
        expected.facing_direction = 15;
        expected.current_elevation = 14;
        expected.previous_elevation = 13;
        assert_eq!(record.state(), expected);
        let flags = [
            ObjectFlag::Active,
            ObjectFlag::TriggerGroundEffectsOnStop,
            ObjectFlag::DisableCoveringGroundEffects,
            ObjectFlag::LandingJump,
            ObjectFlag::Frozen,
            ObjectFlag::FacingDirectionLocked,
            ObjectFlag::DisableAnim,
            ObjectFlag::EnableAnim,
            ObjectFlag::Inanimate,
            ObjectFlag::Invisible,
            ObjectFlag::OffScreen,
            ObjectFlag::TrackedByCamera,
            ObjectFlag::IsPlayer,
            ObjectFlag::SpriteAnimPausedBackup,
            ObjectFlag::SpriteAffineAnimPausedBackup,
            ObjectFlag::DisableJumpLandingGroundEffect,
        ];
        for (i, flag) in flags.into_iter().enumerate() {
            let mut state = ObjectState::default();
            state.set_flag(flag, true);
            assert_eq!(ObjectRecord::capture(state).state().flags, 1 << i);
            assert!(state.flag(flag));
            state.set_flag(flag, false);
            assert_eq!(state.flags, 0);
        }
        let mut bytes = record.bytes();
        bytes[2] |= 0xe0;
        bytes[18] = 0xab;
        bytes[19] = 0xcd;
        let imported = ObjectRecord::from_bytes(bytes);
        assert_eq!(imported.bytes(), bytes);
        assert_eq!(imported.state(), expected);
        assert_eq!(ObjectRecord::capture(imported.state()), record);
    }

    #[test]
    fn retail_scene_objects_capture_all_slots_and_padded_live_coordinates() {
        let scene = NativeScene::from_bytes(include_bytes!(
            "../../../docs/regression-quest-log-rom/pallet_scene.bin"
        ))
        .unwrap();
        let objects: Vec<_> = scene.objects().collect();
        assert_eq!(objects.len(), 16);
        let player = objects[0].state();
        assert!(player.flag(ObjectFlag::Active));
        assert!(player.flag(ObjectFlag::TrackedByCamera));
        assert!(player.flag(ObjectFlag::IsPlayer));
        assert_eq!(
            (player.local_id, player.map_group, player.map_num),
            (255, 3, 0)
        );
        assert_eq!((player.x, player.y), (13, 14)); // scene player pos + MAP_OFFSET
        assert_eq!((player.facing_direction, player.movement_type), (1, 11));
        let npc = objects[1].state();
        assert!(npc.flag(ObjectFlag::Active));
        assert!(npc.flag(ObjectFlag::OffScreen));
        assert_eq!(
            (npc.local_id, npc.graphics_id, npc.movement_type),
            (1, 23, 7)
        );
        assert_eq!((npc.x, npc.y), (12, 22));
        assert_eq!((npc.current_elevation, npc.previous_elevation), (3, 3));
        for object in &objects[2..] {
            let state = object.state();
            assert!(!state.flag(ObjectFlag::Active));
            assert_eq!(state.local_id, 255);
            assert_eq!(state.map_num, 255);
        }
        let states = std::array::from_fn(|i| objects[i].state());
        let mut snapshot = scene.snapshot();
        snapshot.capture_objects(&states);
        assert_eq!(
            &NativeScene::capture(&snapshot).bytes()[8..0x148],
            scene.object_events()
        );
    }

    #[test]
    fn restore_uses_last_matching_template_and_native_neighbor_priority() {
        let state = ObjectState {
            local_id: 63,
            x: 20,
            y: 30,
            previous_metatile_behavior: 9,
            ..Default::default()
        };
        let record = ObjectRecord::capture(state);
        let mut templates = [RestoreTemplate::default(); 64];
        templates[0] = RestoreTemplate {
            local_id: 63,
            x: 2,
            y: 3,
            range_x: 4,
            range_y: 5,
        };
        templates[63] = RestoreTemplate {
            local_id: 63,
            x: -7,
            y: 255,
            range_x: 0xff,
            range_y: 2,
        };
        let mut visited = Vec::new();
        let restored = record.restore(&templates, |x, y| {
            visited.push((x, y));
            if (x, y) == (20, 30) {
                1
            } else {
                9
            }
        });
        assert_eq!(restored.initial, (0, 262));
        assert_eq!(restored.range, (15, 2));
        assert_eq!(restored.previous, (19, 30));
        assert_eq!(restored.current_metatile_behavior, 1);
        assert_eq!(visited, [(20, 30), (20, 30), (19, 30)]);
        for previous in [(20, 30), (19, 30), (21, 30), (20, 29), (20, 31)] {
            let restored =
                record.restore(&templates, |x, y| if (x, y) == previous { 9 } else { 1 });
            assert_eq!(restored.previous, previous);
        }
        let mut no_template = state;
        no_template.local_id = 255;
        let restored = ObjectRecord::capture(no_template).restore(&templates, |_, _| 1);
        assert_eq!(restored.initial, (0, 0));
        assert_eq!(restored.range, (0, 0));
        assert_eq!(restored.previous, (0, 0));
        assert_eq!(restored.state, no_template);
    }

    #[test]
    fn restore_wraps_signed_grid_coordinates_like_native_s16_arguments() {
        let state = ObjectState {
            local_id: 255,
            x: i16::MIN,
            y: i16::MAX,
            previous_metatile_behavior: 9,
            ..Default::default()
        };
        let restored =
            ObjectRecord::capture(state).restore(&[RestoreTemplate::default(); 64], |x, y| {
                if (x, y) == (i16::MAX, i16::MAX) {
                    9
                } else {
                    1
                }
            });
        assert_eq!(restored.previous, (i16::MAX, i16::MAX));
    }
}
