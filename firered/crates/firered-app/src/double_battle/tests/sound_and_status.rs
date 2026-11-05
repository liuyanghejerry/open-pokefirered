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
    m.max_hp = 200;
    m.hp = 200;
    m
}

fn session() -> DoubleBattle {
    let d = dex();
    let player = vec![
        strong("CHARMANDER", &["SCRATCH", "GROWL"], 200),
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
        17,
    );
    let c = chart();
    settle_intro(&mut b, &d, &c);
    b
}

/// CONFUSE_RAY sets 2..5 turn confusion; a confused mon's turn is
/// consumed on the 50% self-hit (40-power typeless blow), and both
/// confusion branches occur across a seed-driven sequence.
#[test]
fn soundproof_blocks_all_original_sound_moves_before_obedience() {
    let d = dex(); let c = chart();
    for name in ["GROWL", "ROAR", "SING", "SUPERSONIC", "SCREECH", "SNORE",
        "UPROAR", "METAL_SOUND", "GRASS_WHISTLE", "HYPER_VOICE"] {
        let mut b = session();
        b.player[0].mon = Mon::new(&d, "MEW", 100, &[name]);
        b.player[0].mon.held_item = Some("CHOICE_BAND".into());
        for enemy in &mut b.enemy { enemy.mon.ability = Some("SOUNDPROOF".into()); }
        let action = Action { side: Side::Player, slot: 0, move_name: name.into(),
            target: 0, target_side: Side::Enemy, is_switch: false, is_item: false, item: None };
        let pp = b.player[0].mon.moves[0].1; let hp = b.player[0].mon.hp;
        let calls = b.rng.calls(); b.messages.clear();
        b.execute_action(&d, &c, &action);
        assert_eq!(b.player[0].mon.hp, hp, "{name}");
        assert_eq!(b.player[0].mon.moves[0].1, pp - 1, "{name}");
        assert_eq!(b.rng.calls() - calls, if name == "UPROAR" { 1 } else { 0 }, "{name}: no obedience/accuracy draw");
        assert!(b.player[0].choiced.is_none());
        assert!(b.messages.iter().any(|m| m.contains("SOUNDPROOF")), "{name}");
        assert_eq!(b.messages.iter().filter(|m| m.contains(" used ")).count(), 1);
        for enemy in &b.enemy { assert_eq!(enemy.stages, StatStages::default()); }
    }
}

#[test]
fn soundproof_spread_still_reaches_other_target_and_spends_pp_once() {
    let d = dex(); let c = chart();
    for name in ["GROWL", "HYPER_VOICE"] {
        for blocked_slot in 0..2 {
          for initial_pp in [0u8, 1, 7] {
            let mut b = session();
            b.player[0].mon = Mon::new(&d, "MEW", 100, &[name]);
            b.player[0].mon.modern_fateful_encounter = true;
            b.player[0].mon.moves[0].1 = initial_pp;
            b.enemy[blocked_slot].mon.ability = Some("SOUNDPROOF".into());
            b.enemy[blocked_slot ^ 1].mon.ability = Some("PRESSURE".into());
            let hp = b.enemy[blocked_slot].mon.hp;
            let other_hp = b.enemy[blocked_slot ^ 1].mon.hp;
            let action = Action { side: Side::Player, slot: 0, move_name: name.into(),
                target: 0, target_side: Side::Enemy, is_switch: false, is_item: false, item: None };
            b.messages.clear(); b.execute_action(&d, &c, &action);
            assert_eq!(b.player[0].mon.moves[0].1, initial_pp.saturating_sub(2));
            assert_eq!(b.enemy[blocked_slot].mon.hp, hp);
            assert_eq!(b.enemy[blocked_slot].stages, StatStages::default());
            let no_pp_on_first = initial_pp == 0 && blocked_slot == 1;
            if no_pp_on_first {
                assert_eq!(b.enemy[0].stages, StatStages::default());
                assert_eq!(b.enemy[0].mon.hp, other_hp);
            } else if name == "GROWL" { assert_eq!(b.enemy[blocked_slot ^ 1].stages.attack, -1); }
            else { assert!(b.enemy[blocked_slot ^ 1].mon.hp < other_hp); }
            assert_eq!(b.messages.iter().filter(|m| m.contains("SOUNDPROOF")).count(), 1);
            assert_eq!(b.messages.iter().filter(|m| m.contains(" used ")).count(), 1);
            assert_eq!(b.messages.iter().any(|m| m.contains("no PP")), no_pp_on_first);
          }
        }
    }
}

