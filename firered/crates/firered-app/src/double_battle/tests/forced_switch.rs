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

fn pass(b: &mut DoubleBattle, d: &Pokedex, c: &TypeChart, mv: &str) {
    b.phase = DPhase::Choose { slot: 0 };
    while matches!(b.phase, DPhase::Resolve) {
        b.page();
    }
    b.messages.clear();
    b.player[0].mon.moves = vec![(mv.to_string(), 20)];
    b.player[1].mon.moves = vec![("SPLASH".to_string(), 20)];
    b.choose_action(d, c, 0, mv, 0);
    b.choose_action(d, c, 1, "SPLASH", 0);
}

/// FORESIGHT lets Normal moves hit a Ghost: without the mark SCRATCH
/// bounces off, with it the damage lands (the `TYPE_FORESIGHT` marker row
/// cuts the table before NORMAL→GHOST, battle_main.c:422 +
/// battle_script_commands.c:1305-1313).
#[test]
fn foresight_lets_normal_moves_hit_ghosts() {
    let d = dex();
    let c = chart();
    let ghost = d.type_id("TYPE_GHOST").unwrap();
    let mut plain = session(1, &["SCRATCH"], &["SPLASH"]);
    for e in plain.enemy.iter_mut() {
        e.mon.type_ids = vec![ghost];
    }
    let before = [plain.enemy[0].mon.hp, plain.enemy[1].mon.hp];
    plain.choose_action(&d, &c, 0, "SCRATCH", 0);
    plain.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(
        plain.messages.iter().any(|m| m.contains("doesn't affect")),
        "with no mark the scratch bounces: {:?}",
        plain.messages
    );
    assert_eq!(
        [plain.enemy[0].mon.hp, plain.enemy[1].mon.hp],
        before,
        "and no damage lands"
    );
    let mut marked = session(1, &["SCRATCH"], &["SPLASH"]);
    for e in marked.enemy.iter_mut() {
        e.mon.type_ids = vec![ghost];
        e.foresight = true;
    }
    let before = [marked.enemy[0].mon.hp, marked.enemy[1].mon.hp];
    marked.choose_action(&d, &c, 0, "SCRATCH", 0);
    marked.choose_action(&d, &c, 1, "SPLASH", 0);
    let hit = (before[0] - marked.enemy[0].mon.hp) as u32
        + (before[1] - marked.enemy[1].mon.hp) as u32;
    assert!(hit > 0, "the marked ghost takes the hit: {:?}", marked.messages);
    // Fighting behaves the same way; a Fire move against a Ghost is
    // already neutral, so the mark must not change it.
    let mut fire = session(1, &["EMBER"], &["SPLASH"]);
    for e in fire.enemy.iter_mut() {
        e.mon.type_ids = vec![ghost];
    }
    let before = [fire.enemy[0].mon.hp, fire.enemy[1].mon.hp];
    fire.choose_action(&d, &c, 0, "EMBER", 0);
    fire.choose_action(&d, &c, 1, "SPLASH", 0);
    let hit = (before[0] - fire.enemy[0].mon.hp) as u32
        + (before[1] - fire.enemy[1].mon.hp) as u32;
    assert!(hit > 0, "fire was never blocked by Ghost");
}

/// TOXIC climbs: 1/16 on the turn it lands, 2/16 after one turn end,
/// 3/16 after two (battle_util.c:817-828), and a switch-in resets it.
#[test]
fn toxic_damage_climbs_and_resets_on_switch() {
    let d = dex();
    let c = chart();
    let mut b = session(2, &["SPLASH"], &["SPLASH"]);
    b.player[0].status = StatusCondition::Poison;
    b.player[0].toxic = 1;
    let mut chips = Vec::new();
    for _ in 0..3 {
        let before = b.player[0].mon.hp;
        pass(&mut b, &d, &c, "SPLASH");
        chips.push(before as u32 - b.player[0].mon.hp as u32);
    }
    assert_eq!(chips, vec![25, 50, 75], "1/16, 2/16, 3/16 of 400");
    // Ordinary poison keeps the flat 1/8.
    let mut plain = session(2, &["SPLASH"], &["SPLASH"]);
    plain.player[0].status = StatusCondition::Poison;
    let before = plain.player[0].mon.hp;
    pass(&mut plain, &d, &c, "SPLASH");
    assert_eq!(before as u32 - plain.player[0].mon.hp as u32, 50, "plain poison is 1/8");
    // A switch-in rebuilds the battler, so the stage goes back to zero.
    let mut switched = session(2, &["SPLASH"], &["SPLASH"]);
    switched.player[0].status = StatusCondition::Poison;
    switched.player[0].toxic = 5;
    switched.player[0].mon.hp = 0;
    switched.player_party.push(strong("PIDGEY", &["SPLASH"], 50));
    pass(&mut switched, &d, &c, "SPLASH");
    assert_eq!(switched.player[0].toxic, 0, "the stage reset with the switch");
}

/// SYNCHRONIZE downgrades the toxic it bounces (`synchronizeMoveEffect ==
/// MOVE_EFFECT_TOXIC → MOVE_EFFECT_POISON`, battle_util.c:2191/2207).
#[test]
fn synchronize_downgrades_toxic() {
    let d = dex();
    let c = chart();
    let mut b = session(3, &["SPLASH"], &["TOXIC"]);
    for p in b.player.iter_mut() {
        p.mon.ability = Some("SYNCHRONIZE".to_string());
    }
    for _ in 0..20 {
        b.phase = DPhase::Choose { slot: 0 };
        while matches!(b.phase, DPhase::Resolve) {
            b.page();
        }
        b.messages.clear();
        b.player[0].status = StatusCondition::None;
        b.player[0].toxic = 0;
        b.player[1].status = StatusCondition::None;
        b.player[1].toxic = 0;
        for e in b.enemy.iter_mut() {
            e.status = StatusCondition::None;
            e.toxic = 0;
        }
        b.choose_action(&d, &c, 0, "SPLASH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        if b.player.iter().any(|p| matches!(p.status, StatusCondition::Poison)) {
            break;
        }
    }
    assert!(
        b.messages.iter().any(|m| m.contains("SYNCHRONIZE")),
        "the reflect fired: {:?}",
        b.messages
    );
    let reflected = b
        .enemy
        .iter()
        .filter(|e| matches!(e.status, StatusCondition::Poison))
        .count();
    assert!(reflected >= 1, "the singer caught the poison back");
    let source_toxic = b.enemy.iter().map(|e| e.toxic).max().unwrap_or(0);
    assert_eq!(source_toxic, 0, "the bounced poison is the plain kind");
}
