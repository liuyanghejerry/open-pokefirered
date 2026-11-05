//! Party regression tests.

use super::*;

#[test]
fn faint_replacement_skips_old_action_and_takes_the_current_turn_weather() {
    let mut b = fixture();
    b.player[0].mon.hp = 1;
    b.weather = 3;
    b.weather_turns = 5;
    turn(&mut b, "SWIFT");
    assert_eq!(b.player[0].mon.species, "PIDGEY");
    assert_eq!(b.player[0].mon.hp, 469,"replacement enters during TryFinish and takes its own sandstorm bill");
    assert_eq!(b.player[0].mon.moves[0].1, 40);
    assert_eq!(b.enemy[0].mon.hp, 469, "only sandstorm, no dead member's SWIFT");
    assert!(!b.messages.iter().any(|m| m.contains("PIDGEY used SWIFT") || m.contains("CHARMANDER used SWIFT")));
    let go = b.messages.iter().position(|m| m.contains("Go, PIDGEY!")).unwrap();
    let last_chip = b.messages.iter().rposition(|m| m.contains("sandstorm")).unwrap();
    assert!(go < last_chip,"TryFinish entry precedes the actual end-turn weather pass");
}

#[test]
fn enemy_replacement_waits_for_exp_then_precedes_later_actions_and_weather() {
    let d = Pokedex::load();
    let mut b = fixture();
    b.player[0].mon.speed = 2000;
    b.enemy[0].mon.hp = 1;
    b.enemy[1].mon.hp = 1;
    b.admit_test_enemy(mon(&d, "SLAKING", "SWIFT", 300));
    b.weather = 3;
    b.weather_turns = 5;
    turn(&mut b, "SWIFT");
    assert!(!b.enemy.iter().any(|m|m.mon.species=="SLAKING"));
    let transcript=finish_exp_interruption_transcript(&mut b);
    let replacement = b.enemy.iter().find(|m| m.mon.species == "SLAKING").unwrap();
    assert_eq!(replacement.mon.hp, 469,"new entrant takes sandstorm during this turn's later residual pass");
    assert_eq!(replacement.mon.moves[0].1, 40);
    assert!(replacement.truant_slack);
    assert!(b.outcome.is_none());
    assert!(!transcript.iter().any(|m| m.contains("SLAKING used SWIFT")));
    let send = transcript.iter().position(|m| m.contains("sent out SLAKING!")).unwrap();
    let other_action = transcript.iter().position(|m| m.contains("SQUIRTLE used SPLASH!")).unwrap();
    let weather = transcript.iter().rposition(|m|m.contains("sandstorm")).unwrap();
    assert!(send < other_action && send < weather,"replacement finishes before later actors and residuals: {transcript:?}");
}

#[test]
fn fainted_party_rows_do_not_receive_simultaneous_ko_experience() {
    let d = Pokedex::load();
    let mut b = fixture();
    let exp = [b.player_party[0].exp, b.player_party[1].exp];
    for p in &mut b.player { p.mon.hp = 0; }
    for p in &mut b.enemy { p.mon.hp = 0; }
    b.admit_test_enemy(mon(&d, "MAGIKARP", "SPLASH", 100));
    b.faint_pass(&d);
    assert_eq!([b.player_party[0].exp, b.player_party[1].exp], exp);
    assert_eq!(b.fainted_foes.len(), 2);
    b.faint_pass(&d);
    assert_eq!(b.fainted_foes.len(), 2, "faint/EXP recorded once");
    assert!(b.outcome.is_none(), "both teams still have bench members");
}

#[test]
fn leech_ooze_uses_actual_hp_and_defers_planter_replacement() {
    let d = Pokedex::load();
    let mut b = fixture();
    b.enemy[0].seeded_by = Some((Side::Player, 0));
    b.player[0].mon.hp = 2;
    b.enemy[0].seeded = true;
    b.enemy[0].mon.hp = 1;
    b.enemy[0].mon.ability = Some("LIQUID_OOZE".into());
    b.admit_test_enemy(mon(&d, "MAGIKARP", "SPLASH", 200));
    b.residual(&d);
    assert_eq!(b.player[0].mon.hp, 1, "only one HP is transferred");
    assert!(b.outcome.is_none());
    let mut b = fixture();
    b.enemy[0].seeded_by = Some((Side::Player, 0));
    b.player[0].mon.hp = 1;
    b.enemy[0].seeded = true;
    b.enemy[0].mon.ability = Some("LIQUID_OOZE".into());
    b.residual(&d);
    assert_eq!(b.player[0].mon.species, "PIDGEY");
    assert_eq!(b.player[0].mon.hp, 500);
    assert_eq!(b.enemy[0].mon.hp, 438);
    assert!(b.messages.iter().any(|m| m == "CHARMANDER fainted!"));
    assert!(b.outcome.is_none());
}

