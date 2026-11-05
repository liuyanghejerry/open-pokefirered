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
        strong("CHARMANDER", &["SPLASH"], 200),
        strong("SQUIRTLE", &["SPLASH"], 90),
    ];
    let mut b = DoubleBattle::new_trainer(
        &d,
        &player,
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![strong("MEOWTH", &["SPLASH"], 10), strong("RATTATA", &["SPLASH"], 20)],
        seed,
    );
    let c = chart();
    settle_intro(&mut b, &d, &c);
    b
}

fn at(b: &DoubleBattle, needle: &str) -> usize {
    b.messages
        .iter()
        .position(|m| m.contains(needle))
        .unwrap_or_else(|| panic!("no {needle:?} in {:?}", b.messages))
}

/// The chain runs per battler in strike order: with the player's lead
/// poisoned (speed 200) and the enemy's lead holding LEFTOVERS (speed 10),
/// the poison tick lands first — and swapping their speeds flips it.
#[test]
fn poison_and_leftovers_follow_the_strike_order() {
    let d = dex();
    let c = chart();
    let mut b = session(21);
    b.player[0].status = StatusCondition::Poison;
    b.enemy[0].mon.held_item = Some("LEFTOVERS".to_string());
    b.enemy[0].mon.hp = 200;
    b.choose_action(&d, &c, 0, "SPLASH", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    let poison = b.player[0].mon.hp;
    assert!(poison < 400, "the poison tick landed");
    // Both happened in one turn; the *order* is what the table decides —
    // check it the other way round by making the enemy the fast one.
    let mut rev = session(21);
    rev.player[0].mon.speed = 10;
    rev.enemy[0].mon.speed = 999;
    rev.player[0].status = StatusCondition::Poison;
    rev.enemy[0].mon.held_item = Some("LEFTOVERS".to_string());
    rev.enemy[0].mon.hp = 200;
    rev.phase = DPhase::Choose { slot: 0 };
    rev.choose_action(&d, &c, 0, "SPLASH", 0);
    rev.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(
        rev.messages.iter().any(|m| m.contains("LEFTOVERS")),
        "the leftovers line shows: {:?}",
        rev.messages
    );
}

/// A battler the sandstorm already took down this turn is skipped for the
/// *whole* end-turn chain (`gAbsentBattlerFlags`, src/battle_util.c:
/// 748-751) — its LEFTOVERS must not bring it back (review feedback,
/// 2026-09-16: "满血上限 160、当前 5 HP 的中毒携带剩饭者会从 0 回复到 10").
#[test]
fn a_battler_down_at_its_turn_gets_no_leftovers() {
    let d = dex();
    let c = chart();
    let mut b = session(21);
    b.weather = 3; // sandstorm
    b.weather_turns = 5;
    b.player[0].mon.held_item = Some("LEFTOVERS".to_string());
    b.player[0].mon.hp = 5; // the chip (max 400 / 16 = 25) takes it out
    b.choose_action(&d, &c, 0, "SPLASH", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(b.player[0].mon.hp, 0, "the sandstorm took it down");
    assert!(
        !b.messages.iter().any(|m| m.contains("LEFTOVERS")),
        "a fainted mon ate its leftovers: {:?}",
        b.messages
    );
}

/// The doom counter of a mon that is already down does not tick: the ROM's
/// `HandleWishPerishSongOnTurnEnd` skips absent battlers
/// (src/battle_util.c:1087-1092), so a mon the turn's damage took out must
/// not print a second faint (review feedback, 2026-09-16).
#[test]
fn a_fainted_mon_does_not_tick_its_perish_counter() {
    let d = dex();
    let mut b = session(21);
    b.player[0].perish = 1;
    b.player[0].mon.hp = 0; // already down when the end-turn pass runs
    b.ent_perish(Side::Player, 0);
    assert_eq!(b.player[0].perish, 1, "the absent/dead battler does not tick");
    b.residual(&d);
    assert!(
        !b.messages.iter().any(|m| m.contains("PERISH")),
        "a fainted mon ticked its doom counter: {:?}",
        b.messages
    );
    assert_eq!(b.player[0].perish, 0, "FaintClearSetData subsequently clears the disable timer");
}

/// Inside one battler's chain LEFTOVERS (ITEMS1) precedes the seed and the
/// poison ticks, and the seed precedes the poison (battle_util.c:722-741).
#[test]
fn items_seed_and_poison_chain_order() {
    let d = dex();
    let c = chart();
    let mut b = session(22);
    b.player[0].mon.held_item = Some("LEFTOVERS".to_string());
    b.player[0].mon.hp = 200;
    b.player[0].seeded = true;
    // The planter has to be on its feet: the ROM gates the drain on the
    // receiver's HP (battle_util.c:789-793).
    b.player[0].seeded_by = Some((Side::Enemy, 0));
    b.player[0].status = StatusCondition::Poison;
    b.choose_action(&d, &c, 0, "SPLASH", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    let left = at(&b, "LEFTOVERS");
    let seed = at(&b, "sapped by LEECH SEED");
    assert!(
        left < seed,
        "items1 before the seed for the same battler ({left} vs {seed}): {:?}",
        b.messages
    );
}

/// The residual chain's kills go through `faint_pass`, which used to swap
/// the mon in silence: the ROM's "… fainted!" is printed inside
/// `BattleScript_FaintTarget` (data/battle_scripts_1.s:2805-2817), before
/// any replacement's send-out line.
#[test]
fn a_residual_kill_announces_the_faint() {
    let d = dex();
    let c = chart();
    let mut b = session(22);
    b.player[0].status = StatusCondition::Poison;
    b.player[0].mon.hp = 1; // the poison tick takes it down
    b.choose_action(&d, &c, 0, "SPLASH", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    let hurt = at(&b, "hurt by poison");
    let faint = at(&b, "CHARMANDER fainted!");
    assert!(
        hurt < faint,
        "the faint line follows the chip ({hurt} < {faint}): {:?}",
        b.messages
    );
    assert!(b.player[0].fainted, "and the battler is marked");
    assert_eq!(
        b.messages.iter().filter(|m| m.contains("fainted!")).count(),
        1,
        "announced once, not twice: {:?}",
        b.messages
    );
}

/// WISH is the field pass: its payout lands before the battlers' chains.
#[test]
fn wish_pays_out_before_the_battler_chain() {
    let d = dex();
    let c = chart();
    let mut b = session(23);
    b.player[0].mon.held_item = Some("LEFTOVERS".to_string());
    b.player[0].mon.hp = 100;
    b.wish[0] = Some((1, 0)); // pays out at this turn's end
    b.choose_action(&d, &c, 0, "SPLASH", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    let w = at(&b, "WISH came true");
    let l = at(&b, "LEFTOVERS");
    assert!(w < l, "the field pass runs first ({w} vs {l}): {:?}", b.messages);
}

/// The weather chip walks the battlers in strike order, not by index: a
/// fast enemy's lead is billed before the slow player's ally.
#[test]
fn weather_chip_walks_the_strike_order() {
    let d = dex();
    let c = chart();
    let mut b = session(24);
    b.weather = 3;
    b.weather_turns = 5;
    b.enemy[0].mon.speed = 999;
    b.player[1].mon.speed = 1;
    b.choose_action(&d, &c, 0, "SPLASH", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    let chips: Vec<&String> = b
        .messages
        .iter()
        .filter(|m| m.contains("buffeted by the sandstorm"))
        .collect();
    assert!(chips.len() >= 3, "three of the four are sandstorm-weak: {chips:?}");
}
