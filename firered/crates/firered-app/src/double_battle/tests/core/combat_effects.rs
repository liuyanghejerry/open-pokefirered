//! Combat effects regression tests.

use super::*;

#[test]
fn lock_on_binds_only_the_marked_target_and_original_user() {
    let d=dex();let c=chart();
    for side in [Side::Player,Side::Enemy] {for owner in 0..2 {
        let target_side=if side==Side::Player {Side::Enemy} else {Side::Player};
        let mut b=setup();b.messages.clear();
        for mon in b.player.iter_mut().chain(b.enemy.iter_mut()) {mon.mon.ability=None;mon.mon.held_item=Some("CHARCOAL".into());}
        b.battler_mut(side,owner).mon.moves=vec![("LOCK_ON".into(),5),("TRICK".into(),10)];
        b.battler_mut(side,1-owner).mon.moves=vec![("TRICK".into(),10)];
        let mut action=Action {side,slot:owner,move_name:"LOCK_ON".into(),target_side,target:0,is_switch:false,is_item:false,item:None};
        let calls=b.rng.calls();b.execute_action(&d,&c,&action);
        assert_eq!(b.rng.calls(),calls+1,"LOCK ON itself checks accuracy");
        assert_eq!(b.battler(target_side,0).always_hit,2);assert_eq!(b.battler(target_side,0).sure_hit_by,Some((side,owner)));
        assert_eq!(b.battler(side,owner).always_hit,0);assert_eq!(b.battler(target_side,1).always_hit,0);
        action.move_name="TRICK".into();action.target=1;
        let calls=b.rng.calls();b.execute_action(&d,&c,&action);
        assert_eq!(b.rng.calls(),calls+1,"the other target does not inherit sure-hit");
        action.slot=1-owner;action.target=0;
        let calls=b.rng.calls();b.execute_action(&d,&c,&action);
        assert_eq!(b.rng.calls(),calls+1,"the partner is not the recorded user");
        action.slot=owner;
        for _ in 0..2 {
            let calls=b.rng.calls();b.execute_action(&d,&c,&action);
            assert_eq!(b.rng.calls(),calls);assert_eq!(b.battler(target_side,0).always_hit,2,"a strike does not spend the timer");
        }
        b.ent_lock_on(target_side,0);assert_eq!(b.battler(target_side,0).always_hit,1);
        b.ent_lock_on(target_side,0);assert_eq!(b.battler(target_side,0).sure_hit_by,None);
        let calls=b.rng.calls();b.execute_action(&d,&c,&action);assert_eq!(b.rng.calls(),calls+1);
    }}
}

#[test]
fn lock_on_failure_does_not_replace_an_existing_other_users_mark() {
    let d=dex();let c=chart();let mut saw_hit=false;let mut saw_miss=false;
    for seed in 0..16 {for guard in 0..3 {
        let mut b=setup();b.rng=EncounterRng::new(seed);b.messages.clear();
        b.player[0].mon.moves=vec![("MIND_READER".into(),5)];b.player[0].mon.ability=None;
        b.enemy[0].mon.ability=None;b.enemy[0].mon.held_item=None;
        b.enemy[0].always_hit=1;b.enemy[0].sure_hit_by=Some((Side::Player,1));
        b.enemy[0].sub_hp=if guard==1 {10} else {0};b.enemy[0].protected=guard==2;
        b.enemy[0].stages.evasion=6;
        let mut expected=b.rng.clone();let hit=expected.next(100)<33;
        let action=Action {side:Side::Player,slot:0,move_name:"MIND_READER".into(),target_side:Side::Enemy,target:0,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);
        let success=guard==0 && hit;
        assert_eq!(b.rng.calls(),u64::from(guard==0));assert_eq!(b.player[0].mon.moves[0].1,4);
        assert_eq!(b.enemy[0].always_hit,if success {2} else {1});
        assert_eq!(b.enemy[0].sure_hit_by,Some((Side::Player,if success {0} else {1})));
        if guard==0 {saw_hit|=hit;saw_miss|=!hit;}
    }}
    assert!(saw_hit && saw_miss);
}

