//! Actual selected single-battle queues, driven through Battle::update.
//!
//! Initial parties/stats/statuses are declared fixtures. After admission these
//! tests use directional/A/B input and (where explicitly noted) the existing
//! external move-lesson return API. They never write live HP, RNG, incoming
//! history, action tickets, current/chosen identities, or completion flags.
//!
//! Original 037335f4: battle_main.c HandleAction_UseMove/ActionFinished,
//! battle_script_commands.c Cmd_moveend UPDATE_LAST_MOVES, and
//! BattleScript_EffectConversion2. An early self-target move clears its own
//! incoming bank at AF; a later enemy attack can then supply new incoming.
use super::*;
use serde_json::Value;

fn tick(b: &mut Battle, d: &Pokedex, c: &TypeChart, button: Option<GbButton>) {
    let mut input = InputState::new();
    input.begin_frame();
    if let Some(button) = button {
        input.press(button);
    }
    b.update(d, c, &input);
}

fn tap(b: &mut Battle, d: &Pokedex, c: &TypeChart, button: GbButton) {
    tick(b, d, c, Some(button));
    tick(b, d, c, None);
}

fn until(b: &mut Battle, d: &Pokedex, c: &TypeChart, mut ready: impl FnMut(&Battle) -> bool) {
    for frame in 0..32_000 {
        if ready(b) {
            return;
        }
        let button = (frame % 2 == 0
            && matches!(b.phase, BattlePhase::Intro | BattlePhase::Resolving { .. }))
        .then_some(GbButton::A);
        tick(b, d, c, button);
    }
    assert!(
        ready(b),
        "actual queue stalled: phase={} text={:?} owner={}",
        b.debug_phase(),
        b.message,
        b.single_action_owner.projection()
    );
}

fn menu(b: &mut Battle, d: &Pokedex, c: &TypeChart) {
    until(b, d, c, |b| {
        matches!(b.phase, BattlePhase::Menu) && b.single_action_owner.pending().is_none()
    });
}

fn choose(b: &mut Battle, d: &Pokedex, c: &TypeChart, slot: usize) {
    assert!(matches!(b.phase, BattlePhase::Menu));
    assert_eq!(b.cursor, 0, "the actual FIGHT menu entry is selected");
    tap(b, d, c, GbButton::A);
    assert!(matches!(b.phase, BattlePhase::MoveSelect));
    // Use the native two-bit cursor controls; no cursor/slot field is written.
    tap(b, d, c, GbButton::Left);
    tap(b, d, c, GbButton::Up);
    if slot & 1 != 0 {
        tap(b, d, c, GbButton::Right);
    }
    if slot & 2 != 0 {
        tap(b, d, c, GbButton::Down);
    }
    assert_eq!(b.move_cursor, slot);
    tap(b, d, c, GbButton::A);
    assert!(matches!(b.phase, BattlePhase::Resolving { .. }));
}

fn fixture_mon(d: &Pokedex, species: &str, moves: &[&str], speed: u16) -> Mon {
    let mut mon = Mon::new(d, species, 50, moves);
    mon.ability = Some("SHELL_ARMOR".into());
    mon.held_item = None;
    mon.traded = false;
    mon.hp = 500;
    mon.max_hp = 500;
    mon.attack = 60;
    mon.defense = 200;
    mon.sp_atk = 60;
    mon.sp_def = 200;
    mon.speed = speed;
    mon
}

#[test]
fn end_turn_poison_replacement_uses_the_cleared_native_current_move() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut player = fixture_mon(&d, "PORYGON", &["SPLASH"], 150);
    player.hp = 60_000;
    player.max_hp = 60_000;
    let mut lead = fixture_mon(&d, "SQUIRTLE", &["WATER_GUN"], 100);
    lead.hp = 1;
    lead.sp_atk = 60_000;
    lead.status = Some(StatusCondition::Poison);
    let mut b = Battle::new_trainer(&d, vec![player], vec![
        lead,
        fixture_mon(&d, "MAGIKARP", &["WATER_GUN"], 90),
        fixture_mon(&d, "RATTATA", &["TACKLE"], 80),
    ], "TESTER".into(), 202);
    b.enemy_status = StatusCondition::Poison;
    b.obedience.exempt = true;
    b.text_speed = 2;
    // No state writes after admission: both selected actions and the poison
    // faint/replacement run through the real update/controller queue.
    menu(&mut b, &d, &c);
    choose(&mut b, &d, &c, 0);
    menu(&mut b, &d, &c);
    assert_eq!(b.single_action_owner.completed(), 2);
    assert_eq!(b.enemy_slot, 1,
        "original C residual-current-NONE selects slot1; stale Water Gun selects slot2");
    assert_eq!(b.enemy.species, "MAGIKARP");
    assert_eq!(b.enemy_queue_slots, vec![2]);
    assert_eq!(b.native_current_move, None);
}

fn history_board(d: &Pokedex, fast: bool) -> Battle {
    let player = fixture_mon(
        d,
        "PORYGON",
        &["AGILITY", "CONVERSION_2"],
        if fast { 150 } else { 60 },
    );
    let mut b = Battle::new_trainer(
        d,
        vec![player],
        vec![fixture_mon(d, "SNORLAX", &["TACKLE"], 100)],
        "TESTER".into(),
        202,
    );
    b.obedience.exempt = true;
    b.text_speed = 2;
    // An admitted accuracy-stage fixture makes Tackle's 95 accuracy a certain
    // hit; its native accuracy RNG is still executed and never reset by tests.
    b.enemy_stages.accuracy = 6;
    b
}

#[test]
fn fast_agility_then_late_tackle_supplies_next_selected_conversion2() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = history_board(&d, true);
    menu(&mut b, &d, &c);
    let before_hp = b.player.hp;
    let original_types = b.player.type_ids.clone();
    choose(&mut b, &d, &c, 0);
    menu(&mut b, &d, &c);
    assert_eq!(b.single_action_owner.completed(), 2);
    assert!(b.player.hp < before_hp, "the later real Tackle landed");
    assert_eq!(b.single_history.landed[0].as_deref(), Some("TACKLE"));
    assert_eq!(
        b.player_last_hit_type,
        Some(d.type_id("TYPE_NORMAL").unwrap())
    );
    assert_eq!(b.single_history.source[0], Some(1));
    assert_eq!(b.single_history.resulting[0].as_deref(), Some("AGILITY"));
    let pp = b.player.moves[1].1;
    choose(&mut b, &d, &c, 1);
    until(&mut b, &d, &c, |b| b.single_action_owner.completed() == 3);
    assert_eq!(b.player.moves[1].1, pp - 1);
    assert_ne!(b.player.type_ids, original_types);
    assert!(b
        .player
        .type_ids
        .iter()
        .all(|kind| ["TYPE_ROCK", "TYPE_GHOST", "TYPE_STEEL"]
            .iter()
            .any(|name| d.type_id(name) == Some(*kind))));
    assert_eq!(b.player_last_move.as_deref(), Some("CONVERSION_2"));
    assert_eq!(
        b.single_history.resulting[0].as_deref(),
        Some("CONVERSION_2")
    );
    assert_eq!(
        b.single_history.landed[0], None,
        "AF consumed the actual user's self-target C2 receipt"
    );
    assert_eq!(b.player_last_hit_type, None);
    assert_eq!(
        b.single_action_owner.projection()["last"]["scheduled_actor"],
        0
    );
    assert_eq!(
        b.single_action_owner.projection()["last"]["native_attacker"],
        0
    );
    assert_eq!(
        b.single_action_owner.projection()["last"]["before"]["landed"][0],
        "CONVERSION_2"
    );
}

