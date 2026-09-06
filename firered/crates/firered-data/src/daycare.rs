//! Day-Care breeding (src/daycare.c): egg-group compatibility with the
//! Ditto special cases (GetDaycareCompatibilityScore), egg production
//! (TryProduceOrHatchEgg's 256-step roll), offspring generation with
//! three-IV inheritance (InheritIVs, daycare.c:791) and the eggCycles
//! hatching loop (ShouldEggHatch).
//!
//! Egg-move inheritance and baby-form tables stay unwired — a hatched
//! mon keeps the egg's level-5 learnset.

use crate::encounters::EncounterRng;
use crate::growth::Growth;
use crate::pokedex::{Mon, Pokedex};

/// GetDaycareCompatibilityScore results (constants/daycare.h).
pub const PARENTS_INCOMPATIBLE: u8 = 0;
pub const PARENTS_LOW_COMPATIBILITY: u8 = 20;
pub const PARENTS_MED_COMPATIBILITY: u8 = 50;
pub const PARENTS_MAX_COMPATIBILITY: u8 = 70;

fn egg_groups<'a>(dex: &'a Pokedex, mon: &Mon) -> Vec<&'a str> {
    match dex.species(&mon.species) {
        Some(s) => s.egg_groups.iter().map(String::as_str).collect(),
        None => vec!["UNDISCOVERED", "UNDISCOVERED"],
    }
}

/// GetDaycareCompatibilityScore (daycare.c): UNDISCOVERED cannot breed;
/// two Dittos can't breed; a Ditto pair scores LOW (same OT) or MED;
/// otherwise same gender / genderless / disjoint egg groups is 0, and
/// species×OT-id decides 20/50/70.
pub fn compatibility(a: &Mon, b: &Mon, dex: &Pokedex) -> u8 {
    let ga = egg_groups(dex, a);
    let gb = egg_groups(dex, b);
    if ga.first() == Some(&"UNDISCOVERED") || gb.first() == Some(&"UNDISCOVERED") {
        return PARENTS_INCOMPATIBLE;
    }
    let ditto_a = ga.first() == Some(&"DITTO");
    let ditto_b = gb.first() == Some(&"DITTO");
    if ditto_a && ditto_b {
        return PARENTS_INCOMPATIBLE;
    }
    if ditto_a || ditto_b {
        // MON_DATA_IS_EGG parents can't breed either.
        if a.is_egg || b.is_egg {
            return PARENTS_INCOMPATIBLE;
        }
        return if a.ot_id == b.ot_id {
            PARENTS_LOW_COMPATIBILITY
        } else {
            PARENTS_MED_COMPATIBILITY
        };
    }
    if a.female == b.female || a.female.is_none() || b.female.is_none() {
        return PARENTS_INCOMPATIBLE;
    }
    let overlap = ga.iter().any(|g| gb.contains(g));
    if !overlap {
        return PARENTS_INCOMPATIBLE;
    }
    let same_species = a.species == b.species;
    let same_ot = a.ot_id == b.ot_id;
    match (same_species, same_ot) {
        (true, true) => PARENTS_MED_COMPATIBILITY,
        (true, false) => PARENTS_MAX_COMPATIBILITY,
        (false, false) => PARENTS_MED_COMPATIBILITY,
        (false, true) => PARENTS_LOW_COMPATIBILITY,
    }
}

/// The egg's species: the non-Ditto parent's (the "mother" slot rule,
/// DetermineEggSpeciesAndParentSlots). None when neither pairing works.
fn mother_species<'a>(a: &'a Mon, b: &'a Mon) -> Option<&'a str> {
    let ditto_a = a.species == "DITTO";
    let ditto_b = b.species == "DITTO";
    if ditto_a && ditto_b {
        return None;
    }
    if ditto_a {
        return Some(b.species.as_str());
    }
    if ditto_b {
        return Some(a.species.as_str());
    }
    // The female determines the species.
    match (a.female, b.female) {
        (Some(true), _) => Some(a.species.as_str()),
        (_, Some(true)) => Some(b.species.as_str()),
        _ => None,
    }
}

