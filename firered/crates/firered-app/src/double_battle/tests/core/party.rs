//! Party regression tests.

use super::*;

#[test]
fn lock_on_switch_and_baton_follow_target_and_owner_native_rules() {
    let d=dex();
    for baton in [false,true] {
        let mut b=setup();b.player_party.push(Mon::new(&d,"PIDGEY",30,&["SPLASH"]));
        b.enemy[0].always_hit=1;b.enemy[0].sure_hit_by=Some((Side::Player,0));
        b.player[1].always_hit=1;b.player[1].sure_hit_by=Some((Side::Player,0));
        b.player[0].always_hit=1;b.player[0].sure_hit_by=Some((Side::Enemy,1));
        if baton {assert!(b.baton_pass_switch(Side::Player,0,&d));}
        else {b.force_switch(Side::Player,0,&d);}
        assert_eq!(b.player[0].mon.species,"PIDGEY");
        assert_eq!(b.enemy[0].always_hit,if baton {2} else {0});
        assert_eq!(b.player[1].always_hit,if baton {1} else {0});
        assert_eq!(b.player[0].always_hit,if baton {1} else {0});
        assert_eq!(b.player[0].sure_hit_by,if baton {Some((Side::Enemy,1))} else {None});
    }
    let mut b=setup();b.admit_test_enemy(Mon::new(&d,"PIDGEY",30,&["SPLASH"]));
    b.enemy[0].always_hit=2;b.enemy[0].sure_hit_by=Some((Side::Player,0));
    b.force_switch(Side::Enemy,0,&d);
    assert_eq!(b.enemy[0].mon.species,"PIDGEY");assert_eq!(b.enemy[0].always_hit,0);assert_eq!(b.enemy[0].sure_hit_by,None);
}

#[test]
fn baton_transfers_native_volatile_mask_before_entry_and_normal_switch_clears_it() {
    let d=dex();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for baton in [false,true] {
        let mut b=setup();
        let receiver=Mon::new(&d,"PIDGEY",30,&["SPLASH"]);
        if side==Side::Player {b.player_party.push(receiver);} else {b.admit_test_enemy(receiver);}
        let old=b.battler_mut(side,slot);
        old.stages.attack=3;old.stages.evasion=-2;
        old.confusion=3;old.focus_energy=true;old.sub_hp=37;old.trapped=true;
        old.cursed=true;old.seeded=true;old.seeded_by=Some((side.other(),1));
        old.perish=2;old.rooted=true;old.mud_sport=true;old.water_sport=true;
        old.nightmare=true;old.bound=3;old.charge=2;old.yawn=2;
        old.foresight=true;old.defense_curl=true;old.stockpile=3;
        old.choiced=Some("SPLASH".into());old.taunted=2;old.infatuated=true;
        if baton {assert!(b.baton_pass_switch(side,slot,&d));}
        else {b.force_switch(side,slot,&d);}
        let new=b.battler(side,slot);
        assert_eq!(new.mon.species,"PIDGEY");
        assert_eq!(new.stages.attack,if baton {3} else {0});
        assert_eq!(new.stages.evasion,if baton {-2} else {0});
        assert_eq!(new.confusion,if baton {3} else {0});
        assert_eq!(new.sub_hp,if baton {37} else {0});
        assert_eq!(new.perish,if baton {2} else {0});
        for flag in [new.focus_energy,new.trapped,new.cursed,new.seeded,new.rooted,new.mud_sport,new.water_sport] {
            assert_eq!(flag,baton);
        }
        assert_eq!(new.seeded_by,baton.then_some((side.other(),1)));
        assert!(!new.nightmare && !new.foresight && !new.defense_curl && !new.infatuated);
        assert_eq!((new.bound,new.charge,new.yawn,new.stockpile,new.taunted),(0,0,0,0,0));
        assert_eq!(new.choiced,None);
    }}}
}

#[test]
fn leech_seed_records_each_target_and_heals_the_receivers_replacement() {
    let d=dex();let c=chart();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {
        let mut b=setup();
        b.battler_mut(side,slot).mon.moves=vec![("LEECH_SEED".into(),10)];
        for target in 0..2 {
            let action=Action {side,slot,move_name:"LEECH_SEED".into(),target_side:side.other(),target,is_switch:false,is_item:false,item:None};
            let marked=b.battler_mut(side.other(),target);marked.always_hit=2;marked.sure_hit_by=Some((side,slot));
            b.execute_action(&d,&c,&action);
            assert!(b.battler(side.other(),target).seeded);
            assert_eq!(b.battler(side.other(),target).seeded_by,Some((side,slot)));
        }
        let receiver=Mon::new(&d,"PIDGEY",30,&["SPLASH"]);
        if side==Side::Player {b.player_party.push(receiver);} else {b.admit_test_enemy(receiver);}
        b.force_switch(side,slot,&d);
        b.battler_mut(side,slot).mon.hp=1;
        let max=b.battler(side,slot).mon.max_hp;let mut heal=0;
        for target in 0..2 {
            let before=b.battler(side.other(),target).mon.hp;
            let drain=(b.battler(side.other(),target).mon.max_hp/8).max(1);
            b.ent_leech_seed(side.other(),target);
            assert_eq!(b.battler(side.other(),target).mon.hp,before.saturating_sub(drain));
            heal+=drain.min(before);
        }
        assert_eq!(b.battler(side,slot).mon.hp,(1+heal).min(max));
    }}
}

