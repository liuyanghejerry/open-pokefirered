use super::*;

#[test]
fn hatch_rebuild_preserves_only_the_original_identity_fields_and_consumes_two_ivs() {
    let dex = Pokedex::shared();
    let mut egg = Mon::new(dex, "TOGEPI", 31, &["GROWL", "METRONOME", "TOXIC"]);
    egg.apply_personality(0x12345678, dex);
    egg.is_egg = true;
    egg.nickname = "タマゴ".into();
    egg.language = 1;
    egg.ot_id = 123;
    egg.ot_name = "FOREIGN".into();
    egg.ot_female = Some(true);
    egg.met_game = 3;
    egg.markings = 0xb7;
    egg.pokerus = 0x31;
    egg.modern_fateful_encounter = true;
    egg.ivs = [1, 31, 7, 24, 5, 19];
    egg.evs = [85; 6];
    egg.status = Some(crate::StatusCondition::Poison);
    egg.hp = 1;
    egg.pp_ups = [3; 4];
    egg.held_item = Some("ORAN_BERRY".into());
    egg.capture_ball = "MASTER_BALL".into();
    egg.pokeball = 1;
    for (_, pp) in &mut egg.moves {
        *pp = 0;
    }
    let before = egg.clone();
    for seed in [0, 1, 0xabcdef12, u32::MAX] {
        let mut rng = EncounterRng::from_native_state(seed);
        let hatched = hatch_mon(&egg, dex, &mut rng).unwrap();
        let mut expected_rng = EncounterRng::from_native_state(seed);
        expected_rng.next(65536);
        expected_rng.next(65536);
        assert_eq!((rng.state(), rng.calls()), (expected_rng.state(), 2));
        assert_eq!(hatched.personality, egg.personality);
        assert_eq!(hatched.ivs, egg.ivs);
        assert_eq!(
            (
                hatched.met_game,
                hatched.markings,
                hatched.pokerus,
                hatched.modern_fateful_encounter
            ),
            (3, 0xb7, 0x31, true)
        );
        assert!(!hatched.is_egg && !hatched.is_bad_egg);
        assert_eq!(
            (
                hatched.level,
                hatched.language,
                hatched.friendship,
                hatched.met_level
            ),
            (5, 2, 120, 0)
        );
        assert_eq!(hatched.exp, dex.growth().exp_for_level("TOGEPI", 5));
        assert_eq!(hatched.evs, [0; 6]);
        assert_eq!(hatched.pp_ups, [0; 4]);
        assert!(hatched.held_item.is_none());
        assert!(hatched.status.is_none());
        assert!(hatched.nickname.is_empty());
        assert_eq!(hatched.capture_ball, "POKE_BALL");
        assert_eq!(hatched.pokeball, 4);
        assert_eq!(hatched.hp, hatched.max_hp);
        assert_eq!(
            hatched
                .moves
                .iter()
                .map(|(name, _)| name)
                .collect::<Vec<_>>(),
            egg.moves.iter().map(|(name, _)| name).collect::<Vec<_>>()
        );
        for (name, pp) in &hatched.moves {
            assert_eq!(*pp, dex.move_(name).unwrap().pp);
        }
        let mut stats = Mon::new_with_ivs(dex, "TOGEPI", 5, &[], egg.ivs);
        stats.apply_personality(egg.personality, dex);
        assert_eq!(
            (
                hatched.max_hp,
                hatched.attack,
                hatched.defense,
                hatched.speed,
                hatched.sp_atk,
                hatched.sp_def
            ),
            (
                stats.max_hp,
                stats.attack,
                stats.defense,
                stats.speed,
                stats.sp_atk,
                stats.sp_def
            )
        );
    }
    assert_eq!(egg, before, "only the caller commits the rebuilt mon");
}
