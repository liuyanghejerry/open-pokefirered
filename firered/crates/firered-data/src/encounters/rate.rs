//! Runtime encounter-rate state from FRLG's `wild_encounter.c`.
//! The rate dice uses ISO_RANDOMIZE2, separately from the global Random().

use super::EncounterRng;

#[derive(Clone, Copy, Debug, Default)]
pub struct RateModifiers {
    pub bike: bool,
    /// 0 = none, 1 = white flute, 2 = black flute (white takes precedence).
    pub flute: u8,
    pub cleanse_tag: bool,
    /// 0 = none, 1 = Stench, 2 = Illuminate; eggs have no ability effect.
    pub ability: u8,
}

#[derive(Clone, Debug, Default)]
pub struct WildEncounterState {
    pub rng_state: u32,
    pub rate_draws: u64,
    pub buff: u16,
    pub steps: u8,
    // The native cooldown task caches these for the subsequent rate test.
    cleanse_tag: bool,
    ability: u8,
}

impl WildEncounterState {
    pub fn seeded(seed: u16) -> Self {
        Self { rng_state: u32::from(seed), ..Self::default() }
    }

    /// ResetEncounterRateModifiers does not reseed or clear the cached lead.
    pub fn reset(&mut self) {
        self.buff = 0;
        self.steps = 0;
    }

    /// SeedWildEncounterRng replaces the ISO state and resets only rate
    /// modifiers. Cached lead effects and the audit draw count survive.
    pub fn seed_native(&mut self, seed: u16) {
        self.rng_state = u32::from(seed);
        self.reset();
    }

    pub fn cooldown_parameters(rate: u16, mods: RateModifiers) -> (u32, u32) {
        let mut minimum = if rate >= 80 { 0 } else if rate < 10 { 8 } else { 8 - u32::from(rate) / 10 } * 256;
        let mut breakthrough = 5 * 256;
        match mods.flute {
            1 => { minimum -= minimum / 2; breakthrough += breakthrough / 2; }
            2 => { minimum *= 2; breakthrough /= 2; }
            _ => {}
        }
        if mods.cleanse_tag {
            minimum += minimum / 3;
            breakthrough -= breakthrough / 3;
        }
        match mods.ability {
            1 => { minimum *= 2; breakthrough /= 2; }
            2 => { minimum /= 2; breakthrough *= 2; }
            _ => {}
        }
        (minimum / 256, breakthrough / 256)
    }

    pub fn cooldown(&mut self, rate: u16, mods: RateModifiers, global: &mut EncounterRng) -> bool {
        let (minimum, breakthrough) = Self::cooldown_parameters(rate, mods);
        self.cleanse_tag = mods.cleanse_tag;
        self.ability = mods.ability;
        if u32::from(self.steps) >= minimum { return true; }
        self.steps += 1;
        global.next(100) < breakthrough
    }

    pub fn adjusted_rate(&self, rate: u16, mods: RateModifiers, ignore_ability: bool) -> u32 {
        let mut value = u32::from(rate) * 16;
        if mods.bike { value = value * 80 / 100; }
        value += u32::from(self.buff) * 16 / 200;
        match mods.flute {
            1 => value += value / 2,
            2 => value /= 2,
            _ => {}
        }
        if self.cleanse_tag { value = value * 2 / 3; }
        if !ignore_ability {
            match self.ability {
                1 => value /= 2,
                2 => value *= 2,
                _ => {}
            }
        }
        value.min(1600)
    }

    pub fn rate_test(&mut self, rate: u16, mods: RateModifiers, ignore_ability: bool) -> bool {
        let threshold = self.adjusted_rate(rate, mods, ignore_ability);
        self.rng_state = self.rng_state.wrapping_mul(0x41c6_4e6d).wrapping_add(12345);
        self.rate_draws += 1;
        (self.rng_state >> 16) % 1600 < threshold
    }

    pub fn failed(&mut self, rate: u16, repel: bool) {
        self.buff = if repel { 0 } else { self.buff.wrapping_add(rate) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_dice_has_native_iso_stream_and_reset_preserves_it() {
        let mut state = WildEncounterState::seeded(1);
        assert!(!state.rate_test(21, RateModifiers::default(), false));
        assert_eq!((state.rng_state, state.rate_draws), (0x41c6_7ea6, 1));
        assert!(state.rate_test(21, RateModifiers::default(), false));
        assert_eq!((state.rng_state, state.rate_draws), (0x967e_b0e7, 2));
        state.failed(21, false);
        state.steps = 5;
        state.reset();
        assert_eq!((state.buff, state.steps, state.rng_state), (0, 0, 0x967e_b0e7));
        state.cleanse_tag = true;
        state.ability = 2;
        state.buff = 21;
        state.steps = 5;
        state.seed_native(0x1234);
        assert_eq!((state.buff,state.steps,state.rng_state,state.rate_draws),(0,0,0x1234,2));
        assert!(state.cleanse_tag);
        assert_eq!(state.ability,2);
    }

    #[test]
    fn cooldown_preserves_fixed_point_order_and_spends_only_global_random() {
        let black = RateModifiers { flute: 2, cleanse_tag: true, ability: 1, ..Default::default() };
        let white = RateModifiers { flute: 1, cleanse_tag: true, ability: 2, ..Default::default() };
        assert_eq!(WildEncounterState::cooldown_parameters(21, black), (32, 0));
        assert_eq!(WildEncounterState::cooldown_parameters(21, white), (2, 10));
        let mut state = WildEncounterState::seeded(7);
        let mut global = EncounterRng::new(1);
        for _ in 0..32 { assert!(!state.cooldown(21, black, &mut global)); }
        assert!(state.cooldown(21, black, &mut global));
        assert_eq!((state.steps, global.calls(), state.rng_state, state.rate_draws), (32, 32, 7, 0));
    }

    #[test]
    fn rate_modifiers_and_failure_buff_follow_native_rounding_and_cache() {
        let mut state = WildEncounterState::default();
        let mods = RateModifiers { bike: true, flute: 1, cleanse_tag: true, ability: 1 };
        state.steps = 255;
        assert!(state.cooldown(21, mods, &mut EncounterRng::new(1)));
        state.buff = 1000;
        assert_eq!(state.adjusted_rate(21, mods, false), 174);
        assert_eq!(state.adjusted_rate(21, mods, true), 348);
        state.failed(21, true);
        assert_eq!(state.buff, 0);
        state.buff = 65530;
        state.failed(21, false);
        assert_eq!(state.buff, 15);
        state.buff = 65535;
        assert_eq!(state.adjusted_rate(80, RateModifiers::default(), true), 1600);
    }
}