#[test]
fn baton_receiver_fainting_on_spikes_does_not_pass_stages_to_next_replacement() {
    let d=dex();let c=chart();let mut b=setup();
    let mut receiver=Mon::new(&d,"RATTATA",30,&["SPLASH"]);receiver.hp=1;
    b.player_party.push(receiver);b.spikes[0]=1;
    b.player[0].mon.moves=vec![("BATON_PASS".into(),10)];
    b.player[0].stages.attack=4;b.player[0].focus_energy=true;
    let action=Action {side:Side::Player,slot:0,move_name:"BATON_PASS".into(),target_side:Side::Player,target:0,is_switch:false,is_item:false,item:None};
    b.execute_action(&d,&c,&action);
    assert_eq!(b.player_party[2].hp,0);
    assert_ne!(b.player[0].mon.species,"RATTATA");
    assert_eq!(b.player[0].stages.attack,0);assert!(!b.player[0].focus_energy);
    assert!(b.messages.iter().any(|m| m=="RATTATA fainted!"));
}

#[test]
fn departing_source_clears_only_its_links_and_baton_keeps_escape_prevention() {
    let d=dex();let c=chart();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {for exit in 0..3 {
        let mut b=setup();
        b.battler_mut(side,slot).mon.moves=vec![("MEAN_LOOK".into(),5),("ATTRACT".into(),5)];
        b.battler_mut(side,slot).mon.female=Some(false);
        b.battler_mut(side.other(),0).mon.female=Some(true);
        b.battler_mut(side.other(),0).mon.ability=None;
        let mut action=Action {side,slot,move_name:"MEAN_LOOK".into(),target_side:side.other(),target:0,is_switch:false,is_item:false,item:None};
        b.execute_action(&d,&c,&action);
        assert_eq!(b.battler(side.other(),0).trapped_by,Some((side,slot)));
        b.battler_mut(side,1-slot).mon.moves=vec![("MEAN_LOOK".into(),5)];
        let other=Action {slot:1-slot,..action.clone()};b.execute_action(&d,&c,&other);
        assert_eq!(b.battler(side.other(),0).trapped_by,Some((side,slot)),"already trapped target keeps original owner");
        action.move_name="ATTRACT".into();b.execute_action(&d,&c,&action);
        assert_eq!(b.battler(side.other(),0).infatuated_by,Some((side,slot)));
        let marked=b.battler_mut(side.other(),0);marked.bound=4;marked.bound_by=Some((side,slot));marked.wrap_move=Some("WRAP".into());
        let unrelated=b.battler_mut(side.other(),1);
        unrelated.trapped=true;unrelated.trapped_by=Some((side,1-slot));
        unrelated.bound=4;unrelated.bound_by=Some((side,1-slot));unrelated.wrap_move=Some("BIND".into());
        unrelated.infatuated=true;unrelated.infatuated_by=Some((side,1-slot));
        let receiver=Mon::new(&d,"PIDGEY",30,&["SPLASH"]);
        if side==Side::Player {b.player_party.push(receiver);} else {b.admit_test_enemy(receiver);}
        match exit {0=>b.force_switch(side,slot,&d),1=>assert!(b.baton_pass_switch(side,slot,&d)),_=>{b.battler_mut(side,slot).mon.hp=0;b.faint_pass(&d);}}
        let marked=b.battler(side.other(),0);
        assert_eq!(marked.trapped,exit==1);
        assert_eq!(marked.trapped_by,(exit==1).then_some((side,slot)));
        assert_eq!(marked.bound,0);assert_eq!(marked.bound_by,None);assert_eq!(marked.wrap_move,None);
        assert!(!marked.infatuated);assert_eq!(marked.infatuated_by,None);
        let unrelated=b.battler(side.other(),1);
        assert!(unrelated.trapped && unrelated.infatuated);assert_eq!(unrelated.bound,4);
    }}}
}

/// Faints pull bench replacements and the battle ends when a side is
/// exhausted; fainted foes are recorded for exp.
#[test]
fn bench_replacement_and_outcome() {
    let d = dex();
    let c = chart();
    let mut b = setup();
    b.admit_test_enemy_bench(vec![battler(&d, "NIDORAN_M", 24, &["TACKLE"], 10)]);
    // Both foes at 1 HP: one quake takes the pair out.
    b.enemy[0].mon.hp = 1;
    b.enemy[1].mon.hp = 1;
    b.choose_action(&d, &c, 0, "EARTHQUAKE", 0);
    b.choose_action(&d, &c, 1, "TAIL_WHIP", 0);
    assert_eq!(b.fainted_foes.len(), 2, "both foes recorded");
    finish_exp_interruption(&mut b);
    assert!(b.enemy[0].alive() || b.enemy[1].alive(), "bench stepped in");
    // Second quake: no bench left — the battle ends.
    b.phase = DPhase::Choose { slot: 0 };
    for e in b.enemy.iter_mut() {
        if e.alive() {
            e.mon.hp = 1;
        }
    }
    b.choose_action(&d, &c, 0, "EARTHQUAKE", 0);
    b.choose_action(&d, &c, 1, "TAIL_WHIP", 0);
    assert!(b.outcome.is_none(),"victory waits for EXP");
    finish_exp_interruption(&mut b);
    assert_eq!(b.outcome, Some(BattleOutcome::Won), "no bench, no fight");
    assert_eq!(b.phase, DPhase::Resolve, "pages still playing out");
}
