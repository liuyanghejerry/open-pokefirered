//! Literal original script-pass results, not a model of the host's bulk loop.
//!
//! pret/pokefirered 037335f4c725d7c9aecdac87066f2002b4bd7e14:
//! - full Cmd_attackcanceler, battle_script_commands.c:819-911;
//! - Cmd_attackstring/ppreduce, :1110-1168;
//! - full Cmd_moveend, :4056-4344, especially MOVEEND_NEXT_TARGET :4308-4330;
//! - Cmd_various/VARIOUS_SET_MAGIC_COAT_TARGET, :6058-6080;
//! - BattleScript_EffectStatDown, battle_scripts_1.s:518-556, and
//!   BattleScript_MagicCoatBounce, :3607-3615.
//!
//! NEXT_TARGET changes to the current target's partner and sets
//! NO_ATTACKSTRING. A subsequent coat swaps the current attacker, but keeps
//! that marker: its reflection does not start another two-target pass.
//! Earlier coats/Follow Me below belong to distinct actors and can legally
//! precede the priority-zero spread action. All snapshots retain setup PP14.
use super::*;

const MOVES: [&str; 5] = ["GROWL", "TAIL_WHIP", "LEER", "STRING_SHOT", "SWEET_SCENT"];

fn kind(name: &str) -> StatKind {
    match name {
        "GROWL" => StatKind::Attack,
        "TAIL_WHIP" | "LEER" => StatKind::Defense,
        "STRING_SHOT" => StatKind::Speed,
        "SWEET_SCENT" => StatKind::Evasion,
        _ => panic!("not an original reflectable spread move"),
    }
}

fn stage_mut(stages: &mut StatStages, kind: StatKind) -> &mut i8 {
    match kind {
        StatKind::Attack => &mut stages.attack,
        StatKind::Defense => &mut stages.defense,
        StatKind::Speed => &mut stages.speed,
        StatKind::SpAtk => &mut stages.sp_atk,
        StatKind::SpDef => &mut stages.sp_def,
        StatKind::Accuracy => &mut stages.accuracy,
        StatKind::Evasion => &mut stages.evasion,
    }
}

fn session(dex: &Pokedex, name: &str) -> DoubleBattle {
    let mon = |species: &str| {
        let mut mon = Mon::new(dex, species, 40, &[name, "MAGIC_COAT"]);
        mon.moves = vec![(name.into(), 20), ("MAGIC_COAT".into(), 14)];
        mon.ability = None;
        mon.held_item = None;
        mon.traded = false;
        mon
    };
    let mut battle = DoubleBattle::new_trainer(
        dex, &[mon("CHARMANDER"), mon("SQUIRTLE")],
        "YOUNG_COUPLE_GIA_JES", "GIA & JES", 20,
        vec![mon("MEOWTH"), mon("RATTATA")], 41,
    );
    battle.messages.clear();
    // `new` mixes fixture seeds; these are literal original gRngValue
    // snapshots, so use the unmixed state (accuracy draws 10 and 13).
    battle.rng = EncounterRng::from_native_state(41);
    let mv = dex.move_(name).unwrap();
    assert_eq!(mv.target, firered_data::pokedex::TARGET_BOTH);
    assert!(mv.magic_coat);
    battle
}

fn coat(battle: &mut DoubleBattle, id: usize) {
    let (side, slot) = battler_at(id);
    battle.battler_mut(side, slot).magic_coat = true;
}

fn action(user: usize, name: &str) -> Action {
    let (side, slot) = battler_at(user);
    // GetMoveTarget(MOVE_TARGET_BOTH) starts at the opposite left position.
    Action { side, slot, move_name: name.into(), target: 0,
        target_side: side.other(), is_switch: false, is_item: false, item: None }
}

fn execute(battle: &mut DoubleBattle, dex: &Pokedex, user: usize, name: &str, accuracy_calls: usize) -> EncounterRng {
    let mut expected = battle.rng.clone();
    for _ in 0..accuracy_calls { expected.next(100); }
    battle.execute_action(dex, &TypeChart::load(), &action(user, name));
    expected
}

