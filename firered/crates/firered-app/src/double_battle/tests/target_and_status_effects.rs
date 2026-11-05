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

fn next_turn(b: &mut DoubleBattle, d: &Pokedex, c: &TypeChart, mv: &str) {
    b.phase = DPhase::Choose { slot: 0 };
    while matches!(b.phase, DPhase::Resolve) {
        b.page();
    }
    b.messages.clear();
    set_moves(b, 1, &["SPLASH"]);
    b.player[0].mon.moves = vec![(mv.to_string(), 20)];
    b.choose_action(d, c, 0, mv, 0);
    b.choose_action(d, c, 1, "SPLASH", 0);
}

/// MUD_SPORT halves *Electric power* field-wide (pokemon.c:2492) — the
/// doubles reading is "one user weakens it for all four battlers". The
/// same seed is replayed with and without the sport, so the only thing
/// that differs is the halver.
#[test]
fn mud_sport_halves_electric_power_field_wide() {
    let d = dex();
    let c = chart();
    for seed in 0..24u32 {
        let at = |with_sport: bool| -> (u32, bool) {
            let mut b = session(seed * 13 + 1, &["SPLASH"], &["THUNDERBOLT"]);
            let before = b.player[0].mon.hp;
            if with_sport {
                b.player[1].mud_sport = true;
            }
            b.choose_action(&d, &c, 0, "SPLASH", 0);
            b.choose_action(&d, &c, 1, "SPLASH", 0);
            (
                (before - b.player[0].mon.hp) as u32,
                b.messages.iter().any(|m| m.contains("critical hit")),
            )
        };
        let (plain, crit_a) = at(false);
        let (sported, crit_b) = at(true);
        if crit_a || crit_b || plain == 0 {
            continue;
        }
        assert!(
            sported * 100 >= plain * 42 && sported * 100 <= plain * 58,
            "electric power halved ({sported} vs {plain} at seed {seed})"
        );
        return;
    }
    panic!("no crit-free electric turn in 24 seeds");
}

