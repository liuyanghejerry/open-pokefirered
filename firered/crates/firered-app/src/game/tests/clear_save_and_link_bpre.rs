#[cfg(test)]
mod clear_save_and_link_bpre_tests {
    use super::*;
    use crate::clear_save_screen::{ClearSaveScreen, Phase as ClearPhase};
    use crate::link_session::{
        is_poke_jump_species, BattleTurnAction, BattleUiStage, LinkBattleMode,
        LinkColosseumBattle, POKE_JUMP_SPECIES,
    };

    #[test]
    fn clear_save_screen_defaults_to_no_and_only_yes_erases_save() {
        let mut s = ClearSaveScreen::new();
        let mut idle = InputState::new();
        while !s.ready() {
            idle.begin_frame();
            assert!(!s.tick(&idle, || panic!("must not clear during init")));
        }
        assert_eq!(s.phase(), ClearPhase::YesNo);
        assert_eq!(s.cursor(), 1, "cursor starts on NO (1)");
        assert_eq!(s.message(), "Clear all save data areas?");

        // Confirming NO triggers SoftReset WITHOUT calling clear_save_data.
        let mut press_a = InputState::new();
        press_a.begin_frame();
        press_a.press(GbButton::A);
        let mut saw_clear = false;
        assert!(!s.tick(&press_a, || saw_clear = true));
        assert!(!s.take_sounds().is_empty(), "SE_SELECT queued");
        let mut saw_reset = false;
        for _ in 0..30 {
            idle.begin_frame();
            if s.tick(&idle, || saw_clear = true) {
                saw_reset = true;
                break;
            }
        }
        assert!(!saw_clear && saw_reset, "NO must reset without clearing save");

        // Moving Up to YES (0) and pressing A invokes clear_save_data then SoftReset.
        let mut s2 = ClearSaveScreen::new();
        while !s2.ready() {
            idle.begin_frame();
            s2.tick(&idle, || {});
        }
        let mut press_up = InputState::new();
        press_up.begin_frame();
        press_up.press(GbButton::Up);
        assert!(!s2.tick(&press_up, || {}));
        assert_eq!(s2.cursor(), 0, "cursor moved to YES (0)");
        let mut cleared = false;
        assert!(!s2.tick(&press_a, || cleared = true));
        assert!(cleared, "YES immediately clears save data");
        assert_eq!(s2.message(), "Clearing data‥\nPlease wait.");
        let mut reset_after_clear = false;
        for _ in 0..30 {
            idle.begin_frame();
            if s2.tick(&idle, || {}) {
                reset_after_clear = true;
                break;
            }
        }
        assert!(reset_after_clear);
    }

    #[test]
    fn all_twelve_link_trade_evolutions_everstone_and_national_dex_gate_match_bpre() {
        let dex = Pokedex::load();
        let growth = dex.growth();
        let cases: &[(&str, Option<&str>, &str, bool)] = &[
            ("KADABRA", None, "ALAKAZAM", false),
            ("MACHOKE", None, "MACHAMP", false),
            ("GRAVELER", None, "GOLEM", false),
            ("HAUNTER", None, "GENGAR", false),
            ("POLIWHIRL", Some("KINGS_ROCK"), "POLITOED", true),
            ("SLOWPOKE", Some("KINGS_ROCK"), "SLOWKING", true),
            ("ONIX", Some("METAL_COAT"), "STEELIX", true),
            ("SCYTHER", Some("METAL_COAT"), "SCIZOR", true),
            ("SEADRA", Some("DRAGON_SCALE"), "KINGDRA", true),
            ("PORYGON", Some("UP_GRADE"), "PORYGON2", true),
            ("CLAMPERL", Some("DEEP_SEA_TOOTH"), "HUNTAIL", true),
            ("CLAMPERL", Some("DEEP_SEA_SCALE"), "GOREBYSS", true),
        ];

        for &(from, item, expected_to, consumes_item) in cases {
            // 1. Everstone blocks every trade evolution.
            let mut blocked = Mon::new(&dex, from, 30, &["TACKLE"]);
            blocked.held_item = Some("EVERSTONE".into());
            assert_eq!(growth.evolve_trade_scene(&mut blocked, true), None);

            // 2. With National Dex enabled, evolves and consumes catalyst item.
            let mut mon = Mon::new(&dex, from, 30, &["TACKLE"]);
            mon.held_item = item.map(str::to_string);
            let target = growth.evolve_trade_scene(&mut mon, true);
            assert_eq!(target.as_deref(), Some(expected_to), "{from} -> {expected_to}");
            if consumes_item {
                assert_eq!(mon.held_item, None, "{from} catalyst item consumed");
            }
        }

        // 3. Pre-National-Dex cross-gen trade item (`SCYTHER + METAL_COAT -> SCIZOR`)
        // returns target so `EvolutionScene` starts and stops at `dex_locked`, WITHOUT
        // consuming `METAL_COAT` (`src/pokemon.c:5125-5133`)!
        let mut scyther = Mon::new(&dex, "SCYTHER", 30, &["SLASH"]);
        scyther.held_item = Some("METAL_COAT".into());
        assert_eq!(
            growth.evolve_trade_scene(&mut scyther, false).as_deref(),
            Some("SCIZOR")
        );
        assert_eq!(
            scyther.held_item.as_deref(),
            Some("METAL_COAT"),
            "pre-National-Dex stop must keep METAL_COAT intact"
        );
    }

