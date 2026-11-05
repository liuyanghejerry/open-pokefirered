//! Day-Care breeding (src/daycare.c): egg-group compatibility with the
//! Ditto special cases (GetDaycareCompatibilityScore), egg production
//! (TryProduceOrHatchEgg's 256-step roll), offspring generation with
//! three-IV inheritance (InheritIVs, daycare.c:791) and the eggCycles
//! hatching loop (ShouldEggHatch).
//!
//! The persistent pending marker and step cadence live in `breeding`; the
//! complete offspring is created only when the field script gives the egg.

use crate::encounters::EncounterRng;
use crate::growth::Growth;
use crate::pokedex::{Gender, Mon, Pokedex};

mod boarding;
mod breeding;
pub use breeding::{BreedingState, StepResult};
mod hatching;
pub use hatching::hatch_mon;
mod mail;
pub use mail::DaycareMail;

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
        return if a.ot_id == b.ot_id {
            PARENTS_LOW_COMPATIBILITY
        } else {
            PARENTS_MED_COMPATIBILITY
        };
    }
    let genders = [a.gender_with(dex), b.gender_with(dex)];
    if genders[0] == genders[1] || genders.contains(&Gender::Genderless) {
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

/// DetermineEggSpeciesAndParentSlots: species is selected before swapping a
/// male/genderless non-Ditto parent into the father slot for move inheritance.
fn parent_slots(a: &Mon, b: &Mon, dex: &Pokedex) -> Option<[usize; 2]> {
    let parents = [a, b];
    let mut slots = None;
    for (i, parent) in parents.iter().enumerate() {
        if parent.species == "DITTO" {
            slots = Some([i ^ 1, i]);
        } else if parent.gender_with(dex) == Gender::Female {
            slots = Some([i, i ^ 1]);
        }
    }
    slots
}

/// gEggMoves (data/pokemon/egg_moves.h): 166 species carry egg-move
/// pools.
fn egg_moves() -> &'static std::collections::BTreeMap<String, Vec<String>> {
    static TABLE: std::sync::OnceLock<std::collections::BTreeMap<String, Vec<String>>> =
        std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        serde_json::from_str(include_str!("../../../assets/egg_moves.json"))
            .expect("egg_moves parse")
    })
}

/// GiveMoveToMon / DeleteFirstMoveAndGiveMoveToMon: append, dropping the
/// oldest move when the four slots are full.
fn give_move(egg: &mut Mon, mv: &str, dex: &Pokedex) {
    if egg.moves.iter().any(|(n, _)| n == mv) {
        return;
    }
    if egg.moves.len() >= 4 {
        egg.moves.remove(0);
    }
    let pp = dex.move_(mv).map(|m| m.pp).unwrap_or(10);
    egg.moves.push((mv.to_string(), pp));
    egg.known_moves = egg.moves.iter().map(|(name, _)| name.clone()).collect();
}

/// BuildEggMoveset (daycare.c:888): the egg opens with its level-5
/// learnset, then (a) the father's moves that are in the baby's egg-move
/// pool, (b) the father's compatible TM/HM moves, and (c) moves shared by
/// both parents that also appear in the baby's level-up learnset.
pub fn build_egg_moveset(
    egg: &mut Mon,
    mother: &Mon,
    father: &Mon,
    dex: &Pokedex,
    growth: &Growth,
) {
    let baby = egg.species.clone();
    let egg_pool = egg_moves().get(&baby).cloned().unwrap_or_default();
    // (a) father's egg moves.
    for (name, _) in father.moves.iter().take(4) {
        if name.is_empty() || name == "NONE" {
            break;
        }
        if egg_pool.contains(name) {
            give_move(egg, name, dex);
        }
    }
    // (b) Father's TM/HM moves the baby can learn (CanMonLearnTMHM).
    for (name, _) in father.moves.iter().take(4) {
        if !name.is_empty() && name != "NONE" && dex.can_learn_tmhm(&baby, name) {
            give_move(egg, name, dex);
        }
    }
    // (c) moves shared by both parents that are in the baby's learnset.
    let shared: Vec<String> = father
        .moves
        .iter()
        .take(4)
        .take_while(|(n, _)| !n.is_empty() && n != "NONE")
        .filter(|(n, _)| mother.moves.iter().take(4).any(|(m, _)| m == n))
        .map(|(n, _)| n.clone())
        .collect();
    for name in shared {
        let in_learnset = growth
            .moves_at_level(&baby, 100)
            .into_iter()
            .any(|lv| lv == name);
        if in_learnset {
            give_move(egg, &name, dex);
        }
    }
}

