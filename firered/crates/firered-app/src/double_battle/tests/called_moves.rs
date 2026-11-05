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
        strong("SMEARGLE", p0_moves, 200),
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

/// METRONOME calls a legal move: across seeds the line it prints never
/// names one of the 18 forbidden entries.
#[test]
fn metronome_calls_a_legal_move() {
    let d = dex();
    let c = chart();
    let mut calls = 0;
    for seed in 0..24u32 {
        let mut b = session(seed * 7 + 1, &["METRONOME"], &["SPLASH"]);
        b.choose_action(&d, &c, 0, "METRONOME", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        for m in &b.messages {
            // The line naming METRONOME itself is the move's own attack
            // string; every *other* "used X!" is what the roll called.
            if !m.contains("SMEARGLE used") || m.contains("used METRONOME!") {
                continue;
            }
            for forbidden in firered_data::battle::METRONOME_FORBIDDEN {
                assert!(
                    !m.contains(&format!("used {forbidden}!")),
                    "METRONOME called {forbidden}: {m}"
                );
            }
            calls += 1;
        }
    }
    assert!(calls > 0, "the roll produced called moves");
}

/// MIMIC copies the target's last move into this slot with `min(pp, 5)`,
/// and fails when the target has not moved.
#[test]
fn mimic_copies_the_targets_last_move() {
    let d = dex();
    let c = chart();
    let mut b = session(1, &["MIMIC"], &["SURF"]);
    b.enemy[0].last_move = Some("SURF".to_string());
    b.choose_action(&d, &c, 0, "MIMIC", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    let slot = b.player[0]
        .mon
        .moves
        .iter()
        .find(|(n, _)| n == "SURF")
        .map(|(_, pp)| *pp);
    assert_eq!(slot, Some(5), "copied at the capped PP: {:?}", b.messages);
    // Nothing to copy: the move fails.
    let mut b = session(1, &["MIMIC"], &["SPLASH"]);
    b.choose_action(&d, &c, 0, "MIMIC", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(
        b.messages.iter().any(|m| m.contains("But it failed!")),
        "no last move: {:?}",
        b.messages
    );
}

/// SKETCH copies too, and records the slot so the game layer can write it
/// back over the party row (`copymovepermanently`).
#[test]
fn sketch_records_its_permanent_slot() {
    let d = dex();
    let c = chart();
    let mut b = session(2, &["SKETCH"], &["EMBER"]);
    b.enemy[0].last_printed_move = Some("EMBER".to_string());
    b.choose_action(&d, &c, 0, "SKETCH", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(
        b.player[0].sketched,
        Some((0, "EMBER".to_string(), d.move_("EMBER").unwrap().pp)),
        "the slot is recorded for the write-back: {:?}",
        b.messages
    );
}

/// SLEEP_TALK only works asleep and calls one of the user's own usable
/// moves.
#[test]
fn sleep_talk_calls_an_own_move() {
    let d = dex();
    let c = chart();
    let mut b = session(3, &["SLEEP_TALK", "TACKLE"], &["SPLASH"]);
    b.player[0].status = StatusCondition::Sleep(4);
    b.choose_action(&d, &c, 0, "SLEEP_TALK", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(
        b.messages.iter().any(|m| m.contains("used TACKLE!")),
        "the sleeper called TACKLE: {:?}",
        b.messages
    );
    // Awake: it fails.
    let mut awake = session(4, &["SLEEP_TALK", "TACKLE"], &["SPLASH"]);
    awake.choose_action(&d, &c, 0, "SLEEP_TALK", 0);
    awake.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(
        awake.messages.iter().any(|m| m.contains("But it failed!")),
        "awake users fail: {:?}",
        awake.messages
    );
}

/// ASSIST pulls a move off the *partner's* moveset — the acting mon's own
/// row is skipped, so a board whose partner only holds forbidden moves
/// fails outright.
#[test]
fn assist_pulls_from_the_partner_and_skips_the_user() {
    let d = dex();
    let c = chart();
    // The partner's moves are all barred: nothing to call.
    let mut barred = session(5, &["ASSIST"], &["SPLASH"]);
    barred.player[1].mon.moves =
        vec![("METRONOME".to_string(), 10), ("SKETCH".to_string(), 1)];
    barred.player[1].party_moves = barred.player[1].mon.moves.clone();
    barred.choose_action(&d, &c, 0, "ASSIST", 0);
    barred.choose_action(&d, &c, 1, "METRONOME", 0);
    assert!(
        barred.messages.iter().any(|m| m.contains("But it failed!")),
        "only barred moves on the partner: {:?}",
        barred.messages
    );
    // A legal partner move is fair game (the user's own row is skipped).
    let mut ok = session(6, &["ASSIST"], &["SPLASH"]);
    ok.player[1].mon.moves = vec![("TACKLE".to_string(), 35)];
    ok.player[1].party_moves = ok.player[1].mon.moves.clone();
    ok.choose_action(&d, &c, 0, "ASSIST", 0);
    ok.choose_action(&d, &c, 1, "TACKLE", 0);
    assert!(
        ok.messages.iter().any(|m| m.contains("used TACKLE!")),
        "the partner's TACKLE was called: {:?}",
        ok.messages
    );
}
