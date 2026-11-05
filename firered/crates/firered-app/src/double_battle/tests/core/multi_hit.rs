//! Multi hit regression tests.

use super::*;

#[test]
fn twineedle_continuation_stops_on_faint_and_keeps_one_accuracy_check() {
    let d=dex();let c=chart();
    let action=Action{side:Side::Player,slot:0,move_name:"TWINEEDLE".into(),target:0,target_side:Side::Enemy,is_switch:false,is_item:false,item:None};
    let mut mv=d.move_("TWINEEDLE").unwrap().clone();mv.accuracy=50;
    let mut hits=0;let mut misses=0;
    for seed in 0..40 {
        let mut b=ability_setup(&d,&c,seed);b.enemy[0].mon.hp=1000;b.enemy[0].mon.max_hp=1000;b.enemy[0].mon.ability=Some("SHIELD_DUST".into());
        b.animation_queue.clear();
        if b.strike(&d,&c,&action,Side::Enemy,0,&mv,false){hits+=1;assert_eq!(b.animation_queue.len(),2);}else{misses+=1;assert!(b.animation_queue.is_empty());assert_eq!(b.enemy[0].mon.hp,1000);}
    }
    assert!(hits>0&&misses>0);
    mv.accuracy=100;
    for endure in [false,true] {
        let mut b=ability_setup(&d,&c,42);b.enemy[0].mon.hp=1;b.enemy[0].mon.ability=Some("SHIELD_DUST".into());b.enemy[0].endured=endure;b.animation_queue.clear();
        assert!(b.strike(&d,&c,&action,Side::Enemy,0,&mv,false));
        assert_eq!(b.enemy[0].mon.hp,if endure{1}else{0});assert_eq!(b.animation_queue.len(),1);
        assert_eq!(b.messages.iter().filter(|m|m.contains("fainted!")).count(),if endure{0}else{1});
    }
}

#[test]
fn twineedle_repeats_full_hit_pipeline_for_custom_held_healing() {
    let c=chart();
    for consume in [false,true] {for substitute in [0,1,1000] {
        let run=|enabled:bool| {
            let mut d=dex();d.set_preview_held_items(&serde_json::json!({"STUDIO_STRIKE_BERRY":{"display":"STRIKE BERRY","consume":consume,"rules":[{"kind":"after_hit_heal","hp_at_most":100,"percent":1}]}}).to_string()).unwrap();
            let mut b=ability_setup(&d,&c,42);
            for v in b.player.iter_mut().chain(b.enemy.iter_mut()){v.mon.ability=Some("SHIELD_DUST".into());v.mon.max_hp=1000;v.mon.hp=400;}
            b.player[0].mon.moves=vec![("TWINEEDLE".into(),20)];b.player[1].mon.moves=vec![("TAIL_WHIP".into(),30)];
            b.enemy[0].sub_hp=substitute;if enabled{b.enemy[0].mon.held_item=Some("STUDIO_STRIKE_BERRY".into());}
            b.choose_action(&d,&c,0,"TWINEEDLE",0);b.choose_action(&d,&c,1,"TAIL_WHIP",0);
            assert_eq!(b.player[0].mon.moves[0].1,19,"one PP for the whole move");
            let heals=b.messages.iter().filter(|m|m.contains("restored HP with STRIKE BERRY")).count();
            (b.enemy[0].mon.hp,heals,b.enemy[0].mon.held_item.is_some())
        };
        let base=run(false);let actual=run(true);let hits=if substitute==1000{0}else if consume||substitute==1{1}else{2};
        assert_eq!(actual.1,hits,"consume={consume}, substitute={substitute}");
        assert_eq!(actual.0,base.0+10*hits as u16);assert_eq!(actual.2,!consume||hits==0);
    }}
}
