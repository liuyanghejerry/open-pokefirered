//! Combat effects regression tests.

use super::*;

#[test]
fn double_focus_setups_follow_native_ids_and_pre_action_guards() {
    let d=Pokedex::load();let mut b=fixture();
    for id in 0..4 {
        let (side,slot)=battler_at(id);let species=["SNORLAX","PIDGEY","SQUIRTLE","CHARMANDER"][id];
        *b.battler_mut(side,slot)=DoubleBattler::new(mon(&d,species,"FOCUS_PUNCH",50));
        b.battler_mut(side,slot).mon.ability=None;
    }
    let actions:[Action;4]=[3,2,1,0].map(|id|{let (side,slot)=battler_at(id);let mut a=assist_action(side);a.slot=slot;a.move_name="FOCUS_PUNCH".into();a});
    let rng=b.rng.clone();b.messages.clear();b.focus_events.clear();b.focus_punch_setups(&d,&actions);
    let expected:Vec<_>=(0..4).map(|id|{let (side,slot)=battler_at(id);format!("{} is tightening\nits focus!",b.prefixed_battler_name(side,slot))}).collect();
    assert_eq!(b.messages,expected);assert_eq!(b.rng.state(),rng.state());assert_eq!(b.rng.calls(),rng.calls());
    for id in 0..4 {for gate in 0..8 {
        let (side,slot)=battler_at(id);let actor=b.battler_mut(side,slot);actor.status=match gate {0=>StatusCondition::Sleep(3),3=>StatusCondition::Freeze,4=>StatusCondition::Paralysis,_=>StatusCondition::None};
        actor.truant_slack=gate==1;actor.mon.moves[0].1=if gate==2 {0} else {5};
        let mut a=assist_action(side);a.slot=slot;a.move_name=if gate==5 {"STRUGGLE"} else {"FOCUS_PUNCH"}.into();a.is_switch=gate==6;a.is_item=gate==7;
        let mut all=actions.clone();for other in &mut all {other.move_name="SPLASH".into();}*all.iter_mut().find(|v|v.side==side && v.slot==slot).unwrap()=a;
        b.messages.clear();b.focus_events.clear();b.focus_punch_setups(&d,&all);assert_eq!(b.messages.len(),usize::from(matches!(gate,3|4)));
    }}
}

#[test]
fn double_focus_setups_are_queued_before_all_actions_in_resolved_turn() {
    let d=Pokedex::load();let c=TypeChart::load();let mut b=fixture();b.admit_test_enemy_bench(Vec::new());
    for id in 0..4 {
        let (side,slot)=battler_at(id);let species=["SNORLAX","PIDGEY","SQUIRTLE","CHARMANDER"][id];
        let actor=b.battler_mut(side,slot);*actor=DoubleBattler::new(mon(&d,species,"FOCUS_PUNCH",(id+1) as u16*100));actor.mon.hp=4000;actor.mon.max_hp=4000;actor.mon.ability=None;actor.stages.accuracy=6;
    }
    for slot in 0..2 {let mut a=assist_action(Side::Player);a.slot=slot;a.move_name="FOCUS_PUNCH".into();b.pending[slot]=Some(a);}
    let expected:Vec<_>=(0..4).map(|id|{let (side,slot)=battler_at(id);format!("{} is tightening\nits focus!",b.prefixed_battler_name(side,slot))}).collect();
    b.messages.clear();b.resolve_turn(&d,&c);assert_eq!(&b.messages[..4],&expected);
    assert_eq!(b.messages.len(), 4);
    assert!(b.pending_turn.is_some());
    b.phase = DPhase::Resolve;
    for _ in 0..4 { b.page(); }
    assert!(b.messages.iter().any(|t|t.contains("used FOCUS PUNCH")));
}