    #[test]
    fn poke_jump_species_table_has_exact_100_bpre_entries_and_party_filter() {
        assert_eq!(POKE_JUMP_SPECIES.len(), 100);
        for ok in ["BULBASAUR", "PIKACHU", "NIDORAN_F", "NIDORAN_M", "MEOWTH", "BAGON"] {
            assert!(is_poke_jump_species(ok), "{ok} must be Jump-eligible");
        }
        for bad in ["CHARIZARD", "BLASTOISE", "DODRIO", "GYARADOS", "DIGLETT", "PIDGEY", "MEWTWO"] {
            assert!(!is_poke_jump_species(bad), "{bad} must NOT be Jump-eligible");
        }
    }

    #[test]
    fn link_colosseum_battle_resolves_single_double_and_4p_multi_lockstep() {
        let dex = Pokedex::load();
        let m_fast = Mon::new(&dex, "JOLTEON", 60, &["THUNDERBOLT"]);
        let m_weak = Mon::new(&dex, "GYARADOS", 20, &["SPLASH"]);
        let mut b = LinkColosseumBattle::new(
            LinkBattleMode::Single2P,
            0,
            vec!["RED".into(), "BLUE".into()],
            vec![vec![m_fast.clone()], vec![m_weak.clone()]],
            0x1234,
        );
        b.resolve_turn(
            &dex,
            &[
                vec![BattleTurnAction::Move { move_slot: 0, target: 1 }],
                vec![BattleTurnAction::Move { move_slot: 0, target: 0 }],
            ],
        );
        assert!(
            matches!(b.stage, BattleUiStage::Finished { outcome: 1, .. }),
            "Player 0 won 2P Single: {:?}",
            b.stage
        );

        // 4P Multi: Team A (spots 0 & 2) vs Team B (spots 1 & 3)
        let mut m4 = LinkColosseumBattle::new(
            LinkBattleMode::Multi4P,
            3, // Spot 3 = Team B!
            vec!["RED".into(), "BLUE".into(), "LEAF".into(), "GREEN".into()],
            vec![
                vec![m_weak.clone()],
                vec![m_fast.clone()],
                vec![m_weak.clone()],
                vec![m_fast],
            ],
            0x5678,
        );
        m4.resolve_turn(
            &dex,
            &[
                vec![BattleTurnAction::Move { move_slot: 0, target: 1 }],
                vec![BattleTurnAction::Move { move_slot: 0, target: 0 }],
                vec![BattleTurnAction::Move { move_slot: 0, target: 3 }],
                vec![BattleTurnAction::Move { move_slot: 0, target: 2 }],
            ],
        );
        assert!(
            matches!(m4.stage, BattleUiStage::Finished { outcome: 1, .. }),
            "Spot 3 (Team B) won 4P Multi when Spots 0 & 2 fainted: {:?}",
            m4.stage
        );
    }
}
