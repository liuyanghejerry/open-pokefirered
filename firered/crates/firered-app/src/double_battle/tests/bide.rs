use super::*;

fn dex() -> Pokedex {
    Pokedex::load()
}

fn chart() -> TypeChart {
    TypeChart::load()
}

fn strong(species: &str, moves: &[&str], speed: u16) -> Mon {
    let mut m = Mon::new(&dex(), species, 40, moves);
    m.speed = speed;
    m.max_hp = 400;
    m.hp = 400;
    m
}

fn session() -> DoubleBattle {
    let d = dex();
    let player = vec![
        strong("CHARMANDER", &["BIDE", "TACKLE"], 200),
        strong("SQUIRTLE", &["TACKLE"], 90),
    ];
    let mut b = DoubleBattle::new_trainer(
        &d,
        &player,
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![
            strong("MEOWTH", &["TACKLE"], 10),
            strong("RATTATA", &["TACKLE"], 20),
        ],
        41,
    );
    let c = chart();
    settle_intro(&mut b, &d, &c);
    b
}

/// BIDE (MoveEffect::Bide): two biding turns absorb the foes' damage,
/// then the release strikes a living foe for double the stored amount.
#[test]
fn bide_absorbs_then_releases_double() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.player[0].mon.moves = vec![("BIDE".to_string(), 10), ("TACKLE".to_string(), 35)];
    // T1: start the bide.
    b.choose_action(&d, &c, 0, "BIDE", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 1);
    assert_eq!(b.player[0].bide_phase, 2);
    assert!(b.messages.iter().any(|m| m.contains("biding its time")));
    // T2: the lock consumes the turn (phase 2 → 3).
    b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
    while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
        b.page();
    }
    b.choose_action(&d, &c, 0, "TACKLE", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 1);
    assert_eq!(b.player[0].bide_phase, 3, "second biding turn; release armed");
    // T3: phase 3 = release armed.
    b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
    while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
        b.page();
    }
    assert_eq!(b.player[0].bide_phase, 3, "release armed");
    // Resolve the release: the stored damage strikes back ×2.
    b.choose_action(&d, &c, 0, "BIDE", 0);
    let stored = b.player[0].bide_stored;
    assert!(stored > 0);
    let (source_side,source_slot)=b.player[0].bide_source.unwrap();
    let f0=b.battler(source_side,source_slot).mon.hp;
    b.player[1].mon.moves=vec![("SPLASH".into(),40)];
    b.choose_action(&d, &c, 1, "SPLASH", 1);
    let db = b;
    assert_eq!(db.battler(source_side,source_slot).mon.hp, f0.saturating_sub((stored * 2).min(u16::MAX as u32) as u16), "third action releases double the stored damage");
    assert!(db.messages.iter().any(|m| m.contains("unleashed")), "{:?}", db.messages);
    assert_eq!(db.player[0].bide_phase, 0);
}

/// BIDE with a counter that never filled: `CANCELLER_BIDE`'s
/// `gTakenDmg == 0` arm (src/battle_util.c:1497-1507) goes to
/// `BattleScript_BideNoEnergyToAttack` (data/battle_scripts_1.s:3275-3281)
/// — the energy line, then `BattleScript_ButItFailed`'s "But it failed!" —
/// with no damage at all. The port used to hand out a flat 1.
#[test]
fn bide_with_no_energy_fails_in_doubles() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.player[0].mon.moves = vec![("BIDE".to_string(), 10), ("TACKLE".to_string(), 35)];
    // Nobody damages anybody, so the counter never fills. GROWL is the
    // move that only moves stat stages — no contact, no damage.
    b.player[1].mon.moves = vec![("GROWL".to_string(), 40)];
    b.enemy[0].mon.moves = vec![("GROWL".to_string(), 40)];
    b.enemy[1].mon.moves = vec![("GROWL".to_string(), 40)];
    // T1: arm the bide.
    b.choose_action(&d, &c, 0, "BIDE", 0);
    b.choose_action(&d, &c, 1, "GROWL", 1);
    assert_eq!(b.player[0].bide_phase, 2);
    // T2: one continuation arms the T3 release (phase 2 → 3).
    for _ in 0..1 {
        b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
        while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
            b.page();
        }
        b.choose_action(&d, &c, 0, "TACKLE", 0);
        b.choose_action(&d, &c, 1, "GROWL", 1);
    }
    assert_eq!(b.player[0].bide_phase, 3, "release armed");
    b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
    while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
        b.page();
    }
    // Resolve the empty release: the energy line, then the failure.
    let f0 = b.enemy[0].mon.hp;
    let f1 = b.enemy[1].mon.hp;
    b.choose_action(&d, &c, 0, "BIDE", 0);
    b.choose_action(&d, &c, 1, "GROWL", 1);
    let db = b;
    assert!(
        db.messages.iter().any(|m| m.contains("unleashed")),
        "{:?}",
        db.messages
    );
    assert!(
        db.messages.iter().any(|m| m == "But it failed!"),
        "{:?}",
        db.messages
    );
    assert_eq!(db.enemy[0].mon.hp, f0, "no damage came out");
    assert_eq!(db.enemy[1].mon.hp, f1, "not even the other foe is scratched");
    assert_eq!(db.player[0].bide_phase, 0, "the bide is spent");
}