fn drops(battle: &DoubleBattle) -> Vec<usize> {
    battle.messages.iter().filter_map(|message| {
        if !message.ends_with("fell!") { return None; }
        (0..4).find(|&id| {
            let (side, slot) = battler_at(id);
            message.starts_with(&format!("{}'s ", battle.battler(side, slot).mon.display_name()))
        })
    }).collect()
}

fn check(
    battle: &DoubleBattle, name: &str, user: usize, affected: &[usize],
    remaining_coats: &[usize], bounce_count: usize, source_pp: u8,
    pressure_holder: Option<usize>, expected_rng: &EncounterRng,
) {
    for id in 0..4 {
        let (side, slot) = battler_at(id);
        let actor = battle.battler(side, slot);
        let expected_stage = if affected.contains(&id) { -1 } else { 0 };
        let mut actual = actor.stages;
        assert_eq!(*stage_mut(&mut actual, kind(name)), expected_stage,
            "{name}, user {user}, actor {id}: only original script-pass targets change");
        assert_eq!(actor.magic_coat, remaining_coats.contains(&id), "{name}, coat actor {id}");
        assert_eq!(actor.mon.moves[0].1, if id == user { source_pp } else { 20 },
            "only the original user's move PP is paid, {name}/{id}");
        assert_eq!(actor.party_moves[0].1, actor.mon.moves[0].1);
        assert_eq!(actor.mon.moves[1].1, if pressure_holder == Some(id) { 13 } else { 14 });
        assert_eq!(actor.party_moves[1].1, actor.mon.moves[1].1);
    }
    assert_eq!(drops(battle), affected, "stat messages follow native target order: {:?}", battle.messages);
    assert_eq!(battle.messages.iter().filter(|s| s.contains("bounced back by MAGIC COAT")).count(), bounce_count);
    assert_eq!(battle.messages.iter().filter(|s| s.contains(" used ")).count(), 1,
        "NEXT_TARGET and reflection carry the original printed-attack marker");
    assert_eq!((battle.rng.state(), battle.rng.calls()), (expected_rng.state(), expected_rng.calls()),
        "each reached accuracycheck consumes its own draw, no targeting/payment draw");
}

#[test]
fn second_target_magic_coat_reenters_for_every_native_reflectable_spread() {
    let dex = Pokedex::load();
    for name in MOVES { for user in 0..4 {
        let mut battle = session(&dex, name);
        let first = (user & 1) ^ 1;
        let second = first ^ 2;
        coat(&mut battle, second);

        let expected = execute(&mut battle, &dex, user, name, 2);

        check(&battle, name, user, &[first, user], &[], 1, 19, None, &expected);
    } }
}

#[test]
fn two_opposing_coats_reflect_the_first_pass_and_leave_the_unreached_coat_armed() {
    let dex = Pokedex::load();
    for name in MOVES { for user in 0..4 {
        let mut battle = session(&dex, name);
        let first = (user & 1) ^ 1;
        let second = first ^ 2;
        coat(&mut battle, first);
        coat(&mut battle, second);

        let expected = execute(&mut battle, &dex, user, name, 2);

        check(&battle, name, user, &[user, user ^ 2], &[second], 1, 19, None, &expected);
    } }
}

#[test]
fn second_target_reflection_retains_no_attackstring_and_does_not_visit_another_coat() {
    let dex = Pokedex::load();
    let mut battle = session(&dex, "GROWL");
    coat(&mut battle, 3);
    coat(&mut battle, 2); // User's partner also acted, but must not be visited.

    let expected = execute(&mut battle, &dex, 0, "GROWL", 2);

    check(&battle, "GROWL", 0, &[1, 0], &[2], 1, 19, None, &expected);
}

