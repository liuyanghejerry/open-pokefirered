//! Native ground-pass gates, cached metatile bytes and covering-state fields.
//! Rendering/reflection/track selection remain the field owner's responsibility.
use crate::object_events::{Flag, ObjectEvent};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Spawn,
    Begin,
    Finish,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct GroundState {
    pub on_move: bool,
    pub on_stop: bool,
    pub disable_cover: bool,
    pub landing_jump: bool,
    pub in_short_grass: bool,
    pub in_shallow_water: bool,
    pub in_sand_pile: bool,
    pub in_hot_springs: bool,
    pub current_behavior: u8,
    pub previous_behavior: u8,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroundPass {
    pub effects: u32,
    pub landed_jump: bool,
    pub covering_disabled: bool,
}
impl GroundState {
    /// ResetObjectEventFldEffData preserves stop/cover/landing and both caches.
    pub fn reset_sprite(&mut self) {
        self.on_move = true;
        self.in_short_grass = false;
        self.in_shallow_water = false;
        self.in_sand_pile = false;
        self.in_hot_springs = false;
    }
    pub fn request_begin(&mut self, jump: bool) {
        self.on_move = true;
        if jump {
            self.disable_cover = true;
        }
    }
    pub fn request_finish(&mut self, jump: bool) {
        self.on_stop = true;
        if jump {
            self.landing_jump = true;
        }
    }
    pub fn refresh_covering(&mut self, mut effects: u32) -> u32 {
        // FireRed's short grass, deep sand and Pacifidlog predicates are FALSE.
        self.in_short_grass = false;
        self.in_sand_pile = false;
        let shallow = self.current_behavior == 0x17 && self.previous_behavior == 0x17;
        if shallow && !self.in_shallow_water {
            effects |= 1 << 6;
        }
        self.in_shallow_water = shallow;
        let hot = self.current_behavior == 0x28 && self.previous_behavior == 0x28;
        if hot && !self.in_hot_springs {
            effects |= 1 << 18;
        }
        self.in_hot_springs = hot;
        effects
    }
    pub fn filter_covering(&mut self, effects: u32) -> u32 {
        if !self.disable_cover {
            return effects;
        }
        self.in_short_grass = false;
        self.in_shallow_water = false;
        self.in_sand_pile = false;
        self.in_hot_springs = false;
        effects & !((1 << 18) | (1 << 17) | (1 << 11) | (1 << 6) | (1 << 1))
    }
    pub fn filter_puddle(self, effects: u32) -> u32 {
        if self.landing_jump {
            effects & !(1 << 10)
        } else {
            effects
        }
    }
    #[inline]
    pub fn will_pass(&self, phase: Phase) -> bool {
        match phase {
            Phase::Spawn | Phase::Begin => self.on_move,
            Phase::Finish => self.on_stop,
        }
    }
    /// Cached behavior is sampled only inside a requested native ground pass.
    /// `effects` contains selections made by other ground detectors; this
    /// method adds only the covering family and applies the native filters.
    pub fn pass(
        &mut self,
        phase: Phase,
        current: u8,
        previous: u8,
        effects: u32,
    ) -> Option<GroundPass> {
        if !self.will_pass(phase) {
            return None;
        }
        self.current_behavior = current;
        self.previous_behavior = previous;
        let mut effects = self.refresh_covering(effects);
        let landed_jump = phase == Phase::Finish && self.landing_jump;
        let covering_disabled = phase == Phase::Begin && self.disable_cover;
        if phase == Phase::Begin {
            effects = self.filter_covering(effects);
        }
        if phase == Phase::Finish {
            effects = self.filter_puddle(effects);
        }
        match phase {
            Phase::Spawn | Phase::Begin => {
                self.on_move = false;
                self.disable_cover = false;
            }
            Phase::Finish => {
                self.on_stop = false;
                self.landing_jump = false;
            }
        }
        Some(GroundPass {
            effects,
            landed_jump,
            covering_disabled,
        })
    }
    pub fn from_native(event: ObjectEvent) -> Self {
        Self {
            on_move: event.has_flag(Flag::TriggerGroundEffectsOnMove),
            on_stop: event.has_flag(Flag::TriggerGroundEffectsOnStop),
            disable_cover: event.has_flag(Flag::DisableCoveringGroundEffects),
            landing_jump: event.has_flag(Flag::LandingJump),
            in_short_grass: event.has_flag(Flag::InShortGrass),
            in_shallow_water: event.has_flag(Flag::InShallowFlowingWater),
            in_sand_pile: event.has_flag(Flag::InSandPile),
            in_hot_springs: event.has_flag(Flag::InHotSprings),
            current_behavior: event.current_metatile_behavior(),
            previous_behavior: event.previous_metatile_behavior(),
        }
    }
    pub fn write_native(self, event: &mut ObjectEvent) {
        for (flag, value) in [
            (Flag::TriggerGroundEffectsOnMove, self.on_move),
            (Flag::TriggerGroundEffectsOnStop, self.on_stop),
            (Flag::DisableCoveringGroundEffects, self.disable_cover),
            (Flag::LandingJump, self.landing_jump),
            (Flag::InShortGrass, self.in_short_grass),
            (Flag::InShallowFlowingWater, self.in_shallow_water),
            (Flag::InSandPile, self.in_sand_pile),
            (Flag::InHotSprings, self.in_hot_springs),
        ] {
            event.set_flag(flag, value);
        }
        event.set_current_metatile_behavior(self.current_behavior);
        event.set_previous_metatile_behavior(self.previous_behavior);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn event(controls: u32) -> ObjectEvent {
        let bits = [2, 3, 4, 5, 18, 19, 20, 21];
        let mut flags = 0x90002001u32;
        for (i, b) in bits.into_iter().enumerate() {
            flags |= ((controls >> i) & 1) << b;
        }
        let mut raw = [0; 36];
        raw[..4].copy_from_slice(&flags.to_le_bytes());
        raw[30] = 0x99;
        raw[31] = 0x77;
        ObjectEvent::from_bytes(raw)
    }
    #[test]
    fn native_phase_gates_cleanup_and_metatile_caches_match_all_original_calls() {
        let csv = include_str!("../../../docs/regression-object-ground-rom/phases.csv");
        let mut count = 0;
        for line in csv.lines().skip(1) {
            let r: Vec<u32> = line.split(',').map(|v| v.parse().unwrap()).collect();
            let mut raw = event(r[1]);
            let mut ground = GroundState::from_native(raw);
            let phase = [Phase::Spawn, Phase::Begin, Phase::Finish][r[0] as usize];
            let pass = ground.pass(phase, r[3] as u8, r[4] as u8, 0);
            assert_eq!(
                pass.is_some(),
                r[1] & (if phase == Phase::Finish { 2 } else { 1 }) != 0
            );
            ground.write_native(&mut raw);
            assert_eq!(
                raw.flags() & 0x003c003c,
                r[5] & 0x003c003c,
                "owned native bits row {count}"
            );
            assert_eq!(
                (
                    raw.current_metatile_behavior(),
                    raw.previous_metatile_behavior()
                ),
                (r[6] as u8, r[7] as u8)
            );
            count += 1;
        }
        assert_eq!(count, 3072);
    }
    #[test]
    fn original_covering_and_puddle_filters_preserve_unrelated_flags_and_effects() {
        let csv = include_str!("../../../docs/regression-object-ground-rom/filters.csv");
        let mut count = 0;
        for line in csv.lines().skip(1) {
            let r: Vec<u32> = line.split(',').map(|v| v.parse().unwrap()).collect();
            let mut raw = event(r[0]);
            let mut ground = GroundState::from_native(raw);
            let effects = if r[1] == 0 {
                ground.filter_covering(r[2])
            } else {
                ground.filter_puddle(r[2])
            };
            ground.write_native(&mut raw);
            assert_eq!((raw.flags(), effects), (r[3], r[4]));
            count += 1;
        }
        assert_eq!(count, 512);
    }
    #[test]
    fn original_covering_detectors_match_every_behavior_and_all_previous_state_combinations() {
        let csv = include_str!("../../../docs/regression-object-ground-rom/covering.csv");
        let mut count = 0;
        for line in csv.lines().skip(1) {
            let r: Vec<u32> = line.split(',').map(|v| v.parse().unwrap()).collect();
            let mut raw = event(r[2] << 4);
            raw.set_current_metatile_behavior(r[0] as u8);
            raw.set_previous_metatile_behavior(r[1] as u8);
            let mut ground = GroundState::from_native(raw);
            let effects = ground.refresh_covering(0x804);
            ground.write_native(&mut raw);
            assert_eq!((raw.flags(), effects), (r[3], r[4]));
            count += 1;
        }
        assert_eq!(count, 20480);
    }
    #[test]
    fn sprite_reset_retains_native_stop_cover_landing_and_cached_bytes() {
        for controls in 0..256 {
            let mut native = event(controls);
            let mut ground = GroundState::from_native(native);
            native.reset_field_effect_data();
            ground.reset_sprite();
            let mut back = event(controls);
            ground.write_native(&mut back);
            assert_eq!(back.flags() & 0x003c003c, native.flags() & 0x003c003c);
            assert_eq!(
                (ground.current_behavior, ground.previous_behavior),
                (0x99, 0x77)
            );
        }
    }
}