#[test]
fn manual_double_switch_rejects_egg_without_spending_action() {
    let d = Pokedex::load();
    let mut b = fixture();
    b.player_party[2].is_egg = true;
    b.choose_switch(&d, &TypeChart::load(), 0, 2);
    assert!(b.messages.iter().any(|m| m == "An EGG can't battle!"));
    assert!(b.pending[0].is_none());
    assert_eq!(b.player[0].mon.species, "CHARMANDER");
}

#[test]
fn defense_curl_flag_survives_haze_and_max_defense_but_clears_on_switch() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    harmless_foes(&mut b);
    b.player[0] = DoubleBattler::new(mon(&d, "CHARMANDER", "DEFENSE_CURL", 50));
    b.player[0].stages.defense = 6;
    let mut a = assist_action(Side::Player); a.move_name = "DEFENSE_CURL".into();
    b.execute_action(&d, &c, &a);
    assert!(b.player[0].defense_curl);
    b.enemy[0] = DoubleBattler::new(mon(&d, "MEOWTH", "HAZE", 60));
    let mut haze = assist_action(Side::Enemy); haze.move_name = "HAZE".into();
    b.execute_action(&d, &c, &haze);
    assert_eq!(b.player[0].stages.defense, 0);
    assert!(b.player[0].defense_curl);
    harmless_foes(&mut b);
    b.choose_switch(&d, &c, 0, 2); b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert!(!b.player[0].defense_curl);
}

#[test]
fn double_party_manual_switch_can_return_to_an_original_row() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    harmless_foes(&mut b);
    b.player[0].mon.hp = 123;
    b.player[0].mon.moves[0].1 = 17;
    b.choose_switch(&d, &c, 0, 2);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(b.slot_party_index, [2, 1]);
    assert_eq!(b.player_party[0].hp, 123);
    b.phase = DPhase::Choose { slot: 0 };
    b.bench_picking = true;
    b.cursor = b.bench_order().iter().position(|&i| i == 0).unwrap();
    let mut input = InputState::new(); input.begin_frame(); input.press(GbButton::A);
    b.update_ui(&d, &c, &input);
    assert!(!b.bench_picking, "the party screen accepts the old lead as a bench member");
    assert_eq!(b.pending[0].as_ref().unwrap().target, 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(b.slot_party_index, [0, 1]);
    assert_eq!(b.player[0].mon.species, "CHARMANDER");
    assert_eq!(b.player[0].mon.hp, 123);
    assert_eq!(b.player[0].mon.moves[0].1, 17);
}

#[test]
fn double_party_switch_reservations_apply_to_the_public_interface() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    harmless_foes(&mut b);
    b.choose_switch(&d, &c, 0, 2);
    b.choose_switch(&d, &c, 1, 2);
    assert!(b.pending[1].is_none());
    assert_eq!(b.pending[0].as_ref().unwrap().target, 2);
    assert_eq!(b.phase, DPhase::Choose { slot: 1 });
    assert!(b.messages.iter().any(|m| m.contains("already been\nselected")));
    b.choose_switch(&d, &c, 1, 3);
    assert_eq!(b.slot_party_index, [2, 3]);
    assert_eq!(b.player[0].mon.species, "PIDGEY");
    assert_eq!(b.player[1].mon.species, "SLAKING");
}

#[test]
fn double_party_egg_refusal_is_visible_on_the_party_screen() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    b.player_party[2].is_egg = true;
    b.bench_picking = true; b.cursor = 2;
    let mut input = InputState::new(); input.begin_frame(); input.press(GbButton::A);
    b.update_ui(&d, &c, &input);
    assert!(b.bench_picking);
    assert_eq!(b.bench_msg.as_deref(), Some("An EGG can't battle!"));
    assert!(b.pending[0].is_none());
    assert_eq!(b.phase, DPhase::Choose { slot: 0 });
}