#[test]
fn mean_look_family_uses_no_accuracy_roll_and_respects_protect_before_substitute() {
    let d=dex();let c=chart();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for target_side in [side,side.other()] {
    for name in ["MEAN_LOOK","SPIDER_WEB","BLOCK"] {for guard in 0..6 {
        let mut b=setup();b.messages.clear();
        let target=if target_side==side {1-slot} else {0};
        let actor=b.battler_mut(side,slot);
        actor.mon.moves=vec![(name.into(),5)];actor.mon.ability=Some("HUSTLE".into());actor.stages.accuracy=-6;
        let marked=b.battler_mut(target_side,target);
        marked.mon.ability=Some("SAND_VEIL".into());marked.mon.held_item=Some("BRIGHT_POWDER".into());marked.stages.evasion=6;
        marked.sub_hp=if guard==1 || guard==3 {20} else {0};marked.protected=matches!(guard,2|3|5);
        marked.trapped=guard>=4;marked.trapped_by=(guard>=4).then_some((side,1-slot));
        let action=Action {side,slot,move_name:name.into(),target_side,target,is_switch:false,is_item:false,item:None};
        let calls=b.rng.calls();b.execute_action(&d,&c,&action);
        assert_eq!(b.rng.calls(),calls,"NO_ACC_CALC never draws ordinary accuracy");
        let marked=b.battler(target_side,target);
        assert_eq!(marked.trapped,guard==0 || guard>=4);
        assert_eq!(marked.trapped_by,if guard==0 {Some((side,slot))} else if guard>=4 {Some((side,1-slot))} else {None});
        assert_eq!(b.battler(side,slot).mon.moves[0].1,4);
        if matches!(guard,2|3|5) {assert!(b.messages.iter().any(|m|m.ends_with("protected itself!")));}
        else if guard!=0 {assert!(b.messages.iter().any(|m|m=="But it failed!"));}
        else {assert!(b.messages.iter().any(|m|m.ends_with("can't\nescape now!")));}
    }}}}}
}

#[test]
fn bide_double_absent_source_falls_back_with_native_target_draws() {
    let d=dex();let c=chart();
    for lure in [false,true] {for seed in 0..16 {
        let mut b=setup();
        for x in b.player.iter_mut().chain(b.enemy.iter_mut()) {x.mon.ability=Some("BATTLE_ARMOR".into());}
        b.enemy[0].mon.type_ids=vec![d.type_id("TYPE_NORMAL").unwrap()];
        b.enemy[0].mon.hp=5000;b.enemy[0].mon.max_hp=5000;b.enemy[1].mon.hp=0;
        b.player[0].bide_phase=3;b.player[0].bide_stored=10;b.player[0].bide_source=Some((Side::Enemy,1));
        b.player[0].stages.accuracy=6;
        if lure {b.followme[1]=Some(0);}
        let action=Action {side:Side::Player,slot:0,move_name:"BIDE".into(),target_side:Side::Player,target:0,is_switch:false,is_item:false,item:None};
        b.rng=EncounterRng::new(seed);let mut expected=b.rng.clone();
        if !lure {loop {if expected.next(4)==1 {break;}}}
        expected.next(100);
        b.execute_action(&d,&c,&action);
        assert_eq!(b.enemy[0].mon.hp,4980);
        assert_eq!(b.rng.calls(),expected.calls());assert_eq!(b.rng.state(),expected.state());
    }}
}

