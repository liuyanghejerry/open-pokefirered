//! Multi hit regression tests.

use super::*;

/// TAUNT (2 turns, the taunted side can't use power-0 moves) and the
/// FURY_CUTTER streak (consecutive hits double the power, miss resets).
#[test]
fn taunt_and_fury_cutter() {
    let d = dex();
    let c = chart();
    // TAUNT lands: the enemy GROWL afterwards fails while taunted.
    let party = vec![Mon::new(&d, "SNORLAX", 30, &["TAUNT", "TACKLE"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 5);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.player.speed = 200; // player first: taunt lands before GROWL
    b.enemy.moves = vec![("GROWL".into(), 30)];
    let steps = b.plan_turn(&d, &c, "TAUNT");
    assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "The foe fell for the taunt!")), "taunt lands");
    assert_eq!(b.enemy_taunted, 1, "taunt 2 -> ticked to 1");
    assert!(steps.iter().any(|s| matches!(s, Step::ShowText(t) if t == "It can't use status moves while taunted!")), "the already selected growl is blocked");
    let pp=b.enemy.moves.clone();
    let steps = b.plan_turn(&d, &c, "TACKLE");
    assert!(steps.iter().any(|s|matches!(s,Step::Attack {attacker_is_player:false,move_name,..} if move_name=="STRUGGLE")), "next selection has no usable move");
    assert_eq!(b.enemy.moves,pp,"STRUGGLE leaves GROWL PP alone");
    assert_eq!(b.player_stages.attack, 0, "no drop");
    assert_eq!(b.enemy_taunted, 0, "expired");
    // FURY_CUTTER: consecutive hits double the power (10 -> 20 -> 40)
    // within the same battle (sleeping target, high HP).
    let party = vec![Mon::new(&d, "SCYTHER", 30, &["FURY_CUTTER"])];
    let mut b = Battle::new(&d, party, "PIDGEY", 22, 9);
    b.enemy.hp = 500;
    b.enemy.max_hp = 500;
    b.enemy_status = StatusCondition::Sleep(9);
    b.enemy.moves=vec![("SPLASH".into(),40)];
    b.enemy.ability=Some("BATTLE_ARMOR".into());
    b.player_stages.accuracy=6;
    for (turn,power) in [10,20,40].into_iter().enumerate() {
        let mut expected=b.rng.clone();
        advance_wild_turn_choice_rng(&mut expected,&[0]);
        expected.next(100); // accuracy; BATTLE_ARMOR suppresses the critical draw.
        let mut mv=d.move_("FURY_CUTTER").unwrap().clone();mv.power=power;
        let base=calc_damage_ctx(&d,&c,&b.player,&b.player_stages,StatusCondition::None,
            &b.enemy,&b.enemy_stages,&mv).0;
        let damage=firered_data::damage_spread(base as u32,expected.next(16) as u8).max(1) as u16;
        let steps=b.plan_turn(&d,&c,"FURY_CUTTER");
        let hit=steps.iter().find_map(|st|match st {
            Step::Attack {attacker_is_player:true,move_name,damage,..} if move_name=="FURY_CUTTER"=>Some(*damage),
            _=>None,
        }).unwrap();
        assert_eq!(hit,damage,"power {power} before native rounding and variance");
        assert_eq!(b.fury_count[0],turn as u32+1);
        assert!(b.start_move_anim("FURY_CUTTER", true, None));
        assert_eq!(b.move_anim.take().unwrap().fury_cutter_count, turn as u8 + 1);
        assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
    }
}

