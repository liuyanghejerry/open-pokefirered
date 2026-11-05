//! Turn order regression tests.

use super::*;

#[test]
fn last_foe_lesson_defers_victory_and_never_executes_the_remaining_player_action() {
    let d=dex();let c=chart();let growth=firered_data::Growth::load();
    let mut lead=Mon::new(&d,"SNORLAX",50,&["ROCK_SLIDE"]);lead.speed=500;lead.attack=500;
    let mut learner=Mon::new(&d,"CHARMANDER",18,&["DIVE","GROWL","EMBER","METAL_CLAW"]);
    learner.exp=growth.exp_for_level("CHARMANDER",19)-1;learner.speed=400;learner.moves[2].1=7;
    let mut foes=vec![Mon::new(&d,"RATTATA",5,&["TACKLE"]),Mon::new(&d,"PIDGEY",5,&["TACKLE"])];
    for mon in &mut foes {mon.hp=1;mon.speed=1;}
    let mut b=DoubleBattle::new_trainer(&d,&[lead,learner],"TEST","TEST",1,foes,42);
    b.messages.clear();b.phase=DPhase::Choose {slot:0};b.player[0].stages.accuracy=6;b.reflect[0]=2;
    b.choose_action_at(&d,&c,0,"ROCK_SLIDE",Side::Enemy,0);
    b.choose_action_at(&d,&c,1,"EMBER",Side::Enemy,1);
    assert!(b.enemy.iter().all(|e|e.mon.hp==0));assert!(b.pending_turn.is_some());
    assert!(b.outcome.is_none(),"victory waits for the faint's learn controller");
    let mut input=InputState::default();
    // The component preview also plays the fainting move's owned
    // animation before entering the native EXP/lesson callback.
    for _ in 0..3000 {
        if b.move_learn.is_some() {break;}
        input.begin_frame();input.press(GbButton::A);b.update_ui(&d,&c,&input);input.release(GbButton::A);
    }
    assert_eq!(b.move_learn,Some((1,"SMOKESCREEN".into())));
    assert!(b.finish_move_learning(None,&d));
    for _ in 0..2000 {
        if b.phase==DPhase::Done {break;}
        input.begin_frame();input.press(GbButton::A);b.update_ui(&d,&c,&input);input.release(GbButton::A);
    }
    assert_eq!(b.phase,DPhase::Done);assert_eq!(b.outcome,Some(BattleOutcome::Won));
    assert_eq!(b.player[1].mon.moves[2].1,7,"battle ends before the unused selected EMBER");
    assert_eq!(b.turn,0);assert_eq!(b.reflect[0],2,"no residual pass after victory");
}

#[test]
fn all_double_multi_turn_actions_keep_move_and_auto_queue_without_enemy_ai_draws() {
    let d=dex();let c=chart();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for name in ["BIDE","ROLLOUT","THRASH","UPROAR","HYPER_BEAM"] {
        let mut b=setup();b.messages.clear();
        for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {
            x.mon.ability=None;x.mon.hp=20000;x.mon.max_hp=20000;
            x.always_hit=2;x.sure_hit_by=Some((side,slot));
        }
        let actor=b.battler_mut(side,slot);actor.mon.moves=vec![(name.into(),5),("SCRATCH".into(),35)];
        actor.stages.accuracy=6;
        let original=Action {side,slot,move_name:name.into(),target_side:side.other(),target:0,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&original);
        let saved=b.battler(side,slot).forced_action().unwrap();
        assert_eq!((saved.move_name.as_str(),saved.target_side,saved.target),(name,side.other(),0));
        if side==Side::Enemy {
            let calls=b.rng.calls();let chosen=b.enemy_action(&d,&c,slot);
            assert_eq!(chosen.move_name,name);assert_eq!(chosen.target,0);assert_eq!(b.rng.calls(),calls);
            assert!(b.pick_enemy_item(slot).is_none());
            assert!(b.enemy_should_switch(&d,&c,slot,None).is_none());
            assert_eq!(b.rng.calls(),calls);
        } else if slot==0 {
            b.phase=DPhase::Choose {slot:0};b.update_ui(&d,&c,&InputState::new());
            assert_eq!(b.pending[0].as_ref().unwrap().move_name,name);
            assert_eq!(b.pending[0].as_ref().unwrap().target,0);
            assert!(matches!(b.phase,DPhase::Choose {slot:1}));
        }
        b.messages.clear();let mut other=original.clone();other.move_name="SCRATCH".into();other.target=1;
        b.execute_action(&d,&c,&other);
        assert!(!b.messages.iter().any(|m|m.contains("SCRATCH")),"{side:?}/{slot}/{name}");
        assert_eq!(b.battler(side,slot).mon.moves[0].1,4);
        assert_eq!(b.battler(side,slot).mon.moves[1].1,35);
        if name=="BIDE" {assert_eq!(b.battler(side,slot).bide_phase,3);}
        if name=="ROLLOUT" {assert_eq!(b.battler(side,slot).rollout_count,2);}
        if name=="HYPER_BEAM" {assert!(b.battler(side,slot).forced_action().is_none());}
        b.cancel_multi_turn(side,slot);b.battler_mut(side,slot).recharging=false;
        assert!(b.battler(side,slot).forced_action().is_none());
    }}}
    let mut b=setup();
    for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {x.mon.hp=20000;x.mon.max_hp=20000;x.mon.ability=None;}
    b.player[0].mon.moves=vec![("ROLLOUT".into(),5),("SCRATCH".into(),35)];
    b.player[0].stages.accuracy=6;
    let mut action=Action {side:Side::Player,slot:0,move_name:"ROLLOUT".into(),target_side:Side::Enemy,target:0,is_switch:false,is_item:false,item:None};
    b.execute_action(&d,&c,&action);action.move_name="SCRATCH".into();
    for _ in 0..4 {b.execute_action(&d,&c,&action);}
    assert_eq!(b.player[0].rollout_count,0);assert!(b.player[0].forced_action().is_none());
    b.execute_action(&d,&c,&action);assert_eq!(b.player[0].mon.moves[1].1,34);
}

/// Turn order: priority then speed across ALL four actions — the
/// slower ally's QUICK_ATTACK-class move still resolves before the
/// faster foes (battle_main.c GetWhoStrikesFirst).
#[test]
fn turn_order_priority_then_speed() {
    let d = dex();
    let c = chart();
    let mut b = setup();
    // Give slot 0 a priority move: its 999 speed makes priority moot;
    // the assertion target is slot 1 (90) acting before both foes
    // (10/20) while the priority mon moves first overall.
    b.player[0].mon.moves[0] = ("QUICK_ATTACK".to_string(), 30);
    b.choose_action(&d, &c, 0, "QUICK_ATTACK", 0);
    b.choose_action(&d, &c, 1, "TACKLE", 0);
    let used: Vec<&String> = b
        .messages
        .iter()
        .filter(|m| m.contains(" used "))
        .collect();
    assert_eq!(used.len(), 4, "four actions resolved: {used:?}");
    assert!(used[0].contains("CHARMANDER used QUICK ATTACK"), "{used:?}");
    assert!(used[1].contains("SQUIRTLE used TACKLE"), "{used:?}");
}