#[test]
fn double_party_forced_switch_preserves_live_outgoing_state_and_skips_eggs() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    harmless_foes(&mut b);
    b.player_party[2].is_egg = true;
    b.player[0].mon.hp = 123;
    b.player[0].status = StatusCondition::Poison;
    b.player[0].mon.moves[0].1 = 17;
    b.force_switch(Side::Player, 0, &d);
    assert_eq!(b.slot_party_index, [3, 1]);
    assert_eq!(b.player_party[0].hp, 123);
    assert_eq!(b.player_party[0].status, Some(StatusCondition::Poison));
    assert_eq!(b.player_party[0].moves[0].1, 17);
    b.choose_switch(&d, &c, 0, 0);
    b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(b.player[0].mon.species, "CHARMANDER");
    assert_eq!(b.player[0].mon.hp, 61, "the restored lead pays one maxHP/8 poison bill");
    assert_eq!(b.player[0].status, StatusCondition::Poison);
    assert_eq!(b.player[0].mon.moves[0].1, 17);
    let mut egg = mon(&d, "TOGEPI", "SPLASH", 40); egg.is_egg = true;
    b.admit_test_enemy_bench(vec![egg, mon(&d, "MAGIKARP", "SPLASH", 40)]);
    b.enemy[0].status = StatusCondition::Poison;
    b.enemy[0].mon.hp = 123; b.enemy[0].mon.moves[0].1 = 17;
    b.force_switch(Side::Enemy, 0, &d);
    assert_eq!(b.enemy[0].mon.species, "MAGIKARP");
    assert!(!b.enemy[0].mon.is_egg);
    b.force_switch(Side::Enemy, 0, &d);
    assert_eq!(b.enemy[0].mon.species, "MEOWTH");
    assert_eq!(b.enemy[0].status, StatusCondition::Poison);
    assert_eq!(b.enemy[0].mon.hp, 123);
    assert_eq!(b.enemy[0].mon.moves[0].1, 17);
}

#[test]
fn double_party_baton_pass_preserves_state_and_native_receiver_rules() {
    let d = Pokedex::load(); let mut b = fixture();
    b.player_party[2].is_egg = true;
    b.player[0].mon.hp = 123; b.player[0].status = StatusCondition::Burn;
    b.player[0].mon.moves[0].1 = 17;
    assert!(b.baton_pass_switch(Side::Player, 0, &d));
    assert_eq!(b.slot_party_index, [3, 1]);
    assert_eq!(b.player_party[0].hp, 123);
    assert_eq!(b.player_party[0].status, Some(StatusCondition::Burn));
    assert_eq!(b.player_party[0].moves[0].1, 17);
    let mut b = fixture(); b.player_party[2].is_egg = true; b.player_party[3].is_egg = true;
    assert!(!b.baton_pass_switch(Side::Player, 0, &d));
    assert_eq!(b.player[0].mon.species, "CHARMANDER");
    let mut egg = mon(&d, "TOGEPI", "SPLASH", 40); egg.is_egg = true;
    b.admit_test_enemy_bench(vec![egg.clone()]);
    assert!(!b.baton_pass_switch(Side::Enemy, 0, &d));
    b.admit_test_enemy(mon(&d, "MAGIKARP", "SPLASH", 40));
    b.enemy[0].status = StatusCondition::Burn;
    assert!(b.baton_pass_switch(Side::Enemy, 0, &d));
    // Original trainers never carry eggs. In this synthetic mixed party,
    // HasNoMonsToSwitch admits the controller because MAGIKARP can battle,
    // but GetMostSuitableMonToSwitchInto itself never reads IS_EGG.
    assert_eq!(b.enemy[0].mon.species, "TOGEPI");
    assert!(b.baton_pass_switch(Side::Enemy, 0, &d));
    assert_eq!(b.enemy[0].mon.species, "MEOWTH");
    assert_eq!(b.enemy[0].status, StatusCondition::Burn);
    opponent_switch_tests::record(&b, "synthetic-opponent-egg");
}