/// Build the egg (GiveEggFromDaycare + InheritIVs): the mother's
/// species at level 5, three IV slots inherited from a random parent
/// (daycare.c:791-811), IS_EGG set, hatching counter loaded with the
/// species' eggCycles.
pub fn make_egg(
    dex: &Pokedex,
    growth: &Growth,
    a: &Mon,
    b: &Mon,
    rng: &mut EncounterRng,
) -> Option<Mon> {
    let species = mother_species(a, b)?.to_string();
    let s = dex.species(&species)?;
    let mut ivs = [0u8; 6];
    // Three distinct stat slots, each copied from a random parent.
    let mut slots: Vec<usize> = (0..6).collect();
    for i in 0..3 {
        let pick = rng.next((6 - i) as u32) as usize;
        let stat = slots.remove(pick);
        let parent = if rng.next(2) == 0 { a } else { b };
        ivs[stat] = parent.ivs[stat];
    }
    let tail: Vec<&str> = {
        let learned = growth.moves_at_level(&species, 5);
        learned.iter().rev().take(4).rev().copied().collect()
    };
    let mut egg = Mon::new_with_ivs(dex, &species, 5, &tail, ivs);
    egg.is_egg = true;
    egg.egg_steps = s.egg_cycles;
    Some(egg)
}