#[test]
fn single_multihit_backup_does_not_inherit_fainted_hp_display() {
    let mut d=dex();let c=chart();let mut mv=d.move_("DOUBLE_KICK").unwrap().clone();mv.accuracy=100;d.apply_move_overrides([mv]);
    let mut b=Battle::new(&d,vec![Mon::new(&d,"RATTATA",5,&["SPLASH"]),Mon::new(&d,"SNORLAX",40,&["SPLASH"])],"HITMONTOP",30,37);
    settle_intro(&mut b,&d,&c);b.player.hp=1;b.player.speed=1;b.player.ability=None;b.enemy.ability=None;b.enemy.moves=vec![("DOUBLE_KICK".into(),30)];
    b.script=b.plan_turn(&d,&c,"SPLASH");
    assert_eq!(b.script.iter().filter(|s|matches!(s,Step::MultiAttack{attacker_is_player:false,..})).count(),1);
    b.script_pos=0;b.phase=BattlePhase::Resolving{t:0};b.apply_step_text();
    let mut input=InputState::new();let mut faint=false;let mut replacement=false;
    for _ in 0..4000 {
        if matches!(b.phase,BattlePhase::Menu){break;}
        if matches!(b.script.get(b.script_pos),Some(Step::Faint{enemy_fainted:false})) {
            faint=true;assert_eq!(b.studio_hp_observation()["shown"][0],0);assert_eq!(b.player.species,"RATTATA");
        }
        if matches!(b.script.get(b.script_pos),Some(Step::AutoSwitchBackup{..})) {
            replacement=true;assert_eq!(b.player.species,"SNORLAX");
            assert_eq!(b.studio_hp_observation()["shown"][0],b.player.hp,"replacement must not inherit the fainted lead's display HP");
        }
        input.begin_frame();input.press(GbButton::A);b.update(&d,&c,&input);input.release(GbButton::A);
    }
    assert!(faint&&replacement);assert!(matches!(b.phase,BattlePhase::Menu));assert!(b.player.hp>0);
}

#[test]
fn single_multihit_contact_hp_waits_for_its_message() {
    for (player_attacks,shell) in [(true,false),(false,false),(true,true),(false,true)] {
        let mut d=dex();let c=chart();let mut mv=d.move_("DOUBLE_KICK").unwrap().clone();mv.accuracy=100;d.apply_move_overrides([mv]);
        let mut b=Battle::new(&d,vec![Mon::new(&d,"HITMONTOP",30,&[if player_attacks{"DOUBLE_KICK"}else{"SPLASH"}])],"HITMONTOP",30,37);settle_intro(&mut b,&d,&c);
        b.player.max_hp=1000;b.player.hp=500;b.enemy.max_hp=1000;b.enemy.hp=500;
        b.player.ability=if player_attacks{None}else{Some("ROUGH_SKIN".into())};b.enemy.ability=if player_attacks{Some("ROUGH_SKIN".into())}else{None};
        b.enemy.moves=vec![(if player_attacks{"SPLASH"}else{"DOUBLE_KICK"}.into(),30)];b.player.speed=if player_attacks{1000}else{1};
        if shell {if player_attacks{b.player.held_item=Some("SHELL_BELL".into());}else{b.enemy.held_item=Some("SHELL_BELL".into());}}
        b.script=b.plan_turn(&d,&c,if player_attacks{"DOUBLE_KICK"}else{"SPLASH"});
        let hits:Vec<_>=b.script.iter().filter_map(|s|match s{Step::MultiAttack{attacker_is_player,move_name,damage,..}if *attacker_is_player==player_attacks&&move_name=="DOUBLE_KICK"=>Some(*damage),_=>None}).collect();assert_eq!(hits.len(),2);
        let heals:Vec<_>=hits.iter().map(|&damage|if shell{(damage/8).max(1)}else{0}).collect();
        let side=usize::from(!player_attacks);let final_hp=if player_attacks{b.player.hp}else{b.enemy.hp};assert_eq!(final_hp,376+heals.iter().sum::<u16>());
        b.script_pos=0;b.phase=BattlePhase::Resolving{t:0};b.apply_step_text();let mut input=InputState::new();let mut attack_steps=std::collections::BTreeSet::new();let mut contact_steps=std::collections::BTreeSet::new();let mut recovery_steps=std::collections::BTreeSet::new();
        for _ in 0..4000 {
            if matches!(b.phase,BattlePhase::Menu){break;}
            let observed=b.studio_hp_observation();let shown=observed["shown"][side].as_u64().unwrap() as u16;
            match b.script.get(b.script_pos) {
                Some(Step::MultiAttack{attacker_is_player,move_name,..}) if *attacker_is_player==player_attacks&&move_name=="DOUBLE_KICK"=>{
                    attack_steps.insert(b.script_pos);let index=attack_steps.len()-1;
                    assert_eq!(shown,500-62*index as u16+heals[..index].iter().sum::<u16>(),"contact damage must wait for its own message");
                }
                Some(Step::ShowText(t)) if t.contains("rough skin")=>{
                    contact_steps.insert(b.script_pos);let index=contact_steps.len();let target=500-62*index as u16+heals[..index-1].iter().sum::<u16>();
                    assert!(shown>=target&&shown<=target+62);if let Some((enemy,_,to))=b.hp_anim{assert_eq!(enemy,!player_attacks);assert_eq!(to,target);}
                }
                Some(Step::ShowText(t) | Step::ShowTextPage(t, _)) if t.contains("SHELL BELL")=>{
                    recovery_steps.insert(b.script_pos);let index=recovery_steps.len();let target=500-62*index as u16+heals[..index].iter().sum::<u16>();
                    assert!(shown<=target&&shown>=target-heals[index-1]);
                    if let Some((enemy,_,to))=b.hp_anim{assert_eq!(enemy,!player_attacks);assert_eq!(to,target);}
                }
                _=>{}
            }
            input.begin_frame();input.press(GbButton::A);b.update(&d,&c,&input);input.release(GbButton::A);
        }
        assert!(matches!(b.phase,BattlePhase::Menu));assert_eq!(attack_steps.len(),2);assert_eq!(contact_steps.len(),2);assert_eq!(recovery_steps.len(),if shell{2}else{0});assert_eq!(b.hp_show,[None,None]);assert_eq!(if player_attacks{b.player.hp}else{b.enemy.hp},final_hp);
    }
}

