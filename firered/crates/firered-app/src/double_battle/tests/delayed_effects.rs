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

/// NIGHTMARE needs a sleeping victim and then takes a quarter of its max
/// HP at every turn end (ENDTURN_NIGHTMARES).
#[test]
fn nightmare_haunts_only_the_sleeping() {
    let d = dex();
    let c = chart();
    // Awake target: the move fails.
    let mut awake = session(1, &["NIGHTMARE"], &["SPLASH"]);
    awake.choose_action(&d, &c, 0, "NIGHTMARE", 0);
    awake.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(
        awake.messages.iter().any(|m| m.contains("But it failed!")),
        "an awake foe can't be haunted: {:?}",
        awake.messages
    );
    assert!(awake.enemy.iter().all(|e| !e.nightmare));
    // Asleep target: the nightmare lands and chips 1/4 each turn end.
    let mut b = session(1, &["NIGHTMARE"], &["SPLASH"]);
    b.enemy[0].status = StatusCondition::Sleep(5);
    let before = b.enemy[0].mon.hp;
    b.choose_action(&d, &c, 0, "NIGHTMARE", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(b.enemy[0].nightmare, "the nightmare took hold");
    assert!(
        before as u32 - b.enemy[0].mon.hp as u32 >= 100,
        "a quarter of 400 came off"
    );
}

/// CURSE splits on the user's typing: a Ghost pays half its HP to curse
/// the target (a quarter per turn end), anyone else pays the same half HP
/// for SPEED down / ATTACK and DEFENSE up.
#[test]
fn curse_ghost_and_mundane_paths() {
    let d = dex();
    let c = chart();
    let ghost = d.type_id("TYPE_GHOST").unwrap();
    let mut g = session(2, &["CURSE"], &["SPLASH"]);
    g.player[0].mon.type_ids = vec![ghost];
    g.choose_action(&d, &c, 0, "CURSE", 0);
    g.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(g.player[0].mon.hp, 200, "the ghost paid half its HP");
    assert!(g.enemy.iter().any(|e| e.cursed), "and laid the curse");
    let before = g.enemy.iter().map(|e| e.mon.hp).sum::<u16>();
    pass(&mut g, &d, &c, "SPLASH");
    let after = g.enemy.iter().map(|e| e.mon.hp).sum::<u16>();
    assert!(before - after >= 100, "the curse chips a quarter ({})", before - after);
    // A non-Ghost pays 0 HP for the stat line, no curse placed.
    let mut m = session(2, &["CURSE"], &["SPLASH"]);
    m.choose_action(&d, &c, 0, "CURSE", 0);
    m.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(m.player[0].mon.hp, 400, "non-Ghost CURSE costs 0 HP");
    assert_eq!(m.player[0].stages.attack, 1, "ATTACK up");
    assert_eq!(m.player[0].stages.defense, 1, "DEFENSE up");
    assert_eq!(m.player[0].stages.speed, -1, "SPEED down");
    assert!(m.enemy.iter().all(|e| !e.cursed), "nobody got cursed");
}

/// GRUDGE empties the PP of the move that finishes its bearer;
/// DESTINY_BOND takes the attacker down with it.
#[test]
fn grudge_and_destiny_bond() {
    let d = dex();
    let c = chart();
    let mut b = session(3, &["SCRATCH"], &["SPLASH"]);
    b.enemy[0].mon.hp = 1;
    b.enemy[0].grudge = true;
    b.admit_test_enemy_bench(Vec::new());
    b.choose_action(&d, &c, 0, "SCRATCH", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    let pp = b.player[0]
        .mon
        .moves
        .iter()
        .find(|(n, _)| n == "SCRATCH")
        .map(|(_, pp)| *pp)
        .unwrap();
    assert_eq!(pp, 0, "the grudged move lost its PP: {:?}", b.messages);
    assert!(
        b.messages.iter().any(|m| m.contains("all its PP due to the GRUDGE!")),
        "the grudge line shows"
    );
    let mut db = session(4, &["SCRATCH"], &["SPLASH"]);
    db.enemy[0].mon.hp = 1;
    db.enemy[0].destiny_bond = true;
    db.admit_test_enemy_bench(Vec::new());
    db.choose_action(&d, &c, 0, "SCRATCH", 0);
    db.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(
        db.player[0].mon.hp, 0,
        "the bond took the attacker with it: {:?}",
        db.messages
    );
}

/// LOCK_ON makes the next strike hit through any evasion, MEAN_LOOK pins
/// the target down (no manual switch), TRICK swaps items and BATON_PASS
/// hands the stat stages to the replacement.
#[test]
fn locks_swaps_and_the_baton() {
    let d = dex();
    let c = chart();
    // LOCK_ON: a wildly evasive foe is still struck next turn.
    let mut l = session(5, &["LOCK_ON"], &["SPLASH"]);
    l.choose_action(&d, &c, 0, "LOCK_ON", 0);
    l.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(
        l.messages.iter().any(|m| m.contains("took aim")),
        "the aim line shows: {:?}",
        l.messages
    );
    // LOCK ON itself must land before making the marked target evasive.
    for e in l.enemy.iter_mut() {e.stages.evasion=6;}
    let before = [l.enemy[0].mon.hp, l.enemy[1].mon.hp];
    pass(&mut l, &d, &c, "SCRATCH");
    let hit = (before[0] - l.enemy[0].mon.hp) as u32 + (before[1] - l.enemy[1].mon.hp) as u32;
    assert!(hit > 0, "the marked strike can't miss: {:?}", l.messages);
    // MEAN_LOOK: the target can't be switched out by hand.
    let mut ml = session(6, &["MEAN_LOOK"], &["SPLASH"]);
    ml.choose_action(&d, &c, 0, "MEAN_LOOK", 0);
    ml.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(ml.enemy.iter().any(|e| e.trapped), "the foe is pinned");
    // TRICK: the items trade places.
    let mut t = session(7, &["TRICK"], &["SPLASH"]);
    t.player[0].mon.held_item = Some("LEFTOVERS".to_string());
    t.enemy[0].mon.held_item = Some("SITRUS_BERRY".to_string());
    t.enemy[1].mon.held_item = None;
    t.choose_action(&d, &c, 0, "TRICK", 0);
    t.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(
        t.player[0].mon.held_item.as_deref(),
        Some("SITRUS_BERRY"),
        "the leftovers went the other way: {:?}",
        t.messages
    );
    // BATON_PASS: the stat stages ride along with the replacement.
    let mut bp = session(8, &["BATON_PASS"], &["SPLASH"]);
    bp.player_party.push(strong("PIDGEY", &["SPLASH"], 50));
    bp.player[0].stages.attack = 4;
    bp.player[0].stages.speed = 2;
    bp.choose_action(&d, &c, 0, "BATON_PASS", 0);
    bp.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(bp.player[0].mon.species, "PIDGEY", "the replacement stepped in");
    assert_eq!(bp.player[0].stages.attack, 4, "and kept the ATTACK stages");
    assert_eq!(bp.player[0].stages.speed, 2, "and the SPEED ones");
    assert!(
        bp.messages.iter().any(|m| m.contains("Go") && m.contains("PIDGEY")),
        "the receiver is announced: {:?}",
        bp.messages
    );
    assert!(!bp.messages.iter().any(|m| m.contains("baton was passed")));
}

/// BELLY_DRUM, PAIN_SPLIT, CONVERSION, MIRROR_MOVE and the STOCKPILE
/// family each do their one thing.
#[test]
fn belly_drum_pain_split_stockpile_and_echoes() {
    let d = dex();
    let c = chart();
    let mut bd = session(9, &["BELLY_DRUM"], &["SPLASH"]);
    bd.choose_action(&d, &c, 0, "BELLY_DRUM", 0);
    bd.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(bd.player[0].mon.hp, 200, "half the HP went");
    assert_eq!(bd.player[0].stages.attack, 6, "maxed ATTACK");
    // PAIN_SPLIT averages the two HP pools.
    let mut ps = session(10, &["PAIN_SPLIT"], &["SPLASH"]);
    ps.player[0].mon.hp = 100;
    for e in ps.enemy.iter_mut() {
        e.mon.hp = 300;
    }
    ps.choose_action(&d, &c, 0, "PAIN_SPLIT", 0);
    ps.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(ps.player[0].mon.hp, 200, "the average");
    // CONVERSION takes an eligible known move's type that the user doesn't already have.
    let mut cv = session(11, &["EMBER", "CONVERSION"], &["SPLASH"]);
    cv.player[0].mon.type_ids = vec![d.type_id("TYPE_NORMAL").unwrap()];
    cv.player[0].mon.moves = vec![
        ("EMBER".to_string(), 20),
        ("CONVERSION".to_string(), 20),
    ];
    cv.choose_action(&d, &c, 0, "CONVERSION", 0);
    cv.choose_action(&d, &c, 1, "SPLASH", 0);
    let fire = d.type_id("TYPE_FIRE").unwrap();
    assert_eq!(cv.player[0].mon.type_ids, vec![fire], "typed like its own move");
    // MIRROR_MOVE repeats a copyable move received by its user.
    let mut mm = session(12, &["MIRROR_MOVE"], &["SCRATCH"]);
    mm.mirror_move.last[0]=Some("SCRATCH".to_string());
    let before = [mm.enemy[0].mon.hp, mm.enemy[1].mon.hp];
    mm.choose_action(&d, &c, 0, "MIRROR_MOVE", 0);
    mm.choose_action(&d, &c, 1, "SPLASH", 0);
    let echoed = (before[0] - mm.enemy[0].mon.hp) as u32
        + (before[1] - mm.enemy[1].mon.hp) as u32;
    assert!(echoed > 0, "the echoed scratch landed: {:?}", mm.messages);
    // STOCKPILE / SWALLOW: three stockpiles buy a bigger heal.
    let mut st = session(13, &["STOCKPILE"], &["SPLASH"]);
    for _ in 0..3 {
        pass(&mut st, &d, &c, "STOCKPILE");
    }
    assert_eq!(st.player[0].stockpile, 3, "three stockpiles banked");
    assert_eq!(st.player[0].stages.defense, 0, "Gen 3 stockpile does not boost defense");
    st.player[0].mon.hp = 100;
    pass(&mut st, &d, &c, "SWALLOW");
    assert_eq!(st.player[0].mon.hp, 500.min(400), "a full heal at three");
    assert_eq!(st.player[0].stockpile, 0, "and the bank is empty");
}

#[test]
fn doubles_bpre_fixes_curse_spit_up_absorb_swagger_and_speed_boost() {
    let d = dex();
    let c = chart();

    // 1. Non-Ghost CURSE in Doubles costs 0 HP and works even below half HP!
    let mut cu = session(21, &["CURSE"], &["SPLASH"]);
    cu.player[0].mon.hp = 50; // <= 400 / 2
    pass(&mut cu, &d, &c, "CURSE");
    assert_eq!(cu.player[0].mon.hp, 50, "non-Ghost CURSE costs 0 HP in Doubles");
    assert_eq!(cu.player[0].stages.speed, -1);
    assert_eq!(cu.player[0].stages.attack, 1);
    assert_eq!(cu.player[0].stages.defense, 1);

    // 2. 3-stockpile SPIT_UP uses full 300 power (> 2-stockpile 200 and unclamped at 255).
    let run_spit = |charges: usize| -> u16 {
        let mut sb = session(22, &["STOCKPILE", "SPIT_UP"], &["SPLASH"]);
        sb.player[0].mon.moves = vec![("STOCKPILE".into(), 10), ("SPIT_UP".into(), 10)];
        sb.enemy[0].mon.max_hp = 1000;
        sb.enemy[0].mon.hp = 1000;
        for _ in 0..charges {
            pass(&mut sb, &d, &c, "STOCKPILE");
        }
        pass(&mut sb, &d, &c, "SPIT_UP");
        1000 - sb.enemy[0].mon.hp
    };
    let dmg2 = run_spit(2);
    let dmg3 = run_spit(3);
    assert!(
        dmg3 > dmg2 && dmg3 >= dmg2 * 14 / 10,
        "3-stockpile SPIT_UP (300 power) must exceed 2-stockpile (200 power): {dmg2} vs {dmg3}"
    );

    // 3. Single-target THUNDERBOLT heals VOLT_ABSORB by 1/4 max_hp, while THUNDER_WAVE paralyzes!
    let mut va = session(23, &["THUNDERBOLT", "THUNDER_WAVE"], &["SPLASH"]);
    va.enemy[0].mon.ability = Some("VOLT_ABSORB".into());
    va.enemy[0].mon.max_hp = 200;
    va.enemy[0].mon.hp = 100;
    pass(&mut va, &d, &c, "THUNDERBOLT");
    assert_eq!(va.enemy[0].mon.hp, 150, "single-target THUNDERBOLT healed VOLT_ABSORB +50 HP");

    pass(&mut va, &d, &c, "THUNDER_WAVE");
    assert_eq!(
        va.enemy[0].status,
        StatusCondition::Paralysis,
        "THUNDER_WAVE paralyzes VOLT_ABSORB in Gen 3 Doubles"
    );

    // 4. SWAGGER raises Attack +2 but OWN_TEMPO blocks confusion!
    let mut sw = session(24, &["SWAGGER"], &["SPLASH"]);
    sw.enemy[0].mon.ability = Some("OWN_TEMPO".into());
    sw.choose_action(&d, &c, 0, "SWAGGER", 0);
    sw.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(sw.enemy[0].stages.attack, 2);
    assert_eq!(sw.enemy[0].confusion, 0, "OWN_TEMPO prevents SWAGGER confusion");

    // 5. Mid-turn SPEED_BOOST (first_turn == 2) skips ent_speed_boost.
    let mut sb = session(25, &["SPLASH"], &["SPLASH"]);
    sb.player[0].mon.ability = Some("SPEED_BOOST".into());
    sb.player[0].first_turn = 2;
    sb.ent_speed_boost(Side::Player, 0);
    assert_eq!(sb.player[0].stages.speed, 0, "first_turn == 2 skips SPEED_BOOST");
}
