use super::*;

fn dex() -> Pokedex {
    Pokedex::load()
}

fn chart() -> TypeChart {
    TypeChart::load()
}

fn mon(species: &str, moves: &[&str], speed: u16, hp: u16) -> Mon {
    let mut m = Mon::new(&dex(), species, 40, moves);
    m.speed = speed;
    m.max_hp = hp;
    m.hp = hp;
    m
}

fn session(seed: u32, player: Vec<Mon>, enemies: Vec<Mon>) -> DoubleBattle {
    let d = dex();
    let mut b = DoubleBattle::new_trainer(
        &d,
        &player,
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        enemies,
        seed,
    );
    let c = chart();
    settle_intro(&mut b, &d, &c);
    b
}

fn pair(a: &str, b: &str) -> (Vec<Mon>, Vec<Mon>) {
    (
        vec![mon(a, &["TACKLE"], 200, 400), mon(b, &["TACKLE"], 90, 400)],
        vec![mon("MEOWTH", &["TACKLE"], 10, 400), mon("RATTATA", &["TACKLE"], 20, 400)],
    )
}

/// FOCUS_BAND in doubles (`Cmd_adjustnormaldamage`,
/// battle_script_commands.c:1587-1612): the defender's 10% is drawn on
/// every damaging hit, a save leaves it at exactly 1 HP and the band is
/// never consumed. Negative side: without the band the very same blows
/// are lethal.
#[test]
fn focus_band_saves_in_doubles() {
    let d = dex();
    let c = chart();
    let run = |item: Option<&str>, seed: u32| -> (u16, bool, Option<String>, bool) {
        let (player, enemies) = pair("CHARMANDER", "SQUIRTLE");
        let mut b = session(seed, player, enemies);
        // The foe's lead is one blow from the floor; only the player's
        // own lead hits it (its partner aims at the other foe), so a save
        // is not immediately undone by a second strike.
        b.player[0].mon.attack = 400;
        b.enemy[0].mon.hp = 1;
        b.enemy[0].mon.held_item = item.map(|s| s.to_string());
        b.choose_action(&d, &c, 0, "TACKLE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        let saved = b.messages.iter().any(|m| m.contains("FOCUS BAND"));
        // TACKLE is 95% accurate: a miss leaves the 1 HP untouched and is
        // not the band's doing.
        let lead = b.messages.iter().position(|m| m.contains("CHARMANDER used TACKLE!")).unwrap();
        let missed = b.messages.iter().skip(lead + 1)
            .take_while(|m| !m.contains(" used "))
            .any(|m| m.contains("attack missed"));
        (
            b.enemy[0].mon.hp,
            saved,
            b.enemy[0].mon.held_item.clone(),
            missed,
        )
    };
    let mut saves = 0usize;
    for seed in 0..80u32 {
        let (hp, saved, held, missed) = run(Some("FOCUS_BAND"), seed);
        if missed {
            assert!(!saved, "seed {seed}: a miss is not a save");
            continue;
        }
        if saved {
            saves += 1;
            assert_eq!(hp, 1, "seed {seed}: the band clamps at 1 HP");
            assert_eq!(
                held.as_deref(),
                Some("FOCUS_BAND"),
                "seed {seed}: the band is not spent"
            );
        } else {
            assert_eq!(hp, 0, "seed {seed}: an unsaved blow is lethal");
        }
        let (bare, bare_saved, _, bare_missed) = run(None, seed);
        assert!(!bare_saved, "seed {seed}: no save line without the band");
        if !bare_missed {
            assert_eq!(bare, 0, "seed {seed}: without the band it goes down");
        }
    }
    assert!(saves > 0, "the band saves sometimes ({saves}/80)");
    // `Cmd_tryKO` (:7104-7126) draws the same band roll before its own
    // lethal number lands, so an OHKO is survivable too.
    let mut ohko_saves = 0usize;
    for seed in 0..60u32 {
        let mut b = session(
            seed,
            vec![
                mon("CHARMANDER", &["FISSURE"], 200, 400),
                mon("SQUIRTLE", &["SPLASH"], 90, 400),
            ],
            vec![mon("GEODUDE", &["SPLASH"], 10, 2000), mon("RATTATA", &["SPLASH"], 20, 2000)],
        );
        b.enemy[0].mon.held_item = Some("FOCUS_BAND".into());
        // STATUS3_ALWAYS_HITS short-circuits `Cmd_tryKO`'s own accuracy
        // arm (battle_script_commands.c:7137-7141), so every seed lands.
        b.enemy[0].always_hit=2;b.enemy[0].sure_hit_by=Some((Side::Player,0));
        b.choose_action(&d, &c, 0, "FISSURE", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 1);
        if b.messages.iter().any(|m| m.contains("FOCUS BAND")) {
            ohko_saves += 1;
            assert_eq!(b.enemy[0].mon.hp, 1, "seed {seed}: the OHKO is clamped");
            assert_eq!(
                b.enemy[0].mon.held_item.as_deref(),
                Some("FOCUS_BAND"),
                "seed {seed}: still not spent"
            );
        }
    }
    assert!(
        ohko_saves > 0,
        "the band catches an OHKO too ({ohko_saves}/60)"
    );
}

/// QUICK_CLAW in doubles (`GetWhoStrikesFirst`, battle_main.c:3447-3480):
/// the 20% draw sets the holder's speed to UINT_MAX for the turn, so even
/// a 10-speed mon can lead. Negative side: without the claw a much slower
/// mon never strikes first.
#[test]
fn quick_claw_moves_first_in_doubles() {
    let d = dex();
    let c = chart();
    let player_first = |item: Option<&str>, seed: u32| -> bool {
        let mut b = session(
            seed,
            vec![
                mon("CHARMANDER", &["TACKLE"], 10, 400),
                mon("SQUIRTLE", &["TACKLE"], 5, 400),
            ],
            vec![
                mon("MEOWTH", &["TACKLE"], 900, 400),
                mon("RATTATA", &["TACKLE"], 800, 400),
            ],
        );
        b.player[0].mon.held_item = item.map(|s| s.to_string());
        b.choose_action(&d, &c, 0, "TACKLE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        let p = b
            .messages
            .iter()
            .position(|m| m.contains("CHARMANDER used TACKLE!"));
        let e = b
            .messages
            .iter()
            .position(|m| m.contains("MEOWTH used TACKLE!"));
        matches!((p, e), (Some(p), Some(e)) if p < e)
    };
    let with = (0..60u32)
        .filter(|&s| player_first(Some("QUICK_CLAW"), s))
        .count();
    let without = (0..60u32).filter(|&s| player_first(None, s)).count();
    assert!(with > 0, "the claw steals the turn sometimes ({with}/60)");
    assert_eq!(without, 0, "without it the slow mon never leads");
}

/// CHOICE_BAND's lock in doubles: the write at MOVEEND_CHOICE_MOVE
/// (battle_script_commands.c:4133-4162), the read that answers a
/// different pick (`CheckMoveLimitations`, battle_util.c:397-399) and the
/// switch-in clear. Negative side: a holder with no record keeps its pick
/// and a non-holder records nothing.
#[test]
fn choice_band_locks_the_doubles_move() {
    let d = dex();
    let c = chart();
    let mut b = session(
        7,
        vec![
            mon("CHARMANDER", &["TACKLE", "GROWL"], 200, 400),
            mon("SQUIRTLE", &["TACKLE", "GROWL"], 90, 400),
            // A third row: the switch-in half of the test needs a bench.
            mon("PIKACHU", &["TACKLE"], 80, 400),
        ],
        vec![mon("MEOWTH", &["TACKLE"], 10, 800), mon("RATTATA", &["TACKLE"], 20, 800)],
    );
    b.player[0].mon.held_item = Some("CHOICE_BAND".into());
    b.choose_action(&d, &c, 0, "TACKLE", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert_eq!(
        b.player[0].choiced.as_deref(),
        Some("TACKLE"),
        "the band recorded the move"
    );
    assert!(b.player[1].choiced.is_none(), "no band, no record");
    while matches!(b.phase, DPhase::Resolve) {
        b.page();
    }
    b.choose_action(&d, &c, 0, "GROWL", 0);
    b.choose_action(&d, &c, 1, "GROWL", 0);
    assert!(
        b.messages
            .iter()
            .any(|m| m.contains("CHARMANDER used TACKLE!")),
        "the lock answers the pick: {}",
        b.messages.join(" | ")
    );
    assert!(
        !b.messages.iter().any(|m| m.contains("CHARMANDER used GROWL!")),
        "the locked pick is replaced: {}",
        b.messages.join(" | ")
    );
    // The partner's own pick still goes through.
    assert!(
        b.messages
            .iter()
            .any(|m| m.contains("SQUIRTLE used GROWL!")),
        "{}",
        b.messages.join(" | ")
    );
    // Switching the locked battler out clears the record: the replacement
    // is a fresh `DoubleBattler` (SwitchInClearSetData, battle_main.c:2426).
    while matches!(b.phase, DPhase::Resolve) {
        b.page();
    }
    b.choose_switch(&d, &c, 0, 2);
    b.choose_action(&d, &c, 1, "TACKLE", 1);
    assert!(b.player[0].choiced.is_none(), "the bench clears the choice");
    assert_eq!(
        b.player[0].mon.species, "PIKACHU",
        "the switch really happened"
    );
    assert!(
        b.messages.iter().any(|m| m == "Go! PIKACHU!"),
        "{}",
        b.messages.join(" | ")
    );
}

/// LEPPA_BERRY in doubles (`HOLD_EFFECT_RESTORE_PP`, battle_util.c:
/// 2573-2607): the first exhausted move gets 10 PP back. Negative side:
/// with every move still holding PP the berry stays in hand.
#[test]
fn leppa_restores_a_doubles_pp() {
    let d = dex();
    let c = chart();
    let mut b = session(
        11,
        vec![
            mon("CHARMANDER", &["TACKLE", "EMBER"], 200, 400),
            mon("SQUIRTLE", &["TACKLE"], 90, 400),
        ],
        vec![mon("MEOWTH", &["TACKLE"], 10, 400), mon("RATTATA", &["TACKLE"], 20, 400)],
    );
    b.player[0].mon.held_item = Some("LEPPA_BERRY".into());
    b.player[0].mon.moves[1].1 = 0;
    b.choose_action(&d, &c, 0, "TACKLE", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 1);
    assert_eq!(b.player[0].mon.moves[1].1, 10, "the empty slot refilled");
    assert_eq!(b.player[0].mon.moves[0].1 > 0, true, "the used slot is untouched");
    assert_eq!(b.player[0].mon.held_item, None, "berry eaten");
    assert_eq!(b.player[0].last_consumed.as_deref(), Some("LEPPA_BERRY"));
    // Negative: nothing exhausted, nothing eaten.
    let mut b2 = session(
        11,
        vec![
            mon("CHARMANDER", &["TACKLE", "EMBER"], 200, 400),
            mon("SQUIRTLE", &["TACKLE"], 90, 400),
        ],
        vec![mon("MEOWTH", &["TACKLE"], 10, 400), mon("RATTATA", &["TACKLE"], 20, 400)],
    );
    b2.player[0].mon.held_item = Some("LEPPA_BERRY".into());
    b2.choose_action(&d, &c, 0, "TACKLE", 0);
    b2.choose_action(&d, &c, 1, "TACKLE", 1);
    assert_eq!(
        b2.player[0].mon.held_item.as_deref(),
        Some("LEPPA_BERRY"),
        "nothing to restore, nothing eaten"
    );
}

/// The sleep berries clear the NIGHTMARE with the sleep in doubles
/// (`HOLD_EFFECT_CURE_SLP` :2757-2762, `HOLD_EFFECT_CURE_STATUS`'s sleep
/// arm :2774-2779). Negative side: LUM curing a poison leaves it alone.
#[test]
fn sleep_berries_clear_the_doubles_nightmare() {
    let d = dex();
    let c = chart();
    let run = |item: &str, status: StatusCondition, nightmare: bool| -> (bool, bool) {
        let (player, enemies) = pair("CHARMANDER", "SQUIRTLE");
        let mut b = session(29, player, enemies);
        b.player[0].status = status;
        b.player[0].nightmare = nightmare;
        b.player[0].mon.held_item = Some(item.into());
        b.choose_action(&d, &c, 0, "TACKLE", 0);
        b.choose_action(&d, &c, 1, "TACKLE", 1);
        assert_eq!(b.player[0].mon.held_item, None, "{item} should be eaten");
        (
            matches!(b.player[0].status, StatusCondition::None),
            b.player[0].nightmare,
        )
    };
    assert_eq!(
        run("CHESTO_BERRY", StatusCondition::Sleep(2), true),
        (true, false),
        "CHESTO wakes it and the nightmare goes"
    );
    assert_eq!(
        run("LUM_BERRY", StatusCondition::Sleep(2), true),
        (true, false),
        "LUM's sleep arm does the same"
    );
    assert_eq!(
        run("LUM_BERRY", StatusCondition::Poison, true),
        (true, true),
        "a poison cure neither is a sleep cure nor clears the nightmare"
    );
}

/// WEATHER_BALL in doubles (`Cmd_setweatherballtype`,
/// battle_script_commands.c:9345-9367): the weather doubles the 50 power
/// *and* retypes the blast — rain WATER (4× on ROCK/GROUND), sun FIRE
/// (a quarter there), a clear field keeps it NORMAL (a quarter).
#[test]
fn weather_ball_retypes_in_doubles() {
    let d = dex();
    let c = chart();
    let shot = |weather: u8, seed: u32| -> (u16, bool, bool) {
        let mut b = session(
            seed,
            vec![
                mon("SNORLAX", &["WEATHER_BALL"], 200, 400),
                mon("SQUIRTLE", &["SPLASH"], 90, 400),
            ],
            vec![mon("GEODUDE", &["SPLASH"], 10, 2000), mon("RATTATA", &["SPLASH"], 20, 2000)],
        );
        b.weather = weather;
        b.weather_turns = if weather == 0 { 0 } else { 5 };
        b.weather_permanent = false;
        let before = b.enemy[0].mon.hp;
        b.choose_action(&d, &c, 0, "WEATHER_BALL", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 1);
        (
            before - b.enemy[0].mon.hp,
            b.messages.iter().any(|m| m == "It's super effective!"),
            b.messages
                .iter()
                .any(|m| m == "It's not very effective..."),
        )
    };
    let (clear, _se, clear_notvery) = shot(0, 5);
    assert!(clear_notvery && clear > 0, "clear: NORMAL vs ROCK/GROUND is a quarter");
    let (rain, rain_se, _) = shot(1, 5);
    assert!(rain_se, "rain retypes it WATER: 4× on ROCK/GROUND");
    let (sun, _sun_se, sun_notvery) = shot(2, 5);
    assert!(sun_notvery, "sun retypes it FIRE: a quarter there too");
    assert!(
        rain > clear * 2 && rain > sun * 2,
        "the ×4 chart and the rain ×1.5 show up ({clear} / {rain} / {sun})"
    );
}

/// The five flavor berries (`TRY_EAT_CONFUSE_BERRY`, battle_util.c:
/// 2454-2469): ≤ 1/2 HP heals `maxHP / 8`; a nature that dislikes the
/// flavor takes a confusion with it, a friendly one doesn't, and above
/// half HP nothing is eaten at all.
#[test]
fn flavor_berries_heal_and_may_confuse_in_doubles() {
    let eat = |nature: u8, hp_frac: u16, item: &str| -> (u16, u16, u8, bool) {
        let (player, enemies) = pair("CHARMANDER", "SQUIRTLE");
        let mut b = session(3, player, enemies);
        b.player[0].mon.nature = nature;
        b.player[0].mon.held_item = Some(item.into());
        let max = b.player[0].mon.max_hp;
        b.player[0].mon.hp = (max / hp_frac).max(1);
        let before = b.player[0].mon.hp;
        b.ent_items(Side::Player, 0, false);
        (
            b.player[0].mon.hp - before,
            max,
            b.player[0].confusion,
            b.player[0].mon.held_item.is_none(),
        )
    };
    // Bold (5) dislikes spicy (FIGY's flavor): heal + confusion.
    let (heal, max, confusion, eaten) = eat(5, 2, "FIGY_BERRY");
    assert_eq!(heal, max / 8, "1/8 max HP");
    assert!(confusion > 0, "the disliked flavor confuses");
    assert!(eaten, "the berry is eaten");
    // Hardy (0) is indifferent to spicy: the same heal, no confusion.
    let (heal, max, confusion, eaten) = eat(0, 2, "FIGY_BERRY");
    assert_eq!(heal, max / 8, "still heals");
    assert_eq!(confusion, 0, "an indifferent nature is not confused");
    assert!(eaten);
    // Above half HP the flavor berries stay put.
    let (heal, _, confusion, eaten) = eat(5, 1, "FIGY_BERRY");
    assert_eq!((heal, confusion, eaten), (0, 0, false));
}

/// The five pinch stat berries plus LANSAT and STARF (battle_util.c:
/// 2655-2718). Positive: each raises its own stat by one at ≤ 1/4 HP,
/// STARF two stages on a random one and LANSAT arms FOCUS_ENERGY.
/// Negative: above the blood line nothing is eaten, and an already-maxed
/// or already-focused target keeps its item.
#[test]
fn pinch_berries_raise_their_stat_in_doubles() {
    let eat = |item: &str, hp_frac: u16| -> DoubleBattle {
        let (player, enemies) = pair("CHARMANDER", "SQUIRTLE");
        let mut b = session(3, player, enemies);
        b.player[0].mon.held_item = Some(item.into());
        let max = b.player[0].mon.max_hp;
        b.player[0].mon.hp = (max / hp_frac).max(1);
        b.ent_items(Side::Player, 0, false);
        b
    };
    for (item, stat, label) in [
        ("LIECHI_BERRY", StatKind::Attack, "ATTACK"),
        ("GANLON_BERRY", StatKind::Defense, "DEFENSE"),
        ("SALAC_BERRY", StatKind::Speed, "SPEED"),
        ("PETAYA_BERRY", StatKind::SpAtk, "SP. ATK"),
        ("APICOT_BERRY", StatKind::SpDef, "SP. DEF"),
    ] {
        let b = eat(item, 4);
        assert_eq!(stage_of(&b.player[0].stages, stat), 1, "{item} +1");
        assert_eq!(b.player[0].mon.held_item, None, "{item} eaten");
        assert!(
            b.messages.iter().any(|m| m.contains(label) && m.contains("rose!")),
            "{item}: {}",
            b.messages.join(" | ")
        );
        // Negative: just above the quarter line, nothing happens.
        let b = eat(item, 3);
        assert_eq!(stage_of(&b.player[0].stages, stat), 0, "{item} at 1/3 HP");
        assert_eq!(
            b.player[0].mon.held_item.as_deref(),
            Some(item),
            "{item} stays put above the blood line"
        );
    }
    // STARF: +2 on exactly one of atk..spDef.
    let b = eat("STARF_BERRY", 4);
    let shifts: Vec<i8> = [
        StatKind::Attack,
        StatKind::Defense,
        StatKind::Speed,
        StatKind::SpAtk,
        StatKind::SpDef,
    ]
    .iter()
    .map(|k| stage_of(&b.player[0].stages, *k))
    .collect();
    assert_eq!(shifts.iter().filter(|s| **s != 0).count(), 1, "one stat only");
    assert!(shifts.contains(&2), "sharply (+2): {shifts:?}");
    assert!(b.messages.iter().any(|m| m.contains("sharply rose!")));
    // Negative: all five already maxed → the berry is not eaten.
    let mut b = session(3, pair("CHARMANDER", "SQUIRTLE").0, pair("CHARMANDER", "SQUIRTLE").1);
    b.player[0].mon.held_item = Some("STARF_BERRY".into());
    let max = b.player[0].mon.max_hp;
    b.player[0].mon.hp = max / 4;
    for k in [
        StatKind::Attack,
        StatKind::Defense,
        StatKind::Speed,
        StatKind::SpAtk,
        StatKind::SpDef,
    ] {
        if let Some(s) = match k {
            StatKind::Attack => Some(&mut b.player[0].stages.attack),
            StatKind::Defense => Some(&mut b.player[0].stages.defense),
            StatKind::Speed => Some(&mut b.player[0].stages.speed),
            StatKind::SpAtk => Some(&mut b.player[0].stages.sp_atk),
            StatKind::SpDef => Some(&mut b.player[0].stages.sp_def),
            _ => None,
        } {
            *s = 6;
        }
    }
    b.ent_items(Side::Player, 0, false);
    assert_eq!(
        b.player[0].mon.held_item.as_deref(),
        Some("STARF_BERRY"),
        "nothing to raise, nothing eaten"
    );
    // LANSAT: FOCUS_ENERGY, and an already-pumped target keeps the berry.
    let b = eat("LANSAT_BERRY", 4);
    assert!(b.player[0].focus_energy, "LANSAT arms FOCUS_ENERGY");
    assert_eq!(b.player[0].mon.held_item, None);
    let mut b = session(3, pair("CHARMANDER", "SQUIRTLE").0, pair("CHARMANDER", "SQUIRTLE").1);
    b.player[0].focus_energy = true;
    let max = b.player[0].mon.max_hp;
    b.player[0].mon.hp = max / 4;
    b.player[0].mon.held_item = Some("LANSAT_BERRY".into());
    b.ent_items(Side::Player, 0, false);
    assert_eq!(
        b.player[0].mon.held_item.as_deref(),
        Some("LANSAT_BERRY"),
        "already focused, nothing eaten"
    );
}

/// WHITE_HERB (`HOLD_EFFECT_RESTORE_STATS`, battle_util.c:2609-2624) and
/// MENTAL_HERB (`HOLD_EFFECT_CURE_ATTRACT`, :2819-2827). Positive halves:
/// a lowered stage snaps back and an infatuated battler is cured, both
/// eating the herb. Negative halves: nothing to fix keeps the herb.
#[test]
fn herbs_clean_up_in_doubles() {
    let (player, enemies) = pair("CHARMANDER", "SQUIRTLE");
    let mut b = session(3, player, enemies);
    b.player[0].stages.attack = -2;
    b.player[0].stages.evasion = -1;
    b.player[0].mon.held_item = Some("WHITE_HERB".into());
    b.ent_items(Side::Player, 0, false);
    assert_eq!(b.player[0].stages.attack, 0, "the drop is undone");
    assert_eq!(b.player[0].stages.evasion, 0, "evasion too");
    assert_eq!(b.player[0].mon.held_item, None, "herb spent");
    assert!(
        b.messages.iter().any(|m| m.contains("restored its status!")),
        "{}",
        b.messages.join(" | ")
    );
    // Negative: nothing lowered.
    let mut b = session(3, pair("CHARMANDER", "SQUIRTLE").0, pair("CHARMANDER", "SQUIRTLE").1);
    b.player[0].mon.held_item = Some("WHITE_HERB".into());
    b.ent_items(Side::Player, 0, false);
    assert_eq!(
        b.player[0].mon.held_item.as_deref(),
        Some("WHITE_HERB"),
        "nothing to restore"
    );
    // MENTAL_HERB: infatuation only.
    let mut b = session(3, pair("CHARMANDER", "SQUIRTLE").0, pair("CHARMANDER", "SQUIRTLE").1);
    b.player[0].infatuated = true;
    b.player[0].taunted = 3;
    b.player[0].mon.held_item = Some("MENTAL_HERB".into());
    b.ent_items(Side::Player, 0, false);
    assert!(!b.player[0].infatuated, "the infatuation is shed");
    assert_eq!(b.player[0].taunted, 3, "Gen III's herb never touches TAUNT");
    assert_eq!(b.player[0].mon.held_item, None, "herb spent");
    // Negative: not infatuated.
    let mut b = session(3, pair("CHARMANDER", "SQUIRTLE").0, pair("CHARMANDER", "SQUIRTLE").1);
    b.player[0].mon.held_item = Some("MENTAL_HERB".into());
    b.ent_items(Side::Player, 0, false);
    assert_eq!(
        b.player[0].mon.held_item.as_deref(),
        Some("MENTAL_HERB"),
        "nothing to cure"
    );
}
