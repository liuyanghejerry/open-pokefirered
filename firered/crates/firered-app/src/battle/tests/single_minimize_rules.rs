use super::*;
fn board(d:&Pokedex, seed:u32)->Battle {
    let mut b=Battle::new(d,vec![Mon::new(d,"RATTATA",100,&["MINIMIZE","STOMP","SPLASH"])],"RATTATA",100,seed);
    b.enemy.moves=vec![("SPLASH".into(),40)];
    for m in [&mut b.player,&mut b.enemy] {m.hp=30000;m.max_hp=30000;m.attack=100;m.defense=100;m.ability=Some("SHELL_ARMOR".into());m.held_item=None;}
    b.player.speed=999;b.enemy.speed=1;b.obedience.exempt=true;b
}
#[test]
fn single_minimize_self_target_cap_haze_switch_and_faint_follow_native_flags() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [true,false] {for cap in [false,true] {
        let mut b=board(&d,23);b.enemy.moves=vec![(if player {"SPLASH"}else{"MINIMIZE"}.into(),40)];
        if player {b.player_stages.evasion=if cap {6}else{0};b.enemy_stages.evasion=-2;}
        else {b.enemy_stages.evasion=if cap {6}else{0};b.player_stages.evasion=-2;}
        b.plan_turn(&d,&c,if player {"MINIMIZE"}else{"SPLASH"});
        assert_eq!((b.player_minimized,b.enemy_minimized),(player,!player));
        assert_eq!(if player {b.player_stages.evasion}else{b.enemy_stages.evasion},if cap {6}else{1});
        assert_eq!(if player {b.enemy_stages.evasion}else{b.player_stages.evasion},-2);
        b.player.moves=vec![("HAZE".into(),30)];b.enemy.moves=vec![("SPLASH".into(),40)];b.plan_turn(&d,&c,"HAZE");
        assert_eq!((b.player_stages.evasion,b.enemy_stages.evasion),(0,0));
        assert_eq!((b.player_minimized,b.enemy_minimized),(player,!player));
        for baton in [true,false] {if player {b.player_minimized=true;}else{b.enemy_minimized=true;}b.switch_in_clear(player,baton);assert!(!if player {b.player_minimized}else{b.enemy_minimized});}
        b.player_minimized=true;b.enemy_minimized=true;if player {b.player.hp=0;}else{b.enemy.hp=0;}
        b.faint_tail(&d,!player,false,false,&mut Vec::new());
        assert!(!if player {b.player_minimized}else{b.enemy_minimized});
    }}
}
#[test]
fn single_minimize_self_stat_family_targets_user_and_stomp_keeps_accuracy_gates() {
    let d=Pokedex::load();let c=TypeChart::load();
    for name in ["SWORDS_DANCE","DEFENSE_CURL","DOUBLE_TEAM","AGILITY","AMNESIA","HARDEN","GROWTH","MEDITATE","SCREECH"] {
        let mut b=board(&d,19);b.player.moves=vec![(name.into(),40)];
        let MoveEffect::StatStage {stat,stages}=move_effect(d.move_(name).unwrap()) else {panic!("stat move {name}")};
        b.plan_turn(&d,&c,name);
        if stages>0 {assert_eq!(stage_of(&b.player_stages,stat),stages);assert_eq!(stage_of(&b.enemy_stages,stat),0);}
        else {assert_eq!(stage_of(&b.player_stages,stat),0);assert_eq!(stage_of(&b.enemy_stages,stat),stages);}
    }
    let mut misses=0;
    for seed in 0..32 {
        let mut b=board(&d,seed);b.player.moves=vec![("STOMP".into(),20)];b.player_stages.accuracy=-6;b.enemy_stages.evasion=6;b.enemy_minimized=true;
        let steps=b.plan_turn(&d,&c,"STOMP");
        if steps.iter().any(|s|matches!(s,Step::Attack {attacker_is_player:true,missed:true,..})) {misses+=1;assert_eq!(b.enemy.hp,30000);}
    }
    assert!(misses>0,"Minimize never makes Stomp bypass accuracy");
    let mut b=board(&d,23);b.player.moves=vec![("STOMP".into(),20)];b.enemy_minimized=true;b.enemy_sub=10000;b.plan_turn(&d,&c,"STOMP");assert_eq!(b.enemy.hp,30000);assert!(b.enemy_sub<10000);
    let mut b=board(&d,23);b.player.moves=vec![("STOMP".into(),20)];b.enemy.moves=vec![("PROTECT".into(),10)];b.enemy_minimized=true;b.plan_turn(&d,&c,"STOMP");assert_eq!(b.enemy.hp,30000);
}

#[test]
fn single_minimize_real_disobedient_selection_sets_native_obeys_flag_and_normal_action_keeps_it() {
    let d=Pokedex::load();let c=TypeChart::load();let mut found=false;
    for seed in 0..128 {
        let mut b=board(&d,seed);b.obedience.exempt=false;b.player.traded=true;
        b.player.moves=vec![("SPLASH".into(),40),("MINIMIZE".into(),10)];
        b.plan_turn(&d,&c,"SPLASH");
        if b.player_stages.evasion==1 {
            found=true;assert!(b.player_minimized,"return2 native OBEYS reaches Cmd_setminimize");assert_eq!(b.player.moves[1].1,9);
            b.obedience.exempt=true;b.plan_turn(&d,&c,"MINIMIZE");assert!(b.player_minimized);assert_eq!(b.player_stages.evasion,2);break;
        }
    }
    assert!(found,"actual IsMonDisobedient RandomMove path reached");
}
#[test]
fn single_minimize_stomp_damage_spread_and_rng_match_original_multiplier_both_sides() {
    let d=Pokedex::load();let c=TypeChart::load();
    for player in [true,false] {for name in ["STOMP","BODY_SLAM"] {for seed in 0..32 {
        let mut plain=board(&d,seed);plain.player.moves=vec![(if player {name}else{"SPLASH"}.into(),40)];plain.enemy.moves=vec![(if player {"SPLASH"}else{name}.into(),40)];
        plain.player_stages.accuracy=6;plain.enemy_stages.accuracy=6;
        let (atk,def)=if player {(&plain.player,&plain.enemy)}else{(&plain.enemy,&plain.player)};
        let base=calc_damage_ctx(&d,&c,atk,&StatStages::default(),StatusCondition::None,def,&StatStages::default(),d.move_(name).unwrap()).0 as u32;
        let mut marked=board(&d,seed);marked.player=plain.player.clone();marked.enemy=plain.enemy.clone();marked.player_stages=plain.player_stages;marked.enemy_stages=plain.enemy_stages;if player {marked.enemy_minimized=true;}else{marked.player_minimized=true;}
        let get=|steps:Vec<Step>|steps.into_iter().find_map(|s|match s {Step::Attack {attacker_is_player,move_name,damage,..} if attacker_is_player==player && move_name==name=>Some(damage as u32),_=>None}).unwrap();
        let normal=get(plain.plan_turn(&d,&c,if player {name}else{"SPLASH"}));let boosted=get(marked.plan_turn(&d,&c,if player {name}else{"SPLASH"}));
        let mult=if name=="STOMP" {2}else{1};
        assert!((0..16).any(|roll|firered_data::damage_spread(base,roll)==normal && firered_data::damage_spread(base*mult,roll)==boosted),"{player}/{name}/{seed}: {base}/{normal}/{boosted}");
        assert_eq!((plain.rng.state(),plain.rng.calls()),(marked.rng.state(),marked.rng.calls()));
    }}}
}
