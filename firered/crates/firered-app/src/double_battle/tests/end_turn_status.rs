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

fn session(seed: u32) -> DoubleBattle {
    let d = dex();
    let player = vec![
        strong("CHARMANDER", &["TACKLE"], 200),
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

/// ENDTURN_ITEMS1 / ENDTURN_ITEMS2 (battle_util.c:780-788): the second item
/// pass runs with moveTurn set, which switches off the pinch berries but
/// leaves the status berries — the pass after YAWN is what cures a mon
/// slept at the end of the turn.
#[test]
fn items2_cures_the_yawn_sleep() {
    let d = dex();
    let c = chart();
    let mut b = session(41);
    b.player[0].mon.held_item = Some("CHESTO_BERRY".into());
    b.player[0].yawn = 1;
    b.choose_action(&d, &c, 0, "TACKLE", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 1);
    assert!(b.player[0].status.is_none(), "the berry woke it again");
    assert_eq!(b.player[0].mon.held_item, None, "berry eaten");
    assert_eq!(b.player[0].last_consumed.as_deref(), Some("CHESTO_BERRY"));
    let asleep = b.messages.iter().position(|m| m.contains("fell asleep!"));
    // STRINGID_PKMNSITEMWOKEIT, rather than the old generic eat caption.
    let woke = b
        .messages
        .iter()
        .position(|m| m == "CHARMANDER's CHESTO BERRY\nwoke it from its sleep!");
    assert!(
        asleep.is_some() && woke.is_some(),
        "{}",
        b.messages.join(" | ")
    );
    assert!(
        asleep < woke,
        "YAWN should come before the ITEMS2 berry: {}",
        b.messages.join(" | ")
    );
}

/// ENDTURN_ORDER (battle_util.c:485-509) rebuilds the chain order with a
/// fresh coin per tied pair, so two same-speed LEFTOVERS holders swap
/// places across seeds.
#[test]
fn endturn_order_rerolls_a_speed_tie() {
    let d = dex();
    let c = chart();
    let (mut player_first, mut enemy_first) = (0usize, 0usize);
    for seed in 0..30u32 {
        let mut b = session(seed);
        for (side, slot) in [(Side::Player, 0), (Side::Enemy, 0)] {
            let mon = &mut b.battler_mut(side, slot).mon;
            mon.held_item = Some("LEFTOVERS".into());
            mon.speed = 50;
            mon.hp = mon.max_hp / 2;
        }
        b.choose_action(&d, &c, 0, "TACKLE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        let p_at = b
            .messages
            .iter()
            .position(|m| m.contains("CHARMANDER") && m.contains("LEFTOVERS"));
        let e_at = b
            .messages
            .iter()
            .position(|m| m.contains("MEOWTH") && m.contains("LEFTOVERS"));
        match (p_at, e_at) {
            (Some(p), Some(e)) if p < e => player_first += 1,
            (Some(_), Some(_)) => enemy_first += 1,
            other => panic!(
                "both should eat their LEFTOVERS: {other:?} ({})",
                b.messages.join(" | ")
            ),
        }
    }
    assert!(
        player_first > 0 && enemy_first > 0,
        "the tie really flips ({player_first} vs {enemy_first})"
    );
}

/// ENDTURN_WRAP (battle_util.c:869-900): only the bound battler is bitten
/// (1/16), and the tick that empties the counter announces the escape
/// instead of biting again — the unbound partner pays nothing.
#[test]
fn wrap_chips_the_bound_battler_only() {
    let d = dex();
    let c = chart();
    let mut b = session(51);
    // The foes do nothing, so the only HP movement is the bind's.
    b.enemy[0].mon.moves = vec![("SPLASH".to_string(), 40)];
    b.enemy[1].mon.moves = vec![("SPLASH".to_string(), 40)];
    b.player[0].bound = 2;
    b.player[0].wrap_move = Some("WRAP".into());
    let bound_before = b.player[0].mon.hp;
    let free_before = b.player[1].mon.hp;
    b.choose_action(&d, &c, 0, "TACKLE", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 1);
    assert_eq!(
        b.player[0].mon.hp,
        bound_before - (b.player[0].mon.max_hp / 16).max(1),
        "1/16 bite"
    );
    assert_eq!(b.player[1].mon.hp, free_before, "the free partner is untouched");
    assert!(
        b.messages.iter().any(|m| m.contains("is hurt by WRAP!")),
        "{}",
        b.messages.join(" | ")
    );
    assert_eq!(b.player[0].bound, 1, "one turn left");
    // The emptying tick frees it and bites no more.
    let hp_before = b.player[0].mon.hp;
    while matches!(b.phase, DPhase::Resolve) {
        b.page();
    }
    b.choose_action(&d, &c, 0, "TACKLE", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 1);
    assert_eq!(b.player[0].bound, 0, "bind over");
    assert_eq!(b.player[0].mon.hp, hp_before, "the last tick does not bite");
    // STRINGID_PKMNFREEDFROM = "{X} was freed from {MOVE}!"
    assert!(
        b.messages.iter().any(|m| m.contains("was freed from WRAP!")),
        "{}",
        b.messages.join(" | ")
    );
}
