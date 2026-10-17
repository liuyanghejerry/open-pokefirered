//! Full native ObjectEvent array: 16 records of 0x24 bytes, copied verbatim
//! by SaveObjectEvents/LoadObjectEvents to SaveBlock1+0x6A0. This is distinct
//! from the active-NPC logical bridge and Quest Log's compressed records.
//! Coordinates include the native MAP_OFFSET (7); do not subtract it here.

pub const EVENT_SIZE: usize = 0x24;
pub const EVENT_COUNT: usize = 16;
pub const BLOCK_SIZE: usize = EVENT_SIZE * EVENT_COUNT;
pub const SAVE_BLOCK_OFFSET: usize = 0x6A0;

/// Native bit positions from include/global.fieldmap.h, not Quest Log bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Flag {
    Active = 0,
    SingleMovementActive = 1,
    TriggerGroundEffectsOnMove = 2,
    TriggerGroundEffectsOnStop = 3,
    DisableCoveringGroundEffects = 4,
    LandingJump = 5,
    HeldMovementActive = 6,
    HeldMovementFinished = 7,
    Frozen = 8,
    FacingDirectionLocked = 9,
    DisableAnim = 10,
    EnableAnim = 11,
    Inanimate = 12,
    Invisible = 13,
    OffScreen = 14,
    TrackedByCamera = 15,
    IsPlayer = 16,
    HasReflection = 17,
    InShortGrass = 18,
    InShallowFlowingWater = 19,
    InSandPile = 20,
    InHotSprings = 21,
    HasShadow = 22,
    SpriteAnimPausedBackup = 23,
    SpriteAffineAnimPausedBackup = 24,
    DisableJumpLandingGroundEffect = 25,
    FixedPriority = 26,
    HideReflection = 27,
}

/// Sprite's two independent pause bits. ObjectEvent keeps copies after
/// unfreezing; the live Sprite is separate state and is recreated on Continue.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AnimationPause {
    pub anim: bool,
    pub affine: bool,
}

/// Raw storage retains inactive slots, bits 28..31 and byte 0x23 padding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectEvent([u8; EVENT_SIZE]);

impl Default for ObjectEvent {
    fn default() -> Self {
        Self([0; EVENT_SIZE])
    }
}

impl ObjectEvent {
    /// FreezeObjectEvent returns TRUE when held movement or frozen rejects
    /// the request. Single movement and active are not gates in this function.
    pub fn freeze_animation(&mut self, pause: &mut AnimationPause) -> bool {
        if self.has_flag(Flag::HeldMovementActive) || self.has_flag(Flag::Frozen) {
            return true;
        }
        self.set_flag(Flag::Frozen, true);
        self.set_flag(Flag::SpriteAnimPausedBackup, pause.anim);
        self.set_flag(Flag::SpriteAffineAnimPausedBackup, pause.affine);
        *pause = AnimationPause { anim: true, affine: true };
        false
    }

    /// UnfreezeObjectEvent restores both Sprite bits only for an active frozen
    /// event. The two ObjectEvent backup bits remain unchanged afterward.
    pub fn unfreeze_animation(&mut self, pause: &mut AnimationPause) {
        if self.has_flag(Flag::Active) && self.has_flag(Flag::Frozen) {
            self.set_flag(Flag::Frozen, false);
            *pause = AnimationPause {
                anim: self.has_flag(Flag::SpriteAnimPausedBackup),
                affine: self.has_flag(Flag::SpriteAffineAnimPausedBackup),
            };
        }
    }

    /// ResetObjectEventFldEffData after a sprite is successfully recreated or
    /// repositioned. Frozen/backup flags and persistent movement fields stay.
    /// Sprite data[1/2] are separate storage and must be reset by the caller.
    pub fn reset_field_effect_data(&mut self) {
        for flag in [
            Flag::SingleMovementActive,
            Flag::HasShadow,
            Flag::HasReflection,
            Flag::InShortGrass,
            Flag::InShallowFlowingWater,
            Flag::InSandPile,
            Flag::InHotSprings,
            Flag::HeldMovementActive,
            Flag::HeldMovementFinished,
        ] {
            self.set_flag(flag, false);
        }
        self.set_flag(Flag::TriggerGroundEffectsOnMove, true);
        self.set_movement_action_id(255);
    }

