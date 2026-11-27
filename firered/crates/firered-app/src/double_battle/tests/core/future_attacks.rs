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

#[test]
fn future_attacks_skip_bide_honor_endure_focus_band_and_replace_between_residual_passes() {
    let d = dex();
    let c = chart();

    // 1) Bide does not accumulate Future Sight / Doom Desire damage, and Substitute breakage queues General_SubstituteFade.
    let mut b = ability_setup(&d, &c, 42);
    for v in b.player.iter_mut().chain(b.enemy.iter_mut()) {
        v.mon.hp = 1000;
        v.mon.max_hp = 1000;
        v.mon.ability = None;
    }
    b.player[0].mon.moves = vec![("FUTURE_SIGHT".into(), 10)];
    b.player[1].mon.moves = vec![("DOOM_DESIRE".into(), 10)];
    let fs = Action {
        side: Side::Player, slot: 0, move_name: "FUTURE_SIGHT".into(),
        target: 0, target_side: Side::Enemy, is_switch: false, is_item: false, item: None,
    };
    b.execute_action(&d, &c, &fs);
    b.execute_action(&d, &c, &Action { slot: 1, target: 1, move_name: "DOOM_DESIRE".into(), ..fs.clone() });
    b.enemy[0].bide_phase = 1;
    b.enemy[0].bide_stored = 25;
    b.enemy[1].sub_hp = 1;
    b.ent_future_attacks();
    b.ent_future_attacks();
    b.animation_queue.clear();
    b.messages.clear();
    b.ent_future_attacks();
    assert_eq!(b.enemy[0].bide_stored, 25, "HITMARKER_IGNORE_BIDE leaves bide_stored untouched");
    assert_eq!(b.enemy[1].sub_hp, 0, "1-HP Substitute broke");
    assert!(b.messages.iter().any(|m| m.contains("SUBSTITUTE faded!")));
    assert_eq!(b.animation_queue.len(), 3, "2 landing anims + 1 General_SubstituteFade");

    // 2) Endure and Focus Band clamp lethal Future Sight damage to 1 HP.
    let mut b_endure = ability_setup(&d, &c, 7);
    for v in b_endure.player.iter_mut().chain(b_endure.enemy.iter_mut()) {
        v.mon.ability = None;
    }
    b_endure.player[0].mon.level = 80;
    b_endure.player[0].mon.sp_atk = 300;
    b_endure.player[0].mon.moves = vec![("FUTURE_SIGHT".into(), 10)];
    b_endure.enemy[0].mon.hp = 20;
    b_endure.enemy[0].mon.max_hp = 200;
    b_endure.enemy[0].endured = true;
    b_endure.execute_action(&d, &c, &fs);
    b_endure.ent_future_attacks();
    b_endure.ent_future_attacks();
    b_endure.messages.clear();
    b_endure.ent_future_attacks();
    assert_eq!(b_endure.enemy[0].mon.hp, 1, "Endure leaves target at 1 HP");
    assert!(b_endure.messages.iter().any(|m| m.contains("ENDURED\nthe hit!")));

    let seed = (0..500u32).find(|&s| {
        let mut t = ability_setup(&d, &c, s);
        for v in t.player.iter_mut().chain(t.enemy.iter_mut()) { v.mon.ability = None; }
        t.player[0].mon.level = 80;
        t.player[0].mon.sp_atk = 300;
        t.player[0].mon.moves = vec![("FUTURE_SIGHT".into(), 10)];
        t.enemy[0].mon.hp = 20;
        t.enemy[0].mon.max_hp = 200;
        t.enemy[0].mon.held_item = Some("FOCUS_BAND".into());
        t.execute_action(&d, &c, &fs);
        t.ent_future_attacks();
        t.ent_future_attacks();
        t.ent_future_attacks();
        t.enemy[0].mon.hp == 1
    }).expect("seed triggering 10% Focus Band on Future Sight");
    let mut b_band = ability_setup(&d, &c, seed);
    for v in b_band.player.iter_mut().chain(b_band.enemy.iter_mut()) { v.mon.ability = None; }
    b_band.player[0].mon.level = 80;
    b_band.player[0].mon.sp_atk = 300;
    b_band.player[0].mon.moves = vec![("FUTURE_SIGHT".into(), 10)];
    b_band.enemy[0].mon.hp = 20;
    b_band.enemy[0].mon.max_hp = 200;
    b_band.enemy[0].mon.held_item = Some("FOCUS_BAND".into());
    b_band.execute_action(&d, &c, &fs);
    b_band.ent_future_attacks();
    b_band.ent_future_attacks();
    b_band.messages.clear();
    b_band.ent_future_attacks();
    assert_eq!(b_band.enemy[0].mon.hp, 1);
    assert!(b_band.messages.iter().any(|m| m.contains("hung on\nusing its FOCUS BAND!")));

    // 3) Residual poison KO replaces BEFORE Future Sight fires, and Perish Song KO replaces at ReplaceAfterPerish.
    let mut b_order = ability_setup(&d, &c, 42);
    for v in b_order.player.iter_mut().chain(b_order.enemy.iter_mut()) {
        v.mon.hp = 500;
        v.mon.max_hp = 500;
        v.mon.ability = None;
    }
    let mut reserve = Mon::new(&d, "SNORLAX", 50, &["GROWL"]);
    reserve.hp = 500;
    reserve.max_hp = 500;
    b_order.enemy_bench.push(reserve);
    b_order.enemy_bench_slots.push(2);
    let mut p_reserve = Mon::new(&d, "LAPRAS", 50, &["GROWL"]);
    p_reserve.hp = 500;
    p_reserve.max_hp = 500;
    b_order.player_party.push(p_reserve);
    b_order.player[0].mon.moves = vec![("FUTURE_SIGHT".into(), 10)];
    b_order.player[0].stages.accuracy = 6;
    b_order.execute_action(&d, &c, &fs);
    b_order.ent_future_attacks();
    b_order.ent_future_attacks();
    // Poison will KO enemy[0] during Phase::Battlers, so SNORLAX switches in at ReplaceAfterBattlers and takes Future Sight!
    b_order.enemy[0].mon.hp = 1;
    b_order.enemy[0].status = StatusCondition::Poison;
    // Perish count 1 on enemy[1] will KO enemy[1] at Phase::Perish -> ReplaceAfterPerish!
    let mut reserve2 = Mon::new(&d, "CHANSEY", 50, &["GROWL"]);
    reserve2.hp = 500;
    reserve2.max_hp = 500;
    b_order.enemy_bench.push(reserve2);
    b_order.enemy_bench_slots.push(3);
    b_order.enemy[1].perish = 1;
    b_order.messages.clear();
    assert!(b_order.residual(&d));
    assert_eq!(b_order.enemy[0].mon.species, "SNORLAX", "poison KO replaced before Future Sight");
    assert!(b_order.enemy[0].mon.hp < 500, "replacement SNORLAX absorbed the stored Future Sight");
    assert_eq!(b_order.enemy[1].mon.species, "CHANSEY", "Perish Song KO replaced at ReplaceAfterPerish");
}