#[test]
fn single_enemy_multihit_hp_timeline_holds_player_box() {
    let mut d=dex();let c=chart();let mut mv=d.move_("DOUBLE_KICK").unwrap().clone();mv.accuracy=100;d.apply_move_overrides([mv]);
    let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",40,&["SPLASH"])],"HITMONTOP",30,43);settle_intro(&mut b,&d,&c);
    b.enemy.moves=vec![("DOUBLE_KICK".into(),30)];b.player.max_hp=1000;b.player.hp=500;b.player.ability=None;b.enemy.ability=None;
    b.script=b.plan_turn(&d,&c,"SPLASH");let final_hp=b.player.hp;
    let snapshots:Vec<_>=b.script.iter().filter_map(|s|match s {Step::MultiAttack{attacker_is_player:false,before_hp,after_hp,..}=>Some((before_hp[0],after_hp[0])),_=>None}).collect();assert_eq!(snapshots.len(),2);assert_eq!(snapshots[0].0,500);assert_eq!(snapshots[1].0,snapshots[0].1);assert_eq!(snapshots[1].1,final_hp);
    b.script_pos=0;b.phase=BattlePhase::Resolving{t:0};b.apply_step_text();let mut input=InputState::new();let mut landed=std::collections::BTreeSet::new();
    for _ in 0..4000 {
        if matches!(b.phase,BattlePhase::Menu){break;}
        if matches!(b.script.get(b.script_pos),Some(Step::MultiAttack{attacker_is_player:false,move_name,..}) if move_name=="DOUBLE_KICK") {
            let index=b.script[..b.script_pos].iter().filter(|s|matches!(s,Step::MultiAttack{..})).count();
            let shown=b.studio_hp_observation()["shown"][0].as_u64().unwrap() as u16;
            if b.move_anim.is_some()||b.pending_anim.is_some(){assert_eq!(shown,snapshots[index].0);}
            if matches!(b.strike,Some(StrikeBeat::Printed)){assert_eq!(shown,snapshots[index].1);landed.insert(index);}
        }
        input.begin_frame();input.press(GbButton::A);b.update(&d,&c,&input);input.release(GbButton::A);
    }
    assert!(matches!(b.phase,BattlePhase::Menu));assert_eq!(landed.len(),2);assert_eq!(b.hp_show,[None,None]);assert_eq!(b.player.hp,final_hp);
}

