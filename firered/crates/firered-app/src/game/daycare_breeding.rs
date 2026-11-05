//! Field bridge for the saved Day-Care production and hatching cadence.
use super::FireRedGame;

impl FireRedGame {
    pub(super) fn daycare_has_pending_egg(&self) -> bool {
        self.daycare_egg.is_some() || self.daycare_breeding.has_pending_egg()
    }

    pub(super) fn give_daycare_egg(&mut self) {
        // FourIsland's script checks this before calling the special. Keep a
        // legacy/debug call from consuming a pending egg when the party is full.
        if self.party.len() >= 6 {
            return;
        }
        let egg = if self.daycare_egg.is_some() {
            self.daycare_egg.take()
        } else if let (Some(a), Some(b)) = (&self.daycare_four_island, &self.daycare2) {
            firered_data::daycare::make_egg(
                &self.pokedex,
                &self.pokedex.growth(),
                &a.mon,
                &b.mon,
                self.daycare_breeding.offspring_personality,
                &mut self.rng,
            )
        } else {
            None
        };
        if let Some(mut egg) = egg {
            self.stamp_mon_origin(&mut egg);
            egg.met_level = 0;
            egg.shiny = egg.shiny_value() < 8;
            self.party.push(egg);
            self.daycare_breeding.remove_egg();
        }
    }

    pub(crate) fn daycare_step_tick(&mut self) -> bool {
        // ShouldEggHatch increments Route 5 before TryProduceOrHatchEgg.
        if let Some(slot) = &mut self.daycare {
            if !slot.mon.species.is_empty() && slot.mon.species != "NONE" {
                slot.steps = slot.steps.wrapping_add(1);
            }
        }
        let result = self.daycare_breeding.advance(
            [self.daycare_four_island.as_mut(), self.daycare2.as_mut()],
            &mut self.party,
            self.daycare_egg.is_some(),
            &self.pokedex,
            &mut self.rng,
        );
        if result.produced_egg {
            self.set_flag("FLAG_PENDING_DAYCARE_EGG");
        }
        let Some(index) = result.hatch else {
            return false;
        };
        self.vars.set("VAR_0x8004", index as u16);
        self.game_stats.increment("GAME_STAT_HATCHED_EGGS");
        self.start_native_script("EventScript_EggHatch", None);
        true
    }
}
