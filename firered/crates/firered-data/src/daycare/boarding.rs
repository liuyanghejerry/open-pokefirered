//! StorePokemonInDaycare / TakeSelectedPokemonFromDaycare. Both locations
//! share these rules, while their stored mons and step counters are distinct.
use crate::{pokedex::max_pp_with_bonus, DaycareSlot, Mon, Pokedex};

fn level_from_exp(dex: &Pokedex, mon: &Mon, exp: u32) -> u8 {
    let growth = dex.growth();
    let mut level = 0;
    while level < 100 && growth.exp_for_level(&mon.species, level + 1) <= exp {
        level += 1;
    }
    level
}

impl DaycareSlot {
    /// The service detaches native mail before boxing; this rule retains the
    /// remaining identity/item and restores PP including PP bonuses.
    pub fn store(mut mon: Mon, dex: &Pokedex) -> Self {
        for (slot, (name, pp)) in mon.moves.iter_mut().enumerate() {
            if let Some(mv) = dex.move_(name) {
                *pp = max_pp_with_bonus(mv.pp, mon.pp_ups[slot]);
            }
        }
        Self {
            mon,
            steps: 0,
            mail: None,
        }
    }

    /// GetLevelAfterDaycareSteps; also used by the withdrawal list's quote.
    pub fn level_after_steps(&self, dex: &Pokedex) -> u8 {
        level_from_exp(dex, &self.mon, self.mon.exp.wrapping_add(self.steps))
    }

    pub fn levels_gained(&self, dex: &Pokedex) -> u8 {
        let before = level_from_exp(dex, &self.mon, self.mon.exp);
        let after = self.level_after_steps(dex);
        after.wrapping_sub(before)
    }

    pub fn cost(&self, dex: &Pokedex) -> u32 {
        100 + 100 * u32::from(self.levels_gained(dex))
    }

    /// Rebuild party data; the service separately restores `self.mail`.
    pub fn withdraw(&self, dex: &Pokedex) -> Mon {
        let mut mon = self.mon.clone();
        let growth = dex.growth();
        // BoxMonToMon derives level/stats from EXP and restores HP/status.
        mon.level = level_from_exp(dex, &mon, mon.exp);
        growth.recalc_stats(&mut mon, dex);
        mon.hp = mon.max_hp;
        mon.status = None;
        if mon.level != 100 {
            mon.exp = mon.exp.wrapping_add(self.steps);
            let mut learned_through = mon.level;
            // TryIncrementMonLevel uses >, whereas CalculateMonStats and
            // the quoted fee use >=. Preserve that original threshold edge:
            // an exact boundary raises the final level without its new move.
            while learned_through < 100
                && mon.exp > growth.exp_for_level(&mon.species, learned_through + 1)
            {
                learned_through += 1;
                mon.exp = mon.exp.min(growth.exp_for_level(&mon.species, 100));
            }
            if learned_through > mon.level {
                growth.apply_level_up(&mut mon, dex, learned_through);
            }
            mon.level = level_from_exp(dex, &mon, mon.exp);
            growth.recalc_stats(&mut mon, dex);
        }
        mon
    }
}

#[cfg(test)]
mod tests;