#[test]
fn slow_agility_consumes_earlier_incoming_and_next_now_fast_conversion2_fails() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = history_board(&d, false);
    menu(&mut b, &d, &c);
    let before_hp = b.player.hp;
    let original_types = b.player.type_ids.clone();
    choose(&mut b, &d, &c, 0);
    menu(&mut b, &d, &c);
    assert!(
        b.player.hp < before_hp,
        "first real Tackle supplied an incoming entry"
    );
    assert_eq!(b.player_stages.speed, 2);
    assert_eq!(b.single_action_owner.completed(), 2);
    let completed = b.single_action_owner.projection();
    assert_eq!(completed["last"]["native_attacker"], 0);
    assert_eq!(completed["last"]["before"]["landed"][0], "AGILITY");
    assert_eq!(completed["last"]["after"]["landed"][0], Value::Null);
    assert_eq!(b.single_history.landed[0], None);
    assert_eq!(b.player_last_hit_type, None);
    let hp = b.player.hp;
    let pp = b.player.moves[1].1;
    choose(&mut b, &d, &c, 1);
    until(&mut b, &d, &c, |b| b.single_action_owner.completed() == 3);
    assert_eq!(
        b.player.hp, hp,
        "Agility made C2 faster than the next pending Tackle"
    );
    assert_eq!(
        b.player.type_ids, original_types,
        "NONE incoming fails before a type selector can choose"
    );
    assert_eq!(b.player.moves[1].1, pp - 1);
    assert_eq!(
        b.single_history.resulting[0].as_deref(),
        Some("CONVERSION_2")
    );
    assert_eq!(
        b.single_action_owner.projection()["last"]["before"]["landed"][0],
        "UNAVAILABLE"
    );
    assert_eq!(
        b.single_action_owner.projection()["last"]["after"]["landed"][0],
        Value::Null
    );
}

#[test]
fn an_actual_substitute_hit_records_incoming_without_permanent_hp_damage() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = Battle::new_trainer(
        &d,
        vec![fixture_mon(&d, "PORYGON", &["SPLASH", "TACKLE"], 150)],
        vec![fixture_mon(&d, "SNORLAX", &["SUBSTITUTE"], 100)],
        "TESTER".into(),
        202,
    );
    b.obedience.exempt = true;
    b.text_speed = 2;
    b.player_stages.accuracy = 6;
    menu(&mut b, &d, &c);
    choose(&mut b, &d, &c, 0);
    menu(&mut b, &d, &c);
    assert_eq!(b.single_action_owner.completed(), 2);
    assert!(
        b.enemy_sub > 0,
        "the enemy really created its substitute in turn one"
    );
    let hp = b.enemy.hp;
    let sub = b.enemy_sub;
    let pp = b.player.moves[1].1;
    choose(&mut b, &d, &c, 1);
    until(&mut b, &d, &c, |b| b.single_action_owner.completed() == 3);
    assert_eq!(b.enemy.hp, hp, "a substitute hit is not a permanent-HP hit");
    assert!(b.enemy_sub > 0 && b.enemy_sub < sub);
    assert_eq!(b.player.moves[1].1, pp - 1);
    assert_eq!(b.single_history.landed[1].as_deref(), Some("TACKLE"));
    assert_eq!(b.enemy_last_hit_type, d.type_id("TYPE_NORMAL"));
    assert_eq!(b.single_history.source[1], Some(0));
    assert_eq!(b.single_history.resulting[0].as_deref(), Some("TACKLE"));
    assert_eq!(
        b.single_action_owner.projection()["last"]["after"]["landed"][1],
        "TACKLE"
    );
}

#[test]
fn ko_moveend_precedes_real_exp_lesson_and_opponent_replacement_but_af_waits() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let growth = firered_data::Growth::load();
    let mut learner = Mon::new(
        &d,
        "CHARMANDER",
        18,
        &["EMBER", "SCRATCH", "GROWL", "METAL_CLAW"],
    );
    learner.exp = growth.exp_for_level("CHARMANDER", 19) - 1;
    learner.speed = 500;
    learner.sp_atk = 500;
    learner.ability = Some("SHELL_ARMOR".into());
    learner.traded = false;
    let mut victim = Mon::new(&d, "RATTATA", 5, &["TACKLE"]);
    victim.hp = 1;
    victim.speed = 1;
    victim.ability = Some("SHELL_ARMOR".into());
    let replacement = Mon::new(&d, "NATU", 5, &["PECK"]);
    let mut b = Battle::new_trainer(
        &d,
        vec![learner],
        vec![victim, replacement],
        "TESTER".into(),
        202,
    );
    b.obedience.exempt = true;
    b.text_speed = 2;
    menu(&mut b, &d, &c);
    let pp = b.player.moves[0].1;
    choose(&mut b, &d, &c, 0);
    until(&mut b, &d, &c, |b| b.move_learn.is_some());
    assert_eq!(b.enemy.species, "RATTATA");
    assert_eq!(b.enemy.hp, 0);
    assert_eq!(
        b.enemy_queue[0].species, "NATU",
        "GetExp/lesson precedes replacement admission"
    );
    assert_eq!(b.enemy.moves[0].1, d.move_("TACKLE").unwrap().pp);
    assert_eq!(b.player.moves[0].1, pp - 1);
    assert_eq!(b.player_last_move.as_deref(), Some("EMBER"));
    assert_eq!(b.single_history.resulting[0].as_deref(), Some("EMBER"));
    assert!(b
        .single_move_end
        .as_ref()
        .is_some_and(|pass| pass.committed));
    assert_eq!(
        b.single_action_owner.completed(),
        0,
        "real MM has run, selected AF has not"
    );
    assert_eq!(b.native_current_move.as_deref(), Some("EMBER"),
        "GetExp and replacement still see gCurrentMove before ActionFinished");
    assert!(b.single_action_owner.pending().is_some());
    let rng = (b.rng.state(), b.rng.calls());
    for _ in 0..120 {
        tick(&mut b, &d, &c, None);
    }
    assert_eq!((b.rng.state(), b.rng.calls()), rng);
    assert_eq!(b.enemy.species, "RATTATA");
    assert_eq!(b.single_action_owner.completed(), 0);
    // Battle hands this menu to Game. Returning the production lesson API is
    // the real child callback; this is not a claim of Game's A/B menu coverage.
    assert!(b.finish_move_learning(None, &d));
    menu(&mut b, &d, &c);
    assert_eq!(b.enemy.species, "NATU");
    assert_eq!(
        b.enemy.moves[0].1,
        d.move_("PECK").unwrap().pp,
        "the replacement cannot execute the departed Rattata's queued Tackle"
    );
    assert_eq!(
        b.single_action_owner.completed(),
        2,
        "the terminal unexecuted selected slot also completes without UseMove"
    );
    assert!(b.single_action_owner.pending().is_none());
    assert_eq!(b.native_current_move, None);
}