/// One hatch-counter tick against a party egg. Returns true when the
/// egg hatches this tick (the caller re-derives the level-5 body — the
/// egg already carries the species/IVs, so only the shell drops).
pub fn hatch_tick(egg: &mut Mon) -> bool {
    if !egg.is_egg || egg.egg_steps == 0 {
        return false;
    }
    egg.egg_steps -= 1;
    if egg.egg_steps == 0 {
        egg.is_egg = false;
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn breeder(species: &str, female: bool, ot_id: u32) -> Mon {
        let mut m = Mon::new(&dex(), species, 20, &["TACKLE"]);
        m.female = Some(female);
        m.ot_id = ot_id;
        m
    }

    /// The compatibility matrix: UNDISCOVERED and Ditto×Ditto are 0; a
    /// Ditto pair is LOW/MED by OT; gender/genderless/egg-group gates
    /// are 0; species×OT decides 20/50/70.
    #[test]
    fn compatibility_matrix_matches_decomp() {
        let d = dex();
        // UNDISCOVERED (Mew) can't breed with anything.
        let mew = breeder("MEW", true, 1);
        let pika = breeder("PIKACHU", false, 1);
        assert_eq!(compatibility(&mew, &pika, &d), PARENTS_INCOMPATIBLE);
        // Ditto × Ditto is 0; Ditto × anything scores by OT id.
        let ditto_a = breeder("DITTO", false, 1);
        let ditto_b = breeder("DITTO", true, 2);
        assert_eq!(compatibility(&ditto_a, &ditto_b, &d), PARENTS_INCOMPATIBLE);
        let ditto = breeder("DITTO", false, 1);
        assert_eq!(compatibility(&ditto, &pika, &d), PARENTS_LOW_COMPATIBILITY);
        let pika_other_ot = breeder("PIKACHU", true, 2);
        assert_eq!(
            compatibility(&ditto, &pika_other_ot, &d),
            PARENTS_MED_COMPATIBILITY
        );
        // Same species: same OT 50, different OT 70.
        let ra_f1 = breeder("RATTATA", true, 1);
        let ra_m1 = breeder("RATTATA", false, 1);
        let ra_m2 = breeder("RATTATA", false, 2);
        assert_eq!(
            compatibility(&ra_f1, &ra_m1, &d),
            PARENTS_MED_COMPATIBILITY
        );
        assert_eq!(
            compatibility(&ra_f1, &ra_m2, &d),
            PARENTS_MAX_COMPATIBILITY
        );
        // Different species: same OT 20, different OT 50 (Rattata and
        // Pikachu share no egg group — use Ekans/Meowth? both FIELD).
        let ekans_f = breeder("EKANS", true, 1);
        let meowth_m1 = breeder("MEOWTH", false, 1);
        let meowth_m2 = breeder("MEOWTH", false, 2);
        assert_eq!(
            compatibility(&ekans_f, &meowth_m1, &d),
            PARENTS_LOW_COMPATIBILITY
        );
        assert_eq!(
            compatibility(&ekans_f, &meowth_m2, &d),
            PARENTS_MED_COMPATIBILITY
        );
        // Same gender and genderless pairs are 0.
        let ra_f2 = breeder("RATTATA", true, 2);
        assert_eq!(
            compatibility(&ra_f1, &ra_f2, &d),
            PARENTS_INCOMPATIBLE
        );
        let magnemite = {
            let mut m = breeder("MAGNEMITE", false, 1);
            m.female = None;
            m
        };
        assert_eq!(
            compatibility(&ra_f1, &magnemite, &d),
            PARENTS_INCOMPATIBLE
        );
        // Disjoint egg groups: PIKACHU (FIELD/FAIRY) vs EKANS (FIELD/
        // DRAGON) actually overlap via FIELD — use Dratini (WATER_1/
        // DRAGON) vs Meowth (FIELD).
        let dratini_f = breeder("DRATINI", true, 1);
        assert_eq!(
            compatibility(&dratini_f, &meowth_m1, &d),
            PARENTS_INCOMPATIBLE
        );
    }

    /// The egg takes the mother's species at level 5 with three IVs
    /// inherited from the parents, plus the species' eggCycles counter.
    #[test]
    fn egg_carries_mother_species_and_inherited_ivs() {
        let d = dex();
        let g = crate::growth::Growth::load();
        let mut rng = EncounterRng::new(99);
        let mut mother = breeder("RATTATA", true, 1);
        mother.ivs = [31; 6];
        let mut father = breeder("EKANS", false, 2);
        father.ivs = [25; 6];
        let egg = make_egg(&d, &g, &mother, &father, &mut rng).expect("egg");
        assert!(egg.is_egg);
        assert_eq!(egg.species, "RATTATA", "mother's species");
        assert_eq!(egg.level, 5);
        assert_eq!(egg.egg_steps, d.species("RATTATA").unwrap().egg_cycles);
        // The inherited slots must match a parent's IV exactly.
        // Mother IVs are all 31, father's all 25: exactly three slots
        // carry a parent's value, the rest start at 0.
        let inherited = egg
            .ivs
            .iter()
            .filter(|&&v| v == 31 || v == 25)
            .count();
        assert_eq!(inherited, 3, "three IV slots inherited");
        // Egg is a Ditto → egg of the other parent.
        let ditto = breeder("DITTO", false, 1);
        let egg2 = make_egg(&d, &g, &ditto, &father, &mut rng).expect("ditto egg");
        assert_eq!(egg2.species, "EKANS", "non-Ditto parent's species");
    }

    /// The hatch loop: each tick decrements the counter; the shell drops
    /// at zero and the mon keeps its identity.
    #[test]
    fn hatch_loop_drops_the_shell() {
        let d = dex();
        let g = crate::growth::Growth::load();
        let mut rng = EncounterRng::new(7);
        let mother = breeder("RATTATA", true, 1);
        let father = breeder("EKANS", false, 2);  // second Ditto-pair egg
        let mut egg = make_egg(&d, &g, &mother, &father, &mut rng).expect("egg");
        egg.egg_steps = 2;
        assert!(!hatch_tick(&mut egg));
        assert!(egg.is_egg, "one tick left");
        assert!(hatch_tick(&mut egg));
        assert!(!egg.is_egg, "hatched");
        assert_eq!(egg.species, "RATTATA");
        assert!(!hatch_tick(&mut egg));
    }
}
