use super::*;
use crate::daycare::make_egg;

fn parent(dex: &Pokedex, species: &str, female: bool, ot: u32) -> Mon {
    let mut mon = Mon::new(dex, species, 20, &["TACKLE"]);
    mon.apply_personality(if female { 0 } else { 255 }, dex);
    mon.ot_id = ot;
    mon
}

fn stats(mon: &Mon) -> [u16; 6] {
    [
        mon.max_hp,
        mon.attack,
        mon.defense,
        mon.speed,
        mon.sp_atk,
        mon.sp_def,
    ]
}

#[test]
fn daycare_breeding_matches_original_production_and_receipt_rng() {
    let dex = Pokedex::shared();
    let growth = dex.growth();
    let mut count = 0;
    for line in include_str!("../../../tests/fixtures/daycare_breeding/cases.csv").lines() {
        let (kind, row) = line.split_once(',').unwrap();
        let n: Vec<u32> = row.split(',').map(|n| n.parse().unwrap()).collect();
        let mut rng = EncounterRng::from_native_state(n[0]);
        if kind == "E" {
            let mut a = parent(dex, "RATTATA", true, 1);
            let mut b = parent(dex, "RATTATA", false, 2);
            a.ivs = [1, 2, 3, 4, 5, 6];
            b.ivs = [21, 22, 23, 24, 25, 26];
            let egg = make_egg(dex, &growth, &a, &b, n[1] as u16, &mut rng).unwrap();
            assert_eq!(egg.personality, n[2], "{line}");
            assert_eq!((rng.state(), rng.calls()), (n[3], n[4] as u64), "{line}");
            assert_eq!(egg.ivs.map(u32::from).as_slice(), &n[11..17], "{line}");
            let mut initial = Mon::new_with_ivs(
                dex,
                "RATTATA",
                5,
                &["TACKLE"],
                std::array::from_fn(|i| n[5 + i] as u8),
            );
            initial.apply_personality(n[2], dex);
            assert_eq!(
                stats(&egg),
                stats(&initial),
                "cached stats precede inheritance: {line}"
            );
            assert_eq!(egg.hp, egg.max_hp);
            assert_eq!((egg.level, egg.met_level, egg.language), (5, 0, 1));
            assert!(egg.is_egg);
        } else {
            assert_eq!(kind, "S");
            let mut a = DaycareSlot::store(parent(dex, "RATTATA", n[1] != 0, 1), dex);
            let mut b = DaycareSlot::store(
                parent(
                    dex,
                    if n[1] == 20 { "EKANS" } else { "RATTATA" },
                    false,
                    if n[1] == 70 { 2 } else { 1 },
                ),
                dex,
            );
            assert_eq!(u32::from(compatibility(&a.mon, &b.mon, dex)), n[1]);
            if n[2] == 1 {
                a.mon.species = "NONE".into();
            }
            if n[2] == 2 {
                b.mon.species = "NONE".into();
            }
            a.steps = u32::MAX;
            b.steps = n[3];
            let mut state = BreedingState {
                offspring_personality: if n[2] == 3 { 12345 } else { 0 },
                step_counter: n[4] as u8,
            };
            let mut party: Vec<_> = (0..5)
                .map(|i| {
                    let mut mon = Mon::new(dex, "RATTATA", 5, &["TACKLE"]);
                    mon.is_egg = i != 0;
                    mon.is_bad_egg = i == 1;
                    mon.egg_steps = u16::from(i == 2 || i == 4);
                    mon.friendship = mon.egg_steps as u8;
                    mon
                })
                .collect();
            let result = state.advance(
                [Some(&mut a), Some(&mut b)],
                &mut party,
                false,
                dex,
                &mut rng,
            );
            assert_eq!(
                (
                    u32::from(state.offspring_personality),
                    u32::from(state.step_counter),
                    a.steps,
                    b.steps,
                    rng.state(),
                    rng.calls()
                ),
                (n[5], n[6], n[7], n[8], n[9], u64::from(n[10])),
                "{line}"
            );
            assert_eq!(u32::from(result.produced_egg), n[11], "{line}");
            assert_eq!(u32::from(result.hatch.is_some()), n[12], "{line}");
            assert_eq!(result.hatch.map_or(999, |i| i as u32), n[13], "{line}");
            assert_eq!(
                (
                    u32::from(party[2].friendship),
                    u32::from(party[4].friendship)
                ),
                (n[14], n[15]),
                "{line}"
            );
            assert!(
                party[1..].iter().all(|egg| egg.is_egg),
                "readiness is not hatching"
            );
            state.remove_egg();
            assert_eq!(state, BreedingState::default());
        }
        count += 1;
    }
    assert_eq!(count, 2048);
}