#[test]
fn a_required_player_replacement_owns_the_real_party_menu_before_action_finished() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut lead = fixture_mon(&d, "PORYGON", &["AGILITY"], 60);
    lead.hp = 1;
    let backup = fixture_mon(&d, "ODDISH", &["SPLASH"], 50);
    let mut b = Battle::new_trainer(
        &d,
        vec![lead, backup],
        vec![fixture_mon(&d, "SNORLAX", &["TACKLE"], 100)],
        "TESTER".into(),
        202,
    );
    b.obedience.exempt = true;
    b.text_speed = 2;
    b.enemy_stages.accuracy = 6;
    menu(&mut b, &d, &c);
    choose(&mut b, &d, &c, 0);
    until(&mut b, &d, &c, |b| {
        b.single_required_switch && matches!(b.phase, BattlePhase::SwitchMenu)
    });
    assert_eq!(b.player.species, "PORYGON");
    assert_eq!(b.player.hp, 0);
    assert_eq!(b.single_action_owner.completed(), 0);
    assert_eq!(b.enemy_last_move.as_deref(), Some("TACKLE"));
    assert_eq!(b.single_history.resulting[1].as_deref(), Some("TACKLE"));
    crate::battle::party::tests::wait(&mut b,&d,&c,|b|
        b.single_party_debug().unwrap()["phase"] == "Picking");
    tap(&mut b, &d, &c, GbButton::B);
    assert!(matches!(b.phase, BattlePhase::SwitchMenu));
    assert!(
        b.single_required_switch,
        "a required replacement cannot cancel to the command menu"
    );
    assert_eq!(
        b.debug_switch_cursor(), 0,
        "the native menu opens on the outgoing battler"
    );
    crate::battle::party::tests::choose(&mut b,&d,&c,1);
    menu(&mut b, &d, &c);
    assert_eq!(b.player.species, "ODDISH");
    assert_eq!(b.party[1].species, "PORYGON");
    assert_eq!(b.party[1].hp, 0);
    assert_eq!(b.player.moves[0].1, d.move_("SPLASH").unwrap().pp);
    assert_eq!(b.single_action_owner.completed(), 2);
    assert!(!b.single_required_switch);
}

#[test]
fn pursuit_is_a_switch_child_with_partial_moveend_and_a_later_try_finish_slot() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut b = Battle::new_trainer(
        &d,
        vec![
            fixture_mon(&d, "PORYGON", &["AGILITY"], 150),
            fixture_mon(&d, "ODDISH", &["SPLASH"], 50),
        ],
        vec![fixture_mon(&d, "SNORLAX", &["PURSUIT"], 100)],
        "TESTER".into(),
        202,
    );
    b.obedience.exempt = true;
    b.text_speed = 2;
    b.enemy_stages.accuracy = 6;
    menu(&mut b, &d, &c);
    let old_hp = b.player.hp;
    let old_pp = b.enemy.moves[0].1;
    tap(&mut b, &d, &c, GbButton::Down);
    assert_eq!(b.cursor, 2);
    tap(&mut b, &d, &c, GbButton::A);
    assert!(matches!(b.phase, BattlePhase::SwitchMenu));
    crate::battle::party::tests::choose(&mut b,&d,&c,1);
    menu(&mut b, &d, &c);
    assert_eq!(b.player.species, "ODDISH");
    assert_eq!(b.party[1].species, "PORYGON");
    assert!(
        b.party[1].hp < old_hp,
        "real Pursuit hit the outgoing Porygon"
    );
    assert_eq!(
        b.player.hp, 500,
        "there is no duplicate hit against the incoming backup"
    );
    assert_eq!(b.enemy.moves[0].1, old_pp - 1);
    assert_eq!(
        b.enemy_last_move, None,
        "switch Pursuit only executes the original partial MoveEnd through Choice"
    );
    assert_eq!(b.single_history.resulting[1], None);
    assert_eq!(b.single_history.source[0], None);
    assert_eq!(b.single_action_owner.completed(), 2);
    let last = b.single_action_owner.projection();
    assert_eq!(last["last"]["kind"], "TryFinish");
    assert_eq!(last["last"]["scheduled_actor"], 1);
    assert_eq!(last["last"]["native_attacker"], 0);
}

#[test]
fn the_last_selected_action_finishes_before_real_turn_residual_hp_controller() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut lead = fixture_mon(&d, "PORYGON", &["AGILITY"], 150);
    lead.status = Some(StatusCondition::Poison);
    let mut b = Battle::new_trainer(
        &d,
        vec![lead],
        vec![fixture_mon(&d, "SNORLAX", &["SPLASH"], 100)],
        "TESTER".into(),
        202,
    );
    b.obedience.exempt = true;
    b.text_speed = 2;
    menu(&mut b, &d, &c);
    assert_eq!(b.player_status, StatusCondition::Poison);
    let hp = b.player.hp;
    choose(&mut b, &d, &c, 0);
    until(&mut b, &d, &c, |b| b.single_residual.is_some());
    assert_eq!(b.single_action_owner.completed(), 2);
    assert!(b.single_action_owner.pending().is_none());
    assert_eq!(
        b.player.hp, hp,
        "the residual's movie/bar has not committed its HP yet"
    );
    assert_eq!(
        b.single_history.landed[1], None,
        "the final enemy self-target action has already had its AF incoming clear"
    );
    menu(&mut b, &d, &c);
    assert_eq!(b.player.hp, hp - b.player.max_hp / 8);
    assert_eq!(
        b.single_action_owner.completed(),
        2,
        "a residual is not a third selected action"
    );
}

fn queue_first_move_without_running_a_deferred_handler(b: &mut Battle, d: &Pokedex, c: &TypeChart) {
    assert!(matches!(b.phase, BattlePhase::Menu));
    tap(b, d, c, GbButton::A);
    assert!(matches!(b.phase, BattlePhase::MoveSelect));
    tick(b, d, c, Some(GbButton::A));
    assert!(matches!(b.phase, BattlePhase::Resolving { .. }));
}

