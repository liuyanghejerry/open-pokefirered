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
        strong("CHARMANDER", &["ENCORE", "TAUNT", "TORMENT", "DISABLE"], 200),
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
        37,
    );
    let c = chart();
    settle_intro(&mut b, &d, &c);
    b
}

/// ENCORE: the target is forced to repeat its last move.
#[test]
fn encore_forces_repeat() {
    let d = dex();
    let c = chart();
    let mut b = session();
    // The foe outspeeds: it acts first so its TACKLE is the last move
    // when the ENCORE resolves.
    b.player[0].mon.speed = 5;
    b.player[0].mon.moves[0] = ("ENCORE".to_string(), 5);
    // T1: foe uses TACKLE (recorded as its last move).
    b.choose_action(&d, &c, 0, "ENCORE", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 1);
    while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
        b.page();
    }
    assert_eq!(
        b.enemy[0].encored.as_ref().map(|(m, _)| m.as_str()),
        Some("TACKLE"),
        "encore locks the last move"
    );
}

/// TAUNT blocks status moves for the taunted side.
#[test]
fn taunt_blocks_status_moves() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.player[0].mon.moves = vec![("TAUNT".to_string(), 10), ("SWORDS_DANCE".to_string(), 20)];
    b.enemy[0].mon.moves = vec![("GROWL".to_string(), 40)];
    b.choose_action(&d, &c, 0, "TAUNT", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    // The taunted foe's GROWL (its only move) fails on the same turn —
    // asserted before the message drain.
    assert!(b.messages.iter().any(|m| m.contains("after the TAUNT!")));
    // 2 turns set on infliction (FRLG tauntTimer), 1 after the same
    // turn's ENDTURN tick.
    assert_eq!(b.enemy[0].taunted, 1, "taunt set");
}

/// ENDTURN_DISABLE / ENDTURN_ENCORE (battle_util.c:975-1016): the zero tick
/// clears the lock and prints the ROM's line; ENDTURN_TAUNT is silent.
#[test]
fn volatile_timers_announce_their_expiry() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.player[0].mon.moves = vec![("TACKLE".to_string(), 35), ("ENCORE".to_string(), 5)];
    b.player[0].disabled = Some(("ENCORE".to_string(), 1));
    b.player[0].encored = Some(("TACKLE".to_string(), 1));
    b.player[0].taunted = 1;
    b.choose_action(&d, &c, 0, "TACKLE", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 1);
    assert!(b.player[0].disabled.is_none(), "disable cleared");
    assert!(b.player[0].encored.is_none(), "encore cleared");
    assert_eq!(b.player[0].taunted, 0, "taunt ran out");
    // STRINGID_PKMNMOVEDISABLEDNOMORE = "{X} is disabled no more!"
    assert!(
        b.messages.iter().any(|m| m.contains("is disabled no more!")),
        "the disable line is printed ({:?})",
        b.messages
    );
    // STRINGID_PKMNENCOREENDED = "{X}'s ENCORE ended!"
    assert!(
        b.messages.iter().any(|m| m.contains("'s ENCORE ended!")),
        "the encore line is printed ({:?})",
        b.messages
    );
    assert!(
        !b.messages
            .iter()
            .any(|m| m.to_lowercase().contains("taunt")),
        "the taunt lapse has no line ({:?})",
        b.messages
    );
}

/// DISABLE blocks the target's last used move.
#[test]
fn disable_blocks_last_move() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.player[0].mon.speed = 5;
    b.player[0].mon.moves = vec![("DISABLE".to_string(), 10)];
    b.enemy[0].mon.moves = vec![("TACKLE".to_string(), 35)];
    b.choose_action(&d, &c, 0, "DISABLE", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
        b.page();
    }
    assert_eq!(
        b.enemy[0].disabled.as_ref().map(|(m, _)| m.as_str()),
        Some("TACKLE"),
        "disable locks the last move"
    );
}