/// WATER_SPORT is the fire-side twin, and the move itself announces the
/// field-wide halver (Cmd_settypebasedhalvers,
/// battle_script_commands.c:9316-9340).
#[test]
fn water_sport_halves_fire_power() {
    let d = dex();
    let c = chart();
    let mut b = session(4, &["WATER_SPORT"], &["SPLASH"]);
    b.choose_action(&d, &c, 0, "WATER_SPORT", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(
        b.messages.iter().any(|m| m.contains("Fire's power was weakened")),
        "the sport line shows: {:?}",
        b.messages
    );
    assert!(b.any_sport(false), "the field carries it");
    let (mut plain, mut sported) = (0u32, 0u32);
    for seed in 0..24u32 {
        let at = |sport: bool| -> (u32, bool) {
            let mut b = session(seed * 7 + 3, &["SPLASH"], &["FLAMETHROWER"]);
            b.player[0].mon.sp_def = 10;
            let before = b.player[0].mon.hp;
            if sport {
                b.player[1].water_sport = true;
            }
            b.choose_action(&d, &c, 0, "SPLASH", 0);
            b.choose_action(&d, &c, 1, "SPLASH", 0);
            (
                (before - b.player[0].mon.hp) as u32,
                b.messages.iter().any(|m| m.contains("critical hit")),
            )
        };
        let (p, ca) = at(false);
        let (sp, cb) = at(true);
        if ca || cb || p == 0 {
            continue;
        }
        plain = p;
        sported = sp;
        break;
    }
    assert!(plain > 0, "the ember connects");
    assert!(
        sported * 100 >= plain * 42 && sported * 100 <= plain * 58,
        "fire power halved ({sported} vs {plain})"
    );
}

/// SPIKES: three layers on the opposing side, each switch-in billed
/// maxHP / ((5 - layers) * 2).
#[test]
fn spikes_stack_and_bill_switch_ins() {
    let d = dex();
    let c = chart();
    let mut b = session(2, &["SPIKES"], &["SPLASH"]);
    for layer in 1..=3 {
        next_turn(&mut b, &d, &c, "SPIKES");
        assert_eq!(b.spikes[1], layer, "layer {layer} lands");
    }
    next_turn(&mut b, &d, &c, "SPIKES");
    assert!(
        b.messages.iter().any(|m| m.contains("But it failed!")),
        "the fourth layer fails"
    );
    // A switch-in on the spiked side pays 1/4 with three layers.
    b.admit_test_enemy_bench(vec![strong("RATTATA", &["SPLASH"], 20)]);
    b.enemy[0].mon.hp = 0;
    next_turn(&mut b, &d, &c, "SPLASH");
    let first_trace=finish_exp_interruption_transcript(&mut b);
    assert!(
        first_trace.iter().any(|m| m.contains("hurt by SPIKES")),
        "the switch-in is billed: {:?}",
        first_trace
    );
    // A FLYING-type walks over them untouched — and *silently*: the ROM's
    // gate (battle_script_commands.c:4971-4975) only skips the bill
    // script, and the game has no "unaffected by SPIKES" string at all.
    b.admit_test_enemy_bench(vec![strong("PIDGEY", &["SPLASH"], 20)]);
    b.enemy[1].mon.hp = 0;
    next_turn(&mut b, &d, &c, "SPLASH");
    finish_exp_interruption(&mut b);
    assert_eq!(b.enemy[1].mon.hp, 400, "PIDGEY floats over the spikes");
    assert!(
        !b.messages.iter().any(|m| m.contains("unaffected")),
        "and gets no line: {:?}",
        b.messages
    );
}

/// `tryfaintmon_spikes`'s walk on the doubles bench
/// (data/battle_scripts_1.s:3365-3370): the mon the bill kills on the way
/// in faints on the spot (`BattleScript_SpikesOnTargetFainted` →
/// `BattleScript_HandleFaintedMon`), the next standing bench mon steps in
/// onto the same layers and is billed in turn, and the walk stops at the
/// first survivor — the killed one is dropped rather than left standing on
/// the field at 0 HP.
#[test]
fn doubles_spikes_walk_the_enemy_bench_until_a_survivor_steps_in() {
    let d = dex();
    let c = chart();
    let player = vec![
        strong("CHARMANDER", &["SPLASH"], 200),
        strong("SQUIRTLE", &["SPLASH"], 90),
    ];
    let foes = vec![
        strong("MEOWTH", &["SPLASH"], 10),
        strong("RATTATA", &["SPLASH"], 20),
        strong("SANDSHREW", &["SPLASH"], 30),
        strong("GEODUDE", &["SPLASH"], 40),
        strong("MACHOP", &["SPLASH"], 50),
    ];
    let mut b = DoubleBattle::new_trainer(
        &d,
        &player,
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        foes,
        4,
    );
    settle_intro(&mut b, &d, &c);
    b.messages.clear();
    // Three layers sit on the foe's side: the first bench mon is one bill
    // from going down, the second one pays and stands, the third never
    // walks.
    b.spikes[1] = 3;
    let first_bill = (b.enemy_bench[0].max_hp / 4).max(1);
    b.enemy_bench[0].hp = first_bill;
    let survivor_hp = b.enemy_bench[1].hp;
    let survivor_bill = (b.enemy_bench[1].max_hp / 4).max(1);
    b.enemy[0].mon.hp = 0;
    next_turn(&mut b, &d, &c, "SPLASH");
    let transcript=finish_exp_interruption_transcript(&mut b);
    let hurt: Vec<(usize, String)> = transcript
        .iter()
        .enumerate()
        .filter_map(|(n, m)| {
            m.strip_suffix(" is hurt by SPIKES!")
                .map(|name| (n, name.to_string()))
        })
        .collect();
    assert_eq!(
        hurt.iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>(),
        vec!["SANDSHREW", "GEODUDE"],
        "both walked mons are billed, in bench order: {:?}",
        transcript
    );
    let at = |needle: &str| {
        transcript
            .iter()
            .position(|m| m.contains(needle))
            .unwrap_or_else(|| panic!("no {needle:?} line: {:?}", transcript))
    };
    let sent_first = at("sent out SANDSHREW!");
    let fainted = at("SANDSHREW fainted!");
    let sent_survivor = at("sent out GEODUDE!");
    assert!(
        sent_first < hurt[0].0
            && hurt[0].0 < fainted
            && fainted < sent_survivor
            && sent_survivor < hurt[1].0,
        "the doomed mon is announced where it pays, the survivor's line follows its send-out"
    );
    assert_eq!(b.enemy[0].mon.species, "GEODUDE", "the survivor is the one sent out");
    assert_eq!(
        b.enemy[0].mon.hp,
        survivor_hp - survivor_bill,
        "and pays its own bill exactly once"
    );
    assert!(b.enemy[0].mon.hp > 0 && !b.enemy[0].fainted, "and stands");
    assert!(
        b.enemy.iter().all(|x| x.mon.hp > 0 || x.fainted),
        "no battler the bill killed is left standing at 0 HP"
    );
    assert!(
        b.fainted_foes.iter().any(|(s, _)| s == "SANDSHREW"),
        "the walked-dead mon scores its faint: {:?}",
        b.fainted_foes
    );
    assert_eq!(
        b.enemy_bench.iter().filter(|m| m.hp != 0).map(|m| m.species.as_str()).collect::<Vec<_>>(),
        vec!["MACHOP"],
        "only MACHOP remains available; fainted original party rows stay recorded"
    );
    let party = b.enemy_party_in_original_order();
    assert_eq!(party[0].hp, 0);
    assert_eq!(party[2].hp, 0);
    assert_eq!(party[4].hp, 400, "and nobody behind the survivor pays");
    // TryFinish replaces after the faint/EXP callback, before later
    // selected actors. The cascade still resolves at this entry.
    assert!(
        at("sent out GEODUDE!") < at("SQUIRTLE used SPLASH!"),
        "the cascade resolves at the switch-in: {:?}",
        transcript
    );
}

/// The same walk on the player's bench: the replacement the bill kills is
/// announced (the doubles' lines are built from the mon's own name, so
/// there is no `Step::Faint` misnaming trap), its party row takes the 0 HP
/// the session writes back, and the next standing row steps in and is
/// billed in turn.
#[test]
fn doubles_spikes_walk_the_player_bench_until_a_survivor_steps_in() {
    let d = dex();
    let c = chart();
    let player = vec![
        strong("CHARMANDER", &["SPLASH"], 200),
        strong("SQUIRTLE", &["SPLASH"], 90),
        strong("SANDSHREW", &["SPLASH"], 30),
        strong("GEODUDE", &["SPLASH"], 40),
        strong("MACHOP", &["SPLASH"], 50),
    ];
    let foes = vec![
        strong("MEOWTH", &["SPLASH"], 10),
        strong("RATTATA", &["SPLASH"], 20),
    ];
    let mut b = DoubleBattle::new_trainer(
        &d,
        &player,
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        foes,
        4,
    );
    settle_intro(&mut b, &d, &c);
    b.messages.clear();
    b.spikes[0] = 3;
    let first_bill = (b.player_party[2].max_hp / 4).max(1);
    b.player_party[2].hp = first_bill;
    let survivor_hp = b.player_party[3].hp;
    let survivor_bill = (b.player_party[3].max_hp / 4).max(1);
    b.player[0].mon.hp = 0;
    next_turn(&mut b, &d, &c, "SPLASH");
    let hurt: Vec<(usize, String)> = b
        .messages
        .iter()
        .enumerate()
        .filter_map(|(n, m)| {
            m.strip_suffix(" is hurt by SPIKES!")
                .map(|name| (n, name.to_string()))
        })
        .collect();
    assert_eq!(
        hurt.iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>(),
        vec!["SANDSHREW", "GEODUDE"],
        "both walked mons are billed, in party order: {:?}",
        b.messages
    );
    let at = |needle: &str| {
        b.messages
            .iter()
            .position(|m| m.contains(needle))
            .unwrap_or_else(|| panic!("no {needle:?} line: {:?}", b.messages))
    };
    let sent_first = at("Go, SANDSHREW!");
    let fainted = at("SANDSHREW fainted!");
    let sent_survivor = at("Go, GEODUDE!");
    assert!(
        sent_first < hurt[0].0
            && hurt[0].0 < fainted
            && fainted < sent_survivor
            && sent_survivor < hurt[1].0,
        "the doomed mon is announced where it pays, the survivor's line follows its send-out"
    );
    assert_eq!(b.player[0].mon.species, "GEODUDE", "the survivor is the one sent out");
    assert_eq!(b.slot_party_index[0], 3, "and the slot points at its party row");
    assert_eq!(
        b.player[0].mon.hp,
        survivor_hp - survivor_bill,
        "it pays its own bill exactly once"
    );
    assert!(b.player[0].mon.hp > 0 && !b.player[0].fainted, "and stands");
    assert_eq!(b.player_party[0].hp, 0, "the lead that went down keeps its 0 HP row");
    assert_eq!(b.player_party[2].hp, 0, "so does the replacement the bill killed");
    assert_eq!(b.player_party[4].hp, 400, "and nobody behind the survivor pays");
    // The original per-action TryFinish replaces before later actors.
    // The incoming survivor still cannot execute the departed mon's action.
    assert!(
        at("Go, GEODUDE!") < at("Foe MEOWTH used SPLASH!"),
        "the cascade resolves before the remaining actors: {:?}",
        b.messages
    );
}

/// The other doubles site that bills a switch-in: the forced switch of
/// ROAR (`Cmd_forcerandomswitch`). The dragged-in mon pays its bill and —
/// when the bill kills it — is announced and marked down on the spot
/// (`faint_pass` then skips it instead of finding a 0 HP battler still
/// standing), while the walk pulls the next standing bench mon, which on
/// this path is the mon the drag just traded onto the bench.
///
/// The visible outcome alone cannot tell the walk from the older fail-safe
/// (`faint_pass` runs right after every action and would repair the slot
/// the same way); the two bench tests above are the ones that pin the walk
/// itself, this one guards the forced switch's own shape.
#[test]
fn doubles_spikes_walk_a_dragged_battler_that_dies_on_the_way_in() {
    let d = dex();
    let c = chart();
    let mut b = session(3, &["ROAR"], &["SPLASH"]);
    b.spikes[1] = 3;
    b.admit_test_enemy_bench(vec![strong("SANDSHREW", &["SPLASH"], 30)]);
    b.enemy_bench[0].hp = (b.enemy_bench[0].max_hp / 4).max(1);
    let billed = (b.enemy_bench[0].max_hp / 4).max(1);
    b.choose_action(&d, &c, 0, "ROAR", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(
        b.messages.iter().any(|m| m == "Foe SANDSHREW was\ndragged out!"),
        "the drag lands: {:?}",
        b.messages
    );
    let hurt: Vec<(usize, String)> = b
        .messages
        .iter()
        .enumerate()
        .filter_map(|(n, m)| {
            m.strip_suffix(" is hurt by SPIKES!")
                .map(|name| (n, name.to_string()))
        })
        .collect();
    assert_eq!(
        hurt.iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>(),
        vec!["SANDSHREW", "MEOWTH"],
        "the dragged-in mon is billed, then the mon behind it: {:?}",
        b.messages
    );
    let at = |needle: &str| {
        b.messages
            .iter()
            .position(|m| m.contains(needle))
            .unwrap_or_else(|| panic!("no {needle:?} line: {:?}", b.messages))
    };
    let sent_first = at("Foe SANDSHREW was\ndragged out!");
    let fainted = at("SANDSHREW fainted!");
    let sent_survivor = at("sent out MEOWTH!");
    assert!(
        sent_first < hurt[0].0
            && hurt[0].0 < fainted
            && fainted < sent_survivor
            && sent_survivor < hurt[1].0,
        "the doomed mon is announced where it pays, the survivor's line follows its send-out"
    );
    assert_eq!(
        b.enemy[0].mon.species, "MEOWTH",
        "the mon behind the killed one is the one left out"
    );
    assert_eq!(b.enemy[0].mon.hp, 400 - billed, "and pays its own bill once");
    assert!(b.enemy[0].mon.hp > 0 && !b.enemy[0].fainted, "and stands");
    assert!(
        b.enemy.iter().all(|x| x.mon.hp > 0 || x.fainted),
        "no battler the bill killed is left standing at 0 HP"
    );
    assert!(
        b.enemy_bench.iter().all(|mon| mon.hp == 0),
        "the killed drag-in keeps its original party row but cannot return: {:?}",
        b.enemy_bench.iter().map(|m| (m.species.clone(), m.hp)).collect::<Vec<_>>()
    );
    assert!(b.outcome.is_none(), "the partner keeps the side alive");
}

/// ROAR drags a foe out and the replacement follows the doubles rule:
/// three mons that can fight (the singles rule is two), never the
/// partner's party index, and no pull on a ROOTED target.
#[test]
fn roar_force_switches_with_the_doubles_gate() {
    let d = dex();
    let c = chart();
    // Two foes only: the doubles gate refuses (needs three).
    let mut thin = session(3, &["ROAR"], &["SPLASH"]);
    thin.choose_action(&d, &c, 0, "ROAR", 0);
    thin.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(
        thin.messages.iter().any(|m| m.contains("But it failed!")),
        "two-mons doubles can't be dragged: {:?}",
        thin.messages
    );
    // Three: the drag goes through and a bench mon steps in.
    let mut b = session(3, &["ROAR"], &["SPLASH"]);
    b.admit_test_enemy_bench(vec![strong("PIDGEY", &["SPLASH"], 30)]);
    b.choose_action(&d, &c, 0, "ROAR", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(
        b.messages.iter().any(|m| m == "Foe PIDGEY was\ndragged out!"),
        "the drag line shows: {:?}",
        b.messages
    );
    assert!(
        b.enemy.iter().any(|e| e.mon.species == "PIDGEY"),
        "the bench replacement stepped in"
    );
    // A rooted target can't be dragged (battle_scripts_1.s:600).
    let mut r = session(3, &["ROAR"], &["SPLASH"]);
    r.admit_test_enemy_bench(vec![strong("PIDGEY", &["SPLASH"], 30)]);
    r.enemy[0].rooted = true;
    r.choose_action(&d, &c, 0, "ROAR", 0);
    r.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(
        r.messages.iter().any(|m| m == "Foe MEOWTH anchored\nitself with its roots!"),
        "roots hold: {:?}",
        r.messages
    );
}

/// INGRAIN heals 1/16 at the turn's end and blocks the manual switch.
#[test]
fn ingrain_heals_and_roots_the_user() {
    let d = dex();
    let c = chart();
    let mut b = session(5, &["INGRAIN"], &["SPLASH"]);
    b.choose_action(&d, &c, 0, "INGRAIN", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(b.player[0].rooted, "the roots went down");
    b.player[0].mon.hp = 200;
    next_turn(&mut b, &d, &c, "INGRAIN");
    assert!(
        b.messages.iter().any(|m| m.contains("absorbed nutrients")),
        "the heal line shows: {:?}",
        b.messages
    );
    assert_eq!(b.player[0].mon.hp, 225, "1/16 of 400 comes back");
    // The rooted mon refuses the manual switch (the party menu would only
    // open while the slot is choosing).
    b.phase = DPhase::Choose { slot: 0 };
    b.choose_switch(&d, &c, 0, 1);
    assert!(
        b.messages.iter().any(|m| m.contains("can't be switched out")),
        "roots pin the user down: {:?}",
        b.messages
    );
}

/// LEECH_SEED drains 1/8 to the *seeder's* HP each turn end, per battler.
#[test]
fn leech_seed_drains_into_the_seeder() {
    let d = dex();
    let c = chart();
    let mut b = session(6, &["LEECH_SEED"], &["SPLASH"]);
    let mut landed = false;
    for seed in 0..12u32 {
        b = session(seed * 5 + 1, &["LEECH_SEED"], &["SPLASH"]);
        b.choose_action(&d, &c, 0, "LEECH_SEED", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        if b.enemy.iter().any(|e| e.seeded) {
            landed = true;
            break;
        }
    }
    assert!(landed, "the seed lands within twelve seeds");
    b.player[0].mon.hp = 200;
    let foe_before = [b.enemy[0].mon.hp, b.enemy[1].mon.hp];
    let mine_before = b.player[0].mon.hp;
    next_turn(&mut b, &d, &c, "SPLASH");
    assert!(
        b.messages.iter().any(|m| m.contains("sapped by LEECH SEED")),
        "the drain line shows: {:?}",
        b.messages
    );
    let sapped = (foe_before[0] - b.enemy[0].mon.hp) as u32 + (foe_before[1] - b.enemy[1].mon.hp) as u32;
    assert_eq!(sapped, 50, "1/8 of 400 off the seeded foe");
    let healed = b.player[0].mon.hp as i32 - mine_before as i32;
    assert!(healed >= 50, "the seeder collected it ({healed})");
}

/// WISH pays out half max HP two turns later, and only once.
#[test]
fn wish_pays_out_two_turns_later() {
    let d = dex();
    let c = chart();
    let mut b = session(7, &["WISH"], &["SPLASH"]);
    b.choose_action(&d, &c, 0, "WISH", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(b.messages.iter().any(|m| m.contains("made a wish")));
    b.player[0].mon.hp = 100;
    next_turn(&mut b, &d, &c, "SPLASH");
    assert!(
        b.messages.iter().any(|m| m.contains("WISH came true")),
        "it pays out on the turn after: {:?}",
        b.messages
    );
    assert_eq!(b.player[0].mon.hp, 300, "half of 400 back");
}

/// YAWN puts the target to sleep one turn later, and the MOONLIGHT
/// family heals by weather (1/2 clear, 2/3 sun, 1/4 rain).
#[test]
fn yawn_sleeps_later_and_weather_heals_scale() {
    let d = dex();
    let c = chart();
    let mut b = session(8, &["YAWN"], &["SPLASH"]);
    b.choose_action(&d, &c, 0, "YAWN", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(
        b.messages.iter().any(|m| m.contains("grew drowsy")),
        "the yawn line shows: {:?}",
        b.messages
    );
    assert!(b.enemy.iter().any(|e| e.yawn > 0), "the fuse is lit");
    next_turn(&mut b, &d, &c, "SPLASH");
    assert!(
        b.enemy.iter().any(|e| matches!(e.status, StatusCondition::Sleep(_))),
        "the drowsy foe fell asleep: {:?}",
        b.messages
    );
    // Weather heals: clear 1/2, sun 2/3, rain 1/4.
    for (weather, want) in [(0u8, 200u16), (2, 266), (1, 100)] {
        let mut h = session(9, &["MOONLIGHT"], &["SPLASH"]);
        h.weather = weather;
        h.player[0].mon.hp = 50;
        h.choose_action(&d, &c, 0, "MOONLIGHT", 0);
        h.choose_action(&d, &c, 1, "SPLASH", 0);
        assert_eq!(
            h.player[0].mon.hp,
            50 + want,
            "weather {weather} heals {want}"
        );
    }
}