#[test]
fn a_first_reflection_reenters_the_partners_coat_then_stops_after_the_second_pass() {
    let dex = Pokedex::load();
    let mut battle = session(&dex, "GROWL");
    coat(&mut battle, 1); // E0 reflected the initial pass to P0.
    coat(&mut battle, 2); // P1 reflects NEXT_TARGET's second pass to E0.

    let expected = execute(&mut battle, &dex, 0, "GROWL", 2);

    check(&battle, "GROWL", 0, &[0, 1], &[], 2, 19, None, &expected);
}

#[test]
fn follow_me_on_the_original_target_side_does_not_skip_its_coated_partner() {
    let dex = Pokedex::load();
    let mut battle = session(&dex, "GROWL");
    coat(&mut battle, 3);
    battle.followme[side_index(Side::Enemy)] = Some(0);

    let expected = execute(&mut battle, &dex, 0, "GROWL", 2);

    check(&battle, "GROWL", 0, &[1, 0], &[], 1, 19, None, &expected);
}

#[test]
fn second_target_coat_reflects_only_to_follow_me_without_another_spread_pass() {
    let dex = Pokedex::load();
    let mut battle = session(&dex, "GROWL");
    coat(&mut battle, 3);
    battle.followme[side_index(Side::Player)] = Some(1);

    let expected = execute(&mut battle, &dex, 0, "GROWL", 2);

    check(&battle, "GROWL", 0, &[1, 2], &[], 1, 19, None, &expected);
}

#[test]
fn first_target_coat_walks_from_the_reflected_follow_me_target_in_native_order() {
    let dex = Pokedex::load();
    let mut battle = session(&dex, "GROWL");
    coat(&mut battle, 1);
    battle.followme[side_index(Side::Player)] = Some(1);

    let expected = execute(&mut battle, &dex, 0, "GROWL", 2);

    check(&battle, "GROWL", 0, &[2, 0], &[], 1, 19, None, &expected);
}

#[test]
fn soundproof_on_the_first_target_still_allows_the_second_targets_canceler() {
    let dex = Pokedex::load();
    let mut battle = session(&dex, "GROWL");
    coat(&mut battle, 3);
    battle.enemy[0].mon.ability = Some("SOUNDPROOF".into());

    let expected = execute(&mut battle, &dex, 0, "GROWL", 1);

    check(&battle, "GROWL", 0, &[0], &[], 1, 19, None, &expected);
}

#[test]
fn soundproof_on_the_second_target_precedes_and_preserves_its_coat() {
    let dex = Pokedex::load();
    let mut battle = session(&dex, "GROWL");
    coat(&mut battle, 3);
    battle.enemy[1].mon.ability = Some("SOUNDPROOF".into());

    let expected = execute(&mut battle, &dex, 0, "GROWL", 1);

    check(&battle, "GROWL", 0, &[1], &[3], 0, 19, None, &expected);
}

#[test]
fn soundproof_is_checked_again_after_a_second_target_reflection() {
    let dex = Pokedex::load();
    let mut battle = session(&dex, "GROWL");
    coat(&mut battle, 3);
    battle.player[0].mon.ability = Some("SOUNDPROOF".into());

    let expected = execute(&mut battle, &dex, 0, "GROWL", 1);

    check(&battle, "GROWL", 0, &[1], &[], 1, 19, None, &expected);
}

#[test]
fn second_target_coat_intercepts_before_its_substitute_gate() {
    let dex = Pokedex::load();
    let mut battle = session(&dex, "GROWL");
    coat(&mut battle, 3);
    battle.enemy[1].sub_hp = 30;

    let expected = execute(&mut battle, &dex, 0, "GROWL", 2);

    check(&battle, "GROWL", 0, &[1, 0], &[], 1, 19, None, &expected);
    assert_eq!(battle.enemy[1].sub_hp, 30);
}

