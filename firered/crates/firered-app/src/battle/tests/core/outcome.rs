//! Outcome regression tests.

use super::*;

#[test]
fn pickup_reads_original_party_order_after_switches_and_uses_permanent_abilities() {
    let d = dex();
    let mut party = vec![Mon::new(&d, "MEOWTH", 21, &["PAY_DAY"]); 3];
    party[0].hp = 0;
    party[1].held_item = Some("NUGGET".into());
    let mut b = Battle::new(&d, party.clone(), "PIDGEY", 10, 1);
    b.origin = vec![2, 0, 1];
    b.party = b.origin.iter().map(|&idx| party[idx].clone()).collect();
    b.player = b.party[0].clone();
    b.player.ability = Some("LIMBER".into());
    b.rng = firered_data::EncounterRng::from_native_state(85);
    b.script = vec![Step::End(BattleOutcome::Won)];
    b.script_pos = 0;
    b.apply_step_text();
    assert_eq!(b.rng.calls(), 4);
    let mut bag = firered_data::Bag::default();
    b.finish(&mut party, &mut bag);
    assert_eq!(party.iter().map(|m|m.held_item.as_deref()).collect::<Vec<_>>(),
        [Some("SPELON_BERRY"),Some("NUGGET"),Some("ORAN_BERRY")]);
    b.apply_step_text();
    assert_eq!(b.rng.calls(),4);
}

#[test]
fn pay_day_pays_before_pickup_and_special_victories_only_run_pickup() {
    use firered_data::battle_seen::{EREADER_TRAINER, TRAINER_TOWER, BATTLE_TOWER, LINK};
    for (outcome, flags, coins, draws) in [
        (BattleOutcome::Won,0,true,2), (BattleOutcome::Won,TRAINER_TOWER,false,2),
        (BattleOutcome::Won,EREADER_TRAINER,false,2),(BattleOutcome::Won,BATTLE_TOWER,false,2),
        (BattleOutcome::Won,LINK,false,0), (BattleOutcome::Caught,0,false,0),
        (BattleOutcome::Lost,0,false,0), (BattleOutcome::Drew,0,false,0),
    ] {
        let d = dex();
        let party = vec![Mon::new(&d,"MEOWTH",20,&["PAY_DAY"])];
        let mut b = Battle::new(&d,party,"PIDGEY",10,1);
        b.native_sendout_flags = flags;
        b.loss_shown = true;
        b.rng = firered_data::EncounterRng::from_native_state(85);
        b.prize_doubled = true;
        b.battle_money.scatter(20);
        b.script = vec![Step::End(outcome)];
        b.script_pos = 0;
        b.apply_step_text();
        if coins {
            assert_eq!(b.message, [format!("{} picked up",b.player_name),"¥200!".into()]);
            assert_eq!(b.battle_money.take_credit(),200);
            assert_eq!(b.rng.calls(),0);
            b.script_pos += 1;
            b.apply_step_text();
        }
        assert_eq!(b.outcome,Some(outcome));
        assert_eq!(b.battle_money.take_credit(),0);
        assert_eq!(b.rng.calls(),draws);
        assert_eq!(b.player.held_item.as_deref(),(draws==2).then_some("SPELON_BERRY"));
    }
}

/// MEAN_LOOK / BLOCK / SPIDER_WEB (`STATUS2_ESCAPE_PREVENTION`), the trap
/// moves (`STATUS2_WRAPPED`) and INGRAIN (`STATUS3_ROOTED`) forbid flight
/// and the recall (`IsRunningFromBattleImpossible`, battle_main.c:
/// 3002-3050; the switch guard, :3200-3207).
#[test]
fn trapping_moves_refuse_the_run_and_the_recall() {
    let d = dex();
    let c = chart();
    // The foe's MEAN_LOOK lands (it is its only move).
    let party = || vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])];
    let mut b = Battle::new(&d, party(), "MEOWTH", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 200;
    b.enemy.moves = vec![("MEAN_LOOK".into(), 10)];
    b.enemy.speed = 1;
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert!(b.player_locked, "MEAN_LOOK armed the escape prevention");
    let run = b.plan_run(&d, &c);
    assert!(
        !run.iter().any(|s| matches!(s, Step::ExecutePlayerRun)),
        "the locked runner cannot flee"
    );
    assert!(
        run.iter().any(|s| matches!(s, Step::SingleSelectionRefusal(crate::battle::run::Refusal::Trapped))),
        "the refusal enters the native selection paragraph"
    );
    assert_eq!(
        b.switch_refusal(),
        Some("SNORLAX can't be switched\nout!".into()),
        "and the party menu refuses the recall"
    );
    // A live bind (WRAP/BIND class) refuses both the same way.
    let mut b = Battle::new(&d, party(), "MEOWTH", 22, 5);
    b.player.speed = 200;
    b.player_trapped = 3;
    assert!(!b.plan_run(&d, &c).iter().any(|s| matches!(s, Step::ExecutePlayerRun)));
    assert!(b.switch_refusal().is_some(), "a wrapped mon stays put");
    // INGRAIN roots it: same two refusals.
    let mut b = Battle::new(&d, party(), "MEOWTH", 22, 5);
    b.player.speed = 200;
    b.player_ingrain = true;
    assert!(!b.plan_run(&d, &c).iter().any(|s| matches!(s, Step::ExecutePlayerRun)));
    assert!(b.switch_refusal().is_some(), "a rooted mon stays put");
    // Control: with none of the three, the run and the recall are free.
    let mut b = Battle::new(&d, party(), "MEOWTH", 22, 5);
    b.player.speed = 200;
    b.enemy.speed = 1;
    assert!(b.switch_refusal().is_none());
    assert!(b.plan_run(&d, &c).iter().any(|s| matches!(s, Step::ExecutePlayerRun)));
}