#[test]
fn surviving_spikes_runs_entry_ability_but_does_not_eat_an_endturn_pp_berry_early() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut lead = fixture_mon(&d, "PORYGON", &["AGILITY"], 60);
    lead.hp = 1;
    let mut backup = fixture_mon(&d, "ARBOK", &["AGILITY", "SPLASH"], 50);
    backup.ability = Some("INTIMIDATE".into());
    backup.held_item = Some("LEPPA_BERRY".into());
    backup.moves[0].1 = 0;
    let mut b = Battle::new_trainer(
        &d,
        vec![lead, backup],
        vec![fixture_mon(&d, "SNORLAX", &["TACKLE"], 100)],
        "TESTER".into(),
        202,
    );
    b.enemy_spikes = 1;
    b.enemy_stages.accuracy = 6;
    b.obedience.exempt = true;
    b.text_speed = 2;
    menu(&mut b, &d, &c);
    choose(&mut b, &d, &c, 0);
    until(&mut b, &d, &c, |b| b.single_required_switch);
    crate::battle::party::tests::choose(&mut b,&d,&c,1);
    until(&mut b, &d, &c, |b| {
        matches!(
            b.script.get(b.script_pos),
            Some(Step::SingleEntryEffects { player: true })
        )
    });
    assert_eq!(b.player.species, "ARBOK");
    assert_eq!(b.player.hp, 500 - 500 / 8);
    assert_eq!(
        b.enemy_stages.attack, 0,
        "hurt-by-spikes child precedes the entry ability"
    );
    assert_eq!(b.player.moves[0].1, 0);
    tick(&mut b, &d, &c, None);
    assert_eq!(
        b.enemy_stages.attack, -1,
        "the surviving replacement's entry ability really executes"
    );
    assert_eq!(
        b.player.moves[0].1, 0,
        "ON_SWITCH_IN is not NORMAL(moveTurn=false)"
    );
    assert_eq!(b.player.held_item.as_deref(), Some("LEPPA_BERRY"));
    until(&mut b, &d, &c, |b| b.single_action_owner.completed() == 1);
    assert_eq!(
        b.player.moves[0].1, 0,
        "TryFinish NORMAL(bank0,TRUE) cannot restore PP"
    );
    assert_eq!(b.player.held_item.as_deref(), Some("LEPPA_BERRY"));
    menu(&mut b, &d, &c);
    assert_eq!(
        b.player.moves[0].1, 10,
        "the real end-turn item phase restores the exhausted cell once"
    );
    assert_eq!(b.player.moves[1].1, d.move_("SPLASH").unwrap().pp);
    assert_eq!(b.player.held_item, None);
    assert_eq!(b.single_action_owner.completed(), 2);
}

#[test]
fn selected_enemy_item_and_switch_do_not_apply_their_effect_during_planning() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for switching in [false, true] {
        let mut enemy = fixture_mon(&d, "SNORLAX", &["TACKLE"], 100);
        if !switching {
            enemy.hp = 5;
        }
        let enemies = if switching {
            vec![enemy, fixture_mon(&d, "NATU", &["PECK"], 100)]
        } else {
            vec![enemy]
        };
        let mut b = Battle::new_trainer(
            &d,
            vec![fixture_mon(&d, "PORYGON", &["AGILITY"], 150)],
            enemies,
            "TESTER".into(),
            202,
        );
        if switching {
            b.enemy_perish = 1;
        }
        // admitted native final-countdown AI selection
        else {
            b.trainer_items = TrainerItems::from_names(&["POTION"]);
        }
        b.obedience.exempt = true;
        b.text_speed = 2;
        menu(&mut b, &d, &c);
        let old_hp = b.enemy.hp;
        let pp = b.enemy.moves[0].1;
        let player_pp = b.player.moves[0].1;
        queue_first_move_without_running_a_deferred_handler(&mut b, &d, &c);
        assert_eq!(b.enemy.species, "SNORLAX");
        assert_eq!(b.enemy.hp, old_hp);
        assert_eq!(b.enemy.moves[0].1, pp);
        assert_eq!(b.player.moves[0].1, player_pp);
        assert!(b.single_action_owner.pending().is_none());
        if switching {
            assert!(matches!(
                b.script.get(b.script_pos),
                Some(Step::PrintSingleSwitchOut { player: false })
            ));
            assert!(matches!(b.script.get(b.script_pos + 1), Some(Step::ExecuteEnemySwitch { .. })));
            assert_eq!(b.enemy_queue[0].species, "NATU");
        } else {
            assert!(
                matches!(b.script.get(b.script_pos), Some(Step::ExecuteTrainerItem {name,..}) if name=="POTION")
            );
            assert_eq!(
                b.trainer_items.len(),
                0,
                "native AI spends inventory during selection, not the HP effect"
            );
        }
        until(&mut b, &d, &c, |b| b.single_action_owner.completed() == 1);
        assert_eq!(
            b.player.moves[0].1, player_pp,
            "later player UseMove has not executed"
        );
        assert_eq!(b.enemy_last_move, None);
        assert_eq!(b.single_history.resulting[1], None);
        let af = b.single_action_owner.projection();
        assert_eq!(af["last"]["native_attacker"], 1);
        assert_eq!(
            af["last"]["kind"],
            if switching { "Switch" } else { "Item" }
        );
        if switching {
            assert_eq!(b.enemy.species, "NATU");
            assert_eq!(b.enemy.moves[0].1, d.move_("PECK").unwrap().pp);
            assert_eq!(b.enemy_queue[0].species, "SNORLAX");
            assert_eq!(b.enemy_queue[0].moves[0].1, pp);
        } else {
            assert_eq!(b.enemy.hp, old_hp + 20);
            assert_eq!(b.enemy.moves[0].1, pp);
        }
        menu(&mut b, &d, &c);
        assert_eq!(b.single_action_owner.completed(), 2);
        assert_eq!(b.player.moves[0].1, player_pp - 1);
    }
}

#[test]
fn ai_item_finishaction_skips_case6_until_the_later_real_move_ends() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut lead = fixture_mon(&d, "PORYGON", &["AGILITY"], 150);
    lead.status = Some(StatusCondition::Burn);
    lead.held_item = Some("RAWST_BERRY".into());
    let mut b = Battle::new_trainer(
        &d,
        vec![lead],
        vec![fixture_mon(&d, "SNORLAX", &["SPLASH"], 100)],
        "TESTER".into(),
        202,
    );
    b.trainer_items = TrainerItems::from_names(&["X_ATTACK"]);
    b.obedience.exempt = true;
    b.text_speed = 2;
    menu(&mut b, &d, &c);
    assert_eq!(b.player_status, StatusCondition::Burn);
    assert_eq!(b.player.held_item.as_deref(), Some("RAWST_BERRY"));
    let player_pp = b.player.moves[0].1;
    let enemy_pp = b.enemy.moves[0].1;
    queue_first_move_without_running_a_deferred_handler(&mut b, &d, &c);
    assert!(matches!(b.script.get(b.script_pos),
        Some(Step::ExecuteTrainerItem {name, ..}) if name == "X_ATTACK"));
    assert_eq!(b.enemy_stages.attack, 0, "selection did not apply the item");
    until(&mut b, &d, &c, |b| b.single_action_owner.completed() == 1);
    let item_af = b.single_action_owner.projection();
    assert_eq!(item_af["last"]["kind"], "Item");
    assert_eq!(item_af["last"]["scheduled_actor"], 1);
    assert_eq!(item_af["last"]["native_attacker"], 1);
    assert_eq!(item_af["last"]["terminal"], "FinishAction");
    assert_eq!(b.enemy_stages.attack, 1, "the actual item script ran");
    assert_eq!(b.enemy.moves[0].1, enemy_pp, "AI item is not a move");
    assert_eq!(
        b.player.moves[0].1, player_pp,
        "the later selected action has not run"
    );
    assert_eq!(
        b.player_status,
        StatusCondition::Burn,
        "AI finishaction does not enter TryFinish case6"
    );
    assert_eq!(b.player.held_item.as_deref(), Some("RAWST_BERRY"));
    assert_eq!(b.party[0].held_item.as_deref(), Some("RAWST_BERRY"));
    assert_eq!(b.player.status, Some(StatusCondition::Burn));
    assert_eq!(b.party[0].status, Some(StatusCondition::Burn));
    until(&mut b, &d, &c, |b| b.single_action_owner.completed() == 2);
    assert_eq!(
        b.player.status, None,
        "the cure's status controller committed the live row"
    );
    assert_eq!(
        b.party[0].status, None,
        "the cure's status controller committed the permanent row before AF"
    );
    assert_eq!(b.player.moves[0].1, player_pp - 1);
    assert_eq!(b.player_stages.speed, 2);
    assert_eq!(
        b.player_status,
        StatusCondition::None,
        "the later move's real End reaches NORMAL(bank0,TRUE)"
    );
    assert_eq!(b.player.held_item, None);
    assert_eq!(b.party[0].held_item, None);
    let move_af = b.single_action_owner.projection();
    assert_eq!(move_af["last"]["kind"], "Move");
    assert_eq!(move_af["last"]["native_attacker"], 0);
    assert_eq!(move_af["last"]["terminal"], "End");
    menu(&mut b, &d, &c);
    assert_eq!(b.single_action_owner.completed(), 2);
}