#[test]
fn spread_pressure_is_paid_once_and_the_second_coaters_extra_pp_persists() {
    let dex = Pokedex::load();
    let mut battle = session(&dex, "GROWL");
    coat(&mut battle, 3);
    battle.player[0].mon.ability = Some("PRESSURE".into());
    for actor in &mut battle.enemy { actor.mon.ability = Some("PRESSURE".into()); }

    let expected = execute(&mut battle, &dex, 0, "GROWL", 2);

    check(&battle, "GROWL", 0, &[1, 0], &[], 1, 17, Some(3), &expected);
}

#[test]
fn a_missed_reflection_consumes_the_coat_but_no_extra_pp_or_accuracy_draw() {
    let dex = Pokedex::load();
    let mut battle = session(&dex, "GROWL");
    coat(&mut battle, 3);
    battle.player[0].stages.evasion = 6;
    battle.rng = EncounterRng::from_native_state(0); // Original accuracy draws: 0, 74.
    let mut rolls = battle.rng.clone();
    assert_eq!((rolls.next(100), rolls.next(100)), (0, 74));

    let expected = execute(&mut battle, &dex, 0, "GROWL", 2);

    assert_eq!(battle.enemy[0].stages.attack, -1);
    assert_eq!(battle.player[0].stages.attack, 0, "the reflection misses 33% accuracy");
    assert_eq!(battle.player[0].stages.evasion, 6);
    check(&battle, "GROWL", 0, &[1], &[], 1, 19, None, &expected);
    assert!(battle.messages.iter().any(|s| s.contains("attack missed")));
}

#[test]
fn first_target_miss_does_not_skip_the_second_targets_magic_coat() {
    let dex = Pokedex::load();
    let mut battle = session(&dex, "GROWL");
    coat(&mut battle, 3);
    battle.enemy[0].stages.evasion = 6;
    battle.rng = EncounterRng::from_native_state(1);
    let mut rolls = battle.rng.clone();
    assert!(rolls.next(100) >= 33, "the first original accuracycheck misses");

    let expected = execute(&mut battle, &dex, 0, "GROWL", 2);

    assert_eq!(battle.enemy[0].stages.evasion, 6);
    check(&battle, "GROWL", 0, &[0], &[], 1, 19, None, &expected);
}

#[test]
fn absent_second_target_does_not_create_another_pass_or_accuracy_draw() {
    let dex = Pokedex::load();
    let mut battle = session(&dex, "TAIL_WHIP");
    battle.enemy[1].mon.hp = 0;
    battle.enemy[1].fainted = true;

    let expected = execute(&mut battle, &dex, 0, "TAIL_WHIP", 1);

    check(&battle, "TAIL_WHIP", 0, &[1], &[], 0, 19, None, &expected);
}

#[test]
fn natural_full_turn_reaches_the_second_targets_magic_coat() {
    let dex = Pokedex::load();
    let mut battle = session(&dex, "GROWL");
    let chart = TypeChart::load();
    for (id, name, speed) in [(0, "GROWL", 100), (1, "SPLASH", 200),
        (2, "SPLASH", 300), (3, "MAGIC_COAT", 400)] {
        let (side, slot) = battler_at(id);
        let actor = battle.battler_mut(side, slot);
        actor.mon.moves = vec![(name.into(), if id == 3 { 15 } else { 20 })];
        actor.mon.speed = speed;
        actor.party_moves = actor.mon.moves.clone();
    }
    settle_intro(&mut battle, &dex, &chart);
    battle.messages.clear();

    battle.choose_action(&dex, &chart, 0, "GROWL", 0);
    battle.choose_action(&dex, &chart, 1, "SPLASH", 0);

    assert!(battle.pending_turn.is_none());
    assert_eq!(battle.last_order, [3, 2, 1, 0], "legal setup before the spread user");
    assert_eq!(battle.enemy[0].stages.attack, -1);
    assert_eq!(battle.player[0].stages.attack, -1);
    assert_eq!(battle.enemy[1].stages.attack, 0);
    assert_eq!(battle.player[1].stages.attack, 0);
    assert!(!battle.enemy[1].magic_coat);
    assert_eq!(battle.player[0].mon.moves[0].1, 19);
    assert_eq!(battle.player[0].party_moves[0].1, 19);
    assert_eq!(battle.enemy[1].mon.moves[0].1, 14, "the one setup payment is retained");
    assert_eq!(drops(&battle), [1, 0]);
    assert_eq!(battle.messages.iter().filter(|s| s.contains("bounced back by MAGIC COAT")).count(), 1);
}

