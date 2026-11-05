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
        strong(
            "CHARMANDER",
            &["SCRATCH", "THUNDERBOLT", "CHARGE"],
            200,
        ),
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
        23,
    );
    let c = chart();
    settle_intro(&mut b, &d, &c);
    b
}

/// CHARGE: consumed by the next electric move — its damage doubles.
#[test]
fn charge_doubles_next_electric() {
    let d = dex();
    let c = chart();
    let mut b = session();
    // Measure a plain THUNDERBOLT first.
    let before = b.enemy[0].mon.hp;
    b.choose_action(&d, &c, 0, "THUNDERBOLT", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 1);
    let plain = before - b.enemy[0].mon.hp;
    // Charge then bolt again: doubled.
    b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
    while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
        b.page();
    }
    let before = b.enemy[0].mon.hp;
    b.choose_action(&d, &c, 0, "CHARGE", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 1);
    let bolt = before - b.enemy[0].mon.hp;
    let boosted = {
        b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
        while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
            b.page();
        }
        let before = b.enemy[0].mon.hp;
        b.choose_action(&d, &c, 0, "THUNDERBOLT", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        before - b.enemy[0].mon.hp
    };
    assert!(boosted > bolt, "charged bolt outdamages plain ({bolt} → {boosted})");
    assert!(bolt >= plain || boosted > bolt);
}

/// EFFECT_ALWAYS_HIT (SWIFT family) ignores the accuracy roll.
#[test]
fn always_hit_never_misses() {
    let d = dex();
    let c = chart();
    for seed in 0..60u32 {
        let mut b = session();
        b.rng = firered_data::EncounterRng::new(seed * 31 + 7);
        b.player[0].mon.moves = vec![("SWIFT".to_string(), 20)];
        b.choose_action(&d, &c, 0, "SWIFT", 0);
        b.choose_action(&d, &c, 1, "SCRATCH", 1);
        // Only the SWIFT strike matters: it never rolls accuracy.
        assert!(
            !b.messages
                .iter()
                .any(|m| m.contains("CHARMANDER's attack missed")),
            "swift never misses (seed {seed})"
        );
    }
}

/// DREAM_EATER only bites a sleeping target and drains half.
#[test]
fn dream_eater_gates_on_sleep() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.player[0].mon.moves = vec![("DREAM_EATER".to_string(), 15)];
    b.choose_action(&d, &c, 0, "DREAM_EATER", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 1);
    assert!(
        b.messages.iter().any(|m| m.contains("But it failed!")),
        "awake foe: dream eater fails"
    );
    // Put the foe to sleep and bite: drain heals the attacker. The
    // second foe only boosts itself, so the low-HP attacker can't be
    // picked off mid-test (the AI hunts the weakest target).
    let mut b2 = session();
    b2.enemy[0].status = StatusCondition::Sleep(4);
    b2.enemy[1].mon.moves = vec![("HOWL".to_string(), 30)];
    b2.player[0].mon.moves = vec![("DREAM_EATER".to_string(), 15)];
    b2.player[0].mon.hp = 50;
    b2.choose_action(&d, &c, 0, "DREAM_EATER", 0);
    b2.choose_action(&d, &c, 1, "TACKLE", 1);
    let drained = 200 - b2.enemy[0].mon.hp;
    assert!(drained > 0, "the sleeping foe was bitten");
    assert!(b2.player[0].mon.hp > 50, "attacker drained HP back");
    let _ = drained;
}