#[test]
fn single_multihit_runs_each_strike_and_held_heal() {
    let mut d=dex();let c=chart();
    d.set_preview_held_items(r#"{"STUDIO_SINGLE_MULTI_CHARM":{"display":"MULTI CHARM","consume":false,"rules":[{"kind":"after_hit_heal","hp_at_most":100,"percent":1}]}}"#).unwrap();
    for name in ["FURY_ATTACK","DOUBLE_KICK","TRIPLE_KICK","TWINEEDLE"] {
        let mut mv=d.move_(name).unwrap().clone();mv.accuracy=100;d.apply_move_overrides([mv]);
        let mut counts=std::collections::BTreeSet::new();
        for sample in 0..64u32 {
            let mut b=Battle::new(&d,vec![Mon::new(&d,"BEEDRILL",30,&[name])],"SNORLAX",40,sample.wrapping_mul(0x9e3779b9));
            b.player.ability=None;b.player.speed=1000;b.enemy.ability=Some("SHIELD_DUST".into());b.enemy.moves=vec![("SPLASH".into(),40)];
            b.enemy.max_hp=10000;b.enemy.hp=4000;b.enemy.held_item=Some("STUDIO_SINGLE_MULTI_CHARM".into());
            let pp=b.player.moves[0].1;let steps=b.plan_turn(&d,&c,name);
            let strikes:Vec<_>=steps.iter().filter_map(|s|match s {Step::MultiAttack{attacker_is_player:true,move_name,damage,missed:false,..} if move_name==name=>Some(*damage),_=>None}).collect();
            counts.insert(strikes.len());
            assert!(strikes.len()>=2,"{name}: {strikes:?}");
            assert_eq!(steps.iter().filter(|s|matches!(s,Step::ShowText(t) if t.contains("MULTI CHARM"))).count(),strikes.len());
            assert_eq!(b.player.moves[0].1,pp-1);
            assert_eq!(b.enemy.hp as u32,4000+100*strikes.len() as u32-strikes.iter().map(|&v|v as u32).sum::<u32>());
        }
        assert_eq!(counts,if name=="FURY_ATTACK"{[2,3,4,5].into_iter().collect()}else{[if name=="TRIPLE_KICK"{3}else{2}].into_iter().collect()});
    }
}

#[test]
fn single_multihit_substitute_consumption_and_faint_boundaries() {
    let mut d=dex();let c=chart();let mut mv=d.move_("TWINEEDLE").unwrap().clone();
    mv.name="STUDIO_SINGLE_SERIES".into();mv.accuracy=100;mv.secondary_effect_chance=100;d.apply_move_overrides([mv]);
    d.set_preview_held_items(r#"{"STUDIO_SINGLE_BERRY":{"display":"ONE BERRY","consume":true,"rules":[{"kind":"after_hit_heal","hp_at_most":100,"percent":1}]}}"#).unwrap();
    let setup=||{
        let mut b=Battle::new(&d,vec![Mon::new(&d,"BEEDRILL",30,&["STUDIO_SINGLE_SERIES"])],"SNORLAX",40,17);
        b.player.ability=None;b.player.speed=1000;b.enemy.ability=Some("SHIELD_DUST".into());b.enemy.moves=vec![("SPLASH".into(),40)];b.enemy.max_hp=1000;b.enemy.hp=500;b
    };
    let damage=|steps:&[Step]|steps.iter().filter_map(|s|match s {Step::MultiAttack{attacker_is_player:true,move_name,damage,missed:false,..} if move_name=="STUDIO_SINGLE_SERIES"=>Some(*damage),_=>None}).collect::<Vec<_>>();
    let mut b=setup();b.enemy_sub=1;b.enemy.held_item=Some("STUDIO_SINGLE_BERRY".into());
    let steps=b.plan_turn(&d,&c,"STUDIO_SINGLE_SERIES");let hits=damage(&steps);assert_eq!(hits.len(),2);assert_eq!(b.enemy_sub,0);assert_eq!(b.enemy.hp,500-hits[1]+10);assert!(b.enemy.held_item.is_none());
    assert_eq!(steps.iter().filter(|s|matches!(s,Step::ShowText(t) if t.contains("ONE BERRY"))).count(),1);
    let mut b=setup();b.enemy_sub=1000;b.enemy.ability=None;b.enemy.held_item=Some("STUDIO_SINGLE_BERRY".into());
    let steps=b.plan_turn(&d,&c,"STUDIO_SINGLE_SERIES");assert_eq!(damage(&steps).len(),2);assert_eq!(b.enemy.hp,500);assert!(b.enemy_status.is_none());assert!(b.enemy.held_item.is_some());
    let mut b=setup();b.enemy.hp=1;let steps=b.plan_turn(&d,&c,"STUDIO_SINGLE_SERIES");assert_eq!(damage(&steps).len(),1);assert!(steps.iter().any(|s|matches!(s,Step::Faint{enemy_fainted:true})));
    let mut b=setup();b.enemy.hp=1;b.is_trainer=true;b.admit_test_enemy(Mon::new(&d,"PIDGEY",20,&["SPLASH"]));
    let replacement_hp=b.enemy_queue[0].hp;let steps=b.plan_turn(&d,&c,"STUDIO_SINGLE_SERIES");assert_eq!(damage(&steps).len(),1);assert_eq!(b.enemy.species,"PIDGEY");assert_eq!(b.enemy.hp,replacement_hp);
    let mut b=setup();b.enemy_sub=1;b.enemy.ability=None;
    let steps=b.plan_turn(&d,&c,"STUDIO_SINGLE_SERIES");assert_eq!(damage(&steps).len(),2);assert_eq!(steps.iter().filter(|s|matches!(s,Step::StatusInflict{is_player_target:false,status:StatusCondition::Poison})).count(),1);
    let mut b=setup();b.enemy.hp=1;b.enemy.moves=vec![("ENDURE".into(),10)];
    let steps=b.plan_turn(&d,&c,"STUDIO_SINGLE_SERIES");assert_eq!(damage(&steps).len(),1);assert_eq!(b.enemy.hp,1);
    let mut b=setup();b.enemy.ability=Some("PRESSURE".into());let pp=b.player.moves[0].1;
    let steps=b.plan_turn(&d,&c,"STUDIO_SINGLE_SERIES");assert_eq!(damage(&steps).len(),2);assert_eq!(b.player.moves[0].1,pp-2);
    let mut b=setup();b.player.hp=1;b.enemy.ability=Some("ROUGH_SKIN".into());
    // TWINEEDLE is non-contact; override the custom rule to exercise the shared contact pipeline.
    let mut contact=d.move_("STUDIO_SINGLE_SERIES").unwrap().clone();contact.makes_contact=true;
    let mut contact_d=dex();contact_d.apply_move_overrides([contact]);
    let steps=b.plan_turn(&contact_d,&c,"STUDIO_SINGLE_SERIES");assert_eq!(damage(&steps).len(),1);assert_eq!(b.player.hp,0);
}

#[test]
fn single_enemy_multihit_uses_same_substitute_and_healing_path() {
    let mut d=dex();let c=chart();let mut mv=d.move_("DOUBLE_KICK").unwrap().clone();mv.name="STUDIO_ENEMY_SERIES".into();mv.accuracy=100;d.apply_move_overrides([mv]);
    d.set_preview_held_items(r#"{"STUDIO_SINGLE_REPLY":{"display":"REPLY CHARM","consume":false,"rules":[{"kind":"after_hit_heal","hp_at_most":100,"percent":1}]}}"#).unwrap();
    for sub in [0,1,1000] {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"SNORLAX",40,&["SPLASH"])],"BEEDRILL",30,73);
        b.enemy.moves=vec![("STUDIO_ENEMY_SERIES".into(),20)];b.enemy.ability=None;b.player.ability=None;b.player.max_hp=1000;b.player.hp=500;b.player_sub=sub;b.player.held_item=Some("STUDIO_SINGLE_REPLY".into());
        let steps=b.plan_turn(&d,&c,"SPLASH");let hits:Vec<_>=steps.iter().filter_map(|s|match s {Step::MultiAttack{attacker_is_player:false,move_name,damage,missed:false,..} if move_name=="STUDIO_ENEMY_SERIES"=>Some(*damage),_=>None}).collect();
        assert_eq!(hits.len(),2);assert_eq!(b.enemy.moves[0].1,19);
        assert_eq!(b.player.hp,match sub {0=>500-hits[0]-hits[1]+20,1=>500-hits[1]+10,_=>500});
    }
}