    /// MoveObjectEventToMapCoords receives coordinates already including
    /// MAP_OFFSET. It changes current/previous, never initial/template coords.
    pub fn reposition(&mut self, x: i16, y: i16) {
        self.set_current_coords(x, y);
        self.set_previous_coords(x, y);
        self.reset_field_effect_data();
    }

    pub fn from_bytes(bytes: [u8; EVENT_SIZE]) -> Self {
        Self(bytes)
    }
    pub fn bytes(self) -> [u8; EVENT_SIZE] {
        self.0
    }
    pub fn flags(self) -> u32 {
        u32::from_le_bytes(self.0[..4].try_into().unwrap())
    }
    pub fn has_flag(self, flag: Flag) -> bool {
        self.flags() & (1 << flag as u8) != 0
    }
    pub fn set_flag(&mut self, flag: Flag, enabled: bool) {
        let mask = 1 << flag as u8;
        let flags = if enabled {
            self.flags() | mask
        } else {
            self.flags() & !mask
        };
        self.0[..4].copy_from_slice(&flags.to_le_bytes());
    }
    pub fn sprite_id(self) -> u8 {
        self.0[4]
    }
    pub fn set_sprite_id(&mut self, value: u8) {
        self.0[4] = value;
    }
    pub fn graphics_id(self) -> u8 {
        self.0[5]
    }
    pub fn set_graphics_id(&mut self, value: u8) {
        self.0[5] = value;
    }
    pub fn movement_type(self) -> u8 {
        self.0[6]
    }
    pub fn set_movement_type(&mut self, value: u8) {
        self.0[6] = value;
    }
    pub fn trainer_type(self) -> u8 {
        self.0[7]
    }
    pub fn set_trainer_type(&mut self, value: u8) {
        self.0[7] = value;
    }
    pub fn local_id(self) -> u8 {
        self.0[8]
    }
    pub fn set_local_id(&mut self, value: u8) {
        self.0[8] = value;
    }
    pub fn map_num(self) -> u8 {
        self.0[9]
    }
    pub fn set_map_num(&mut self, value: u8) {
        self.0[9] = value;
    }
    pub fn map_group(self) -> u8 {
        self.0[10]
    }
    pub fn set_map_group(&mut self, value: u8) {
        self.0[10] = value;
    }
    pub fn field_effect_sprite_id(self) -> u8 {
        self.0[26]
    }
    pub fn set_field_effect_sprite_id(&mut self, value: u8) {
        self.0[26] = value;
    }
    pub fn warp_arrow_sprite_id(self) -> u8 {
        self.0[27]
    }
    pub fn set_warp_arrow_sprite_id(&mut self, value: u8) {
        self.0[27] = value;
    }
    pub fn movement_action_id(self) -> u8 {
        self.0[28]
    }
    pub fn set_movement_action_id(&mut self, value: u8) {
        self.0[28] = value;
    }
    pub fn trainer_range_berry_tree_id(self) -> u8 {
        self.0[29]
    }
    pub fn set_trainer_range_berry_tree_id(&mut self, value: u8) {
        self.0[29] = value;
    }
    pub fn current_metatile_behavior(self) -> u8 {
        self.0[30]
    }
    pub fn set_current_metatile_behavior(&mut self, value: u8) {
        self.0[30] = value;
    }
    pub fn previous_metatile_behavior(self) -> u8 {
        self.0[31]
    }
    pub fn set_previous_metatile_behavior(&mut self, value: u8) {
        self.0[31] = value;
    }
    pub fn previous_movement_direction(self) -> u8 {
        self.0[32]
    }
    pub fn set_previous_movement_direction(&mut self, value: u8) {
        self.0[32] = value;
    }
    pub fn direction_sequence_index(self) -> u8 {
        self.0[33]
    }
    pub fn set_direction_sequence_index(&mut self, value: u8) {
        self.0[33] = value;
    }
    pub fn player_copyable_movement(self) -> u8 {
        self.0[34]
    }
    pub fn set_player_copyable_movement(&mut self, value: u8) {
        self.0[34] = value;
    }
    /// (low nibble, high nibble), preserving the native four-bit domain.
    pub fn elevations(self) -> (u8, u8) {
        (self.0[11] & 15, self.0[11] >> 4)
    }
    /// ObjectEventUpdateElevation. Inputs are MapGridGetElevationAt results,
    /// not the object's cached elevation. A 15 on either tile inhibits both
    /// writes; previousElevation remembers the last nonzero current tile.
    /// The direct native function does NOT inspect fixedPriority.
    pub fn update_elevation(&mut self, current_tile: u8, previous_tile: u8) {
        assert!(current_tile <= 15 && previous_tile <= 15);
        if current_tile == 15 || previous_tile == 15 {
            return;
        }
        let (_, previous) = self.elevations();
        self.0[11] = current_tile
            | ((if current_tile == 0 {
                previous
            } else {
                current_tile
            }) << 4);
    }