/// AlterEggSpeciesWithIncenseItem (daycare.c): WYNAUT needs a parent
/// holding LAX_INCENSE (else WOBBUFFET) and AZURILL needs SEA_INCENSE
/// (else MARILL).
fn incense_fallback(species: &str, mother: &Mon, father: &Mon) -> String {
    let held = |m: &Mon, item: &str| m.held_behavior() == Some(item);
    match species {
        "WYNAUT" if !held(mother, "LAX_INCENSE") && !held(father, "LAX_INCENSE") => {
            "WOBBUFFET".to_string()
        }
        "AZURILL" if !held(mother, "SEA_INCENSE") && !held(father, "SEA_INCENSE") => {
            "MARILL".to_string()
        }
        other => other.to_string(),
    }
}

/// GiveEggFromDaycare: complete the saved low personality half at receipt,
/// create the base level-5 mon, then inherit IVs and moves. The field owner
/// supplies player OT/met data without consuming additional random numbers.
pub fn make_egg(
    dex: &Pokedex,
    growth: &Growth,
    a: &Mon,
    b: &Mon,
    offspring_personality: u16,
    rng: &mut EncounterRng,
) -> Option<Mon> {
    if offspring_personality == 0 {
        return None;
    }
    let parents = [a, b];
    let [mut mother, mut father] = parent_slots(a, b, dex)?;
    let mut species = growth.baby_species(&parents[mother].species);
    if offspring_personality & 0x8000 != 0 {
        species = match species.as_str() {
            "NIDORAN_F" => "NIDORAN_M".into(),
            "ILLUMISE" => "VOLBEAT".into(),
            _ => species,
        };
    }
    if parents[father].species == "DITTO" && parents[mother].gender_with(dex) != Gender::Female {
        std::mem::swap(&mut mother, &mut father);
    }
    species = incense_fallback(&species, a, b);
    let entry = dex.species(&species)?;
    let personality = u32::from(offspring_personality) | (rng.next(0x1_0000) << 16);
    let mut egg = create_level_five_mon(dex, growth, &species, personality, rng);
    // Original InheritIVs writes boxed IVs after CreateMon has calculated
    // party stats. Those cached stats are recalculated when the egg hatches.
    inherit_ivs(&mut egg, parents, rng);
    build_egg_moveset(&mut egg, parents[mother], parents[father], dex, growth);
    egg.is_egg = true;
    egg.egg_steps = entry.egg_cycles;
    egg.friendship = entry.egg_cycles as u8;
    egg.language = 1;
    egg.nickname = "タマゴ".into();
    egg.met_level = 0;
    Some(egg)
}

/// CreateMon with fixed personality and random IVs, shared by receipt and
/// CreatedHatchedMon. Player OT/met fields are supplied by the field owner.
fn create_level_five_mon(dex: &Pokedex, growth: &Growth, species: &str,
    personality: u32, rng: &mut EncounterRng) -> Mon {
    let iv1 = rng.next(0x1_0000);
    let iv2 = rng.next(0x1_0000);
    let ivs = [
        iv1 & 31,
        (iv1 >> 5) & 31,
        (iv1 >> 10) & 31,
        iv2 & 31,
        (iv2 >> 5) & 31,
        (iv2 >> 10) & 31,
    ]
    .map(|iv| iv as u8);
    let moves = growth.initial_moveset_at_level(species, 5);
    let mut egg = Mon::new_with_ivs(dex, species, 5, &moves, ivs);
    egg.apply_personality(personality, dex);
    egg.hp = egg.max_hp;
    egg
}

fn inherit_ivs(egg: &mut Mon, parents: [&Mon; 2], rng: &mut EncounterRng) {
    let mut available = [0usize, 1, 2, 3, 4, 5];
    let mut selected = [0; 3];
    for (i, stat) in selected.iter_mut().enumerate() {
        *stat = available[rng.next((6 - i) as u32) as usize];
        // Preserve the original RemoveIVIndexFromList bug: its argument is
        // the stat value, but is used as an index into the compacted list.
        // The trailing entries are not cleared; a stat can be selected twice.
        available[*stat] = 0xff;
        let old = available;
        let mut dest = 0;
        for value in old {
            if value != 0xff {
                available[dest] = value;
                dest += 1;
            }
        }
    }
    let which_parent = std::array::from_fn::<_, 3, _>(|_| rng.next(2) as usize);
    for (stat, parent) in selected.into_iter().zip(which_parent) {
        egg.ivs[stat] = parents[parent].ivs[stat];
    }
}

