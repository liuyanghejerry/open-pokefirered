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

/// The hook's landing spot: a contact hit on a ROUGH_SKIN bearer bills
/// the *attacker* maxHP/16 — the doubles engine had no move-end hook at
/// all before M526, so nothing of this family could land.
#[test]
fn rough_skin_bills_the_contact_attacker() {
    let d = dex();
    let c = chart();
    let mut b = session(3, &["SCRATCH"], &["SPLASH"]);
    b.enemy[0].mon.ability = Some("ROUGH_SKIN".to_string());
    let before = b.player[0].mon.hp;
    b.choose_action(&d, &c, 0, "SCRATCH", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(
        b.messages.iter().any(|m| m.contains("ROUGH SKIN\nhurt")),
        "the rough skin line shows: {:?}",
        b.messages
    );
    assert!(
        b.player[0].mon.hp < before || b.player[0].mon.hp == 0,
        "a quarter of the attacker's HP went away"
    );
}

/// STATIC paralyses the attacker 1/3 of the time on contact — over seeds
/// both outcomes appear (the old engine never rolled it).
#[test]
fn static_paralyses_contact_attackers_sometimes() {
    let d = dex();
    let c = chart();
    let (mut hit, mut miss) = (0, 0);
    for seed in 0..24u32 {
        let mut b = session(seed * 7 + 1, &["SCRATCH"], &["SPLASH"]);
        b.enemy[0].mon.ability = Some("STATIC".to_string());
        b.choose_action(&d, &c, 0, "SCRATCH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        if matches!(b.player[0].status, StatusCondition::Paralysis) {
            hit += 1;
        } else {
            miss += 1;
        }
    }
    assert!(hit > 0, "STATIC fires sometimes ({hit}/24)");
    assert!(miss > 0, "and stays quiet the rest ({miss}/24)");
}

/// COLOR_CHANGE retypes the struck bearer — the other hook M518 listed
/// as unlandable in doubles.
#[test]
fn color_change_retypes_the_struck_battler() {
    let d = dex();
    let c = chart();
    let mut b = session(4, &["EMBER"], &["SPLASH"]);
    b.enemy[0].mon.ability = Some("COLOR_CHANGE".to_string());
    b.choose_action(&d, &c, 0, "EMBER", 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    let fire = d.type_id("TYPE_FIRE").unwrap();
    assert!(
        b.messages.iter().any(|m| m.contains("COLOR CHANGE made it the")),
        "the retype line shows: {:?}",
        b.messages
    );
    let hit = [0usize, 1].into_iter().find(|&s| b.enemy[s].mon.type_ids == vec![fire]);
    assert!(hit.is_some(), "the struck foe is FIRE now");
}

/// CUTE_CHARM infatuates the attacker (1/3, opposite genders only) and
/// OBLIVIOUS shrugs it off — both were dead code in doubles before.
#[test]
fn cute_charm_infatuates_and_oblivious_blocks() {
    let d = dex();
    let c = chart();
    let (mut got, mut blocked) = (0, 0);
    for seed in 0..24u32 {
        let mut b = session(seed * 11 + 2, &["SCRATCH"], &["SPLASH"]);
        b.enemy[0].mon.ability = Some("CUTE_CHARM".to_string());
        b.enemy[0].mon.female = Some(true);
        b.player[0].mon.female = Some(false);
        b.choose_action(&d, &c, 0, "SCRATCH", 0);
        b.choose_action(&d, &c, 1, "SPLASH", 0);
        if b.player[0].infatuated {
            got += 1;
        }
        // Same seed, OBLIVIOUS this time: never infatuated.
        let mut o = session(seed * 11 + 2, &["SCRATCH"], &["SPLASH"]);
        o.enemy[0].mon.ability = Some("CUTE_CHARM".to_string());
        o.enemy[0].mon.female = Some(true);
        o.player[0].mon.female = Some(false);
        o.player[0].mon.ability = Some("OBLIVIOUS".to_string());
        o.choose_action(&d, &c, 0, "SCRATCH", 0);
        o.choose_action(&d, &c, 1, "SPLASH", 0);
        if !o.player[0].infatuated {
            blocked += 1;
        }
    }
    assert!(got > 0, "CUTE_CHARM infatuates sometimes ({got}/24)");
    assert_eq!(blocked, 24, "OBLIVIOUS blocks every roll");
}
