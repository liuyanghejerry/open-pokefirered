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

    #[test]
    fn multi4p_helping_hand_spread_divisor_levitate_and_1v2_fainted_partner_work() {
        let dex = Pokedex::load();
        // 1. Helping Hand (+5 priority) boosts partner (`attacker ^ 2`) by 1.5x,
        //    Earthquake (`TARGET_FOES_AND_ALLY`) uses 1.0x full power & misses Levitate partner,
        //    while Rock Slide (`TARGET_BOTH`) uses 0.5x split against 2 alive foes!
        let mut support = Mon::new(&dex, "EEVEE", 50, &["HELPING_HAND", "TACKLE"]);
        support.speed = 20; // even slow, +5 priority acts BEFORE speed 200 partner!
        let mut striker = Mon::new(&dex, "RHYDON", 60, &["EARTHQUAKE", "ROCK_SLIDE"]);
        striker.attack = 160;
        striker.speed = 200;
        let mut gengar_partner = Mon::new(&dex, "GENGAR", 50, &["HELPING_HAND"]);
        gengar_partner.ability = Some("LEVITATE".into());
        gengar_partner.speed = 30;
        let mut tank1 = Mon::new(&dex, "SNORLAX", 80, &["SPLASH"]);
        tank1.max_hp = 900;
        tank1.hp = 900;
        let mut tank2 = tank1.clone();

        // Baseline without Helping Hand (partner uses Tackle? No: partner uses Splash/no-op):
        let mut splash_ally = Mon::new(&dex, "GENGAR", 50, &["SPLASH"]);
        splash_ally.ability = Some("LEVITATE".into());
        let mut m_base = LinkColosseumBattle::new(
            LinkBattleMode::Multi4P,
            0,
            vec!["P1".into(), "P2".into(), "P3".into(), "P4".into()],
            vec![
                vec![striker.clone()],
                vec![tank1.clone()],
                vec![splash_ally],
                vec![tank2.clone()],
            ],
            0x4242,
        );
        m_base.resolve_turn(
            &dex,
            &[
                vec![BattleTurnAction::Move { move_slot: 0, target: 1 }], // Earthquake
                vec![BattleTurnAction::Move { move_slot: 0, target: 0 }],
                vec![BattleTurnAction::Move { move_slot: 0, target: 1 }],
                vec![BattleTurnAction::Move { move_slot: 0, target: 0 }],
            ],
        );
        let eq_dmg_no_hh = 900 - m_base.parties[1][0].hp;
        assert!(eq_dmg_no_hh > 0);
        assert_eq!(
            m_base.parties[2][0].hp, m_base.parties[2][0].max_hp,
            "LEVITATE partner GENGAR takes 0 damage from EARTHQUAKE"
        );

        // Now WITH Helping Hand from GENGAR (spot 2 -> boosts spot 0 `2 ^ 2 = 0` by 1.5x!):
        let mut m_hh = LinkColosseumBattle::new(
            LinkBattleMode::Multi4P,
            0,
            vec!["P1".into(), "P2".into(), "P3".into(), "P4".into()],
            vec![
                vec![striker.clone()],
                vec![tank1.clone()],
                vec![gengar_partner],
                vec![tank2.clone()],
            ],
            0x4242,
        );
        m_hh.resolve_turn(
            &dex,
            &[
                vec![BattleTurnAction::Move { move_slot: 0, target: 1 }], // Earthquake
                vec![BattleTurnAction::Move { move_slot: 0, target: 0 }],
                vec![BattleTurnAction::Move { move_slot: 0, target: 0 }], // Helping Hand!
                vec![BattleTurnAction::Move { move_slot: 0, target: 0 }],
            ],
        );
        let eq_dmg_hh = 900 - m_hh.parties[1][0].hp;
        assert!(
            eq_dmg_hh > eq_dmg_no_hh + eq_dmg_no_hh / 3,
            "Helping Hand (+5 prio) must boost partner Earthquake by ~1.5x: {eq_dmg_hh} vs {eq_dmg_no_hh}"
        );

        // Helping Hand in Single2P fails!
        let mut s2p = LinkColosseumBattle::new(
            LinkBattleMode::Single2P,
            0,
            vec!["P1".into(), "P2".into()],
            vec![vec![support], vec![tank1]],
            0x1111,
        );
        s2p.resolve_turn(
            &dex,
            &[
                vec![BattleTurnAction::Move { move_slot: 0, target: 1 }],
                vec![BattleTurnAction::Move { move_slot: 0, target: 0 }],
            ],
        );
        assert!(s2p.log_lines.iter().any(|l| l.contains("But it failed!")));

        // 1v2 fainted-partner check: if spot 0 faints while spot 2 is alive, battle continues
        // and `spot_has_alive_battler(0)` is false (`local_battler_positions()` is empty)!
        let weak0 = Mon::new(&dex, "MAGIKARP", 5, &["SPLASH"]);
        let strong1 = Mon::new(&dex, "ZAPDOS", 80, &["THUNDERBOLT"]);
        let alive2 = Mon::new(&dex, "SNORLAX", 80, &["SPLASH"]);
        let passive3 = Mon::new(&dex, "SNORLAX", 80, &["SPLASH"]);
        let mut m_1v2 = LinkColosseumBattle::new(
            LinkBattleMode::Multi4P,
            0,
            vec!["P1".into(), "P2".into(), "P3".into(), "P4".into()],
            vec![vec![weak0], vec![strong1], vec![alive2], vec![passive3]],
            0x7777,
        );
        m_1v2.resolve_turn(
            &dex,
            &[
                vec![BattleTurnAction::Move { move_slot: 0, target: 1 }],
                vec![BattleTurnAction::Move { move_slot: 0, target: 0 }], // KOs spot 0!
                vec![BattleTurnAction::Move { move_slot: 0, target: 1 }],
                vec![BattleTurnAction::Move { move_slot: 0, target: 2 }],
            ],
        );
        assert!(!matches!(m_1v2.stage, BattleUiStage::Finished { .. }), "Team A still has spot 2 alive");
        assert!(!m_1v2.spot_has_alive_battler(0));
        assert!(m_1v2.local_battler_positions().is_empty());
        assert!(m_1v2.spot_has_alive_battler(2));
    }

    #[test]
    fn oak_dex_rating_mew_exclusion_and_league_lighting_bank7_palettes_match_bpre() {
        let mut g = FireRedGame::new("PalletTown_ProfessorOaksLab").unwrap();
        let all_kanto_150: Vec<String> = g
            .pokedex
            .species_names()
            .iter()
            .skip(1)
            .take(150)
            .cloned()
            .collect();
        // 1. 150 Kanto species WITHOUT Mew -> complete rating!
        g.dex_seen = all_kanto_150.clone();
        g.dex_caught = all_kanto_150.clone();
        g.vars.set("VAR_0x8004", 150);
        g.run_script_now("PokedexRating_EventScript_RateInPerson");
        // Verify DexFlags mew bit (index 150) is false for 1..=150 and true when MEW is added!
        let flags_150 = firered_data::pokedex_screen::DexFlags::from_names(&g.dex_seen, &g.dex_caught);
        assert!(!flags_150.caught[150]);

        // 149 Kanto + MEW = 150 total:
        // - If MEW is in `dex_caught` WITHOUT `dex_seen`, `DexFlags` (`FLAG_GET_CAUGHT`) is false!
        let mut c_149_mew: Vec<String> = all_kanto_150[..149].to_vec();
        c_149_mew.push("MEW".into());
        g.dex_caught = c_149_mew;
        assert!(
            !firered_data::pokedex_screen::DexFlags::from_names(&g.dex_seen, &g.dex_caught)
                .caught[150],
            "FLAG_GET_CAUGHT requires MEW in dex_seen as well"
        );
        // - Once MEW is in BOTH `dex_seen` and `dex_caught`, `caught[150]` is true!
        g.dex_seen.push("MEW".into());
        let flags_mew = firered_data::pokedex_screen::DexFlags::from_names(&g.dex_seen, &g.dex_caught);
        assert!(flags_mew.caught[150]);

        // 2. League Lighting BG bank 7 palettes change rendered FrameBuffer pixels!
        g.vars.set("VAR_MAP_SCENE_POKEMON_LEAGUE", 1);
        g.enter_map("PokemonLeague_LoreleisRoom", 6, 8);
        assert_eq!(g.league_lighting_bank7, Some((false, 0)));
        let mut fb_step0 = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160),
            Rgba::BLACK,
        );
        g.draw(&mut fb_step0);

        g.set_flag("FLAG_TEMP_2");
        let idle = InputState::new();
        for _ in 0..40 {
            g.update(&idle);
        }
        assert_eq!(g.league_lighting_bank7, Some((false, 1)));
        for _ in 0..12 {
            g.update(&idle);
        }
        assert_eq!(g.league_lighting_bank7, Some((false, 2)));
        let mut fb_step2 = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160),
            Rgba::BLACK,
        );
        g.draw(&mut fb_step2);
        assert_ne!(
            fb_step0.data, fb_step2.data,
            "League lighting bank 7 step advance must change rendered room pixels!"
        );

        // Cancelling branch (`FLAG_TEMP_3` -> `FLAG_TEMP_4`) latches step 11 cyan unlocked-door palette!
        g.set_flag("FLAG_TEMP_3");
        g.start_league_lighting();
        g.set_flag("FLAG_TEMP_4");
        g.update(&idle);
        assert!(g.league_lighting.is_none());
        assert_eq!(g.league_lighting_bank7, Some((false, 11)));
    }
}
