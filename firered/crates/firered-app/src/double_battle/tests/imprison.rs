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
        strong("CHARMANDER", &["IMPRISON", "SNATCH", "MAGIC_COAT"], 200),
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

/// IMPRISON: a move shared with the imprisoner's moveset is barred
/// (decomp GetImprisonedMovesCount). Its unobeyed MoveEnd records UNAVAILABLE.
#[test]
fn imprison_bars_shared_move() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.player[0].mon.moves = vec![("IMPRISON".to_string(), 10), ("TACKLE".to_string(), 35)];
    b.enemy[0].mon.moves = vec![("TACKLE".to_string(), 35)];
    b.choose_action(&d, &c, 0, "IMPRISON", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    // CHARMANDER (200) IMPRISONs first; the foes' TACKLEs share a move
    // with the imprisoner and are sealed.
    assert!(b
        .messages
        .iter()
        .any(|m| m.contains("can't use the sealed TACKLE!")));
    assert_eq!(
        b.enemy[0].last_move.as_deref(), Some("UNAVAILABLE"),
        "the cancelled action's MoveEnd keeps UNAVAILABLE distinct from NONE"
    );
}

/// IMPRISON only bars moves the imprisoner itself knows.
#[test]
fn imprison_only_bars_shared_moves() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.player[0].mon.moves = vec![("IMPRISON".to_string(), 10)];
    b.enemy[0].mon.moves = vec![("TACKLE".to_string(), 35)];
    b.enemy[0].mon.ability = Some("PRESSURE".into());
    b.enemy[1].mon.ability = Some("PRESSURE".into());
    b.choose_action(&d, &c, 0, "IMPRISON", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert!(!b.player[0].imprison);
    assert_eq!(b.player[0].mon.moves[0].1, 7, "both opposing Pressure abilities apply on failure");
    assert_eq!(b.player[0].party_moves[0].1, 7);
    assert_eq!(b.player_party[b.slot_party_index[0]].moves[0].1, 7);
    assert!(b.messages.iter().any(|line| line == "But it failed!"));
    assert!(
        !b.messages
            .iter()
            .any(|m| m.contains("can't use the sealed")),
        "no shared move → nothing sealed"
    );
    assert_eq!(
        b.enemy[0].last_move.as_deref(),
        Some("TACKLE"),
        "unsealed TACKLE lands"
    );
}

/// SNATCH: the armed side steals a snatchable move (REST yes) and
/// gains its effect this turn; the flag clears and the next turn
/// lands normally.
#[test]
fn snatch_steals_foe_move() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.player[0].mon.moves = vec![("SNATCH".to_string(), 10)];
    b.enemy[0].mon.moves = vec![("REST".to_string(), 10)];
    b.player[0].mon.hp = 250;
    b.enemy[0].mon.hp = 300;
    b.enemy[0].mon.max_hp = 400;
    b.choose_action(&d, &c, 0, "SNATCH", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    // CHARMANDER arms first; MEOWTH's REST is snatched — the snatcher
    // gains the effect (full heal + sleep 2) in its place.
    assert!(b
        .messages
        .iter()
        .any(|m| m.contains("SNATCHED") && m.contains("Foe MEOWTH") && m.contains("'s move!"))
        || b.messages.iter().any(|m| m.contains("Foe MEOWTH SNATCHED")),
        "the ROM's own line (`sText_PkmnSnatchedMove`): {:?}",
        b.messages);
    assert_eq!(
        b.player[0].mon.hp, 400,
        "snatcher gained the REST heal"
    );
    assert!(
        matches!(b.player[0].status, StatusCondition::Sleep(2)),
        "snatcher fell asleep for 2 turns"
    );
    assert!(
        b.enemy[0].mon.hp < 300,
        "REST owner got nothing (still chipped)"
    );
    // Next turn the arming has cleared; GROWL (not snatchable) lands.
    // The message log accumulates across turns — clear it to scope
    // the following assertion to this turn.
    b.messages.clear();
    b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
    b.player[0].mon.moves = vec![("TACKLE".to_string(), 35)];
    b.enemy[0].mon.moves = vec![("GROWL".to_string(), 40)];
    b.choose_action(&d, &c, 0, "TACKLE", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 1);
    assert!(
        !b.messages.iter().any(|m| m.contains("SNATCHED")),
        "snatch arming cleared at turn start"
    );
    assert_eq!(
        b.player[0].stages.attack, -1,
        "GROWL lands after the arming cleared"
    );
}

/// MAGIC_COAT: a coat-affected move (GROWL yes) bounces onto its
/// original user and applies there.
#[test]
fn magic_coat_bounces_status() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.player[0].mon.moves = vec![("MAGIC_COAT".to_string(), 15)];
    b.enemy[0].mon.moves = vec![("GROWL".to_string(), 40)];
    b.choose_action(&d, &c, 0, "MAGIC_COAT", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert!(b
        .messages
        .iter()
        .any(|m| m.contains("bounced back by MAGIC COAT!")));
    assert_eq!(
        b.enemy[0].stages.attack, -1,
        "the bounced GROWL struck its own user"
    );
    assert_eq!(
        b.player[0].stages.attack, 0,
        "the coat holder is unaffected"
    );
}

/// M352: the rebound channel bypasses the atkCanceller gates — a
/// bounced move lands even when the coat holder has that very move
/// DISABLEd and tormented off it. (TAUNT can't feature: it would
/// block the MAGIC_COAT arming itself, which is also a status move.)
#[test]
fn bounce_ignores_volatile_gates() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.player[0].mon.moves = vec![("MAGIC_COAT".to_string(), 15)];
    b.enemy[0].mon.moves = vec![("GROWL".to_string(), 40)];
    b.player[0].disabled = Some(("GROWL".to_string(), 2));
    b.player[0].tormented = true;
    b.player[0].last_move = Some("GROWL".to_string());
    b.choose_action(&d, &c, 0, "MAGIC_COAT", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert!(b
        .messages
        .iter()
        .any(|m| m.contains("bounced back by MAGIC COAT!")));
    assert_eq!(
        b.enemy[0].stages.attack, -1,
        "the bounce lands despite the holder's disable+torment"
    );
}

/// M352: the stolen move runs on the rebound channel — the snatcher's
/// own PP for that move is untouched.
#[test]
fn snatch_does_not_spend_snatcher_pp() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.player[0].mon.moves = vec![("SNATCH".to_string(), 10), ("REST".to_string(), 10)];
    b.enemy[0].mon.moves = vec![("REST".to_string(), 10)];
    b.player[0].mon.hp = 250;
    b.player[0].mon.max_hp = 400;
    b.choose_action(&d, &c, 0, "SNATCH", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert!(b.messages.iter().any(|m| m.contains("SNATCHED") && m.contains("Foe MEOWTH") && m.contains("'s move!"))
        || b.messages.iter().any(|m| m.contains("Foe MEOWTH SNATCHED")),
        "the ROM's own line (`sText_PkmnSnatchedMove`): {:?}",
        b.messages);
    assert_eq!(b.player[0].mon.hp, 400, "snatcher gained the REST heal");
    let rest_pp = b
        .player[0]
        .mon
        .moves
        .iter()
        .find(|(n, _)| n == "REST")
        .unwrap()
        .1;
    assert_eq!(rest_pp, 10, "the stolen REST spends no snatcher PP");
    let snatch_pp = b
        .player[0]
        .mon
        .moves
        .iter()
        .find(|(n, _)| n == "SNATCH")
        .unwrap()
        .1;
    assert_eq!(snatch_pp, 9, "arming SNATCH itself spent its PP");
}