fn coater_receives_band_by_actual_trick(dex: &Pokedex, knows_growl: bool) -> DoubleBattle {
    let mut battle = session(dex, "GROWL");
    // E1 already used priority-four MAGIC_COAT without a Choice Band. A
    // different actor can now give it a band before slow P0 uses GROWL.
    coat(&mut battle, 3);
    if !knows_growl {
        battle.enemy[1].mon.moves[0].0 = "SPLASH".into();
        battle.enemy[1].party_moves = battle.enemy[1].mon.moves.clone();
    }
    battle.player[1].mon.moves = vec![("TRICK".into(),20)];
    battle.player[1].party_moves = battle.player[1].mon.moves.clone();
    battle.player[1].mon.held_item = Some("CHOICE_BAND".into());
    let trick = Action {side:Side::Player,slot:1,move_name:"TRICK".into(),
        target_side:Side::Enemy,target:1,is_switch:false,is_item:false,item:None};
    battle.execute_action(dex,&TypeChart::load(),&trick);
    assert_eq!(battle.enemy[1].mon.held_behavior(),Some("CHOICE_BAND"));
    assert!(battle.enemy[1].choiced.is_none(),"Trick clears the new holder's old choice");
    assert!(battle.player[1].mon.held_item.is_none());
    assert_eq!(battle.player[1].mon.moves[0].1,19);
    assert!(battle.enemy[1].magic_coat);
    battle.messages.clear();
    battle
}

fn check_band_reflection(battle: &DoubleBattle, expected_rng: &EncounterRng) {
    assert_eq!(drops(battle),[1,0]);
    assert_eq!(battle.enemy[0].stages.attack,-1);
    assert_eq!(battle.player[0].stages.attack,-1);
    assert_eq!(battle.enemy[1].stages.attack,0);
    assert_eq!(battle.player[1].stages.attack,0);
    assert!(!battle.enemy[1].magic_coat);
    assert_eq!(battle.player[0].mon.moves[0].1,19);
    assert_eq!(battle.player[0].party_moves[0].1,19);
    assert_eq!(battle.enemy[1].mon.moves[0].1,20,"reflection never pays the coater's effect move PP");
    assert_eq!(battle.enemy[1].mon.moves[1].1,14);
    assert_eq!(battle.enemy[1].party_moves[1].1,14);
    assert_eq!((battle.rng.state(),battle.rng.calls()),(expected_rng.state(),expected_rng.calls()));
}

#[test]
fn a_new_band_received_after_coat_records_the_reflected_chosen_move_on_its_actual_attacker() {
    // Original Cmd_moveend:4056-4080 reads holdEffect/choicedMove from
    // current gBattlerAttacker; MOVEEND_CHOICE_MOVE:4142-4166 writes the
    // unchanged gChosenMove if the new holder's choice is still empty.
    let dex = Pokedex::load();
    let mut battle = coater_receives_band_by_actual_trick(&dex,true);

    let expected = execute(&mut battle,&dex,0,"GROWL",2);

    check_band_reflection(&battle,&expected);
    assert_eq!(battle.enemy[1].choiced.as_deref(),Some("GROWL"),
        "MoveEnd belongs to the current coater, retaining the original chosen move");
}

