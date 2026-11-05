use super::*;

fn board(d: &Pokedex, species: &str) -> DoubleBattle {
    let make = |s| Mon::new(d, s, 30, &["TACKLE", "SPLASH"]);
    let mut b = DoubleBattle::new_trainer(
        d, &[make(species), make("RATTATA"), make("PIDGEY")],
        "TESTER", "TESTER", 30,
        vec![make("MEOWTH"), make("RATTATA"), make("PIDGEY")], 558,
    );
    b.phase = DPhase::Choose { slot: 0 };
    for mon in b.player.iter_mut().chain(b.enemy.iter_mut()) {
        mon.mon.ability = None;
    }
    b
}

#[test]
fn manual_switch_ability_matrix() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for (species, own, trap, pinned) in [
        ("MAGNEMITE", None, "SHADOW_TAG", true),
        ("PIDGEY", None, "SHADOW_TAG", true),
        ("MEOWTH", Some("SHADOW_TAG"), "SHADOW_TAG", true),
        ("MEOWTH", None, "ARENA_TRAP", true),
        ("PIDGEY", None, "ARENA_TRAP", false),
        ("MEOWTH", Some("LEVITATE"), "ARENA_TRAP", false),
        ("MAGNEMITE", None, "MAGNET_PULL", true),
        ("MAGNEMITE", Some("LEVITATE"), "MAGNET_PULL", true),
        ("MEOWTH", None, "MAGNET_PULL", false),
    ] {
        for foe in 0..2 {
            let mut b = board(&d, species);
            b.player[0].mon.ability = own.map(str::to_string);
            b.enemy[foe].mon.ability = Some(trap.into());
            b.choose_switch(&d, &c, 0, 2);
            assert_eq!(b.pending[0].is_none(), pinned, "{species}/{own:?}/{trap}/{foe}");
            if pinned {
                assert!(matches!(b.phase, DPhase::Choose { slot: 0 }));
                assert!(b.messages.last().unwrap().contains(trap));
            }
        }
    }
}

#[test]
fn manual_magnet_pull_checks_partner_but_not_self() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for ability in ["SHADOW_TAG", "ARENA_TRAP", "MAGNET_PULL"] {
        let mut b = board(&d, "MAGNEMITE");
        b.player[1].mon.ability = Some(ability.into());
        b.choose_switch(&d, &c, 0, 2);
        assert_eq!(b.pending[0].is_none(), ability == "MAGNET_PULL");
        if ability == "MAGNET_PULL" {
            assert_eq!(b.messages.last().unwrap(), "RATTATA's MAGNET_PULL\nprevents switching!");
        }
    }
    let mut b = board(&d, "MAGNEMITE");
    b.player[0].mon.ability = Some("MAGNET_PULL".into());
    b.choose_switch(&d, &c, 0, 2);
    assert!(b.pending[0].as_ref().is_some_and(|a| a.is_switch));
}

#[test]
fn ai_magnet_pull_checks_the_entire_field() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for species in ["MAGNETON", "MEOWTH"] {
        for bearer in 0..4 {
            let mut b = board(&d, "RATTATA");
            b.enemy[0].mon = Mon::new(&d, species, 30, &["TACKLE", "SPLASH"]);
            b.enemy[0].mon.ability = None;
            b.enemy[0].perish = 1;
            let (side, slot) = battler_at(bearer);
            b.battler_mut(side, slot).mon.ability = Some("MAGNET_PULL".into());
            b.choose_action(&d, &c, 0, "SPLASH", 0);
            b.choose_action(&d, &c, 1, "SPLASH", 0);
            let withdrew = b.messages.iter().any(|m| m.contains(&format!("withdrew {species}!")));
            assert_eq!(withdrew, species != "MAGNETON", "{species}/{bearer}: {:?}", b.messages);
        }
    }
}

#[test]
fn ai_arena_trap_preserves_original_flying_levitate_bug() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for species in ["PIDGEY", "GASTLY"] {
        let mut b = board(&d, "RATTATA");
        b.enemy[0].mon = Mon::new(&d, species, 30, &["TACKLE", "SPLASH"]);
        b.enemy[0].perish = 1;
        b.player[0].mon.ability = Some("ARENA_TRAP".into());
        b.choose_action(&d, &c, 0, "SPLASH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert!(!b.messages.iter().any(|m| m.contains("withdrew")));
    }
}
