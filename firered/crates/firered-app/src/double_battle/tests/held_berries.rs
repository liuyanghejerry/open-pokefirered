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

fn session(seed: u32, player_moves: &[&str], enemy_species: &str) -> DoubleBattle {
    let d = dex();
    let player = vec![
        strong("CHARMANDER", player_moves, 200),
        strong("SQUIRTLE", &["TACKLE"], 90),
    ];
    let mut b = DoubleBattle::new_trainer(
        &d,
        &player,
        "YOUNG_COUPLE_GIA_JES",
        "GIA & JES",
        20,
        vec![
            strong(enemy_species, &["TACKLE"], 10),
            strong("RATTATA", &["TACKLE"], 20),
        ],
        seed,
    );
    let c = chart();
    settle_intro(&mut b, &d, &c);
    b
}

/// BERRY_JUICE heals its param (20) at ≤ 1/2 HP and is consumed; above the
/// line nothing happens (the ORAN/SITRUS trigger face).
#[test]
fn berry_juice_heals_in_doubles() {
    let d = dex();
    let c = chart();
    let harmless = |b: &mut DoubleBattle| {
        // GROWL deals no damage, so the only HP movement is the berry.
        for i in 0..2 {
            b.enemy[i].mon.moves = vec![("GROWL".to_string(), 40)];
        }
    };
    let mut b = session(3, &["WATER_GUN"], "MEOWTH");
    harmless(&mut b);
    b.player[0].mon.held_item = Some("BERRY_JUICE".into());
    b.player[0].mon.hp = 40;
    b.player[0].mon.max_hp = 400;
    b.choose_action(&d, &c, 0, "WATER_GUN", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert_eq!(b.player[0].mon.hp, 60, "+20 from the crisis line");
    assert_eq!(b.player[0].mon.held_item, None, "the juice was drunk");
    assert!(
        b.messages.iter().any(|m| m == "CHARMANDER's BERRY JUICE\nrestored health!"),
        "the heal line: {:?}",
        b.messages
    );
    // Negative: above half HP the juice stays in the pack.
    let mut b2 = session(3, &["WATER_GUN"], "MEOWTH");
    harmless(&mut b2);
    b2.player[0].mon.held_item = Some("BERRY_JUICE".into());
    b2.player[0].mon.hp = 250;
    b2.player[0].mon.max_hp = 400;
    b2.choose_action(&d, &c, 0, "WATER_GUN", 0);
    b2.choose_action(&d, &c, 1, "TACKLE", 0);
    assert_eq!(b2.player[0].mon.hp, 250, "no heal above the line");
    assert_eq!(
        b2.player[0].mon.held_item.as_deref(),
        Some("BERRY_JUICE"),
        "still held"
    );
}

/// SEA_INCENSE's ×1.05 (`HOLD_EFFECT_WATER_POWER` param 5) lands on water
/// strikes and nothing else.
#[test]
fn sea_incense_boosts_water_in_doubles() {
    let d = dex();
    let c = chart();
    let dealt = |item: Option<&str>| -> u32 {
        let mut sum = 0u32;
        for seed in 0..12u32 {
            let mut b = session(seed, &["WATER_GUN"], "MEOWTH");
            b.player[0].mon.held_item = item.map(|s| s.to_string());
            b.enemy[0].mon.hp = 300;
            b.enemy[0].mon.max_hp = 300;
            let before = b.enemy[0].mon.hp;
            b.choose_action(&d, &c, 0, "WATER_GUN", 0);
            b.choose_action(&d, &c, 1, "TACKLE", 0);
            sum += before.saturating_sub(b.enemy[0].mon.hp) as u32;
        }
        sum
    };
    let plain = dealt(None);
    let incense = dealt(Some("SEA_INCENSE"));
    let mystic = dealt(Some("MYSTIC_WATER"));
    assert!(incense > plain, "SEA_INCENSE lifts water ({plain} -> {incense})");
    assert!(
        mystic > incense,
        "MYSTIC_WATER's ×1.1 beats it ({incense} -> {mystic})"
    );
}

/// AMULET_COIN doubles the prize (`HOLD_EFFECT_DOUBLE_PRIZE` →
/// `moneyMultiplier = 2`) — from the field, not from the bag.
#[test]
fn amulet_coin_doubles_the_prize_in_doubles() {
    let mut b = session(3, &["WATER_GUN"], "MEOWTH");
    b.money_mult = 20;
    b.trainer_last_level = 30;
    let base = b.prize();
    assert_eq!(base, 4 * 30 * 20 * 2, "the class and double-battle multipliers");
    b.player[0].mon.held_item = Some("AMULET_COIN".into());
    b.switch_in_held_item(Side::Player,0);
    assert_eq!(b.prize(), base * 2, "AMULET_COIN doubles it");
    // Negative: the same field off a different battle with no coin.
    let mut b2 = session(3, &["WATER_GUN"], "MEOWTH");
    b2.money_mult = 20;
    b2.trainer_last_level = 30;
    assert_eq!(b2.prize(), base, "no coin, no multiplier");
}
