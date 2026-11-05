//! CreatedHatchedMon / AddHatchedMonToParty's mon rebuild. Field origin and
//! Pokédex flags are committed by the caller at loader state 4.
use super::create_level_five_mon;
use crate::{encounters::EncounterRng, Mon, Pokedex};

pub fn hatch_mon(egg: &Mon, dex: &Pokedex, rng: &mut EncounterRng) -> Option<Mon> {
    dex.species(&egg.species)?;
    let growth = dex.growth();
    // CreateMon consumes two random IV words even though the egg's IVs
    // overwrite them immediately. The fixed personality consumes no draw.
    let mut hatched = create_level_five_mon(dex, &growth, &egg.species, egg.personality, rng);
    hatched.ivs = egg.ivs;
    hatched.moves = egg.moves.clone();
    hatched.known_moves = egg.moves.iter().map(|(name, _)| name.clone()).collect();
    hatched.language = 2;
    hatched.met_game = egg.met_game;
    hatched.markings = egg.markings;
    hatched.friendship = 120;
    hatched.pokerus = egg.pokerus;
    hatched.modern_fateful_encounter = egg.modern_fateful_encounter;
    hatched.met_level = 0;
    for (name, pp) in &mut hatched.moves {
        *pp = dex.move_(name).map_or(0, |mv| mv.pp);
    }
    growth.recalc_stats(&mut hatched, dex);
    hatched.hp = hatched.max_hp;
    Some(hatched)
}

#[cfg(test)]
mod tests;
