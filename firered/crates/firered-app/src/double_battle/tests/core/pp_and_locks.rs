//! Pp and locks regression tests.

use super::*;

#[test]
fn live_lesson_defers_remaining_doubles_actions_pp_rng_and_residuals() {
    for forgotten_slot in [1,2] {
    let d=dex();let c=chart();let growth=firered_data::Growth::load();
    let mut lead=Mon::new(&d,"SNORLAX",50,&["TACKLE"]);lead.speed=500;lead.attack=500;
    let mut learner=Mon::new(&d,"CHARMANDER",18,&["DIVE","GROWL","EMBER","METAL_CLAW"]);
    learner.exp=growth.exp_for_level("CHARMANDER",19)-1;learner.speed=400;learner.moves[2].1=7;
    learner.max_hp=500;learner.hp=500;
    let mut foes=vec![Mon::new(&d,"RATTATA",5,&["TACKLE"]),Mon::new(&d,"SNORLAX",30,&["TACKLE"])];
    foes[0].hp=1;foes[0].speed=1;foes[1].hp=1000;foes[1].max_hp=1000;foes[1].speed=1;
    let mut b=DoubleBattle::new_trainer(&d,&[lead,learner],"TEST","TEST",1,foes,42);
    b.messages.clear();b.phase=DPhase::Choose {slot:0};b.reflect[0]=2;
    b.choose_action_at(&d,&c,0,"TACKLE",Side::Enemy,0);
    b.choose_action_at(&d,&c,1,"EMBER",Side::Enemy,1);
    assert!(b.pending_turn.is_some());assert!(b.outcome.is_none());
    assert_eq!(b.enemy[1].mon.hp,1000,"later target has not been hit");
    assert_eq!(b.player[1].mon.moves[2].1,7,"later action has not spent PP");
    assert_eq!(b.reflect[0],2);assert_eq!(b.turn,0);
    let order=b.last_order;let calls=b.rng.calls();
    let mut input=InputState::default();
    for _ in 0..100 {
        if b.move_learn.is_some() {break;}
        input.begin_frame();input.press(GbButton::A);b.update_ui(&d,&c,&input);input.release(GbButton::A);
    }
    assert_eq!(b.move_learn,Some((1,"SMOKESCREEN".into())));
    for _ in 0..120 {b.update_ui(&d,&c,&InputState::default());}
    assert_eq!(b.enemy[1].mon.hp,1000);assert_eq!(b.player[1].mon.moves[2].1,7);
    assert_eq!(b.rng.calls(),calls);assert_eq!(b.reflect[0],2);assert_eq!(b.last_order,order);
    b.player[1].choiced=Some("GROWL".into());
    assert!(b.finish_move_learning(Some(forgotten_slot),&d));
    assert_eq!(b.player[1].choiced.as_deref(),Some("GROWL"),"choice cleanup belongs to learned-page completion");
    for _ in 0..4000 {
        if b.phase!=DPhase::Resolve {break;}
        input.begin_frame();input.press(GbButton::A);b.update_ui(&d,&c,&input);input.release(GbButton::A);
    }
    assert_eq!(b.phase,DPhase::Choose {slot:0});assert!(b.pending_turn.is_none());
    if forgotten_slot==1 {assert!(b.enemy[1].mon.hp<1000);} else {assert_eq!(b.enemy[1].mon.hp,1000,"replacement SMOKESCREEN does not deal EMBER damage");}
    assert_eq!(b.player[1].last_move.as_deref(),Some(if forgotten_slot==1 {"EMBER"} else {"SMOKESCREEN"}));
    assert_eq!(b.player[1].mon.moves[2].1,if forgotten_slot==1 {6} else {19});
    assert!(b.rng.calls()>calls);assert_eq!(b.turn,1);assert_eq!(b.reflect[0],1);
    assert_eq!(b.last_order,order);assert_eq!(b.player[1].choiced,if forgotten_slot==1 {None} else {Some("GROWL".into())});
    assert_eq!(b.player_party[1].moves[forgotten_slot].0,"SMOKESCREEN");
    }
}

#[test]
fn double_fake_out_late_use_fails_after_pp_without_hit_draws() {
    let d=dex();let c=chart();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for pressure in [false,true] {
        let mut b=setup();b.messages.clear();
        for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {x.mon.ability=None;x.status=StatusCondition::None;}
        let actor=b.battler_mut(side,slot);actor.first_turn=0;actor.mon.moves=vec![("FAKE_OUT".into(),10)];
        if pressure {b.battler_mut(side.other(),slot).mon.ability=Some("PRESSURE".into());}
        let hp=b.battler(side.other(),slot).mon.hp;
        b.rng=EncounterRng::new(42);let expected=b.rng.clone();
        let action=Action {side,slot,move_name:"FAKE_OUT".into(),target_side:side.other(),target:slot,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);
        assert_eq!(b.battler(side,slot).mon.moves[0].1,if pressure {8} else {9});
        assert_eq!(b.battler(side.other(),slot).mon.hp,hp);assert!(!b.battler(side.other(),slot).flinched);
        assert_eq!(b.messages.last().map(String::as_str),Some("But it failed!"));
        assert!(b.messages.iter().any(|m|m.contains("used FAKE OUT!")));
        assert_eq!(b.rng.calls(),expected.calls());assert_eq!(b.rng.state(),expected.state());
    }}}
}

#[test]
fn semi_invulnerable_two_turn_action_keeps_move_target_and_spends_pp_once() {
    let d=dex();let c=chart();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for name in ["FLY","DIG","DIVE","BOUNCE"] {
        let mut b=setup();b.messages.clear();
        b.battler_mut(side,slot).mon.moves=vec![(name.into(),1),("SCRATCH".into(),5)];
        let target=b.battler_mut(side.other(),0);target.mon.type_ids=vec![d.type_id("TYPE_NORMAL").unwrap()];
        target.mon.hp=5000;target.mon.max_hp=5000;target.always_hit=2;target.sure_hit_by=Some((side,slot));
        let before=target.mon.hp;let partner_before=b.battler(side.other(),1).mon.hp;
        let mut action=Action {side,slot,move_name:name.into(),target_side:side.other(),target:0,is_switch:false,is_item:false,item:None};
        let calls=b.rng.calls();b.execute_action(&d,&c,&action);
        assert_eq!(b.rng.calls(),calls);assert_eq!(b.battler(side.other(),0).mon.hp,before);
        assert_eq!(b.battler(side,slot).semi_move(),Some(name));assert_eq!(b.battler(side,slot).mon.moves[0].1,0);
        action.move_name="SCRATCH".into();action.target=1;
        b.execute_action(&d,&c,&action);
        assert!(b.battler(side.other(),0).mon.hp<before);
        assert_eq!(b.battler(side.other(),1).mon.hp,partner_before);
        let actor=b.battler(side,slot);assert!(!actor.charging);assert!(actor.locked_action.is_none());
        assert_eq!(actor.mon.moves[0].1,0);assert_eq!(actor.mon.moves[1].1,5);
    }}}
}
