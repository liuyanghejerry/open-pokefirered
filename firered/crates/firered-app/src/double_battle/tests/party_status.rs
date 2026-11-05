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

fn session(seed: u32, p0_moves: &[&str], foe_moves: &[&str]) -> DoubleBattle {
    let d = dex();
    let player = vec![
        strong("CHARMANDER", p0_moves, 200),
        strong("SQUIRTLE", &["SPLASH"], 90),
    ];
    let mut b = DoubleBattle::new_trainer(
        &d,
        &player,
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![strong("MEOWTH", foe_moves, 10), strong("RATTATA", foe_moves, 20)],
        seed,
    );
    let c = chart();
    settle_intro(&mut b, &d, &c);
    b
}

fn set_moves(b: &mut DoubleBattle, slot: usize, moves: &[&str]) {
    b.player[slot].mon.moves = moves.iter().map(|m| (m.to_string(), 20u8)).collect();
}

/// SYNCHRONIZE bounces burn/paralysis/poison back onto the battler that
/// inflicted it (battle_util.c:2185-2210) — and only those three.
#[test]
fn synchronize_reflects_the_right_statuses() {
    let d = dex();
    let c = chart();
    let mut b = session(1, &["SPLASH"], &["THUNDER_WAVE"]);
    b.player[0].mon.ability = Some("SYNCHRONIZE".to_string());
    b.choose_action(&d, &c, 0, "SPLASH", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    let victim = [0usize, 1].into_iter().find(|&s| {
        matches!(b.player[s].status, StatusCondition::Paralysis)
    });
    let victim = victim.expect("the wave paralysed a player slot");
    assert!(
        b.messages.iter().any(|m| m.contains("SYNCHRONIZE")),
        "the reflect line shows: {:?}",
        b.messages
    );
    let src = b
        .enemy
        .iter()
        .any(|e| matches!(e.status, StatusCondition::Paralysis));
    assert!(src, "the source foe caught it back");
    let _ = victim;
    // Sleep never travels: SING on a Synchronize holder leaves the singer
    // awake.
    let mut s = session(2, &["SPLASH"], &["SING"]);
    s.player[0].mon.ability = Some("SYNCHRONIZE".to_string());
    s.player[1].mon.ability = Some("SYNCHRONIZE".to_string());
    s.choose_action(&d, &c, 0, "SPLASH", 0);
    s.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(
        s.enemy.iter().all(|e| matches!(e.status, StatusCondition::None)),
        "sleep is not reflected: {:?}",
        s.messages
    );
}

/// Initial battlers start at zero; only actual switches initialize one.
#[test]
fn truant_loafs_every_other_turn() {
    let d = dex();
    let c = chart();
    let mut b = session(3, &["SPLASH"], &["SPLASH"]);
    b.player[0].mon.ability = Some("TRUANT".into());
    let initial = b.player[0].mon.moves[0].1;
    for turn in 0..4 {
        b.phase = DPhase::Choose { slot: 0 };
        b.messages.clear();
        b.choose_action(&d, &c, 0, "SPLASH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(b.player[0].mon.moves[0].1, initial - (turn / 2 + 1));
        assert_eq!(b.messages.iter().any(|m| m.contains("loafing around")), turn % 2 == 1);
        assert_eq!(b.player[0].truant_slack, turn % 2 == 0);
    }
}

#[test]
fn truant_sleep_and_entry_use_endturn_counter() {
    let d = dex();
    let c = chart();
    let mut b = session(3, &["SPLASH"], &["SPLASH"]);
    b.player[0].mon.ability = Some("TRUANT".into());
    b.player[0].status = StatusCondition::Sleep(2);
    let pp = b.player[0].mon.moves[0].1;
    for turn in 0..3 {
        b.phase = DPhase::Choose { slot: 0 };
        b.messages.clear();
        b.choose_action(&d, &c, 0, "SPLASH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(b.player[0].mon.moves[0].1, pp - u8::from(turn == 2));
        if turn == 1 {
            assert!(b.messages.iter().any(|m| m.contains("woke up")));
            assert!(b.messages.iter().any(|m| m.contains("loafing around")));
        }
    }
    b.player[0].truant_slack = true;
    b.player[0].truant_late_entry = true;
    b.ent_battler_chain(Side::Player, 0);
    assert!(b.player[0].truant_slack, "faint send-out occurs after residuals");
    b.player[0].truant_late_entry = false;
    b.ent_battler_chain(Side::Player, 0);
    assert!(!b.player[0].truant_slack, "voluntary send-out gets this turn's residual pass");
    b.player[0].mon.hp = 0;
    b.ent_battler_chain(Side::Player, 0);
    assert!(!b.player[0].truant_slack, "fainted battlers do not tick");
}

#[test]
fn truant_voluntary_and_faint_replacement_have_different_first_actions() {
    let d = dex();
    let c = chart();
    for faint_entry in [false, true] {
        let mut b = session(3, &["SPLASH"], &["SPLASH"]);
        b.player_party.push(strong("SLAKING", &["SPLASH"], 50));
        if faint_entry {
            b.player[0].mon.hp = 1;
            b.player[0].status = StatusCondition::Poison;
            b.choose_action(&d, &c, 0, "SPLASH", 0);
        } else {
            b.choose_switch(&d, &c, 0, 2);
        }
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(b.player[0].mon.species, "SLAKING");
        assert_eq!(b.player[0].truant_slack, faint_entry);
        let pp = b.player[0].mon.moves[0].1;
        b.phase = DPhase::Choose { slot: 0 };
        b.messages.clear();
        b.choose_action(&d, &c, 0, "SPLASH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(b.player[0].mon.moves[0].1, pp - u8::from(!faint_entry));
        assert_eq!(b.messages.iter().any(|m| m.contains("loafing around")), faint_entry);
    }
}

/// SHED_SKIN cures the holder's status a third of the time at the turn's
/// end (battle_util.c:1835-1856): across seeds some turns shed and some
/// don't.
#[test]
fn shed_skin_cures_sometimes() {
    let d = dex();
    let c = chart();
    let (mut cured, mut held) = (0, 0);
    for seed in 0..24u32 {
        let mut b = session(seed * 7 + 1, &["SPLASH"], &["SPLASH"]);
        b.player[0].mon.ability = Some("SHED_SKIN".to_string());
        b.player[0].status = StatusCondition::Burn;
        b.choose_action(&d, &c, 0, "SPLASH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        if matches!(b.player[0].status, StatusCondition::None) {
            cured += 1;
            assert!(
                b.messages.iter().any(|m| m.contains("shed its skin")),
                "the shed line shows: {:?}",
                b.messages
            );
        } else {
            held += 1;
        }
    }
    assert!(cured > 0, "some turns shed ({cured}/24)");
    assert!(held > 0, "and some don't ({held}/24)");
}

/// KING'S ROCK flinches the struck target 10% of the time on a flagged
/// move; SHELL BELL heals the striker an eighth of what it dealt
/// (battle_util.c:2994-3030).
#[test]
fn kings_rock_and_shell_bell() {
    let d = dex();
    let c = chart();
    // KING'S ROCK: over seeds the foe flinches sometimes.
    let (mut flinched, mut not) = (0, 0);
    for seed in 0..40u32 {
        let mut b = session(seed * 3 + 1, &["SCRATCH"], &["SPLASH"]);
        b.player[0].mon.held_item = Some("KINGS_ROCK".to_string());
        b.choose_action(&d, &c, 0, "SCRATCH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        // The flinch flag is consumed when the foe's own action comes
        // around, so read the line it printed.
        if b.messages.iter().any(|m| m.contains("flinched")) {
            flinched += 1;
        } else {
            not += 1;
        }
    }
    assert!(flinched > 0, "KING'S ROCK flinches sometimes ({flinched}/40)");
    assert!(not > 0, "…and not always ({not}/40)");
    // SHELL BELL: the striker heals a slice of the damage it dealt.
    let mut b = session(5, &["SCRATCH"], &["SPLASH"]);
    b.player[0].mon.held_item = Some("SHELL_BELL".to_string());
    b.player[0].mon.hp = 100;
    let before = b.player[0].mon.hp;
    let foe_before = [b.enemy[0].mon.hp, b.enemy[1].mon.hp];
    b.choose_action(&d, &c, 0, "SCRATCH", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    let dealt = (foe_before[0] - b.enemy[0].mon.hp) as u32
        + (foe_before[1] - b.enemy[1].mon.hp) as u32;
    assert!(dealt > 0, "the scratch connected");
    assert!(
        b.messages.iter().any(|m| m.contains("SHELL BELL")),
        "the bell line shows: {:?}",
        b.messages
    );
    assert!(b.player[0].mon.hp > before, "the striker got some back");
}