#[test]
fn daycare_receipt_selects_species_from_saved_gender_bit_without_an_extra_roll() {
    let dex = Pokedex::shared();
    for (mother, female_species, male_species) in [
        ("NIDORAN_F", "NIDORAN_F", "NIDORAN_M"),
        ("ILLUMISE", "ILLUMISE", "VOLBEAT"),
    ] {
        for (low, species) in [
            (1, female_species),
            (0x8000, male_species),
            (0xfffe, male_species),
        ] {
            for reverse in [false, true] {
                let a = parent(dex, mother, true, 1);
                let b = parent(dex, "DITTO", false, 2);
                let (a, b) = if reverse { (&b, &a) } else { (&a, &b) };
                let mut rng = EncounterRng::from_native_state(123);
                let egg = make_egg(dex, &dex.growth(), a, b, low, &mut rng).unwrap();
                assert_eq!(egg.species, species);
                assert_eq!(egg.personality as u16, low);
                assert_eq!(rng.calls(), 9);
            }
        }
    }
}

#[test]
fn daycare_move_inheritance_uses_parent_roles_and_ignores_remaining_pp() {
    let dex = Pokedex::shared();
    for ditto in [false, true] {
        for reverse in [false, true] {
            let mut mother = parent(dex, if ditto { "DITTO" } else { "PIKACHU" }, true, 1);
            mother.moves = vec![("PRESENT".into(), 15)]; // Only a father's egg move may pass.
            let mut father = parent(dex, "RAICHU", false, 2);
            father.moves = vec![("BIDE".into(), 0), ("TOXIC".into(), 0)];
            let (a, b) = if reverse {
                (&father, &mother)
            } else {
                (&mother, &father)
            };
            let egg = make_egg(
                dex,
                &dex.growth(),
                a,
                b,
                1,
                &mut EncounterRng::from_native_state(1),
            )
            .unwrap();
            assert_eq!(egg.species, "PICHU");
            assert!(egg
                .moves
                .iter()
                .any(|(m, pp)| m == "BIDE" && *pp == dex.move_(m).unwrap().pp));
            assert!(egg
                .moves
                .iter()
                .any(|(m, pp)| m == "TOXIC" && *pp == dex.move_(m).unwrap().pp));
            assert!(!egg.moves.iter().any(|(m, _)| m == "PRESENT"));
            assert_eq!(
                egg.known_moves,
                egg.moves.iter().map(|(m, _)| m.clone()).collect::<Vec<_>>()
            );
        }
    }
}

#[test]
fn daycare_compatibility_uses_species_and_personality_not_cached_gender() {
    let dex = Pokedex::shared();
    let mut a = parent(dex, "RATTATA", true, 1);
    let b = parent(dex, "RATTATA", false, 2);
    a.female = Some(false);
    assert_eq!(compatibility(&a, &b, dex), 70);
    a.personality = 255;
    a.female = Some(true);
    assert_eq!(compatibility(&a, &b, dex), 0);
}

#[test]
fn daycare_legacy_pending_egg_suppresses_production_without_rng() {
    let dex = Pokedex::shared();
    let mut a = DaycareSlot::store(parent(dex, "RATTATA", true, 1), dex);
    let mut b = DaycareSlot::store(parent(dex, "RATTATA", false, 2), dex);
    b.steps = 254;
    let mut state = BreedingState::default();
    let mut rng = EncounterRng::from_native_state(0);
    assert_eq!(
        state.advance([Some(&mut a), Some(&mut b)], &mut [], true, dex, &mut rng),
        StepResult::default()
    );
    assert_eq!(rng.calls(), 0);
    assert!(!state.has_pending_egg());
}

#[test]
fn daycare_original_iv_removal_can_inherit_the_same_stat_twice() {
    let dex = Pokedex::shared();
    let mut a = parent(dex, "RATTATA", true, 1);
    let mut b = parent(dex, "RATTATA", false, 2);
    a.ivs = [1, 2, 3, 4, 5, 6];
    b.ivs = [21, 22, 23, 24, 25, 26];
    let mut rng = EncounterRng::from_native_state(36);
    let egg = make_egg(dex, &dex.growth(), &a, &b, 1, &mut rng).unwrap();
    // Original C seed 36 selects HP, Defense, Defense, all from parent 1.
    let line = include_str!("../../../tests/fixtures/daycare_breeding/cases.csv")
        .lines()
        .find(|line| line.starts_with("E,36,"))
        .unwrap();
    let n: Vec<u32> = line
        .split(',')
        .skip(1)
        .map(|n| n.parse().unwrap())
        .collect();
    let mut expected: [u8; 6] = std::array::from_fn(|i| n[5 + i] as u8);
    expected[0] = 21;
    expected[2] = 23;
    assert_eq!(egg.ivs, expected);
    assert_eq!(rng.calls(), 9);
}
