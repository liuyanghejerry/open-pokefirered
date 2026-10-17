//! Logical field-object persistence for the current port runtime.
//! Native SaveObjectEvents copies 16 full 36-byte records. This bridge stores
//! the fields currently represented by Npc; it is not a native save-block dump.
//! Sprite interpolation, held actions and AI delay live in rebuilt sprite/task
//! state and must not be resumed by Continue's SpawnObjectEventsOnReturnToField.

use serde::{Deserialize, Serialize};

fn is_false(value: &bool) -> bool { !*value }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldObjectSnapshot {
    #[serde(default)]
    pub object_slot: Option<u8>,
    pub map: String,
    pub local_id: u16,
    pub sprite_name: String,
    /// Live ObjectEvent.graphicsId after initial dynamic resolution, before
    /// GetObjectEventGraphicsInfo resolves it when creating a sprite.
    /// Legacy logical saves cannot recover this ID from a rendered sheet name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub graphics_id: Option<u8>,
    /// Native elevation cache and previous coordinate. Unknown in legacy saves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elevation: Option<FieldElevationSnapshot>,
    pub movement_type: String,
    pub initial: (i32, i32),
    pub current: (i32, i32),
    pub range: (i32, i32),
    pub facing: u8,
    #[serde(default, skip_serializing_if = "is_false")]
    pub facing_locked: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inanimate: Option<bool>,
    pub original_direction: u8,
    pub invisible: bool,
    /// Visual visibility separated from legacy port hidden/interaction state.
    /// Missing in older saves; derive the initial value from movement type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sprite_invisible: Option<bool>,
    pub trainer_type: String,
    pub trainer_range: u8,
    pub direction_sequence_index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldElevationSnapshot {
    pub current: u8,
    pub previous: u8,
    pub previous_coords: (i32, i32),
    #[serde(default)]
    pub fixed_priority: bool,
    /// Cached ObjectEvent metatile behaviors; unknown in legacy logical saves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub behaviors: Option<FieldBehaviorSnapshot>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldBehaviorSnapshot {
    pub current: u8,
    pub previous: u8,
}

impl FieldElevationSnapshot {
    pub fn from_template(elevation: u8, position: (i32, i32)) -> Self {
        // Native assignment to four-bit fields truncates template elevation.
        Self {
            current: elevation & 15,
            previous: elevation & 15,
            previous_coords: position,
            fixed_priority: false,
            behaviors: None,
        }
    }

    pub fn valid(&self) -> bool {
        self.current <= 15 && self.previous <= 15
    }

    pub fn update(&mut self, current_tile: u8, previous_tile: u8) {
        let mut event = crate::object_events::ObjectEvent::default();
        event
            .set_elevations(self.current, self.previous)
            .expect("valid elevation cache");
        event.set_flag(
            crate::object_events::Flag::FixedPriority,
            self.fixed_priority,
        );
        event.update_elevation_and_priority(current_tile, previous_tile);
        (self.current, self.previous) = event.elevations();
    }

    /// DoGroundEffects refreshes behavior even when FixedPriority suppresses
    /// UpdateObjectEventElevationAndPriority. Native fields truncate to u8.
    pub fn update_behaviors(&mut self, current:u16, previous:u16) {
        self.behaviors=Some(FieldBehaviorSnapshot {current:current as u8,previous:previous as u8});
    }

    pub fn mismatches_tile(&self, tile: u8) -> bool {
        let mut event = crate::object_events::ObjectEvent::default();
        event
            .set_elevations(self.current, self.previous)
            .expect("valid elevation cache");
        event.elevation_mismatches_tile(tile)
    }
}

/// Logical state for the non-header objects represented by the runtime.
/// This complements NPC snapshots; it is not a full native byte array.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuxiliaryObjectSnapshot {
    pub player_invisible: bool,
    /// Saved ObjectEvent.graphicsId, rather than a serialized Sprite clock.
    /// ReturnToField derives avatar gender/state and creates a fresh face anim.
    /// Older port saves omitted it and keep their legacy tile-based fallback.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub player_graphics_id: Option<u8>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub player_facing_locked: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub player_inanimate: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub player_movement_direction: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub player_elevation: Option<FieldElevationSnapshot>,
    pub camera: Option<CameraObjectSnapshot>,
    /// Other active map-local camera events. Absent in legacy single-camera saves.
    #[serde(default)]
    pub additional_cameras: Vec<CameraObjectSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CameraObjectSnapshot {
    pub object_slot: u8,
    pub map: String,
    pub initial: (i32, i32),
    pub current: (i32, i32),
    /// Same zero-based direction representation as FieldObjectSnapshot.
    pub facing: u8,
    #[serde(default, skip_serializing_if = "is_false")]
    pub facing_locked: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inanimate: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elevation: Option<FieldElevationSnapshot>,
}

#[cfg(test)]
mod ground_behavior_tests {
    use super::*;
    #[test]
    fn behaviors_are_independent_of_fixed_elevation_and_unknown_in_legacy_saves() {
        let mut e:FieldElevationSnapshot=serde_json::from_str(r#"{"current":3,"previous":4,"previous_coords":[5,6],"fixed_priority":true}"#).unwrap();
        assert!(e.behaviors.is_none());
        e.update(0,15);e.update_behaviors(0x1ff,0x102);
        assert_eq!((e.current,e.previous),(3,4),"fixed priority suppresses elevation only");
        assert_eq!(e.behaviors,Some(FieldBehaviorSnapshot {current:255,previous:2}));
        assert_eq!(serde_json::from_str::<FieldElevationSnapshot>(&serde_json::to_string(&e).unwrap()).unwrap(),e);
    }
}