#[test]
fn double_party_spikes_chain_skips_egg_and_counts_live_field_members() {
    let d = Pokedex::load(); let mut b = fixture();
    b.player_party[2].is_egg = true;
    b.player[0].mon.hp = 1; b.spikes[0] = 1;
    b.spikes_bill_chain(Side::Player, 0, &d);
    assert_eq!(b.slot_party_index, [3, 1]);
    assert_eq!(b.player[0].mon.hp, 438);
    assert_eq!(b.player_party[2].hp, 500, "an egg never pays an entry bill");
    assert!(!b.messages.iter().any(|m| m.contains("Go, PIDGEY!")));
    assert_eq!(b.side_party_alive(Side::Player), 2);
    b.player[1].mon.hp = 0;
    assert_eq!(b.side_party_alive(Side::Player), 1, "a stale positive party row is not a live field member");
    b.admit_test_enemy(b.player_party[2].clone());
    assert_eq!(b.side_party_alive(Side::Enemy), 2);
    b.force_switch(Side::Enemy, 0, &d);
    assert_eq!(b.enemy[0].mon.species, "MEOWTH", "an egg-only bench cannot be dragged in");
}

#[test]
fn double_party_saved_primary_status_survives_intro_and_switch_in() {
    let d = Pokedex::load();
    for status in [StatusCondition::Poison, StatusCondition::Burn, StatusCondition::Paralysis,
        StatusCondition::Sleep(3), StatusCondition::Freeze] {
        let mut saved = mon(&d, "CHARMANDER", "SWIFT", 40);
        saved.status = Some(status);
        let b = DoubleBattler::new(saved.clone());
        assert_eq!(b.status, status, "intro must load the party primary status");
        let incoming = DoubleBattler::switch_in(saved);
        assert_eq!(incoming.status, status, "a switch resets volatile state, not the primary status");
        assert_eq!(incoming.confusion, 0);
        assert_eq!(incoming.stages, StatStages::default());
    }
}

#[test]
fn assist_party_excludes_eggs_but_includes_fainted_zero_pp_members_on_both_sides() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for side in [Side::Player, Side::Enemy] {
        let mut b = fixture();
        let mut actor = mon(&d, "SMEARGLE", "ASSIST", 50);
        actor.moves[0].1 = 10;
        *b.battler_mut(side, 0) = DoubleBattler::new(actor);
        b.battler_mut(side, 1).party_moves = vec![("METRONOME".into(), 10)];
        let mut egg = mon(&d, "TOGEPI", "SURF", 40); egg.is_egg = true;
        let mut fainted = mon(&d, "PIDGEY", "TACKLE", 40);
        fainted.hp = 0; fainted.moves[0].1 = 0;
        if side == Side::Player {
            b.player_party[2] = egg; b.player_party[3] = fainted;
        } else { b.admit_test_enemy_bench(vec![egg, fainted]); }
        b.execute_action(&d, &c, &assist_action(side));
        assert!(b.messages.iter().any(|m| m.ends_with("used TACKLE!")), "{side:?}: {:?}", b.messages);
        assert!(!b.messages.iter().any(|m| m.ends_with("used SURF!")));
        assert_eq!(b.battler(side, 0).mon.moves[0].1, 9);
    }
}

#[test]
fn assist_party_empty_non_egg_pool_fails_without_calling_an_egg_move() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for side in [Side::Player, Side::Enemy] {
        let mut b = fixture();
        *b.battler_mut(side, 0) = DoubleBattler::new(mon(&d, "SMEARGLE", "ASSIST", 50));
        b.battler_mut(side, 1).party_moves = vec![("SKETCH".into(), 1)];
        let mut egg = mon(&d, "TOGEPI", "SURF", 40); egg.is_egg = true;
        if side == Side::Player { b.player_party[2] = egg.clone(); b.player_party[3] = egg; }
        else { b.admit_test_enemy_bench(vec![egg]); }
        b.execute_action(&d, &c, &assist_action(side));
        assert!(b.messages.iter().any(|m| m == "But it failed!"));
        assert!(!b.messages.iter().any(|m| m.ends_with("used SURF!")));
    }
}