/// `runTries`' two ends (M1069 §9's open question): it is reset once per
/// **battle** — `BattleStartClearSetData` is the engine's only `= 0`
/// (src/battle_main.c:2281, called from `BeginBattleIntro` :2198), and
/// `SwitchInClearSetData` / `FaintClearSetData` never touch it — and it
/// increments in TryRunFromBattle's ordinary speed branch, even if no roll
/// is needed. Item/ability/ghost escapes skip that branch entirely.
#[test]
fn run_tries_are_battle_scoped_and_every_speed_attempt_spends_one() {
    let d = dex();
    let c = chart();
    let board = |seed: u32| {
        let party = vec![Mon::new(&d, "SNORLAX", 30, &["TACKLE"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, seed);
        b.enemy.hp = 500;
        b.enemy.max_hp = 500;
        b.enemy.moves = vec![("TACKLE".into(), 35)];
        b
    };
    // Battle start: the constructor's zero is `BattleStartClearSetData`.
    let mut b = board(5);
    assert_eq!(b.run_tries, 0, "a fresh battle starts at zero");
    // A slower runner fails *and still spends one*.
    b.player.speed = 1;
    b.enemy.speed = 200;
    let calls = b.rng.calls();
    let escaped = b.try_single_escape();
    assert!(
        !escaped,
        "the slower runner is caught"
    );
    assert_eq!(b.run_tries, 1, "the rolled attempt spent one");
    assert!(b.rng.calls() > calls, "and drew the speed roll");
    // Tries accumulate across the battle, and a switch does not clear
    // them (`SwitchInClearSetData` has no such line).
    let _ = b.try_single_escape();
    assert_eq!(b.run_tries, 2, "the next attempt spends another");
    b.switch_in_clear(true, false);
    assert_eq!(b.run_tries, 2, "a switch-in leaves the counter alone");
    // RUN_AWAY: free, with neither a draw nor a try.
    let mut away = board(5);
    away.player.ability = Some("RUN_AWAY".into());
    away.player.speed = 1;
    away.enemy.speed = 200;
    let calls = away.rng.calls();
    assert!(
        away.try_single_escape(),
        "RUN_AWAY flees"
    );
    assert_eq!(away.run_tries, 0, "the always-run arm spends nothing");
    assert_eq!(away.rng.calls(), calls, "and rolls nothing");
    // A runner that is not slower still increments, without consuming RNG.
    let mut fast = board(5);
    fast.player.speed = 200;
    fast.enemy.speed = 1;
    let calls = fast.rng.calls();
    assert!(fast.try_single_escape());
    assert_eq!(fast.run_tries, 1, "the not-slower speed arm also increments");
    assert_eq!(fast.rng.calls(), calls, "and rolls nothing");
    // A new battle starts over.
    assert_eq!(board(6).run_tries, 0, "the next battle's own zero");
}

/// M1077: AMULET_COIN doubles the prize money
/// (`HOLD_EFFECT_DOUBLE_PRIZE` → `gBattleStruct->moneyMultiplier`,
/// battle_util.c:2535-2537 + battle_script_commands.c:5373), and only from
/// a battler that actually took the field.
#[test]
fn amulet_coin_doubles_the_prize() {
    let d = dex();
    let party = || {
        vec![
            Mon::new(&d, "SNORLAX", 30, &["TACKLE"]),
            Mon::new(&d, "RATTATA", 20, &["TACKLE"]),
        ]
    };
    let mut b = Battle::new(&d, party(), "PIDGEY", 20, 3);
    b.trainer_last_level = 20;
    b.trainer_money_mult = 10;
    let base = b.prize();
    assert_eq!(base, 4 * 20 * 10, "4 × last level × class multiple");
    use firered_data::battle_seen::{BATTLE_TOWER, EREADER_TRAINER, LINK, TRAINER_TOWER};
    let flags = b.native_sendout_flags;
    for special in [LINK, TRAINER_TOWER, BATTLE_TOWER, EREADER_TRAINER] {
        b.native_sendout_flags = flags | special;
        assert_eq!(b.prize(), 0, "the original special victory script skips getmoneyreward");
    }
    b.native_sendout_flags = flags;
    // Negative: no coin anywhere.
    assert_eq!(b.money_multiplier(), 1);
    // A coin on a bench mon that never came out does not count.
    b.party[1].held_item = Some("AMULET_COIN".into());
    assert_eq!(b.prize(), base, "a never-sent holder is not on the field");
    // The lead's own coin does, and the win's line names the doubled sum.
    b.player.held_item = Some("AMULET_COIN".into());
    b.single_entry_items(true, &mut Vec::new());
    assert_eq!(b.money_multiplier(), 2);
    assert_eq!(b.prize(), base * 2, "AMULET_COIN doubles it");
    // Swapping the coin holder in lights it up the same way (the switch is
    // the ITEMEFFECT_ON_SWITCH_IN trigger).
    let mut b2 = Battle::new(&d, party(), "PIDGEY", 20, 3);
    b2.trainer_last_level = 20;
    b2.trainer_money_mult = 10;
    b2.party[1].held_item = Some("AMULET_COIN".into());
    assert_eq!(b2.prize(), base);
    b2.try_switch_with(1, false).expect("a healthy bench mon");
    b2.single_entry_items(true, &mut Vec::new());
    assert_eq!(b2.prize(), base * 2, "the coin entered with it");
    b2.player.held_item = None;
    b2.reset_single_sent_mons(false);
    assert_eq!(b2.prize(), base * 2, "losing the coin cannot undo its entry effect");
}
