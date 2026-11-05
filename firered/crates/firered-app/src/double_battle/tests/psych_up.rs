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

/// PSYCH_UP copies the target's stages onto the user.
#[test]
fn psych_up_copies_the_targets_stages() {
    let d = dex();
    let c = chart();
    let mut b = session(1, &["PSYCH_UP"], &["SPLASH"]);
    for f in b.enemy.iter_mut() {
        f.stages.attack = 3;
        f.stages.sp_def = -2;
    }
    b.player[0].stages.attack = -1;
    b.choose_action(&d, &c, 0, "PSYCH_UP", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(b.player[0].stages.attack, 3, "the stages came over");
    assert_eq!(b.player[0].stages.sp_def, -2);
    assert!(
        b.messages.iter().any(|m| m.contains("copied")),
        "the copy line shows: {:?}",
        b.messages
    );
}

/// FLATTER raises SP. ATK one stage and confuses — the doubles branch
/// used to fall through both the name list and the generic parser.
#[test]
fn flatter_boosts_special_attack_and_confuses() {
    let d = dex();
    let c = chart();
    let mut b = session(2, &["FLATTER"], &["SPLASH"]);
    b.choose_action(&d, &c, 0, "FLATTER", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    let hit = [0usize, 1]
        .into_iter()
        .find(|&s| b.enemy[s].stages.sp_atk == 1)
        .unwrap_or_else(|| panic!("no foe got the boost: {:?}", b.messages));
    assert!(b.enemy[hit].confusion > 0, "and the confusion landed");
    assert!(
        b.messages.iter().any(|m| m.contains("became confused")),
        "the confusion line shows: {:?}",
        b.messages
    );
}

/// MEMENTO drops the target's ATTACK and SP. ATK two stages and faints
/// the user.
#[test]
fn memento_lowers_and_sacrifices_the_user() {
    let d = dex();
    let c = chart();
    let mut b = session(3, &["MEMENTO"], &["SPLASH"]);
    b.choose_action(&d, &c, 0, "MEMENTO", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(b.player[0].mon.hp, 0, "the user gave itself up");
    let lowered = b
        .enemy
        .iter()
        .any(|e| e.stages.attack == -2 && e.stages.sp_atk == -2);
    assert!(lowered, "and the target sagged: {:?}", b.messages);
}

/// FORESIGHT marks the target so its evasion stops counting.
#[test]
fn foresight_ignores_the_marked_evasion() {
    let d = dex();
    let c = chart();
    // A wildly evasive foe: without the mark a 100%-accuracy move whiffs.
    let mut marked = session(4, &["FORESIGHT"], &["SPLASH"]);
    marked.enemy[0].stages.evasion = 6;
    marked.choose_action(&d, &c, 0, "FORESIGHT", 0);
    marked.choose_action(&d, &c, 1, "SPLASH", 0);
    let target = [0usize, 1].into_iter().find(|&s| marked.enemy[s].foresight).unwrap();
    assert!(
        marked.messages.iter().any(|m| m.contains("identified")),
        "the mark line shows: {:?}",
        marked.messages
    );
    marked.player[0].mon.moves = vec![("SCRATCH".to_string(), 20)];
    let before = marked.enemy[target].mon.hp;
    marked.phase = DPhase::Choose { slot: 0 };
    while matches!(marked.phase, DPhase::Resolve) {
        marked.page();
    }
    marked.messages.clear();
    marked.choose_action(&d, &c, 0, "SCRATCH", target);
    marked.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(
        marked.enemy[target].mon.hp < before,
        "the marked battler can't dodge: {:?}",
        marked.messages
    );
}

/// ROLE_PLAY copies the target's ability, SPITE charges the target's
/// last move four PP and TELEPORT simply fails in a trainer battle.
#[test]
fn role_play_spite_and_teleport() {
    let d = dex();
    let c = chart();
    let mut b = session(5, &["ROLE_PLAY"], &["SPLASH"]);
    b.enemy[0].mon.ability = Some("STATIC".to_string());
    b.choose_action(&d, &c, 0, "ROLE_PLAY", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(
        b.player[0].mon.ability.as_deref(),
        Some("STATIC"),
        "the ability was copied: {:?}",
        b.messages
    );
    // SPITE: the foe's last move loses 2-5 PP (`Random() % 4 + 2`).
    let mut s = session(6, &["SPITE"], &["SPLASH"]);
    s.enemy[0].last_move = Some("SPLASH".to_string());
    let before_pp = s.enemy[0]
        .mon
        .moves
        .iter()
        .find(|(n, _)| n == "SPLASH")
        .map(|(_, pp)| *pp)
        .unwrap();
    s.choose_action(&d, &c, 0, "SPITE", 0);
    s.choose_action(&d, &c, 1, "SPLASH", 0);
    let after_pp = s.enemy[0]
        .mon
        .moves
        .iter()
        .find(|(n, _)| n == "SPLASH")
        .map(|(_, pp)| *pp)
        .unwrap();
    // The foe also spends one PP using the move itself, so SPITE's two
    // are the floor, not the exact fall.
    assert!(
        (2..=6).contains(&(before_pp - after_pp)),
        "2-5 PP (plus the foe's own use) went away ({before_pp} -> {after_pp})"
    );
    assert!(
        s.messages.iter().any(|m| m.contains("lost PP!")),
        "the spite line shows: {:?}",
        s.messages
    );
    // TELEPORT: a trainer battle refuses it.
    let mut t = session(7, &["TELEPORT"], &["SPLASH"]);
    t.choose_action(&d, &c, 0, "TELEPORT", 0);
    t.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(
        t.messages.iter().any(|m| m.contains("But it failed!")),
        "TELEPORT fails in a trainer battle: {:?}",
        t.messages
    );
}
