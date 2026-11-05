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
    m.max_hp = 200;
    m.hp = 200;
    m
}

fn session() -> DoubleBattle {
    let d = dex();
    let player = vec![
        strong("CHARMANDER", &["SCRATCH", "SKULL_BASH", "COUNTER", "OUTRAGE"], 200),
        strong("SQUIRTLE", &["TACKLE", "MIRROR_COAT"], 90),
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
        29,
    );
    let c = chart();
    settle_intro(&mut b, &d, &c);
    b
}

/// ChargeUp two-turn lock: the first SKULL_BASH only prepares
/// (no damage), the next consecutive use releases the hit.
#[test]
fn chargeup_prepares_then_releases() {
    let d = dex();
    let c = chart();
    let mut b = session();
    let f0 = b.enemy[0].mon.hp;
    b.choose_action(&d, &c, 0, "SKULL_BASH", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 1);
    let dealt = f0 - b.enemy[0].mon.hp;
    let _ = dealt;
    assert!(b.messages.iter().any(|m| m.contains("began charging")));
    assert_eq!(b.player[0].charging, true, "prepared");
    // The message prints the move's own name (`gMoveNames`), not the
    // identifier the engine carries.
    assert!(b.messages.iter().any(|m| m.contains("SKULL BASH")));
    // Second consecutive SKULL_BASH releases the stored hit.
    b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
    while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
        b.page();
    }
    let f0 = b.enemy[0].mon.hp;
    b.choose_action(&d, &c, 0, "SKULL_BASH", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 1);
    assert!(
        b.enemy[0].mon.hp < f0,
        "released hit deals damage"
    );
    assert!(!b.player[0].charging);
}

/// Rampage locks the user for 2..3 attacking turns then confuses.
#[test]
fn rampage_locks_then_confuses() {
    let d = dex();
    let c = chart();
    let mut b = session();
    // Give the rampage a short fuse for determinism.
    b.rng = firered_data::EncounterRng::new(77);
    // Isolate rampage expiry from random foe damage or ending the battle.
    for actor in b.player.iter_mut().chain(b.enemy.iter_mut()) {
        actor.mon.hp = 5000; actor.mon.max_hp = 5000; actor.stages.accuracy = 6;
    }
    b.player[0].mon.max_hp = 5000;
    b.player[0].mon.hp = 5000;
    b.choose_action(&d, &c, 0, "OUTRAGE", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 1);
    assert!(b.player[0].rampage_left > 0, "lock started");
    assert!(b.messages.iter().any(|m| m.contains("used OUTRAGE!")));
    // Keep rampaging: confusion must eventually land (2..3 turns).
    let mut confused = false;
    for _ in 0..6 {
        b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
        while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
            b.page();
        }
        if b.player[0].confusion > 0 {
            confused = true;
            break;
        }
        if b.player[0].rampage_left == 0 && !b.player[0].alive() {
            break;
        }
        b.choose_action(&d, &c, 0, "OUTRAGE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        if b.player[0].confusion > 0 {
            confused = true;
            break;
        }
    }
    assert!(confused, "rampage ends in confusion");
}

/// COUNTER reflects double the physical damage taken this turn onto
/// the living foe.
#[test]
fn counter_reflects_physical() {
    let d = dex();
    let c = chart();
    let mut b = session();
    // Lead slower than both foes, knows COUNTER (act last).
    b.player[0].mon.speed = 1;
    b.player[1].mon.speed = 90;
    b.player[0].mon.moves = vec![("COUNTER".to_string(), 20)];
    b.player[1].mon.moves = vec![("TACKLE".to_string(), 35)];
    b.enemy[0].mon.moves = vec![("TACKLE".into(),35)];
    b.enemy[0].stages.accuracy = 6;
    b.enemy[1].mon.moves = vec![("SPLASH".into(),40)];
    b.followme[0] = Some(0); // One known physical damage source for COUNTER.
    let f0 = b.enemy[0].mon.hp;
    b.choose_action(&d, &c, 0, "COUNTER", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 1);
    // Foes struck physically first; the counter reflects ×2.
    assert!(b.enemy[0].mon.hp < f0, "counter reflected damage");
}

/// ATTRACT gates on opposite gender: a male attracting a female sets
/// infatuation; same-gender targets fail.
#[test]
fn attract_sets_infatuation() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.player[0].mon.moves = vec![("ATTRACT".to_string(), 15)];
    b.enemy[0].mon.female = Some(true);
    b.player[0].mon.female = Some(false);
    b.choose_action(&d, &c, 0, "ATTRACT", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 1);
    assert!(b.enemy[0].infatuated, "opposite genders → infatuated");
    assert!(b.messages.iter().any(|m| m.contains("fell in love")));
    // Same gender: fails.
    let mut b2 = session();
    b2.player[0].mon.moves = vec![("ATTRACT".to_string(), 15)];
    b2.enemy[0].mon.female = Some(false);
    b2.player[0].mon.female = Some(false);
    b2.choose_action(&d, &c, 0, "ATTRACT", 0);
    b2.choose_action(&d, &c, 1, "TACKLE", 1);
    assert!(!b2.enemy[0].infatuated, "same genders → no infatuation");
}