/// TORMENT: the same move can't be used twice in a row.
#[test]
fn torment_blocks_repeats() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.player[0].mon.moves = vec![("TORMENT".to_string(), 10)];
    b.enemy[0].mon.moves = vec![("GROWL".to_string(), 40)];
    b.choose_action(&d, &c, 0, "TORMENT", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 1);
    assert!(b.enemy[0].tormented, "torment set");
}

/// A board built for the gate moves: the player's lead moves first
/// (speed 300) and carries ENCORE / DISABLE / SPITE; the foes are slow so
/// their TACKLEs land on turn 1 and leave a `last_move` behind.
fn gate_board(seed: u32) -> DoubleBattle {
    let d = dex();
    let player = vec![
        strong("CHARMANDER", &["ENCORE", "DISABLE", "SPITE", "TACKLE"], 300),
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
        seed,
    );
    let c = chart();
    settle_intro(&mut b, &d, &c);
    b
}

/// One resolved turn; the lines it printed come back (the phase walk
/// drains `messages`).
fn play_gate(
    b: &mut DoubleBattle,
    d: &Pokedex,
    c: &TypeChart,
    m0: &str,
    m1: &str,
) -> Vec<String> {
    b.choose_action(d, c, 0, m0, 0);
    b.choose_action(d, c, 1, m1, 1);
    let mut lines = Vec::new();
    while matches!(b.phase, crate::double_battle::DPhase::Resolve) {
        if let Some(l) = b.messages.first().cloned() {
            lines.push(l);
        }
        b.page();
    }
    b.messages.clear();
    lines
}

/// Turn 1 (both foes record TACKLE), then the case's own `setup`, then
/// the gate move on turn 2 with the lead acting before the foes.
fn land_gate(
    seed: u32,
    gate: &str,
    setup: &dyn Fn(&mut DoubleBattle),
) -> (DoubleBattle, Vec<String>) {
    let d = dex();
    let c = chart();
    let mut b = gate_board(seed);
    play_gate(&mut b, &d, &c, "TACKLE", "TACKLE");
    setup(&mut b);
    let lines = play_gate(&mut b, &d, &c, gate, "TACKLE");
    (b, lines)
}

/// ENCORE's timer is `Random() % 4 + 3` — 3 to 6 turns
/// (`Cmd_trysetencore`, battle_script_commands.c:7668-7670).
#[test]
fn double_encore_lasts_three_to_six_turns() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..40u32 {
        let (b, lines) = land_gate(seed, "ENCORE", &|_| {});
        let (name, timer) = b.enemy[0].encored.clone().expect("encore locked");
        assert_eq!(name, "TACKLE");
        assert!(
            lines.iter().any(|m| m.contains("received an encore!")),
            "the lock line ({lines:?})"
        );
        // ENDTURN's tick already came off the roll.
        seen.insert(timer + 1);
    }
    assert_eq!(
        seen.into_iter().collect::<Vec<_>>(),
        vec![3, 4, 5, 6],
        "the whole 3-6 spread shows up"
    );
}

/// ENCORE's gates (:7652-7666): STRUGGLE / ENCORE / MIRROR_MOVE as the
/// last move, a move no longer on the moveset, a slot with no PP, and an
/// already-encored target all refuse the lock.
#[test]
fn double_encore_refuses_its_gates() {
    let (b, lines) = land_gate(3, "ENCORE", &|b: &mut DoubleBattle| {
        b.enemy[0].last_move = Some("STRUGGLE".into());
    });
    assert!(b.enemy[0].encored.is_none(), "STRUGGLE is not encorable");
    assert!(lines.iter().any(|m| m == "But it failed!"), "{lines:?}");
    let (b, lines) = land_gate(3, "ENCORE", &|b: &mut DoubleBattle| {
        b.enemy[0].mon.moves = vec![("TACKLE".to_string(), 0)];
    });
    assert!(b.enemy[0].encored.is_none(), "a slot with no PP is refused ({lines:?})");
    let (b, lines) = land_gate(3, "ENCORE", &|b: &mut DoubleBattle| {
        b.enemy[0].last_move = Some("EMBER".into());
    });
    assert!(b.enemy[0].encored.is_none(), "an unknown move is refused ({lines:?})");
    let (b, _) = land_gate(3, "ENCORE", &|b: &mut DoubleBattle| {
        b.enemy[0].encored = Some(("TACKLE".to_string(), 4));
    });
    assert_eq!(
        b.enemy[0].encored.as_ref().map(|(_, t)| *t),
        Some(3),
        "the old lock only ticked"
    );
    // Control: with a plain last move the same gate succeeds.
    let (b, _) = land_gate(3, "ENCORE", &|_| {});
    assert!(b.enemy[0].encored.is_some());
}