#[test]
fn semi_invulnerable_target_evades_swift_but_exact_lock_and_native_exceptions_connect() {
    let d=dex();let c=chart();
    let make=|prepared:&str| {
        let mut b=setup();b.enemy[0].mon.moves=vec![(prepared.into(),5)];
        b.enemy[1].mon.hp=0; // isolate the marked target of spread SWIFT
        b.enemy[0].mon.hp=10000;b.enemy[0].mon.max_hp=10000;
        b.enemy[0].mon.type_ids=vec![d.type_id("TYPE_NORMAL").unwrap()];
        b.enemy[0].mon.ability=Some("BATTLE_ARMOR".into());b.player[1].mon.ability=None;
        let action=Action {side:Side::Enemy,slot:0,move_name:prepared.into(),target_side:Side::Player,target:0,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);b.messages.clear();b
    };
    for prepared in ["FLY","DIG","DIVE"] {
        let mut b=make(prepared);b.player[1].mon.moves=vec![("SWIFT".into(),5)];
        let action=Action {side:Side::Player,slot:1,move_name:"SWIFT".into(),target_side:Side::Enemy,target:0,is_switch:false,is_item:false,item:None};
        let calls=b.rng.calls();b.execute_action(&d,&c,&action);
        assert_eq!(b.rng.calls(),calls);assert_eq!(b.enemy[0].mon.hp,10000);
        b.enemy[0].always_hit=2;b.enemy[0].sure_hit_by=Some((Side::Player,0));
        b.execute_action(&d,&c,&action);assert_eq!(b.enemy[0].mon.hp,10000,"partner's lock cannot bypass semi-invulnerability");
        b.enemy[0].sure_hit_by=Some((Side::Player,1));b.execute_action(&d,&c,&action);
        assert!(b.enemy[0].mon.hp<10000);
    }
    for (prepared,name,mult) in [("FLY","GUST",2),("FLY","TWISTER",2),("FLY","THUNDER",1),("FLY","SKY_UPPERCUT",1),("DIG","EARTHQUAKE",2),("DIVE","SURF",2),("DIVE","WHIRLPOOL",2)] {
        let mut airborne=make(prepared);let mut grounded=make(prepared);grounded.cancel_multi_turn(Side::Enemy,0);
        airborne.player[1].stages.accuracy=6;grounded.player[1].stages.accuracy=6;
        airborne.rng=EncounterRng::new(5);grounded.rng=EncounterRng::new(5);
        let action=Action {side:Side::Player,slot:1,move_name:name.into(),target_side:Side::Enemy,target:0,is_switch:false,is_item:false,item:None};
        assert!(airborne.strike(&d,&c,&action,Side::Enemy,0,d.move_(name).unwrap(),false));
        assert!(grounded.strike(&d,&c,&action,Side::Enemy,0,d.move_(name).unwrap(),false));
        let boosted=10000-airborne.enemy[0].mon.hp;let plain=10000-grounded.enemy[0].mon.hp;
        assert!((boosted as i32-plain as i32*mult).abs()<=1,"{prepared}/{name}: {boosted}/{plain}");
        assert_eq!(airborne.rng.calls(),grounded.rng.calls());
    }
}

#[test]
fn trick_double_substitute_protect_lock_and_tower_preserve_rng_order() {
    let d=dex();let c=chart();let mut saw_hit=false;let mut saw_miss=false;
    for seed in 0..32 {for target_side in [Side::Player,Side::Enemy] {
        for guard in 0..4 {for allowed in [true,false] {
            let mut b=setup();b.rng=EncounterRng::new(seed);b.messages.clear();b.trick_allowed=allowed;
            b.player[0].mon.moves=vec![("TRICK".into(),10)];b.player[0].mon.held_item=Some("CHARCOAL".into());
            b.player[0].mon.ability=None;b.player[0].always_hit=0;
            let target=b.battler_mut(target_side,1);target.mon.held_item=Some("SILK_SCARF".into());
            target.mon.ability=None;target.stages.evasion=6;
            target.sub_hp=if guard==1 {10} else {0};target.protected=guard==2;
            target.always_hit=if guard==3 {2} else {0};target.sure_hit_by=(guard==3).then_some((Side::Player,0));
            let mut predicted=b.rng.clone();let hit=predicted.next(100)<33;
            let action=Action {side:Side::Player,slot:0,move_name:"TRICK".into(),target_side,target:1,is_switch:false,is_item:false,item:None};
            b.execute_action(&d,&c,&action);
            let rolled=guard==0;assert_eq!(b.rng.calls(),u64::from(rolled));
            let success=allowed && (guard==3 || (rolled && hit));
            assert_eq!(b.player[0].mon.moves[0].1,9);
            assert_eq!(b.player[0].mon.held_item.as_deref(),Some(if success {"SILK_SCARF"} else {"CHARCOAL"}));
            assert_eq!(b.battler(target_side,1).mon.held_item.as_deref(),Some(if success {"CHARCOAL"} else {"SILK_SCARF"}));
            assert_eq!(b.messages.iter().any(|text|text.ends_with("attack missed!")),rolled && !hit);
            assert_eq!(b.messages.iter().any(|text|text.ends_with("protected itself!")),guard==2);
            if rolled {saw_hit|=hit;saw_miss|=!hit;}
        }}
    }}
    assert!(saw_hit && saw_miss);
}