#[test]
fn ordinary_item_end_and_failed_ball_finishaction_have_distinct_case6_effects() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for route in ["ordinary", "failed-ball", "ghost-ball"] {
        let mut lead = fixture_mon(&d, "PORYGON", &["AGILITY"], 150);
        lead.status = Some(StatusCondition::Burn);
        lead.held_item = Some("RAWST_BERRY".into());
        let ball = route != "ordinary";
        let mut b = if ball {
            let mut b = Battle::new(&d, vec![lead], "MEWTWO", 50, 202);
            b.enemy = fixture_mon(&d, "MEWTWO", &["TACKLE"], 100);
            b.ghost_battle = route == "ghost-ball";
            b
        } else {
            Battle::new_trainer(
                &d,
                vec![lead],
                vec![fixture_mon(&d, "SNORLAX", &["TACKLE"], 100)],
                "TESTER".into(),
                202,
            )
        };
        b.obedience.exempt = true;
        b.text_speed = 2;
        b.enemy_stages.accuracy = 6;
        let item = if ball { "POKE_BALL" } else { "X_DEFEND" };
        b.bag.add(item, 1);
        menu(&mut b, &d, &c);
        assert_eq!(
            b.player_status,
            StatusCondition::Burn,
            "{route} initial status"
        );
        assert_eq!(b.party[0].status, Some(StatusCondition::Burn));
        assert_eq!(b.player.held_item.as_deref(), Some("RAWST_BERRY"));
        let old_hp = b.player.hp;
        let enemy_pp = b.enemy.moves[0].1;
        let player_pp = b.player.moves[0].1;
        let item_count = b.bag.count(item);
        use_real_bag(&mut b, &d, &c, item);
        b.finish_capture_prefix_for_test(&d);
        assert_eq!(b.bag.count(item), item_count - 1);
        if ball {
            assert!(
                matches!(
                    b.pending_ball.as_ref().map(|p| &p.outcome),
                    Some(firered_data::CatchOutcome::BrokeOut(_))
                ),
                "{route} must admit an actual failed/dodged ball, not a seeded active outcome"
            );
            assert!(
                b.ball_anim.is_some(),
                "the actual ball controller owns the movie"
            );
        }
        until(&mut b, &d, &c, |b| b.single_action_owner.completed() == 1);
        let first_af = b.single_action_owner.projection();
        assert_eq!(first_af["last"]["kind"], "Item");
        assert_eq!(first_af["last"]["native_attacker"], 0);
        assert_eq!(
            first_af["last"]["terminal"],
            if ball { "FinishAction" } else { "End" }
        );
        assert_eq!(b.player.hp, old_hp, "{route}: enemy move has not run");
        assert_eq!(b.enemy.moves[0].1, enemy_pp);
        assert_eq!(b.player.moves[0].1, player_pp);
        let expected_status = if ball {
            Some(StatusCondition::Burn)
        } else {
            None
        };
        assert_eq!(
            status_option(b.player_status),
            expected_status,
            "{route}: real firstAF status"
        );
        assert_eq!(
            b.player.status, expected_status,
            "{route}: firstAF live Mon status"
        );
        assert_eq!(
            b.party[0].status, expected_status,
            "{route}: firstAF permanent status"
        );
        assert_eq!(b.player.held_item.as_deref(), ball.then_some("RAWST_BERRY"));
        assert_eq!(
            b.party[0].held_item.as_deref(),
            ball.then_some("RAWST_BERRY")
        );
        until(&mut b, &d, &c, |b| b.single_action_owner.completed() == 2);
        assert_eq!(b.enemy.moves[0].1, enemy_pp - 1);
        assert_eq!(b.player.moves[0].1, player_pp);
        assert!(
            b.player.hp < old_hp,
            "{route}: the actual pending enemy move ran"
        );
        assert_eq!(b.player_status, StatusCondition::None);
        assert_eq!(b.player.status, None);
        assert_eq!(
            b.party[0].status, None,
            "do not wait for menu/export to repair the permanent row"
        );
        assert_eq!(b.player.held_item, None);
        assert_eq!(b.party[0].held_item, None);
        let second_af = b.single_action_owner.projection();
        assert_eq!(second_af["last"]["kind"], "Move");
        assert_eq!(second_af["last"]["scheduled_actor"], 1);
        assert_eq!(
            second_af["last"]["native_attacker"],
            1,
            "the later move's case 8 consumes any remaining Rawst without assigning attacker0"
        );
        menu(&mut b, &d, &c);
    }
}

fn use_real_bag(b: &mut Battle, d: &Pokedex, c: &TypeChart, item: &str) {
    assert!(matches!(b.phase, BattlePhase::Menu));
    tap(b, d, c, GbButton::Right);
    tap(b, d, c, GbButton::A);
    assert!(matches!(b.phase, BattlePhase::BagMenu));
    for _ in 0..5 {
        if b.bag_state
            .rows(&b.bag, d.items())
            .iter()
            .any(|(name, _)| name == item)
        {
            break;
        }
        tap(b, d, c, GbButton::Right);
    }
    for _ in 0..b.bag_state.rows(&b.bag, d.items()).len() {
        if b.bag_state.cursor_item(&b.bag, d.items()).as_deref() == Some(item) {
            break;
        }
        tap(b, d, c, GbButton::Down);
    }
    assert_eq!(
        b.bag_state.cursor_item(&b.bag, d.items()).as_deref(),
        Some(item)
    );
    tap(b, d, c, GbButton::A);
    assert_eq!(b.bag_state.menu.as_ref().unwrap().0[0], "USE");
    tick(b, d, c, Some(GbButton::A));
}