#[test]
fn assist_party_player_order_survives_switches_and_ignores_temporary_copies() {
    let d = Pokedex::load(); let c = TypeChart::load();
    for seed in 0..32 {
        let mut b = fixture();
        b.player_party = vec![mon(&d, "CHARMANDER", "EMBER", 40),
            mon(&d, "SQUIRTLE", "TACKLE", 40), mon(&d, "PIDGEY", "SCRATCH", 40),
            mon(&d, "SMEARGLE", "ASSIST", 40)];
        b.player[0] = DoubleBattler::switch_in(b.player_party[3].clone());
        b.player[1] = DoubleBattler::new(b.player_party[1].clone());
        b.slot_party_index = [3, 1];
        // The partner acquired a temporary MIMIC/TRANSFORM moveset.
        b.player[1].mon.moves = vec![("SURF".into(), 5)];
        b.rng = EncounterRng::new(seed);
        let mut expected_rng = EncounterRng::new(seed);
        let expected = ["EMBER", "TACKLE", "SCRATCH"]
            [((expected_rng.next(256) * 3) >> 8) as usize];
        b.execute_action(&d, &c, &assist_action(Side::Player));
        assert!(b.messages.iter().any(|m| m == &format!("SMEARGLE used {expected}!")),
            "seed {seed}: {:?}", b.messages);
        assert!(!b.messages.iter().any(|m| m.ends_with("used SURF!")));
    }
}

#[test]
fn assist_party_sees_a_partners_permanent_sketch_immediately() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    b.player[0] = DoubleBattler::new(mon(&d, "SMEARGLE", "ASSIST", 50));
    b.player[1] = DoubleBattler::new(mon(&d, "SMEARGLE", "SKETCH", 40));
    b.player_party[2].is_egg = true; b.player_party[3].is_egg = true;
    b.enemy[0].last_printed_move = Some("TACKLE".into());
    let mut sketch = assist_action(Side::Player); sketch.slot = 1; sketch.move_name = "SKETCH".into();
    b.execute_action(&d, &c, &sketch);
    assert!(b.player[1].sketched.is_some());
    b.execute_action(&d, &c, &assist_action(Side::Player));
    assert!(b.messages.iter().any(|m| m == "SMEARGLE used TACKLE!"));
}

#[test]
fn sketch_rules_spent_pp_and_permanent_move_survive_manual_switch() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    harmless_foes(&mut b);
    b.player[0] = DoubleBattler::new(mon(&d, "SMEARGLE", "SKETCH", 40));
    b.player_party[0] = b.player[0].mon.clone();
    b.enemy[0].last_printed_move = Some("TACKLE".into());
    let mut a = assist_action(Side::Player); a.move_name = "SKETCH".into();
    b.execute_action(&d, &c, &a);
    a.move_name = "TACKLE".into(); b.execute_action(&d, &c, &a);
    let remaining = d.move_("TACKLE").unwrap().pp - 1;
    b.choose_switch(&d, &c, 0, 2); b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(b.player_party[0].moves[0], ("TACKLE".into(), remaining));
    b.phase = DPhase::Choose { slot: 0 };
    b.choose_switch(&d, &c, 0, 0); b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(b.player[0].mon.moves[0], ("TACKLE".into(), remaining));
}

#[test]
fn copy_persistence_mimic_original_pressure_pp_survives_switching() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = copied_mimic();
    assert_eq!(b.player[0].mon.moves[0], ("SURF".into(), 5));
    assert_eq!(b.player[0].persistent_moves()[0], ("MIMIC".into(), 8));
    b.choose_switch(&d, &c, 0, 2); b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(b.player_party[0].moves[0], ("MIMIC".into(), 8));
    b.phase = DPhase::Choose { slot: 0 };
    b.choose_switch(&d, &c, 0, 0); b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(b.player[0].mon.moves[0], ("MIMIC".into(), 8));
}

#[test]
fn copy_persistence_sketch_then_transform_retains_permanent_move_on_switch() {
    let d = Pokedex::load(); let c = TypeChart::load(); let mut b = fixture();
    harmless_foes(&mut b);
    let actor = Mon::new(&d, "SMEARGLE", 40, &["SKETCH", "TRANSFORM"]);
    b.player[0] = DoubleBattler::new(actor.clone()); b.player_party[0] = actor;
    b.enemy[0].last_printed_move = Some("SURF".into());
    let mut a = assist_action(Side::Player); a.move_name = "SKETCH".into();
    b.execute_action(&d, &c, &a); a.move_name = "TRANSFORM".into();
    b.execute_action(&d, &c, &a);
    assert!(b.player[0].transformed);
    b.choose_switch(&d, &c, 0, 2); b.choose_action(&d, &c, 1, "SPLASH", 0);
    assert_eq!(b.player_party[0].moves, vec![("SURF".into(), d.move_("SURF").unwrap().pp), ("TRANSFORM".into(), 9)]);
    assert_eq!(b.player_party[0].species, "SMEARGLE");
}