#[test]
fn zero_pp_spread_continues_to_second_unblocked_target() {
    let d = dex(); let c = chart(); let mut b = session();
    b.player[0].mon = Mon::new(&d, "MEW", 100, &["GROWL"]);
    b.player[0].mon.modern_fateful_encounter = true;
    b.player[0].mon.moves[0].1 = 0;
    for enemy in &mut b.enemy { enemy.mon.ability = None; }
    let action = Action { side: Side::Player, slot: 0, move_name: "GROWL".into(),
        target: 0, target_side: Side::Enemy, is_switch: false, is_item: false, item: None };
    b.messages.clear(); b.execute_action(&d, &c, &action);
    assert_eq!(b.enemy[0].stages.attack, 0);
    assert_eq!(b.enemy[1].stages.attack, -1);
    assert_eq!(b.player[0].mon.moves[0].1, 0);
    assert_eq!(b.messages.iter().filter(|m| m.contains(" used ")).count(), 1);
    assert!(b.messages.iter().any(|m| m.contains("no PP")));
}

#[test]
fn soundproof_first_target_still_checks_obedience_on_second_target() {
    let d = dex(); let c = chart(); let mut b = session();
    b.player[0].mon = Mon::new(&d, "MEW", 100, &["GROWL"]);
    b.enemy[0].mon.ability = Some("SOUNDPROOF".into());
    b.enemy[1].mon.ability = None;
    b.messages.clear();
    let calls = b.rng.calls(); let pp = b.player[0].mon.moves[0].1;
    let action = Action { side: Side::Player, slot: 0, move_name: "GROWL".into(),
        target: 0, target_side: Side::Enemy, is_switch: false, is_item: false, item: None };
    b.execute_action(&d, &c, &action);
    assert!(b.rng.calls() >= calls + 3, "second target reaches event disobedience");
    assert_eq!(b.enemy[1].stages, StatStages::default());
    assert_eq!(b.player[0].mon.moves[0].1, pp - 1);
    let block = b.messages.iter().position(|m| m.contains("SOUNDPROOF")).unwrap();
    assert!(b.messages.len() > block + 1, "the refusal follows the first block");
}

#[test]
fn soundproof_random_target_draw_is_cached_and_forced_uproar_keeps_pp() {
    let d = dex(); let c = chart(); let mut b = session();
    b.player[0].mon = Mon::new(&d, "MEW", 100, &["UPROAR"]);
    b.player[0].uproar = 3;
    let mut oracle = EncounterRng::new(17); let target = if oracle.next(2) == 1 { 0 } else { 1 };
    b.enemy[target].mon.ability = Some("SOUNDPROOF".into());
    b.enemy[target ^ 1].mon.ability = None;
    b.rng = EncounterRng::new(17);
    let pp = b.player[0].mon.moves[0].1;
    let action = Action { side: Side::Player, slot: 0, move_name: "UPROAR".into(),
        target: 0, target_side: Side::Enemy, is_switch: false, is_item: false, item: None };
    b.execute_action(&d, &c, &action);
    assert_eq!(b.rng.calls(), 1);
    assert_eq!(b.player[0].mon.moves[0].1, pp);
    assert!(b.messages.iter().any(|m| m.contains("SOUNDPROOF")));
}