#[test]
fn a_real_player_item_or_failed_ball_finishes_before_the_opponents_pending_move() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    for ball in [false, true] {
        let lead = fixture_mon(&d, "PORYGON", &["AGILITY"], 150);
        let mut b = if ball {
            let mut battle = Battle::new(&d, vec![lead], "MEWTWO", 50, 202);
            battle.enemy = fixture_mon(&d, "MEWTWO", &["TACKLE"], 100);
            battle
        } else {
            Battle::new_trainer(
                &d,
                vec![lead],
                vec![fixture_mon(&d, "SNORLAX", &["TACKLE"], 100)],
                "TESTER".into(),
                202,
            )
        };
        let item = if ball { "POKE_BALL" } else { "X_DEFEND" };
        b.bag.add(item, 1);
        b.obedience.exempt = true;
        b.text_speed = 2;
        b.enemy_stages.accuracy = 6;
        menu(&mut b, &d, &c);
        let count = b.bag.count(item);
        let hp = b.player.hp;
        let enemy_pp = b.enemy.moves[0].1;
        let player_pp = b.player.moves[0].1;
        use_real_bag(&mut b, &d, &c, item);
        b.finish_capture_prefix_for_test(&d);
        assert_eq!(b.bag.count(item), count - 1);
        assert_eq!(b.single_action_owner.completed(), 0);
        assert_eq!(b.enemy.moves[0].1, enemy_pp);
        if ball {
            assert!(
                matches!(
                    b.pending_ball.as_ref().map(|p| &p.outcome),
                    Some(firered_data::CatchOutcome::BrokeOut(_))
                ),
                "declared initial Mewtwo/ball/seed must reach a genuine failed throw"
            );
            assert!(b.ball_anim.is_some());
        } else {
            assert_eq!(b.player_stages.defense, 1);
        }
        until(&mut b, &d, &c, |b| b.single_action_owner.completed() == 1);
        assert_eq!(b.player.hp, hp);
        assert_eq!(b.player.moves[0].1, player_pp);
        assert_eq!(b.enemy.moves[0].1, enemy_pp);
        assert!(b.caught.is_none());
        let af = b.single_action_owner.projection();
        assert_eq!(af["last"]["kind"], "Item");
        assert_eq!(af["last"]["scheduled_actor"], 0);
        assert_eq!(af["last"]["native_attacker"], 0);
        menu(&mut b, &d, &c);
        assert_eq!(b.single_action_owner.completed(), 2);
        assert_eq!(b.enemy.moves[0].1, enemy_pp - 1);
        assert!(b.player.hp < hp);
    }
}

#[test]
fn try_finish_normal_true_uses_only_bank_zero_and_retains_its_actual_item_attacker() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut player = fixture_mon(&d, "PORYGON", &["AGILITY"], 60);
    player.status = Some(StatusCondition::Burn);
    player.held_item = Some("RAWST_BERRY".into());
    let mut b = Battle::new_trainer(
        &d,
        vec![player],
        vec![fixture_mon(&d, "SNORLAX", &["CONFUSE_RAY"], 100)],
        "TESTER".into(),
        202,
    );
    b.enemy_stages.accuracy = 6;
    // SafeguardProtected ends with end2, so this move skips MoveEnd's
    // earlier berry scan. NORMAL(bank0,TRUE) must still cure after it.
    b.player_safeguard = 5;
    b.obedience.exempt = true;
    b.text_speed = 2;
    menu(&mut b, &d, &c);
    let pp = b.player.moves[0].1;
    choose(&mut b, &d, &c, 0);
    until(&mut b, &d, &c, |b| b.single_action_owner.completed() == 1);
    assert_eq!(b.player_status, StatusCondition::None);
    assert_eq!(b.player.held_item, None);
    assert_eq!(
        b.player.moves[0].1, pp,
        "the player's selected move is still pending"
    );
    assert_eq!(b.enemy_last_move, None, "end2 does not commit move history");
    assert_eq!(b.single_history.resulting[1], None);
    let af = b.single_action_owner.projection();
    assert_eq!(af["last"]["scheduled_actor"], 1);
    assert_eq!(
        af["last"]["native_attacker"], 0,
        "original NORMAL(bank0,TRUE) item tail assigns attacker0 without restoring attacker1"
    );
    assert_eq!(b.single_history.landed[0], None);
    assert_eq!(
        b.single_history.source[0],
        None,
        "the blocked confusion move never records an incoming hit"
    );
}

// Original RunTurnActionsFunctions (battle_main.c:3704-3724) checks outcome
// before *each* selected dispatch. checkteamslost returns through end2; it
// does not skip the unused slot or begin victory immediately. These tests
// drive actual menus/KO/EXP/AF and never supply a live outcome or receipt.
#[test]
fn a_fast_player_final_ko_retires_the_unused_enemy_slot_before_victory() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut lead = fixture_mon(&d, "PORYGON", &["PSYBEAM"], 150);
    lead.status = Some(StatusCondition::Poison);
    let mut victim = fixture_mon(&d, "NIDORINA", &["TACKLE"], 60);
    victim.hp = 1;
    let mut b = Battle::new_trainer(&d, vec![lead], vec![victim], "TESTER".into(), 202);
    b.obedience.exempt = true;
    b.text_speed = 2;
    menu(&mut b, &d, &c);
    let hp = b.player.hp;
    let pp = b.player.moves[0].1;
    let enemy_pp = b.enemy.moves[0].1;
    choose(&mut b, &d, &c, 0);
    until(&mut b, &d, &c, |b| b.single_action_owner.completed() == 1);
    assert_eq!(
        b.enemy.hp, 0,
        "the actual selected Psybeam caused the final KO"
    );
    assert_eq!(b.player_last_move.as_deref(), Some("PSYBEAM"));
    assert_eq!(b.single_history.resulting[0].as_deref(), Some("PSYBEAM"));
    assert_eq!(b.player.moves[0].1, pp - 1);
    assert_eq!(b.enemy.moves[0].1, enemy_pp);
    assert_eq!(b.player.hp, hp, "no terminal-turn poison residual");
    assert_eq!(b.single_pending_outcome, Some(BattleOutcome::Won));
    assert_eq!(
        b.outcome, None,
        "Game must still own Battle until the unused selected slot returns"
    );
    let first = b.single_action_owner.projection();
    assert_eq!(first["last"]["scheduled_actor"], 0);
    assert_eq!(first["last"]["native_attacker"], 0);
    assert_eq!(first["last"]["terminal"], "End");
    let rng = (b.rng.state(), b.rng.calls());
    until(&mut b, &d, &c, |b| b.single_action_owner.completed() == 2);
    assert_eq!(
        (b.rng.state(), b.rng.calls()),
        rng,
        "outcome override has no target, accuracy or move RNG"
    );
    let last = b.single_action_owner.projection();
    assert_eq!(last["last"]["scheduled_actor"], 1);
    assert_eq!(
        last["last"]["native_attacker"], 0,
        "unused slot never assigns attacker1"
    );
    assert_eq!(last["last"]["terminal"], "Outcome");
    assert_eq!(b.enemy_last_move, None);
    assert_eq!(b.single_history.resulting[1], None);
    assert_eq!(b.enemy.moves[0].1, enemy_pp, "unused enemy slot pays no PP");
    assert_eq!(b.player.hp, hp);
    assert!(b.single_residual.is_none());
    until(&mut b, &d, &c, |b| b.outcome.is_some());
    assert_eq!(b.outcome, Some(BattleOutcome::Won));
    assert_eq!(b.single_action_owner.completed(), 2);
    assert!(b.single_action_owner.pending().is_none());
    assert_eq!(b.player.hp, hp);
    assert_eq!(b.player.moves[0].1, pp - 1);
    assert_eq!(
        b.battle_turn, 1,
        "terminal outcome never enters the next turn"
    );
}