#[test]
fn single_triple_kick_scales_and_checks_each_accuracy() {
    let mut d=dex();let c=chart();let mut mv=d.move_("TRIPLE_KICK").unwrap().clone();mv.accuracy=50;d.apply_move_overrides([mv]);
    let mut counts=std::collections::BTreeSet::new();
    for sample in 0..128u32 {
        let mut b=Battle::new(&d,vec![Mon::new(&d,"HITMONTOP",30,&["TRIPLE_KICK"])],"SNORLAX",40,sample.wrapping_mul(0x9e3779b9));
        b.player.ability=None;b.player.speed=1000;b.enemy.ability=Some("BATTLE_ARMOR".into());b.enemy.moves=vec![("SPLASH".into(),40)];b.enemy.max_hp=10000;b.enemy.hp=10000;
        let steps=b.plan_turn(&d,&c,"TRIPLE_KICK");let hits:Vec<_>=steps.iter().filter_map(|s|match s {Step::MultiAttack{attacker_is_player:true,move_name,damage,missed:false,dyn_power,..} if move_name=="TRIPLE_KICK"=>Some((*damage,dyn_power.unwrap().power)),_=>None}).collect();
        counts.insert(hits.len());for (i,h) in hits.iter().enumerate(){assert_eq!(h.1,10*(i+1) as u16);if i>0{assert!(h.0>hits[i-1].0);}}
    }
    assert_eq!(counts,[0,1,2,3].into_iter().collect());
}