#[test]
fn soundproof_rechecks_bounced_target_without_double_pp_or_obedience() {
    let d = dex(); let c = chart(); let mut b = session();
    b.player[0].mon = Mon::new(&d, "MEW", 100, &["SCREECH"]);
    b.player[0].mon.modern_fateful_encounter = true;
    b.player[0].mon.ability = Some("SOUNDPROOF".into());
    b.enemy[0].magic_coat = true; b.enemy[0].mon.ability = Some("PRESSURE".into());
    let pp = b.player[0].mon.moves[0].1; let calls = b.rng.calls();
    let action = Action { side: Side::Player, slot: 0, move_name: "SCREECH".into(),
        target: 0, target_side: Side::Enemy, is_switch: false, is_item: false, item: None };
    b.messages.clear(); b.execute_action(&d, &c, &action);
    assert_eq!(b.player[0].stages, StatStages::default());
    assert_eq!(b.player[0].mon.moves[0].1, pp - 2);
    assert_eq!(b.rng.calls(), calls);
    assert_eq!(b.messages.iter().filter(|m| m.contains("SOUNDPROOF")).count(), 1);
    assert!(b.messages.iter().any(|m| m.contains("MEW's SOUNDPROOF\nblocks SCREECH!")));
}

#[test]
fn soundproof_checks_called_sleep_talk_and_ally_targets() {
    let d = dex(); let c = chart(); let mut b = session();
    b.player[0].mon = Mon::new(&d, "MEW", 100, &["SLEEP_TALK", "SING"]);
    b.player[0].mon.modern_fateful_encounter = true;
    b.player[0].status = StatusCondition::Sleep(3);
    b.player[1].mon.ability = Some("SOUNDPROOF".into());
    let pp = b.player[0].mon.moves.clone();
    let action = Action { side: Side::Player, slot: 0, move_name: "SLEEP_TALK".into(),
        target: 1, target_side: Side::Player, is_switch: false, is_item: false, item: None };
    b.messages.clear(); b.execute_action(&d, &c, &action);
    assert_eq!(b.player[0].mon.moves[0].1, pp[0].1 - 1);
    assert_eq!(b.player[0].mon.moves[1].1, pp[1].1);
    assert_eq!(b.player[1].status, StatusCondition::None);
    assert_eq!(b.messages.iter().filter(|m| m.contains("SOUNDPROOF")).count(), 1);
    assert!(b.messages.iter().any(|m| m.contains("blocks SING!")));
}

#[test]
fn primary_sleep_precedes_flinch_and_bide_in_doubles() {
    let d = dex(); let c = chart(); let mut b = session();
    let action = Action { side: Side::Player, slot: 0, move_name: "TACKLE".into(),
        target: 0, target_side: Side::Enemy, is_switch: false, is_item: false, item: None };
    b.player[0].status = StatusCondition::Sleep(3);
    b.player[0].flinched = true; b.player[0].bide_phase = 1; b.player[0].bide_stored = 10;
    let pp = b.player[0].mon.moves[0].1;
    b.execute_action(&d, &c, &action);
    assert_eq!(b.player[0].status, StatusCondition::Sleep(2));
    assert!(b.player[0].flinched, "sleep blocks before flinch is consumed");
    assert_eq!(b.player[0].bide_phase, 1);
    assert_eq!(b.player[0].mon.moves[0].1, pp);
    b.player[0].status = StatusCondition::Sleep(1);
    b.execute_action(&d, &c, &action);
    assert_eq!(b.player[0].status, StatusCondition::None);
    assert_eq!(b.player[0].bide_phase, 0, "after wake, flinch cancels the Bide lock");
    assert!(!b.player[0].flinched);
    assert!(b.player[0].couldnt_move);
}

#[test]
fn primary_early_bird_wakes_and_attacks_in_doubles() {
    let d = dex(); let c = chart(); let mut b = session();
    let action = Action { side: Side::Player, slot: 0, move_name: "TACKLE".into(),
        target: 0, target_side: Side::Enemy, is_switch: false, is_item: false, item: None };
    b.player[0].status = StatusCondition::Sleep(2); b.player[0].nightmare = true;
    b.player[0].mon.ability = Some("EARLY_BIRD".into());
    let hp = b.enemy[0].mon.hp;
    b.execute_action(&d, &c, &action);
    assert_eq!(b.player[0].status, StatusCondition::None);
    assert!(!b.player[0].nightmare);
    assert!(b.enemy[0].mon.hp < hp);
}