/// DISABLE's timer is `Random() % 4 + 2` — 2 to 5 turns
/// (`Cmd_disablelastusedattack`, :7635-7636) — and an empty slot or an
/// already-disabled target refuses the lock.
#[test]
fn double_disable_lasts_two_to_five_turns() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..40u32 {
        let (b, lines) = land_gate(seed, "DISABLE", &|_| {});
        let (name, timer) = b.enemy[0].disabled.clone().expect("disable locked");
        assert_eq!(name, "TACKLE");
        assert!(lines.iter().any(|m| m.contains("was disabled!")), "{lines:?}");
        seen.insert(timer + 1);
    }
    assert_eq!(
        seen.into_iter().collect::<Vec<_>>(),
        vec![2, 3, 4, 5],
        "the whole 2-5 spread shows up"
    );
    let (b, lines) = land_gate(3, "DISABLE", &|b: &mut DoubleBattle| {
        b.enemy[0].mon.moves = vec![("TACKLE".to_string(), 0)];
    });
    assert!(b.enemy[0].disabled.is_none(), "an empty slot is refused ({lines:?})");
    assert!(lines.iter().any(|m| m == "But it failed!"), "{lines:?}");
    let (b, _) = land_gate(3, "DISABLE", &|b: &mut DoubleBattle| {
        b.enemy[0].disabled = Some(("TACKLE".to_string(), 4));
    });
    assert_eq!(
        b.enemy[0].disabled.as_ref().map(|(_, t)| *t),
        Some(3),
        "the old lock only ticked"
    );
}

/// SPITE takes `Random() % 4 + 2` PP — 2 to 5, capped at what the slot
/// holds — and a last move with PP <= 1 refuses the move
/// (`Cmd_tryspiteppreduce`, :7943-7980).
#[test]
fn double_spite_takes_two_to_five_pp() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..40u32 {
        let (b, lines) = land_gate(seed, "SPITE", &|b: &mut DoubleBattle| {
            b.enemy[0].mon.moves = vec![("TACKLE".to_string(), 30)];
            // Asleep so its own TACKLE cannot spend the PP we measure.
            b.enemy[0].status = StatusCondition::Sleep(3);
        });
        let left = b.enemy[0].mon.moves[0].1;
        assert!(left < 30 && left >= 25, "2-5 points off ({left} left, {lines:?})");
        assert!(lines.iter().any(|m| m.contains("lost PP!")), "{lines:?}");
        seen.insert(30 - left);
    }
    assert_eq!(
        seen.into_iter().collect::<Vec<_>>(),
        vec![2, 3, 4, 5],
        "the whole 2-5 spread shows up"
    );
    // A slot down to its last PP refuses the whole move.
    let (b, lines) = land_gate(3, "SPITE", &|b: &mut DoubleBattle| {
        b.enemy[0].mon.moves = vec![("TACKLE".to_string(), 1)];
        b.enemy[0].status = StatusCondition::Sleep(3);
    });
    assert_eq!(b.enemy[0].mon.moves[0].1, 1, "no PP comes off ({lines:?})");
    assert!(lines.iter().any(|m| m == "But it failed!"), "{lines:?}");
}