#[test]
fn a_fast_enemy_final_ko_retires_the_unused_player_slot_with_retained_attacker() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut lead = fixture_mon(&d, "PORYGON", &["RECOVER"], 60);
    lead.hp = 1;
    let mut b = Battle::new_trainer(
        &d,
        vec![lead],
        vec![fixture_mon(&d, "SNORLAX", &["TACKLE"], 150)],
        "TESTER".into(),
        202,
    );
    b.enemy_stages.accuracy = 6;
    b.obedience.exempt = true;
    b.text_speed = 2;
    menu(&mut b, &d, &c);
    let pp = b.player.moves[0].1;
    let enemy_pp = b.enemy.moves[0].1;
    choose(&mut b, &d, &c, 0);
    until(&mut b, &d, &c, |b| b.single_action_owner.completed() == 1);
    assert_eq!(
        b.player.hp, 0,
        "the actual enemy Tackle caused the final KO"
    );
    assert_eq!(b.enemy_last_move.as_deref(), Some("TACKLE"));
    assert_eq!(b.single_history.resulting[1].as_deref(), Some("TACKLE"));
    assert_eq!(b.single_pending_outcome, Some(BattleOutcome::Lost));
    assert_eq!(b.outcome, None);
    let rng = (b.rng.state(), b.rng.calls());
    until(&mut b, &d, &c, |b| b.single_action_owner.completed() == 2);
    assert_eq!((b.rng.state(), b.rng.calls()), rng);
    let last = b.single_action_owner.projection();
    assert_eq!(last["last"]["scheduled_actor"], 0);
    assert_eq!(
        last["last"]["native_attacker"], 1,
        "unused player slot retains actual enemy attacker"
    );
    assert_eq!(last["last"]["terminal"], "Outcome");
    assert_eq!(b.player_last_move, None);
    assert_eq!(b.single_history.resulting[0], None);
    assert_eq!(
        b.player.moves[0].1, pp,
        "the queued Recover never executes or pays PP"
    );
    assert_eq!(b.enemy.moves[0].1, enemy_pp - 1);
    assert_eq!(
        b.player.hp, 0,
        "unused Recover cannot heal the fainted user"
    );
    until(&mut b, &d, &c, |b| b.outcome.is_some());
    assert_eq!(b.outcome, Some(BattleOutcome::Lost));
    assert_eq!(b.single_action_owner.completed(), 2);
    assert!(b.single_action_owner.pending().is_none());
    assert_eq!(b.battle_turn, 1);
}

#[test]
fn a_final_ko_in_the_second_selected_slot_does_not_manufacture_a_third_af() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let lead = fixture_mon(&d, "PORYGON", &["PSYBEAM"], 60);
    let mut victim = fixture_mon(&d, "PORYGON", &["AGILITY"], 150);
    victim.hp = 1;
    let mut b = Battle::new_trainer(&d, vec![lead], vec![victim], "TESTER".into(), 202);
    b.obedience.exempt = true;
    b.text_speed = 2;
    menu(&mut b, &d, &c);
    let hp = b.player.hp;
    let pp = b.player.moves[0].1;
    let enemy_pp = b.enemy.moves[0].1;
    choose(&mut b, &d, &c, 0);
    until(&mut b, &d, &c, |b| b.single_action_owner.completed() == 1);
    assert_eq!(
        b.enemy.hp, 1,
        "first selected action was actual harmless Agility"
    );
    assert_eq!(b.enemy_last_move.as_deref(), Some("AGILITY"));
    assert_eq!(b.player.moves[0].1, pp);
    assert_eq!(b.enemy.moves[0].1, enemy_pp - 1);
    assert_eq!(b.single_pending_outcome, None);
    until(&mut b, &d, &c, |b| b.single_action_owner.completed() == 2);
    let last = b.single_action_owner.projection();
    assert_eq!(last["last"]["scheduled_actor"], 0);
    assert_eq!(last["last"]["native_attacker"], 0);
    assert_eq!(last["last"]["terminal"], "End");
    assert_eq!(b.enemy.hp, 0);
    assert_eq!(b.single_pending_outcome, Some(BattleOutcome::Won));
    assert_eq!(b.player.moves[0].1, pp - 1);
    until(&mut b, &d, &c, |b| b.outcome.is_some());
    assert_eq!(b.outcome, Some(BattleOutcome::Won));
    assert_eq!(
        b.single_action_owner.completed(),
        2,
        "no unused selected slot remains"
    );
    assert!(b.single_action_owner.pending().is_none());
    assert_eq!(b.player.hp, hp);
    assert_eq!(b.battle_turn, 1);
}

#[test]
fn pursuit_then_required_backup_spikes_ko_keeps_one_switch_ticket_before_outcome_af() {
    let d = Pokedex::load();
    let c = TypeChart::load();
    let mut lead = fixture_mon(&d, "PORYGON", &["AGILITY"], 150);
    lead.hp = 1;
    let mut backup = fixture_mon(&d, "ODDISH", &["SPLASH"], 50);
    backup.hp = 1;
    let mut b = Battle::new_trainer(
        &d,
        vec![lead, backup],
        vec![fixture_mon(&d, "SNORLAX", &["PURSUIT"], 100)],
        "TESTER".into(),
        202,
    );
    b.enemy_spikes = 3;
    b.enemy_stages.accuracy = 6;
    b.obedience.exempt = true;
    b.text_speed = 2;
    menu(&mut b, &d, &c);
    let enemy_pp = b.enemy.moves[0].1;
    let lead_pp = b.player.moves[0].1;
    let backup_pp = b.party[1].moves[0].1;
    // A genuine voluntary switch admits the Pursuit child before recall.
    tap(&mut b, &d, &c, GbButton::Down);
    tap(&mut b, &d, &c, GbButton::A);
    assert!(matches!(b.phase, BattlePhase::SwitchMenu));
    crate::battle::party::tests::choose(&mut b,&d,&c,1);
    until(&mut b, &d, &c, |b| {
        b.single_required_switch && matches!(b.phase, BattlePhase::SwitchMenu)
    });
    assert_eq!(b.player.species, "PORYGON");
    assert_eq!(
        b.player.hp, 0,
        "the real Pursuit child caused the outgoing KO"
    );
    assert_eq!(b.enemy.moves[0].1, enemy_pp - 1);
    assert_eq!(b.single_action_owner.completed(), 0);
    let pending = b.single_action_owner.projection();
    assert_eq!(pending["pending"]["serial"], 1);
    assert_eq!(pending["pending"]["scheduled_actor"], 0);
    assert_eq!(pending["pending"]["kind"], "Switch");
    assert_eq!(
        b.single_pending_outcome, None,
        "the living backup is a real required choice"
    );
    // The compulsory menu cannot be cancelled; SEND OUT resumes the child.
    crate::battle::party::tests::wait(&mut b,&d,&c,|b|
        b.single_party_debug().unwrap()["phase"] == "Picking");
    tap(&mut b, &d, &c, GbButton::B);
    assert!(matches!(b.phase, BattlePhase::SwitchMenu));
    assert_eq!(b.debug_switch_cursor(), 0);
    crate::battle::party::tests::choose(&mut b,&d,&c,1);
    until(&mut b, &d, &c, |b| b.single_action_owner.completed() == 1);
    assert_eq!(b.player.species, "ODDISH");
    assert_eq!(b.player.hp, 0, "actual entry Spikes KOs the final backup");
    assert!(b.party.iter().all(|mon| mon.hp == 0));
    let first = b.single_action_owner.projection();
    assert_eq!(first["last"]["kind"], "Switch");
    assert_eq!(first["last"]["terminal"], "End2");
    assert_eq!(b.single_pending_outcome, Some(BattleOutcome::Lost));
    assert_eq!(b.outcome, None);
    let rng = (b.rng.state(), b.rng.calls());
    until(&mut b, &d, &c, |b| b.single_action_owner.completed() == 2);
    let last = b.single_action_owner.projection();
    assert_eq!(last["last"]["scheduled_actor"], 1);
    assert_eq!(
        last["last"]["native_attacker"],
        first["last"]["native_attacker"]
    );
    assert_eq!(last["last"]["terminal"], "Outcome");
    assert_eq!((b.rng.state(), b.rng.calls()), rng);
    assert_eq!(
        b.enemy.moves[0].1,
        enemy_pp - 1,
        "the original pursuer's slot cannot repeat its child"
    );
    assert_eq!(
        b.enemy_last_move, None,
        "Pursuit keeps its partial MoveEnd contract"
    );
    assert_eq!(b.single_history.resulting[1], None);
    assert_eq!(b.party[0].moves[0].1, backup_pp);
    assert_eq!(b.party[1].moves[0].1, lead_pp);
    until(&mut b, &d, &c, |b| b.outcome.is_some());
    assert_eq!(b.outcome, Some(BattleOutcome::Lost));
    assert_eq!(b.single_action_owner.completed(), 2);
    assert!(b.single_action_owner.pending().is_none());
}