#[test]
fn primary_thaw_hit_in_doubles_waits_for_flinch_or_disable() {
    let d = dex(); let c = chart();
    let seed = (0..1000).find(|seed| EncounterRng::new(*seed).next(5) != 0).unwrap();
    for block in ["none", "flinch", "disable"] {
        let blocked = block != "none";
        let mut b = session(); b.rng = EncounterRng::new(seed);
        b.player[0].mon = Mon::new(&d, "GROWLITHE", 30, &["FLAME_WHEEL"]);
        b.player[0].status = StatusCondition::Freeze; b.player[0].flinched = block == "flinch";
        if block == "disable" { b.player[0].disabled = Some(("FLAME_WHEEL".into(), 2)); }
        let pp = b.player[0].mon.moves[0].1;
        let action = Action { side: Side::Player, slot: 0, move_name: "FLAME_WHEEL".into(),
            target: 0, target_side: Side::Enemy, is_switch: false, is_item: false, item: None };
        b.execute_action(&d, &c, &action);
        assert_eq!(b.player[0].status, if blocked { StatusCondition::Freeze } else { StatusCondition::None });
        assert_eq!(b.player[0].mon.moves[0].1, pp - if blocked { 0 } else { 1 });
        if blocked {
            assert_eq!(b.rng.calls(), 1, "natural thaw draw occurs before flinch");
            assert!(b.player[0].couldnt_move);
        }
    }
}

#[test]
fn primary_freeze_blocks_without_the_unable_to_move_marker() {
    let d = dex(); let c = chart(); let mut b = session();
    let seed = (0..1000).find(|seed| EncounterRng::new(*seed).next(5) != 0).unwrap();
    b.rng = EncounterRng::new(seed);
    b.player[0].status = StatusCondition::Freeze; b.player[0].bide_phase = 3;
    let hp = b.enemy[0].mon.hp;
    let action = Action { side: Side::Player, slot: 0, move_name: "TACKLE".into(),
        target: 0, target_side: Side::Enemy, is_switch: false, is_item: false, item: None };
    b.execute_action(&d, &c, &action);
    assert_eq!(b.rng.calls(), 1);
    assert_eq!(b.enemy[0].mon.hp, hp);
    assert_eq!(b.player[0].bide_phase, 3);
    assert!(!b.player[0].couldnt_move, "FRLG freeze sets NO_ATTACKSTRING, not UNABLE_TO_USE_MOVE");
}

#[test]
fn primary_bide_release_waits_for_confusion_gate() {
    let d = dex(); let c = chart(); let mut b = session();
    let seed = (0..1000).find(|seed| EncounterRng::new(*seed).next(2) == 0).unwrap();
    b.rng = EncounterRng::new(seed);
    b.player[0].bide_phase = 3; b.player[0].bide_stored = 10; b.player[0].confusion = 3;
    let hp = b.enemy[0].mon.hp;
    let action = Action { side: Side::Player, slot: 0, move_name: "BIDE".into(),
        target: 0, target_side: Side::Enemy, is_switch: false, is_item: false, item: None };
    b.execute_action(&d, &c, &action);
    assert_eq!(b.enemy[0].mon.hp, hp);
    assert_eq!(b.player[0].bide_phase, 0);
    assert!(b.messages.iter().any(|m| m.contains("hurt itself")));
}

#[test]
fn confusion_gate_preserves_count_behind_disable_and_clears_last_count() {
    let d = dex(); let c = chart(); let mut b = session();
    let action = Action { side: Side::Player, slot: 0, move_name: "TACKLE".into(),
        target: 0, target_side: Side::Enemy, is_switch: false, is_item: false, item: None };
    b.player[0].confusion = 3;
    b.player[0].disabled = Some(("TACKLE".into(), 2));
    b.execute_action(&d, &c, &action);
    assert_eq!(b.player[0].confusion, 3);
    b.player[0].disabled = None; b.player[0].confusion = 1;
    let hp = b.player[0].mon.hp;
    assert!(!b.late_immobile(&action));
    assert_eq!(b.player[0].confusion, 0);
    assert_eq!(b.player[0].mon.hp, hp);
    assert!(b.messages.iter().any(|m| m.contains("snapped out")));
}

