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

#[test]
fn live_double_raging_rough_skin_orders_rage_before_rough_skin_and_enigma_berry_heals() {
    use dotzuki_renderer::input::{GbButton, InputState};
    use firered_data::enigma_berry::EnigmaBerry;

    let d = dex();
    let c = chart();
    let mut b = session(5, &["SCRATCH"], &["SPLASH"]);
    b.live_action_callbacks = true;
    b.enemy[0].mon.ability = Some("ROUGH_SKIN".to_string());
    b.enemy[0].rage = true;

    let heal_berry = EnigmaBerry::new_custom("NUTPEA", 1, 35);
    b.player[1].mon.max_hp = 100;
    b.player[1].mon.hp = 40;
    b.player[1].mon.held_item = Some("ENIGMA_BERRY".into());
    b.player_party[1].held_item = Some("ENIGMA_BERRY".into());
    b.set_enigma_berry(Some(heal_berry));

    // Enemy holding ENIGMA_BERRY must NOT inherit player's custom EnigmaBerry.
    b.enemy[1].mon.held_item = Some("ENIGMA_BERRY".into());
    assert_eq!(b.enemy[1].mon.held_behavior(), Some("ENIGMA_BERRY"));

    let p0_before = b.player[0].mon.hp;
    let action = Action {
        side: Side::Player,
        slot: 0,
        move_name: "SCRATCH".into(),
        target_side: Side::Enemy,
        target: 0,
        is_switch: false,
        is_item: false,
        item: None,
    };
    b.execute_action(&d, &c, &action);

    let mut saw_rage = false;
    let mut saw_post_hp = false;
    for frame in 0..4000 {
        if let Some(strike) = b.live_strike.as_ref() {
            saw_rage |= strike.phase == DoubleStrikePhase::Rage;
            saw_post_hp |= strike.phase == DoubleStrikePhase::PostHpBar;
        } else {
            break;
        }
        let mut input = InputState::new();
        input.begin_frame();
        if frame % 2 == 0 {
            input.press(GbButton::A);
        }
        b.update_ui(&d, &c, &input);
    }
    assert!(b.live_strike.is_none());
    assert!(saw_rage && saw_post_hp, "live strike walked Rage before Rough Skin PostHpBar");
    assert_eq!(b.enemy[0].stages.attack, 1, "Rage boosted enemy Attack before Rough Skin");
    assert!(b.player[0].mon.hp < p0_before, "Rough Skin damaged contact attacker via live PostHpBar");

    let act = b.prepare_normal_item(Side::Player, 1, false).expect("Enigma Berry activates at <=50% HP");
    b.dispatch_held_item(act);
    for frame in 0..1000 {
        if b.live_strike.is_none() {
            break;
        }
        let mut input = InputState::new();
        input.begin_frame();
        if frame % 2 == 0 {
            input.press(GbButton::A);
        }
        b.update_ui(&d, &c, &input);
    }
    assert_eq!(b.player[1].mon.hp, 75, "Player Enigma Berry healed custom 35 HP");
    assert!(b.player[1].mon.held_item.is_none());
}