/// Original OpponentHandleChoosePokemon/GetMostSuitableMonToSwitchInto,
/// executed by the retained C fixture: Giovanni replaces his fainted slot0
/// with slot4 (Rhyhorn50) against Fire/Flying Charizard. This goes through the
/// real selected move, faint, EXP/finish and replacement callbacks.
#[test]
fn giovanni_original_c_replacement_uses_the_counter_after_a_real_faint() {
    let d=Pokedex::load();let c=TypeChart::load();
    let player=Mon::new(&d,"CHARIZARD",60,&["FLAMETHROWER"]);
    let mut foes=vec![
        Mon::new(&d,"RHYHORN",45,&["TAKE_DOWN","ROCK_BLAST","SCARY_FACE","EARTHQUAKE"]),
        Mon::new(&d,"DUGTRIO",42,&["SLASH","SAND_TOMB","MUD_SLAP","EARTHQUAKE"]),
        Mon::new(&d,"NIDOQUEEN",44,&["BODY_SLAM","DOUBLE_KICK","POISON_STING","EARTHQUAKE"]),
        Mon::new(&d,"NIDOKING",45,&["THRASH","DOUBLE_KICK","POISON_STING","EARTHQUAKE"]),
        Mon::new(&d,"RHYHORN",50,&["TAKE_DOWN","ROCK_BLAST","SCARY_FACE","EARTHQUAKE"]),
    ];
    // Declared fixture before admission; no live HP/queue/selection writes.
    foes[0].hp=1;
    let mut b=Battle::new_trainer(&d,vec![player],foes,"LEADER GIOVANNI".into(),17);
    b.anim_on=false;
    menu(&mut b,&d,&c);choose(&mut b,&d,&c,0);menu(&mut b,&d,&c);
    assert_eq!((b.enemy.species.as_str(),b.enemy.level),("RHYHORN",50),
        "original C selected slot4; a first-alive queue pop incorrectly picks Dugtrio42");
    assert_eq!(b.enemy_queue.iter().map(|m|m.species.as_str()).collect::<Vec<_>>(),
        vec!["DUGTRIO","NIDOQUEEN","NIDOKING"]);
}

#[test]
fn opponent_replacement_keeps_original_slots_after_actual_roar_and_faint() {
    let d=Pokedex::load();let c=TypeChart::load();
    let player=Mon::new(&d,"CHARIZARD",60,&["ROAR","FLAMETHROWER"]);
    let foes=(30..33).map(|level|{let mut m=Mon::new(&d,"MAGIKARP",level,&["SPLASH"]);m.hp=1;m}).collect();
    let mut b=Battle::new_trainer(&d,vec![player],foes,"TEST".into(),17);b.anim_on=false;
    menu(&mut b,&d,&c);choose(&mut b,&d,&c,0);menu(&mut b,&d,&c);
    assert_ne!(b.enemy_slot,0,"Roar samples and rejects the active original slot");
    assert_eq!(b.enemy_queue.len(),2,"forced-out live member remains in the original party");
    assert_eq!(b.enemy_queue_slots.last(),Some(&0),"recall appends but does not renumber");
    choose(&mut b,&d,&c,1);menu(&mut b,&d,&c);
    assert_eq!((b.enemy_slot,b.enemy.level),(0,30),"native equal-damage scan uses fixed slot0, even at the back of the queue");
}

#[test]
fn opponent_replacement_reenters_original_choice_after_spikes_faint() {
    let d=Pokedex::load();let c=TypeChart::load();
    let player=Mon::new(&d,"CHARIZARD",60,&["FLAMETHROWER"]);
    let mut foes=vec![
        Mon::new(&d,"RHYHORN",45,&["TAKE_DOWN","ROCK_BLAST","SCARY_FACE","EARTHQUAKE"]),
        Mon::new(&d,"DUGTRIO",42,&["SLASH","SAND_TOMB","MUD_SLAP","EARTHQUAKE"]),
        Mon::new(&d,"NIDOQUEEN",44,&["BODY_SLAM","DOUBLE_KICK","POISON_STING","EARTHQUAKE"]),
        Mon::new(&d,"NIDOKING",45,&["THRASH","DOUBLE_KICK","POISON_STING","EARTHQUAKE"]),
        Mon::new(&d,"RHYHORN",50,&["TAKE_DOWN","ROCK_BLAST","SCARY_FACE","EARTHQUAKE"]),
    ];
    foes[0].hp=1;foes[4].hp=1;
    let mut b=Battle::new_trainer(&d,vec![player],foes,"LEADER GIOVANNI".into(),17);
    b.anim_on=false;b.player_spikes=1;
    menu(&mut b,&d,&c);choose(&mut b,&d,&c,0);
    let mut seen=vec![];
    until(&mut b,&d,&c,|b|{
        if seen.last()!=Some(&b.enemy_slot){seen.push(b.enemy_slot);}
        matches!(b.phase,BattlePhase::Menu)&&b.single_action_owner.pending().is_none()
    });
    assert!(seen.windows(2).any(|x|x==[4,1]),"actual first replacement faints on Spikes, then C oracle selects slot1: {seen:?}");
    assert_eq!((b.enemy.species.as_str(),b.enemy.level),("DUGTRIO",42));
    assert_eq!(b.enemy_queue_slots,vec![2,3]);
    assert_eq!(b.native_current_move,None,"SwitchInClearSetData clears the current move before the repeated choice");
}