#[test]
fn an_existing_magic_coat_choice_is_not_overwritten_by_the_reflected_move() {
    let dex = Pokedex::load();
    let mut battle = session(&dex,"GROWL");
    battle.enemy[1].mon.held_item = Some("CHOICE_BAND".into());
    battle.enemy[1].mon.moves[1].1 = 15;
    battle.enemy[1].party_moves = battle.enemy[1].mon.moves.clone();
    let setup = Action {side:Side::Enemy,slot:1,move_name:"MAGIC_COAT".into(),
        target_side:Side::Player,target:0,is_switch:false,is_item:false,item:None};
    battle.execute_action(&dex,&TypeChart::load(),&setup);
    assert_eq!(battle.enemy[1].choiced.as_deref(),Some("MAGIC_COAT"));
    assert_eq!(battle.enemy[1].mon.moves[1].1,14);
    assert!(battle.enemy[1].magic_coat);
    battle.messages.clear();

    let expected = execute(&mut battle,&dex,0,"GROWL",2);

    check_band_reflection(&battle,&expected);
    assert_eq!(battle.enemy[1].choiced.as_deref(),Some("MAGIC_COAT"));
}

#[test]
fn a_new_band_does_not_keep_a_reflected_chosen_move_absent_from_the_coaters_moves() {
    let dex = Pokedex::load();
    let mut battle = coater_receives_band_by_actual_trick(&dex,false);
    assert!(!battle.enemy[1].mon.moves.iter().any(|(name,_)|name=="GROWL"));

    let expected = execute(&mut battle,&dex,0,"GROWL",2);

    check_band_reflection(&battle,&expected);
    assert!(battle.enemy[1].choiced.is_none(),
        "the original four-slot scan clears a choice the current attacker does not know");
}

#[test]
fn a_reflected_sleep_talk_call_keeps_the_selected_move_as_its_choice_identity() {
    let dex=Pokedex::load();
    let chart=TypeChart::load();
    for knows_selected_move in [false,true] {
        let mut battle=session(&dex,"GROWL");
        battle.player[0].mon.moves=vec![("SLEEP_TALK".into(),10),("GROWL".into(),20)];
        battle.player[0].party_moves=battle.player[0].mon.moves.clone();
        battle.player[0].status=StatusCondition::Sleep(4);
        // Both are legal pre-turn movesets. The first coater knows only
        // the called effect; the second knows the actual selected move.
        battle.enemy[1].mon.moves=vec![(if knows_selected_move {"SLEEP_TALK"} else {"GROWL"}.into(),20),("MAGIC_COAT".into(),14)];
        battle.enemy[1].party_moves=battle.enemy[1].mon.moves.clone();
        coat(&mut battle,3);
        battle.player[1].mon.moves=vec![("TRICK".into(),20)];
        battle.player[1].party_moves=battle.player[1].mon.moves.clone();
        battle.player[1].mon.held_item=Some("CHOICE_BAND".into());
        let mut trick=action(2,"TRICK");trick.target=1;
        battle.execute_action(&dex,&chart,&trick);
        assert_eq!(battle.enemy[1].mon.held_behavior(),Some("CHOICE_BAND"));
        assert!(battle.enemy[1].magic_coat && battle.enemy[1].choiced.is_none());
        battle.messages.clear();
        let mut expected=battle.rng.clone();
        // Cmd_trychoosesleeptalkmove changes gCalledMove/gCurrentMove,
        // never gChosenMove. Slot one is the sole callable move.
        while expected.next(4)!=1 {}
        expected.next(100);expected.next(100);

        battle.execute_action(&dex,&chart,&action(0,"SLEEP_TALK"));

        assert_eq!(drops(&battle),vec![1,0]);
        assert_eq!(battle.enemy[1].choiced.as_deref(),knows_selected_move.then_some("SLEEP_TALK"),
            "Choice follows the original selected move, not the called GROWL");
        assert!(!battle.enemy[1].magic_coat);
        assert_eq!(battle.player[0].mon.moves,vec![("SLEEP_TALK".into(),9),("GROWL".into(),20)]);
        assert_eq!(battle.player[0].party_moves,battle.player[0].mon.moves);
        assert_eq!(battle.enemy[1].mon.moves[0].1,20);
        assert_eq!(battle.enemy[1].mon.moves[1].1,14);
        assert_eq!((battle.rng.state(),battle.rng.calls()),(expected.state(),expected.calls()));
    }
}
