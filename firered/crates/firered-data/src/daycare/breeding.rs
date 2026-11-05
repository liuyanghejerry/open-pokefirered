//! Persistent DayCare.offspringPersonality / stepCounter and their step order.
use super::{compatibility, hatch_tick};
use crate::{encounters::EncounterRng, DaycareSlot, Mon, Pokedex};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BreedingState {
    pub offspring_personality: u16,
    pub step_counter: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StepResult {
    pub produced_egg: bool,
    pub hatch: Option<usize>,
}

impl BreedingState {
    pub fn has_pending_egg(&self) -> bool {
        self.offspring_personality != 0
    }

    /// RemoveEggFromDayCare. The field script owns clearing its pending flag.
    pub fn remove_egg(&mut self) {
        self.offspring_personality = 0;
        self.step_counter = 0;
    }

    /// TryProduceOrHatchEgg: growth, production, then the first ready party
    /// egg. Legacy pre-generated pending eggs block new production too.
    pub fn advance(
        &mut self,
        mut parents: [Option<&mut DaycareSlot>; 2],
        party: &mut [Mon],
        legacy_pending: bool,
        dex: &Pokedex,
        rng: &mut EncounterRng,
    ) -> StepResult {
        let mut valid = 0;
        for slot in parents.iter_mut().flatten() {
            if !slot.mon.species.is_empty() && slot.mon.species != "NONE" {
                slot.steps = slot.steps.wrapping_add(1);
                valid += 1;
            }
        }
        let mut result = StepResult::default();
        if !self.has_pending_egg() && !legacy_pending && valid == 2 {
            let a = parents[0].as_ref().unwrap();
            let b = parents[1].as_ref().unwrap();
            if b.steps & 0xff == 0xff {
                let score = compatibility(&a.mon, &b.mon, dex);
                // Even incompatible parents consume the probability draw.
                if u32::from(score) > rng.next(0x1_0000) * 100 / 0xffff {
                    self.offspring_personality = (rng.next(0xfffe) + 1) as u16;
                    result.produced_egg = true;
                }
            }
        }
        self.step_counter = self.step_counter.wrapping_add(1);
        if self.step_counter == 255 {
            for (index, mon) in party.iter_mut().enumerate() {
                if hatch_tick(mon) {
                    result.hatch = Some(index);
                    break;
                }
            }
        }
        result
    }
}

#[cfg(test)]
mod tests;
