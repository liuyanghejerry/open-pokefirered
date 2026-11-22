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

/// PERISH_SONG puts a three-turn fuse on **every** battler that can hear
/// it (all four in a double battle, the singer's own side included) and
/// they drop when it burns out (battle_script_commands.c:8133-8159 +
/// battle_util.c:1117-1134). SOUNDPROOF is the one exemption.
#[test]
fn perish_song_fuses_the_whole_field() {
    let d = dex();
    let c = chart();
    let mut b = session(1, &["PERISH_SONG"], &["SPLASH"]);
    b.player[1].mon.ability = Some("SOUNDPROOF".to_string());
    b.choose_action(&d, &c, 0, "PERISH_SONG", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(
        b.messages.iter().any(|m| m.contains("three turns")),
        "the song line shows: {:?}",
        b.messages
    );
    // The turn's own end already burned one tick off the fuses.
    assert_eq!(b.player[0].perish, 3, "the casting turn prints three");
    assert_eq!(b.player[1].perish, 0, "SOUNDPROOF never hears it");
    assert!(b.enemy.iter().all(|e| e.perish == 3), "so are both foes");
    // Three subsequent turn ends print two, one, then zero.
    pass(&mut b, &d, &c, "SPLASH");
    assert_eq!(b.player[0].perish, 2);
    pass(&mut b, &d, &c, "SPLASH");
    assert_eq!(b.player[0].perish, 1, "second tick");
    assert!(
        b.messages.iter().any(|m| m.contains("PERISH count fell to 1")),
        "the countdown is announced: {:?}",
        b.messages
    );
    pass(&mut b, &d, &c, "SPLASH");
    assert_eq!(b.player[0].mon.hp, 0, "the singer dropped on zero");
    assert!(b.enemy.iter().all(|e| e.mon.hp == 0), "and so did both foes");
    assert!(
        b.player[1].mon.hp > 0,
        "the SOUNDPROOF ally lives through it"
    );
}

/// REFRESH cures poison / burn / paralysis only, TICKLE drops ATTACK and
/// DEFENSE, SKILL_SWAP trades abilities and RECYCLE brings back the eaten
/// item.
#[test]
fn refresh_tickle_skill_swap_and_recycle() {
    let d = dex();
    let c = chart();
    let mut r = session(2, &["REFRESH"], &["SPLASH"]);
    r.player[0].status = StatusCondition::Burn;
    r.choose_action(&d, &c, 0, "REFRESH", 0);
    r.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(matches!(r.player[0].status, StatusCondition::None), "the burn is gone");
    // Sleep is not refreshable.
    let mut s = session(2, &["REFRESH"], &["SPLASH"]);
    s.player[0].status = StatusCondition::Sleep(3);
    s.choose_action(&d, &c, 0, "REFRESH", 0);
    s.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(
        matches!(s.player[0].status, StatusCondition::Sleep(_)),
        "sleep stays"
    );
    // TICKLE: both defences… rather, ATTACK and DEFENSE drop one stage.
    let mut t = session(3, &["TICKLE"], &["SPLASH"]);
    t.choose_action(&d, &c, 0, "TICKLE", 0);
    t.choose_action(&d, &c, 1, "SPLASH", 0);
    let tickled = [0usize, 1]
        .into_iter()
        .find(|&i| t.enemy[i].stages.attack == -1 && t.enemy[i].stages.defense == -1);
    assert!(tickled.is_some(), "TICKLE dropped both: {:?}", t.messages);
    // SKILL_SWAP.
    let mut sw = session(4, &["SKILL_SWAP"], &["SPLASH"]);
    sw.player[0].mon.ability = Some("BLAZE".to_string());
    sw.enemy[0].mon.ability = Some("STATIC".to_string());
    sw.choose_action(&d, &c, 0, "SKILL_SWAP", 0);
    sw.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(sw.player[0].mon.ability.as_deref(), Some("STATIC"), "traded");
    assert!(
        sw.enemy.iter().any(|e| e.mon.ability.as_deref() == Some("BLAZE")),
        "and the other way"
    );
    // RECYCLE: the berry this battler already ate comes back.
    let mut rc = session(5, &["RECYCLE"], &["SPLASH"]);
    rc.player[0].last_consumed = Some("ORAN_BERRY".to_string());
    rc.player[0].mon.held_item = None;
    rc.choose_action(&d, &c, 0, "RECYCLE", 0);
    rc.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(
        rc.player[0].mon.held_item.as_deref(),
        Some("ORAN_BERRY"),
        "the item is back: {:?}",
        rc.messages
    );
    let actor = rc.prefixed_battler_name(Side::Player, 0);
    assert!(rc.messages.contains(&format!("{actor} found\none ORAN BERRY!")));
}