#[test]
fn trick_items_and_target_only_sticky_hold_protect_double_slots() {
    let d=dex();let c=chart();
    for target_side in [Side::Enemy,Side::Player] {for slot in 0..2 {
    for (mine,theirs,actor_sticky,target_sticky,success,ability_page) in [
        (Some("CHARCOAL"),Some("SILK_SCARF"),true,false,true,false),
        (None,Some("SILK_SCARF"),false,false,true,false),
        (Some("CHARCOAL"),None,false,false,true,false),
        (None,None,false,true,false,false),
        (Some("CHARCOAL"),Some("SILK_SCARF"),false,true,false,true),
        (Some("ORANGE_MAIL"),Some("SILK_SCARF"),false,true,false,false),
        (Some("CHARCOAL"),Some("RETRO_MAIL"),false,true,false,false),
        (Some("ENIGMA_BERRY"),Some("SILK_SCARF"),false,false,false,false),
        (Some("CHARCOAL"),Some("ENIGMA_BERRY"),false,false,false,false),
    ] {
        let target=1-slot;let mut b=setup();b.messages.clear();
        b.player[slot].mon.moves=vec![("TRICK".into(),10)];
        b.player[slot].mon.held_item=mine.map(str::to_string);
        b.battler_mut(target_side,target).mon.held_item=theirs.map(str::to_string);
        b.player[slot].mon.ability=if actor_sticky {Some("STICKY_HOLD".into())} else {None};
        b.battler_mut(target_side,target).mon.ability=if target_sticky {Some("STICKY_HOLD".into())} else {None};
        let action=Action {side:Side::Player,slot,move_name:"TRICK".into(),target_side,target,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);
        assert_eq!(b.player[slot].mon.moves[0].1,9);
        assert_eq!(b.player[slot].mon.held_item.as_deref(),if success {theirs} else {mine});
        assert_eq!(b.battler(target_side,target).mon.held_item.as_deref(),if success {mine} else {theirs});
        assert_eq!(b.messages.iter().any(|text|text.contains("STICKY HOLD\nmade TRICK ineffective!")),ability_page);
        assert_eq!(b.messages.iter().any(|text|text=="But it failed!"),!success && !ability_page);
    }}}
}

#[test]
fn protect_family_resets_after_an_intervening_move() {
    let d = dex(); let c = chart();
    for position in 0..4 {
        let (side, slot) = battler_at(position);
        for seed in 0..16 {
            let mut b = setup(); b.messages.clear();
            b.rng = EncounterRng::new(seed);
            b.battler_mut(side, slot).protect_uses = 3;
            b.battler_mut(side, slot).last_move = Some("PROTECT".into());
            let mut action = Action { side, slot, move_name: "SPLASH".into(),
                target: 0, target_side: side.other(), is_switch: false, is_item: false, item: None };
            b.execute_action(&d, &c, &action);
            assert_eq!(b.battler(side, slot).last_move.as_deref(), Some("SPLASH"));
            action.move_name = "PROTECT".into();
            b.execute_action(&d, &c, &action);
            assert!(b.battler(side, slot).protected, "fresh streak must succeed: {position}/{seed}");
            assert_eq!(b.battler(side, slot).protect_uses, 1);
        }
    }
}

#[test]
fn stat_drop_accuracy_and_playback_do_not_repeat_effects() {
    let d=dex();let c=chart();let mut misses=0;let mut hits=0;
    for seed in 0..32 {
        let mut b=setup();b.messages.clear();b.phase=DPhase::Resolve;b.rng=EncounterRng::new(seed);
        b.player[0].stages.accuracy=-6;b.enemy[0].stages.evasion=6;
        let action=Action{side:Side::Player,slot:0,move_name:"SAND_ATTACK".into(),target:0,target_side:Side::Enemy,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);
        if b.enemy[0].stages.accuracy==0 {misses+=1;assert!(b.animation_queue.is_empty());}
        else {hits+=1;assert_eq!(b.enemy[0].stages.accuracy,-1);assert_eq!(b.animation_queue.len(),1);}
    }
    assert!(misses>0 && hits>0);
    let mut b=setup();b.messages.clear();b.phase=DPhase::Resolve;
    b.player[0].mon.moves=vec![("GROWL".into(),20)];
    let action=Action{side:Side::Player,slot:0,move_name:"GROWL".into(),target:0,target_side:Side::Enemy,is_switch:false,is_item:false,item:None};
    b.execute_action(&d,&c,&action);
    assert_eq!(b.animation_queue.iter().map(|a|a.positions).collect::<Vec<_>>(),vec![[0,1],[0,3]]);
    let mut saw=false;
    for _ in 0..3000 {
        if b.tick_move_animation() {saw|=b.active_animation.is_some();}
        else if b.animation_queue.is_empty() {break;}
        else {b.page();}
    }
    assert!(saw && b.active_animation.is_none() && b.animation_queue.is_empty());
    assert_eq!(b.enemy[0].stages.attack,-1);assert_eq!(b.enemy[1].stages.attack,-1);
    assert_eq!(b.player[0].mon.moves[0].1,19);
}