/// TWINEEDLE strikes twice, then checks its saved poison effect once.
#[test]
fn twineedle_hits_twice_and_poisons() {
    let d = dex();
    let c = chart();
    let mut poisoned = false;
    for seed in 0..60u32 {
        let party = vec![Mon::new(&d, "BEEDRILL", 30, &["TWINEEDLE"])];
        let mut b = Battle::new(&d, party, "PIDGEY", 22, seed);
        b.enemy.hp = 2000;
        b.enemy.max_hp = 2000;
        let steps = b.plan_turn(&d, &c, "TWINEEDLE");
        assert!(
            steps.iter().any(|st| matches!(st, Step::MultiAttack { move_name, damage, missed, .. } if move_name == "TWINEEDLE" && !*missed && *damage > 0)),
            "twineedle connects"
        );
        if matches!(b.enemy_status, StatusCondition::Poison) {
            poisoned = true;
            break;
        }
    }
    assert!(poisoned, "the poison secondary triggers in some grain");
}

/// ROLLOUT: consecutive uses double the power (cap x4).
#[test]
fn rollout_escalates_consecutive_uses() {
    let d = dex();
    let c = chart();
    // Scan seeds until one lands three consecutive hits (the 85-100%
    // spread draw shifts the accuracy stream per seed).
    for seed in 0..60u32 {
        let party = vec![Mon::new(&d, "DONPHAN", 30, &["ROLLOUT"])];
        let mut b = Battle::new(&d, party, "SNORLAX", 40, seed);
        b.enemy.hp = 3000;
        b.enemy.max_hp = 3000;
        b.enemy_status = StatusCondition::Sleep(3);
        let hit = |b: &mut Battle| -> u16 {
            b.plan_turn(&d, &c, "ROLLOUT").iter().find_map(|s| match s {
                Step::Attack { move_name, damage, .. } if move_name == "ROLLOUT" => Some(*damage),
                _ => None,
            }).unwrap_or(0)
        };
        let (d1, d2, d3) = (hit(&mut b), hit(&mut b), hit(&mut b));
        if d1 == 0 || d2 == 0 || d3 == 0 {
            continue;
        }
        // Uses double each consecutive turn: hits are ×1, ×2, ×4 of
        // the base. d1 itself carries one spread draw, so the ratios
        // range from (×k ×0.85) to (×k ÷0.85).
        assert!(d2 + 1 >= d1 * 17 / 10 && d2 <= d1 * 24 / 10 + 1, "escalates 1->2 ({d1},{d2},{d3})");
        assert!(d3 + 1 >= d1 * 34 / 10 && d3 <= d1 * 47 / 10 + 1, "escalates 2->3 ({d1},{d2},{d3})");
        return;
    }
    panic!("no three-hit rollout over 60 seeds");
}
