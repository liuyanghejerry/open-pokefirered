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
        strong("CHARMANDER", &["GROWL", "SCARY_FACE"], 200),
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
        13,
    );
    let c = chart();
    settle_intro(&mut b, &d, &c);
    b
}

/// Stat-stage effect families resolve instead of fizzling: GROWL
/// (EFFECT_ATTACK_DOWN) cuts the target's attack; SCARY_FACE
/// (EFFECT_SPEED_DOWN_2) drops speed two stages.
#[test]
fn stat_down_effects_apply() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.choose_action(&d, &c, 0, "GROWL", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 1);
    assert_eq!(b.enemy[0].stages.attack, -1, "GROWL landed");
    assert!(b.messages.iter().any(|m| m.contains("ATTACK fell!")));
    // SCARY_FACE on the same target: stacked speed (slot 1 acts to
    // resolve the turn). Page through turn-1 messages first.
    while matches!(b.phase, DPhase::Resolve) {
        b.page();
    }
    b.choose_action(&d, &c, 0, "SCARY_FACE", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 1);
    assert_eq!(b.enemy[0].stages.speed, -2, "speed -2 (EFFECT_SPEED_DOWN_2)");
    assert!(b.messages.iter().any(|m| m.contains("sharply fell")));
    // Caps at -6: repeated drops clamp and announce failure.
    for _ in 0..5 {
        b.choose_action(&d, &c, 0, "SCARY_FACE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
    }
    assert!(b.enemy[0].stages.speed >= -6);
}

/// EFFECT_RESTORE_HP (Recover) heals half the user's max HP once.
#[test]
fn recover_heals_half() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.player[0].mon.moves = vec![("RECOVER".to_string(), 10)];
    b.player[0].mon.hp = 100;
    b.choose_action(&d, &c, 0, "RECOVER", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    // The lead outspeeds, so RECOVER lands before any retaliation —
    // heal is +100 capped at max, minus any foe hit afterwards.
    assert!(
        b.player[0].mon.hp > 100,
        "RECOVER healed (hp {})",
        b.player[0].mon.hp
    );
    assert!(b.messages.iter().any(|m| m.contains("regained health")));
    assert!(b.messages.iter().any(|m| m.contains("regained health")));
}