#[test]
fn double_user_hp_survival_adjustment_and_dream_eater_substitute_gate() {
    let d=Pokedex::load();let c=TypeChart::load();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {
        for name in ["DOUBLE_EDGE","ABSORB","DREAM_EATER"] {for hp in [1,4] {for ooze in [true,false] {
            let mut b=fixture();let target=(side.other(),slot^1);
            let actor=b.battler_mut(side,slot);*actor=DoubleBattler::new(mon(&d,"SNORLAX",name,50));actor.mon.hp=100;actor.mon.max_hp=160;actor.mon.ability=None;actor.stages.accuracy=6;
            let t=b.battler_mut(target.0,target.1);*t=DoubleBattler::new(mon(&d,"SNORLAX","SPLASH",50));t.mon.hp=hp;t.endured=true;t.mon.ability=ooze.then(||"LIQUID_OOZE".into());
            if name=="DREAM_EATER" {t.status=StatusCondition::Sleep(3);}
            let mut a=assist_action(side);a.slot=slot;a.move_name=name.into();a.target=target.1;
            b.execute_action(&d,&c,&a);
            assert_eq!(b.battler(target.0,target.1).mon.hp,1);
            assert_eq!(b.battler(side,slot).mon.hp,if name=="DOUBLE_EDGE" || name=="ABSORB" && ooze {99} else {101});
        }}}
        for asleep in [true,false] {
            let mut b=fixture();let target=(side.other(),slot^1);
            let actor=b.battler_mut(side,slot);*actor=DoubleBattler::new(mon(&d,"SNORLAX","DREAM_EATER",50));actor.mon.hp=100;actor.mon.ability=None;
            let t=b.battler_mut(target.0,target.1);t.mon.ability=None;t.mon.hp=100;t.sub_hp=1;
            t.status=if asleep {StatusCondition::Sleep(3)} else {StatusCondition::None};
            let mut a=assist_action(side);a.slot=slot;a.move_name="DREAM_EATER".into();a.target=target.1;let rng=b.rng.clone();
            b.execute_action(&d,&c,&a);
            assert_eq!(b.battler(side,slot).mon.hp,100);assert_eq!(b.battler(target.0,target.1).mon.hp,100);assert_eq!(b.battler(target.0,target.1).sub_hp,1);
            assert_eq!(b.battler(side,slot).persistent_moves()[0].1,39);
            assert_eq!(b.rng.calls(),rng.calls());assert_eq!(b.rng.state(),rng.state());
        }
    }}
}

#[test]
fn double_focus_punch_body_hits_interrupt_but_substitutes_do_not() {
    let d=Pokedex::load();let c=TypeChart::load();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for incoming in ["SCRATCH","WATER_GUN"] {for sub in [0,1,5000] {for ally in [true,false] {
        let mut b=fixture();
        for ts in [Side::Player,Side::Enemy] {for i in 0..2 {
            let m=if ts==side && i==slot {"FOCUS_PUNCH"} else {incoming};
            let t=b.battler_mut(ts,i);*t=DoubleBattler::new(mon(&d,"SNORLAX",m,50));
            t.mon.hp=20000;t.mon.max_hp=20000;t.mon.ability=None;t.stages.accuracy=6;
        }}
        b.battler_mut(side,slot).sub_hp=sub;
        let source=if ally {(side,slot^1)} else {(side.other(),slot^1)};
        let mut hit=assist_action(source.0);hit.slot=source.1;hit.move_name=incoming.into();hit.target_side=side;hit.target=slot;
        b.execute_action(&d,&c,&hit);
        assert_eq!(b.battler(side,slot).took_phys+b.battler(side,slot).took_spec>0,sub==0);
        b.messages.clear();let rng=b.rng.clone();
        let mut a=assist_action(side);a.slot=slot;a.move_name="FOCUS_PUNCH".into();a.target=0;
        b.enemy[0].mon.ability=if side==Side::Player {Some("PRESSURE".into())} else {None};
        b.player[0].mon.ability=if side==Side::Enemy {Some("PRESSURE".into())} else {None};
        let hp=b.battler(side.other(),0).mon.hp;
        let printed=b.battler(side,slot).last_printed_move.clone();
        b.execute_action(&d,&c,&a);
        assert_eq!(b.messages.iter().any(|t|t.contains("lost its\nfocus")),sub==0);
        assert_eq!(b.messages.iter().any(|t|t.contains(&format!("used {}!",crate::battle::move_label("FOCUS_PUNCH")))),sub!=0);
        assert_eq!(b.battler(side,slot).persistent_moves()[0].1,38);
        if sub==0 {
            assert_eq!(b.battler(side.other(),0).mon.hp,hp);
            assert_eq!(b.battler(side,slot).last_printed_move,printed);
            assert_eq!(b.rng.calls(),rng.calls());assert_eq!(b.rng.state(),rng.state());
        } else {assert!(b.battler(side.other(),0).mon.hp<hp);}
    }}}}}
}