/// One hatch-counter tick against a party egg. Returns true when the
/// egg is ready. Only the hatch scene may remove its shell or replace its
/// identity; later party eggs are not processed after the first ready egg.
pub fn hatch_tick(egg: &mut Mon) -> bool {
    if !egg.is_egg || egg.is_bad_egg {
        return false;
    }
    // TryProduceOrHatchEgg tests zero before decrementing the cycle count.
    if egg.egg_steps == 0 {
        return true;
    }
    egg.egg_steps -= 1;
    egg.friendship = egg.egg_steps as u8;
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
        m.apply_personality(if female { 0 } else { 255 }, &dex());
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
        assert_eq!(compatibility(&ra_f1, &ra_m1, &d), PARENTS_MED_COMPATIBILITY);
        assert_eq!(compatibility(&ra_f1, &ra_m2, &d), PARENTS_MAX_COMPATIBILITY);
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
        assert_eq!(compatibility(&ra_f1, &ra_f2, &d), PARENTS_INCOMPATIBLE);
        let magnemite = {
            let mut m = breeder("MAGNEMITE", false, 1);
            m.female = None;
            m
        };
        assert_eq!(compatibility(&ra_f1, &magnemite, &d), PARENTS_INCOMPATIBLE);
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
        let egg = make_egg(&d, &g, &mother, &father, 1, &mut rng).expect("egg");
        assert!(egg.is_egg);
        assert_eq!(egg.species, "RATTATA", "mother's species");
        assert_eq!(egg.level, 5);
        assert_eq!(egg.egg_steps, d.species("RATTATA").unwrap().egg_cycles);
        assert_eq!(
            rng.calls(),
            9,
            "PID high, packed IVs, selections, then parents"
        );
        assert_eq!(egg.personality as u16, 1, "pending low half is retained");
        assert!(egg.ivs.iter().all(|iv| *iv <= 31));
        // Egg is a Ditto → egg of the other parent.
        let ditto = breeder("DITTO", false, 1);
        let egg2 = make_egg(&d, &g, &ditto, &father, 1, &mut rng).expect("ditto egg");
        assert_eq!(egg2.species, "EKANS", "non-Ditto parent's species");
    }

    /// The egg's four base moves come from the one `CreateMon` rule:
    /// `CreateEgg` is `CreateMon(..., EGG_HATCH_LEVEL == 5, ...)`
    /// (src/daycare.c:1087-1091) → `GiveBoxMonInitialMoveset`. `baby_species`
    /// always lands on a species the two rules agree on at L5 (every baby
    /// form's level-5 prefix is at most four rows and has no repeats), so
    /// M1070's switch of `make_egg` to the helper is behaviour-neutral for
    /// every egg the game can produce; the only species where the raw learnset
    /// tail and the rule differ at L5 are evolved forms, which can never be
    /// an egg.
    #[test]
    fn egg_base_moves_follow_give_box_mon_initial_moveset() {
        let d = dex();
        let g = crate::growth::Growth::load();
        let mut babies = 0;
        for species in d.species_names() {
            let tail: Vec<&str> = g
                .moves_at_level(&species, 5)
                .iter()
                .rev()
                .take(4)
                .rev()
                .copied()
                .collect();
            let want = g.initial_moveset_at_level(&species, 5);
            if tail != want {
                assert_ne!(
                    g.baby_species(&species),
                    species,
                    "{species} differs at L5 but is not an evolved form"
                );
                continue;
            }
            if g.baby_species(&species) == species {
                babies += 1;
            }
        }
        assert!(babies > 200, "the dex's baby forms ({babies})");
    }

    /// GetEggSpecies: the baby-most form of the mother's line.
    #[test]
    fn baby_species_walks_the_chain() {
        let g = crate::growth::Growth::load();
        assert_eq!(g.baby_species("RAICHU"), "PICHU");
        assert_eq!(g.baby_species("PIKACHU"), "PICHU");
        assert_eq!(g.baby_species("CHARMANDER"), "CHARMANDER");
        assert_eq!(g.baby_species("BLASTOISE"), "SQUIRTLE");
    }

    /// BuildEggMoveset pass (a): the father's moves that sit in the
    /// baby's egg-move pool are handed to the egg.
    #[test]
    fn father_egg_moves_pass_down() {
        let d = dex();
        let g = crate::growth::Growth::load();
        let mut rng = EncounterRng::new(5);
        let mother = breeder("PIKACHU", true, 1);
        let mut father = breeder("RAICHU", false, 2);
        // BIDE is in PICHU's egg-move pool (egg_moves.h).
        father.moves = vec![("BIDE".to_string(), 10), ("TACKLE".to_string(), 35)];
        let egg = make_egg(&d, &g, &mother, &father, 1, &mut rng).expect("egg");
        assert_eq!(egg.species, "PICHU", "baby form of the Pikachu line");
        assert!(
            egg.moves.iter().any(|(n, _)| n == "BIDE"),
            "father's egg move inherited: {:?}",
            egg.moves
        );
        assert!(egg.moves.len() <= 4);
    }

    /// BuildEggMoveset pass (c): a move shared by both parents that is
    /// also in the baby's level-up learnset is handed down.
    #[test]
    fn shared_parent_move_passes_down() {
        let d = dex();
        let g = crate::growth::Growth::load();
        let mut rng = EncounterRng::new(11);
        let mut mother = breeder("RATTATA", true, 1);
        mother.moves = vec![("QUICK_ATTACK".to_string(), 30)];
        let mut father = breeder("RATTATA", false, 2);
        father.moves = vec![("QUICK_ATTACK".to_string(), 30)];
        let egg = make_egg(&d, &g, &mother, &father, 1, &mut rng).expect("egg");
        assert!(
            egg.moves.iter().any(|(n, _)| n == "QUICK_ATTACK"),
            "shared learnset move inherited: {:?}",
            egg.moves
        );
    }

    /// BuildEggMoveset pass (b): the father's TM moves the baby can
    /// learn (CanMonLearnTMHM via the tmhm bitfield) pass down.
    #[test]
    fn father_tm_moves_pass_down() {
        let d = dex();
        let g = crate::growth::Growth::load();
        assert!(d.can_learn_tmhm("BULBASAUR", "TOXIC"));
        assert!(!d.can_learn_tmhm("RATTATA", "GIGA_DRAIN"), "compat bit off");
        assert!(d.can_learn_tmhm("BULBASAUR", "CUT"), "HM01 cut");
        assert!(!d.can_learn_tmhm("BULBASAUR", "FLY"), "HM02 fly off");
        let mut rng = EncounterRng::new(21);
        let mother = breeder("BULBASAUR", true, 1);
        let mut father = breeder("VENUSAUR", false, 2);
        // SLUDGE_BOMB = TM36, compatible with the BULBASAUR line.
        father.moves = vec![("SLUDGE_BOMB".to_string(), 15), ("TACKLE".to_string(), 35)];
        let egg = make_egg(&d, &g, &mother, &father, 1, &mut rng).expect("egg");
        assert!(
            egg.moves.iter().any(|(n, _)| n == "SLUDGE_BOMB"),
            "father's TM move inherited: {:?}",
            egg.moves
        );
    }

    /// Incense-gated baby forms (AlterEggSpeciesWithIncenseItem):
    /// without LAX_INCENSE a Wobbuffet pair yields WOBBUFFET; with it,
    /// WYNAUT. The Nidoran line flips gender by coin.
    #[test]
    fn incense_gates_wynaut_and_azurill() {
        let d = dex();
        let g = crate::growth::Growth::load();
        let mut rng = EncounterRng::new(3);
        let mut wob_f = breeder("WOBBUFFET", true, 1);
        let wob_m = breeder("WOBBUFFET", false, 2);
        let egg = make_egg(&d, &g, &wob_f, &wob_m, 1, &mut rng).expect("egg");
        assert_eq!(egg.species, "WOBBUFFET", "no incense → base form");
        wob_f.held_item = Some("LAX_INCENSE".to_string());
        let egg2 = make_egg(&d, &g, &wob_f, &wob_m, 1, &mut rng).expect("egg2");
        assert_eq!(egg2.species, "WYNAUT", "LAX_INCENSE gates the baby");
        // Nidoran gender coin: both outcomes are valid Nidoran.
        let nido_f = breeder("NIDORAN_F", true, 1);
        let nido_m = breeder("NIDORAN_M", false, 2);
        let egg3 = make_egg(&d, &g, &nido_f, &nido_m, 1, &mut rng).unwrap();
        assert!(matches!(egg3.species.as_str(), "NIDORAN_F" | "NIDORAN_M"));
    }

    /// The hatch loop: each tick decrements the counter; the shell drops
    /// at zero and the mon keeps its identity.
    #[test]
    fn hatch_loop_reports_readiness_without_changing_the_shell() {
        let d = dex();
        let g = crate::growth::Growth::load();
        let mut rng = EncounterRng::new(7);
        let mother = breeder("RATTATA", true, 1);
        let father = breeder("EKANS", false, 2); // second Ditto-pair egg
        let mut egg = make_egg(&d, &g, &mother, &father, 1, &mut rng).expect("egg");
        egg.egg_steps = 2;
        assert!(!hatch_tick(&mut egg));
        assert!(egg.is_egg, "one tick left");
        assert!(!hatch_tick(&mut egg));
        assert!(egg.is_egg, "zero cycles waits for the next counter tick");
        assert!(hatch_tick(&mut egg));
        assert!(egg.is_egg, "the hatch scene owns dropping the shell");
        assert_eq!(egg.species, "RATTATA");
        assert!(hatch_tick(&mut egg), "still ready until the scene commits");
    }
}