    /// UpdateObjectEventElevationAndPriority, called by native ground-effect
    /// callbacks. None means leave BOTH elevations and sprite priority alone.
    /// Some is (OAM priority, subsprite table), even when a tile 15 prevented
    /// elevation writes. Ground-effect trigger flags belong to the caller.
    pub fn update_elevation_and_priority(
        &mut self,
        current_tile: u8,
        previous_tile: u8,
    ) -> Option<(u8, u8)> {
        if self.has_flag(Flag::FixedPriority) {
            return None;
        }
        self.update_elevation(current_tile, previous_tile);
        const PRIORITY: [u8; 16] = [2, 2, 2, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 0, 0, 2];
        const SUBSPRITE: [u8; 16] = [1, 1, 1, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 0, 0, 1];
        let elevation = usize::from(self.elevations().1);
        Some((PRIORITY[elevation], SUBSPRITE[elevation]))
    }

    /// IsElevationMismatchAt: destination 0/15 are unconstrained, whereas a
    /// cached OBJECT elevation of 15 is not a wildcard. Object-to-object
    /// compatibility is a different native predicate.
    pub fn elevation_mismatches_tile(self, destination: u8) -> bool {
        assert!(destination <= 15);
        let current = self.elevations().0;
        current != 0 && destination != 0 && destination != 15 && current != destination
    }

    /// AreElevationsCompatible uses currentElevation for object collision.
    /// Only zero is a wildcard; two different nonzero elevations don't collide.
    pub fn elevation_compatible_with(self, other: Self) -> bool {
        let a = self.elevations().0;
        let b = other.elevations().0;
        a == 0 || b == 0 || a == b
    }

