//! Future attacks regression tests.

use super::*;

#[test]
fn future_attacks_land_on_third_turn_and_trigger_live_held_rule() {
    let mut d=dex();let c=chart();
    d.set_preview_held_items(r#"{"STUDIO_FUTURE_BERRY":{"display":"FUTURE BERRY","consume":true,"rules":[{"kind":"after_hit_heal","hp_at_most":100,"percent":25,"self_status":"burn"}]}}"#).unwrap();
    for name in ["FUTURE_SIGHT","DOOM_DESIRE"] {
        let run=|held:bool| {
            let mut b=ability_setup(&d,&c,42);
            for v in b.player.iter_mut().chain(b.enemy.iter_mut()){v.mon.ability=None;v.mon.max_hp=1000;v.mon.hp=400;v.mon.moves=vec![("GROWL".into(),40)];}
            b.player[0].mon.moves=vec![(name.into(),10),("GROWL".into(),40)];
            if held{b.enemy[0].mon.held_item=Some("STUDIO_FUTURE_BERRY".into());}
            for turn in 0..3 {
                if turn==2{b.enemy[0].status=StatusCondition::Burn;assert!(!matches!(b.enemy[0].mon.status,Some(StatusCondition::Burn)));}
                b.choose_action(&d,&c,0,if turn==0{name}else{"GROWL"},0);b.choose_action(&d,&c,1,"GROWL",0);
                if turn<2{assert_eq!(b.enemy[0].mon.hp,400);assert_eq!(b.future_shots[1].as_ref().unwrap().turns,2-turn);assert_eq!(b.studio_snapshot()["future_attacks"][0]["turns"],2-turn);}
                while !b.messages.is_empty(){b.page();}
            }
            assert!(b.future_shots[1].is_none());assert_eq!(b.player[0].mon.moves[0].1,9);
            (b.enemy[0].mon.hp,b.enemy[0].mon.held_item.is_some())
        };
        let base=run(false);let healed=run(true);assert!(base.0<400);assert_eq!(healed.0,base.0+250);assert!(!healed.1);
    }
}

#[test]
fn future_attacks_keep_target_slots_damage_and_substitute_isolation() {
    let d=dex();let c=chart();let mut b=ability_setup(&d,&c,42);
    for v in b.player.iter_mut().chain(b.enemy.iter_mut()){v.mon.hp=1000;v.mon.max_hp=1000;v.mon.ability=None;}
    b.player[0].mon.moves=vec![("FUTURE_SIGHT".into(),10)];b.player[1].mon.moves=vec![("DOOM_DESIRE".into(),10)];
    let action=Action{side:Side::Player,slot:0,move_name:"FUTURE_SIGHT".into(),target:0,target_side:Side::Enemy,is_switch:false,is_item:false,item:None};
    b.execute_action(&d,&c,&action);assert_eq!(b.enemy[0].mon.hp,1000);let stored=b.future_shots[1].as_ref().unwrap().damage;
    b.execute_action(&d,&c,&action);assert_eq!(b.future_shots[1].as_ref().unwrap().damage,stored);assert!(b.messages.iter().any(|m|m=="But it failed!"));
    b.execute_action(&d,&c,&Action{slot:1,target:1,move_name:"DOOM_DESIRE".into(),..action.clone()});assert!(b.future_shots[3].is_some());
    // A switched-in occupant owns this slot; its new defenses do not
    // recalculate damage already stored by the original attacker.
    b.enemy[0].mon=Mon::new(&d,"UMBREON",50,&["GROWL"]);b.enemy[0].mon.hp=1000;b.enemy[0].mon.max_hp=1000;b.enemy[0].mon.sp_def=u16::MAX;b.enemy[0].sub_hp=1000;
    b.player[0].mon.hp=0;b.enemy[0].protected=true;
    b.ent_future_attacks();b.ent_future_attacks();assert_eq!(b.enemy[0].sub_hp,1000);
    b.animation_queue.clear();b.ent_future_attacks();
    assert!(b.future_shots.iter().all(Option::is_none));assert_eq!(b.enemy[0].mon.hp,1000);assert!(b.enemy[0].sub_hp<1000);assert!(b.enemy[1].mon.hp<1000);assert_eq!(b.animation_queue.len(),2);
}