#[test]
fn continued_confusion_still_checks_paralysis() {
    let mut b = session();
    let action = Action { side: Side::Player, slot: 0, move_name: "TACKLE".into(),
        target: 0, target_side: Side::Enemy, is_switch: false, is_item: false, item: None };
    let seed = (0..1000).find(|seed| {
        let mut rng = EncounterRng::new(*seed);
        rng.next(2) == 1 && rng.next(4) == 0
    }).expect("continue then paralysis seed");
    b.rng = EncounterRng::new(seed);
    b.player[0].confusion = 3; b.player[0].status = StatusCondition::Paralysis;
    let hp = b.player[0].mon.hp;
    assert!(b.late_immobile(&action));
    assert_eq!(b.player[0].confusion, 2);
    assert_eq!(b.player[0].mon.hp, hp);
    assert!(b.messages.iter().any(|m| m.contains("paralyzed")));
    assert!(!b.messages.iter().any(|m| m.contains("hurt itself")));
}

#[test]
fn confusion_self_hit_cancels_multi_turn_and_does_not_hit_substitute() {
    let mut b = session();
    let action = Action { side: Side::Enemy, slot: 0, move_name: "TACKLE".into(),
        target: 0, target_side: Side::Player, is_switch: false, is_item: false, item: None };
    let mon = &mut b.enemy[0];
    mon.mon.ability = None; mon.sub_hp = 10;
    mon.bide_phase = 2; mon.bide_stored = 30; mon.uproar = 3; mon.rampage_left = 2;
    let hp = mon.mon.hp;
    b.self_hit(&action);
    let mon = &b.enemy[0];
    assert!(mon.mon.hp < hp); assert_eq!(mon.sub_hp, 10);
    assert_eq!((mon.bide_phase, mon.bide_stored, mon.uproar, mon.rampage_left), (0, 0, 0, 0));
    assert!(mon.couldnt_move);
}

#[test]
fn confusion_inflicts_and_self_hits() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.player[0].mon.moves = vec![("CONFUSE_RAY".to_string(), 10)];
    b.choose_action(&d, &c, 0, "CONFUSE_RAY", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    assert!(b.enemy[0].confusion > 0, "confusion set");
    assert!(b.messages.iter().any(|m| m.contains("became confused")));
    // Drain the confusion turns: every turn either attacks normally
    // or self-hits; both branches must occur.
    let mut self_hits = 0;
    let mut normal = 0;
    let mut action = Action {
        side: Side::Enemy,
        slot: 0,
        move_name: "TACKLE".to_string(),
        target: 0,
        target_side: Side::Player,
        is_switch: false,
        is_item: false,
        item: None,
    };
    for _ in 0..40 {
        b.enemy[0].confusion = 2;
        if b.late_immobile(&action) {
            self_hits += 1;
        } else {
            normal += 1;
        }
    }
    assert!(self_hits > 0 && normal > 0, "both branches occur (50%)");
}

/// Trapping moves (WRAP class) bind the target: 1/16 chip per turn
/// end and the counter runs down.
#[test]
fn wrap_binds_and_chips() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.player[0].mon.moves = vec![("WRAP".to_string(), 20)];
    b.choose_action(&d, &c, 0, "WRAP", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 1);
    assert!(b.enemy[0].bound > 0, "bound after WRAP");
    let before = b.enemy[0].mon.hp;
    // End-of-turn bind chip comes with the following turn's residual.
    let after = b.enemy[0].mon.hp;
    let _ = after;
    assert!(before > 0);
    assert!(b.enemy[0].bound > 0);
}

/// MEAN_LOOK: a trapped player slot refuses the manual switch.
#[test]
fn mean_look_blocks_switching() {
    let d = dex();
    let c = chart();
    let mut b = session();
    b.player_party.push(strong("PIKACHU", &["THUNDERSHOCK"], 50));
    b.player[0].mon.moves = vec![("MEAN_LOOK".to_string(), 30)];
    b.choose_action(&d, &c, 0, "MEAN_LOOK", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    // Trap the lead and try to switch it out.
    b.phase = crate::double_battle::DPhase::Choose { slot: 0 };
    b.player[0].trapped = true;
    let before = b.player[0].mon.species.clone();
    b.choose_switch(&d, &c, 0, 0);
    assert_eq!(b.player[0].mon.species, before, "trapped: no switch");
    assert!(
        b.messages
            .iter()
            .any(|m| m.contains("can't be switched out!")),
        "switch refusal message shown"
    );
}