    pub fn set_elevations(&mut self, low: u8, high: u8) -> Result<(), &'static str> {
        if low > 15 || high > 15 {
            return Err("ObjectEvent nibble exceeds 15");
        }
        self.0[11] = low | (high << 4);
        Ok(())
    }
    /// (low nibble, high nibble), preserving the native four-bit domain.
    pub fn directions(self) -> (u8, u8) {
        (self.0[24] & 15, self.0[24] >> 4)
    }
    pub fn set_directions(&mut self, low: u8, high: u8) -> Result<(), &'static str> {
        if low > 15 || high > 15 {
            return Err("ObjectEvent nibble exceeds 15");
        }
        self.0[24] = low | (high << 4);
        Ok(())
    }
    /// (low nibble, high nibble), preserving the native four-bit domain.
    pub fn ranges(self) -> (u8, u8) {
        (self.0[25] & 15, self.0[25] >> 4)
    }
    pub fn set_ranges(&mut self, low: u8, high: u8) -> Result<(), &'static str> {
        if low > 15 || high > 15 {
            return Err("ObjectEvent nibble exceeds 15");
        }
        self.0[25] = low | (high << 4);
        Ok(())
    }
    pub fn initial_coords(self) -> (i16, i16) {
        (
            i16::from_le_bytes(self.0[12..14].try_into().unwrap()),
            i16::from_le_bytes(self.0[14..16].try_into().unwrap()),
        )
    }
    pub fn set_initial_coords(&mut self, x: i16, y: i16) {
        self.0[12..14].copy_from_slice(&x.to_le_bytes());
        self.0[14..16].copy_from_slice(&y.to_le_bytes());
    }
    pub fn current_coords(self) -> (i16, i16) {
        (
            i16::from_le_bytes(self.0[16..18].try_into().unwrap()),
            i16::from_le_bytes(self.0[18..20].try_into().unwrap()),
        )
    }
    pub fn set_current_coords(&mut self, x: i16, y: i16) {
        self.0[16..18].copy_from_slice(&x.to_le_bytes());
        self.0[18..20].copy_from_slice(&y.to_le_bytes());
    }
    pub fn previous_coords(self) -> (i16, i16) {
        (
            i16::from_le_bytes(self.0[20..22].try_into().unwrap()),
            i16::from_le_bytes(self.0[22..24].try_into().unwrap()),
        )
    }
    pub fn set_previous_coords(&mut self, x: i16, y: i16) {
        self.0[20..22].copy_from_slice(&x.to_le_bytes());
        self.0[22..24].copy_from_slice(&y.to_le_bytes());
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectEvents([ObjectEvent; EVENT_COUNT]);

impl Default for ObjectEvents {
    fn default() -> Self {
        Self([ObjectEvent::default(); EVENT_COUNT])
    }
}

impl ObjectEvents {
    /// ObjectEvent portion of UnfreezeObjectEvents. Sprite animation flags
    /// must separately be restored from the two retained backup bits.
    pub fn unfreeze_active(&mut self) {
        for event in &mut self.0 {
            if event.has_flag(Flag::Active) {
                event.set_flag(Flag::Frozen, false);
            }
        }
    }

    /// Read the complete saved array without filtering by the active bit.
    pub fn from_save_block(bytes: &[u8]) -> Result<Self, &'static str> {
        let block = bytes
            .get(SAVE_BLOCK_OFFSET..SAVE_BLOCK_OFFSET + BLOCK_SIZE)
            .ok_or("SaveBlock1 ends before ObjectEvents")?;
        Self::from_bytes(block)
    }

    /// Native SaveObjectEvents copies all 16 records, including inactive ones.
    /// Party data before the array and ObjectEventTemplates after it are untouched.
    pub fn write_to_save_block(&self, bytes: &mut [u8]) -> Result<(), &'static str> {
        let block = bytes
            .get_mut(SAVE_BLOCK_OFFSET..SAVE_BLOCK_OFFSET + BLOCK_SIZE)
            .ok_or("SaveBlock1 ends before ObjectEvents")?;
        block.copy_from_slice(&self.bytes());
        Ok(())
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() != BLOCK_SIZE {
            return Err("ObjectEvents must occupy 0x240 bytes");
        }
        Ok(Self(std::array::from_fn(|i| {
            ObjectEvent::from_bytes(
                bytes[i * EVENT_SIZE..(i + 1) * EVENT_SIZE]
                    .try_into()
                    .unwrap(),
            )
        })))
    }
    pub fn bytes(&self) -> [u8; BLOCK_SIZE] {
        let mut bytes = [0; BLOCK_SIZE];
        for (i, event) in self.0.iter().enumerate() {
            bytes[i * EVENT_SIZE..(i + 1) * EVENT_SIZE].copy_from_slice(&event.bytes());
        }
        bytes
    }
    pub fn slots(&self) -> &[ObjectEvent; EVENT_COUNT] {
        &self.0
    }
    pub fn slots_mut(&mut self) -> &mut [ObjectEvent; EVENT_COUNT] {
        &mut self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn freeze_and_unfreeze_match_original_cpu_gate_backups_and_sprite_bits() {
        let trace=include_str!("../../../docs/regression-object-freeze-rom/trace.csv");
        let modes=[1,65,257,3,0,64,256,2];
        let mut event=ObjectEvent::default();
        let mut pause=AnimationPause::default();
        let mut count=0;
        for line in trace.lines().skip(1) {
            let r:Vec<u32>=line.split(',').map(|v|v.parse().unwrap()).collect();
            let (mode,p,b,stage)=(r[0],r[1],r[2],r[3]);
            if stage==0 {
                let mut bytes=[0;EVENT_SIZE];
                bytes[..4].copy_from_slice(&(0x80004000u32|modes[mode as usize]|((b&1)<<23)|((b>>1)<<24)).to_le_bytes());
                event=ObjectEvent::from_bytes(bytes);
                pause=AnimationPause {anim:p&1!=0,affine:p&2!=0};
            }
            let result=if stage<2 {u32::from(event.freeze_animation(&mut pause))}
                else {event.unfreeze_animation(&mut pause);0};
            assert_eq!((result,event.flags(),0x25|(u32::from(pause.anim)<<6)|(u32::from(pause.affine)<<7)),
                (r[4],r[5],r[6]),"original CPU mode={mode} pause={p} backup={b} stage={stage}");
            count+=1;
        }
        assert_eq!(count,512);
    }

    #[test]
    fn elevation_crossing_zero_and_fifteen_retains_native_cached_state() {
        let mut event = ObjectEvent::from_bytes([0xA5; EVENT_SIZE]);
        event.set_flag(Flag::FixedPriority, false);
        event.set_elevations(3, 3).unwrap();
        assert_eq!(event.update_elevation_and_priority(0, 3), Some((2, 1)));
        assert_eq!(event.elevations(), (0, 3));
        assert!(!event.elevation_mismatches_tile(4));
        assert_eq!(event.update_elevation_and_priority(4, 0), Some((1, 2)));
        assert_eq!(event.elevations(), (4, 4));
        // The 15 tile doesn't replace currentElevation with 15. On leaving,
        // the PREVIOUS coordinate still being on 15 blocks the update too.
        assert_eq!(event.update_elevation_and_priority(15, 4), Some((1, 2)));
        assert_eq!(event.update_elevation_and_priority(3, 15), Some((1, 2)));
        assert_eq!(event.elevations(), (4, 4));
        assert!(event.elevation_mismatches_tile(3));
        assert!(!event.elevation_mismatches_tile(15));
        assert_eq!(event.update_elevation_and_priority(3, 3), Some((2, 1)));
        event.set_flag(Flag::FixedPriority, true);
        let before = event.bytes();
        assert_eq!(event.update_elevation_and_priority(4, 3), None);
        assert_eq!(event.bytes(), before);
        // A direct ObjectEventUpdateElevation call bypasses fixedPriority.
        event.update_elevation(4, 3);
        assert_eq!(event.elevations(), (4, 4));
        assert!(event.has_flag(Flag::FixedPriority));
    }

    #[test]
    fn native_elevation_update_preserves_every_other_byte_and_flag() {
        // All old nibble pairs and all map elevation pairs. This checks the
        // raw 36-byte state, including inactive slots and unused flag bits.
        for old in 0..=255u8 {
            for current in 0..=15u8 {
                for previous in 0..=15u8 {
                    let mut raw = [0xFF; EVENT_SIZE];
                    raw[11] = old;
                    let mut event = ObjectEvent::from_bytes(raw);
                    event.update_elevation(current, previous);
                    let mut expected = raw;
                    if current != 15 && previous != 15 {
                        expected[11] = if current == 0 {
                            old & 0xF0
                        } else {
                            current * 17
                        };
                    }
                    assert_eq!(event.bytes(), expected);
                }
            }
        }
    }

    #[test]
    fn native_elevation_priority_and_collision_predicates_are_distinct() {
        let priority = [2, 2, 2, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 0, 0, 2];
        let subsprite = [1, 1, 1, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 0, 0, 1];
        for a in 0..=15u8 {
            let mut event = ObjectEvent::default();
            event.set_elevations(a, a).unwrap();
            // A blocked map update still applies priority from saved elevation.
            assert_eq!(
                event.update_elevation_and_priority(15, 0),
                Some((priority[a as usize], subsprite[a as usize]))
            );
            for b in 0..=15u8 {
                let mut other = ObjectEvent::default();
                other.set_elevations(b, b).unwrap();
                assert_eq!(
                    event.elevation_compatible_with(other),
                    a == 0 || b == 0 || a == b
                );
                assert_eq!(
                    event.elevation_mismatches_tile(b),
                    a != 0 && b != 0 && b != 15 && a != b
                );
            }
        }
    }

    #[test]
    fn retail_live_arrays_preserve_player_npcs_and_inactive_slots() {
        let pallet = include_bytes!("../../../docs/regression-object-events-rom/pallet-live.bin");
        let route = include_bytes!("../../../docs/regression-object-events-rom/route1-live.bin");
        for raw in [pallet, route] {
            let block = ObjectEvents::from_bytes(raw).unwrap();
            assert_eq!(&block.bytes(), raw);
            let player = block.slots()[0];
            for flag in [
                Flag::Active,
                Flag::HeldMovementActive,
                Flag::HeldMovementFinished,
                Flag::TrackedByCamera,
                Flag::IsPlayer,
            ] {
                assert!(player.has_flag(flag), "{flag:?}");
            }
            assert_eq!(player.local_id(), 255);
            assert_eq!(player.movement_action_id(), 0);
            assert_eq!(player.warp_arrow_sprite_id(), 0x3D);
            assert_eq!(player.elevations(), (3, 3));
            assert_eq!(player.directions(), (1, 1));
            assert_eq!(player.player_copyable_movement(), 1);
        }
        let pallet = ObjectEvents::from_bytes(pallet).unwrap();
        assert_eq!(
            pallet
                .slots()
                .iter()
                .filter(|o| o.has_flag(Flag::Active))
                .count(),
            3
        );
        assert_eq!(pallet.slots()[0].initial_coords(), (13, 14));
        assert_eq!(pallet.slots()[0].current_coords(), (13, 15));
        assert_eq!(pallet.slots()[0].previous_coords(), (13, 15));
        let npc = pallet.slots()[1];
        assert_eq!(
            (npc.graphics_id(), npc.movement_type(), npc.local_id()),
            (0x17, 7, 1)
        );
        assert_eq!(npc.ranges(), (1, 4));
        assert_eq!(npc.current_coords(), (12, 22));
        assert_eq!(npc.movement_action_id(), 255);
        let route = ObjectEvents::from_bytes(route).unwrap();
        assert_eq!(
            route
                .slots()
                .iter()
                .filter(|o| o.has_flag(Flag::Active))
                .count(),
            2
        );
        assert_eq!(route.slots()[0].current_coords(), (19, 14));
        // Connection kept a Route 21 NPC in physical slot 1, with its own map ID.
        assert_eq!(
            (route.slots()[1].map_group(), route.slots()[1].map_num()),
            (3, 19)
        );
        assert!(route.slots()[1].has_flag(Flag::OffScreen));
    }

    #[test]
    fn preserves_unused_bits_padding_and_inactive_records_on_mutation() {
        let raw: [u8; BLOCK_SIZE] = std::array::from_fn(|i| (i.wrapping_mul(73) + 19) as u8);
        let mut block = ObjectEvents::from_bytes(&raw).unwrap();
        assert_eq!(block.bytes(), raw);
        let event = &mut block.slots_mut()[15];
        let before = event.bytes();
        event.set_flag(Flag::Active, false);
        event.set_flag(Flag::Frozen, true);
        event.set_current_coords(i16::MIN, i16::MAX);
        event.set_directions(15, 0).unwrap();
        assert_eq!(event.current_coords(), (i16::MIN, i16::MAX));
        assert_eq!(event.directions(), (15, 0));
        assert_eq!(
            event.flags() & 0xF0000000,
            u32::from_le_bytes(before[..4].try_into().unwrap()) & 0xF0000000
        );
        assert_eq!(event.bytes()[35], before[35]);
        let mutated = block.bytes();
        assert_eq!(&mutated[..15 * EVENT_SIZE], &raw[..15 * EVENT_SIZE]);
        let before = block.clone();
        assert!(block.slots_mut()[15].set_ranges(16, 0).is_err());
        assert!(block.slots_mut()[15].set_elevations(0, 255).is_err());
        assert_eq!(block, before);
        assert!(ObjectEvents::from_bytes(&raw[..BLOCK_SIZE - 1]).is_err());
        assert!(ObjectEvents::from_bytes(&[0; BLOCK_SIZE + 1]).is_err());
    }

    #[test]
    fn retail_saved_block_is_not_the_live_array_before_first_save() {
        let saved = include_bytes!("../../../docs/regression-object-events-rom/pallet-saved.bin");
        let block = ObjectEvents::from_bytes(saved).unwrap();
        assert_eq!(block.bytes(), [0; BLOCK_SIZE]);
        assert!(block.slots().iter().all(|o| !o.has_flag(Flag::Active)));
    }

    #[test]
    fn native_full_array_copy_leaves_party_and_templates_intact() {
        let raw = include_bytes!("../../../docs/regression-object-events-rom/pallet-live.bin");
        let mut objects = ObjectEvents::from_bytes(raw).unwrap();
        // An inactive slot can carry stale state, which C struct copies retain.
        objects.slots_mut()[15].set_local_id(42);
        objects.slots_mut()[15].set_previous_coords(-123, 456);
        let mut save = vec![0xA5; 0x3D68];
        objects.write_to_save_block(&mut save).unwrap();
        assert!(save[..0x6A0].iter().all(|b| *b == 0xA5));
        assert!(save[0x8E0..].iter().all(|b| *b == 0xA5));
        assert_eq!(ObjectEvents::from_save_block(&save).unwrap(), objects);
        let mut short = vec![0xA5; 0x8DF];
        assert!(objects.write_to_save_block(&mut short).is_err());
        assert!(short.iter().all(|b| *b == 0xA5));
        assert!(ObjectEvents::from_save_block(&short).is_err());
    }

    #[test]
    fn retail_menu_save_round_trips_all_sixteen_records() {
        // Extracted after normal menu input, independently matched to the
        // checksummed Flash sector and the native live array by the verifier.
        let saved =
            include_bytes!("../../../docs/regression-object-events-rom/pallet-after-save.bin");
        let block = ObjectEvents::from_bytes(saved).unwrap();
        assert_eq!(&block.bytes(), saved);
        assert!(block.slots()[0].has_flag(Flag::IsPlayer));
        assert_eq!(
            block
                .slots()
                .iter()
                .filter(|o| o.has_flag(Flag::Active))
                .count(),
            3
        );
        let mut sb = vec![0; 0x3D68];
        block.write_to_save_block(&mut sb).unwrap();
        assert_eq!(&sb[0x6A0..0x8E0], saved);
        assert_eq!(ObjectEvents::from_save_block(&sb).unwrap(), block);
    }

    #[test]
    fn retail_continue_rebuild_resets_transient_flags_and_retains_inactive_bytes() {
        let saved =
            include_bytes!("../../../docs/regression-object-events-rom/pallet-after-save.bin");
        let reloaded =
            include_bytes!("../../../docs/regression-object-events-rom/pallet-reloaded.bin");
        let native = ObjectEvents::from_bytes(reloaded).unwrap();
        let mut block = ObjectEvents::from_bytes(saved).unwrap();
        block.unfreeze_active();
        for (slot, event) in block.slots_mut().iter_mut().enumerate() {
            if event.has_flag(Flag::Active) {
                event.reset_field_effect_data();
                // Sprite allocation IDs belong to the newly rebuilt sprite
                // pool, not ObjectEvent persistence. Use the observed IDs.
                event.set_sprite_id(native.slots()[slot].sprite_id());
                if event.has_flag(Flag::IsPlayer) {
                    event.set_warp_arrow_sprite_id(native.slots()[slot].warp_arrow_sprite_id());
                }
            }
        }
        assert_eq!(&block.bytes(), reloaded);
        assert_eq!(&block.bytes()[3 * EVENT_SIZE..], &saved[3 * EVENT_SIZE..]);
        assert!(block.slots()[1].has_flag(Flag::SpriteAnimPausedBackup));
        assert!(!block.slots()[1].has_flag(Flag::Frozen));
    }

    #[test]
    fn reposition_invisible_object_keeps_home_and_animation_backups() {
        let mut event = ObjectEvent::from_bytes([0xFF; EVENT_SIZE]);
        let home = event.initial_coords();
        event.reposition(-32768, 32767);
        assert_eq!(event.initial_coords(), home);
        assert_eq!(event.current_coords(), (-32768, 32767));
        assert_eq!(event.previous_coords(), event.current_coords());
        for flag in [
            Flag::Active,
            Flag::Invisible,
            Flag::Frozen,
            Flag::SpriteAnimPausedBackup,
            Flag::SpriteAffineAnimPausedBackup,
            Flag::TriggerGroundEffectsOnMove,
        ] {
            assert!(event.has_flag(flag));
        }
        for flag in [
            Flag::SingleMovementActive,
            Flag::HeldMovementActive,
            Flag::HeldMovementFinished,
            Flag::HasShadow,
            Flag::HasReflection,
            Flag::InShortGrass,
            Flag::InShallowFlowingWater,
            Flag::InSandPile,
            Flag::InHotSprings,
        ] {
            assert!(!event.has_flag(flag));
        }
        assert_eq!(event.bytes()[35], 255);
        assert_eq!(event.flags() & 0xF0000000, 0xF0000000);
    }
}
