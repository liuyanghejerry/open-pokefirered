use super::*;
fn shared(dex:&Pokedex, specs:[(u16,&str);4])->DoubleBattle {
    let mons:Vec<_>=specs.iter().map(|(speed,ability)|{
        let mut mon=Mon::new(dex,"PORYGON",30,&["TACKLE"]);
        mon.speed=*speed;mon.ability=Some((*ability).into());mon
    }).collect();
    let mut rng=EncounterRng::from_native_state(1);
    DoubleBattle::new_trainer_shared(dex,&[mons[0].clone(),mons[2].clone()],"TEST","TEST",0,vec![mons[1].clone(),mons[3].clone()],&mut rng)
}
#[test]
fn initial_weather_is_speed_sorted_before_native_intimidate_and_trace_scans() {
    let dex=Pokedex::load();
    let mut b=shared(&dex,[(100,"DRIZZLE"),(10,"DROUGHT"),(40,"TRACE"),(80,"INTIMIDATE")]);
    b.messages.clear();b.run_entry_abilities();
    assert_eq!(b.weather,2,"slower Drought overwrites faster Drizzle");
    let rain=b.messages.iter().position(|m|m.contains("DRIZZLE")).unwrap();
    let sun=b.messages.iter().position(|m|m.contains("DROUGHT")).unwrap();
    let drop=b.messages.iter().position(|m|m.contains("INTIMIDATE")).unwrap();
    let trace=b.messages.iter().position(|m|m.contains("TRACED")).unwrap();
    assert!(rain<sun && sun<drop && drop<trace);
    assert_eq!(b.rng.calls(),1,"unique speeds; only two-candidate Trace draws");
    let mut b=shared(&dex,[(100,"TRACE"),(80,"INTIMIDATE"),(40,"NONE"),(10,"NONE")]);
    b.run_entry_abilities();
    assert_eq!(b.player[0].mon.ability.as_deref(),Some("INTIMIDATE"));
    assert_eq!(b.enemy[0].stages.attack,0,"copied Intimidate is not immediately reactivated by Trace script");
    assert_eq!(b.rng.calls(),0,"one eligible foe has no selection draw");
    let mut b=shared(&dex,[(100,"TRACE"),(80,"INTIMIDATE"),(40,"NONE"),(10,"NONE")]);
    b.entry_abilities(Side::Player,0);
    assert_eq!(b.enemy[0].stages.attack,0,"switch-in Trace does not reactivate its copied ability");
}
#[test]
fn initial_equal_speed_sort_consumes_six_fresh_native_pair_coins() {
    let dex=Pokedex::load();
    let mut b=shared(&dex,[(100,"DRIZZLE"),(100,"DROUGHT"),(100,"SAND_STREAM"),(100,"NONE")]);
    let mut rng=EncounterRng::from_native_state(1);let mut order=[0,1,2,3];
    for i in 0..3 {for j in i+1..4 {if rng.next(2)==1 {order.swap(i,j);}}}
    b.messages.clear();b.run_entry_abilities();
    let expected:Vec<_>=order.iter().filter_map(|id|match *id {0=>Some("DRIZZLE"),1=>Some("DROUGHT"),2=>Some("SAND STREAM"),_=>None}).collect();
    assert_eq!(b.messages.len(),3);
    for (msg,ability) in b.messages.iter().zip(expected) {assert!(msg.contains(ability),"{msg} vs {ability}");}
    assert_eq!((b.rng.state(),b.rng.calls()),(rng.state(),6));
}
#[test]
fn initial_trace_zero_one_two_candidates_and_speed_modifier_order() {
    let dex=Pokedex::load();
    for (foes,calls,want) in [(["NONE","NONE"],0,"TRACE"),(["STURDY","NONE"],0,"STURDY"),(["NONE","KEEN_EYE"],0,"KEEN_EYE"),(["STURDY","KEEN_EYE"],1,"STURDY")] {
        let mut b=shared(&dex,[(100,"TRACE"),(80,foes[0]),(40,"NONE"),(10,foes[1])]);
        b.entry_trace(Side::Player,0);
        assert_eq!(b.rng.calls(),calls);
        assert_eq!(b.player[0].mon.ability.as_deref(),Some(want));
    }
    let mut dead=shared(&dex,[(100,"TRACE"),(80,"STURDY"),(40,"NONE"),(10,"KEEN_EYE")]);
    dead.enemy[0].mon.hp=0;dead.entry_trace(Side::Player,0);
    assert_eq!(dead.rng.calls(),0,"one living candidate does not draw");
    assert_eq!(dead.player[0].mon.ability.as_deref(),Some("KEEN_EYE"));
    let mut b=shared(&dex,[(101,"SWIFT_SWIM"),(80,"NONE"),(40,"NONE"),(10,"NONE")]);
    b.weather=1;b.speed_badge=true;
    b.player[0].stages.speed=-1;b.player[0].mon.held_item=Some("MACHO_BRACE".into());b.player[0].status=StatusCondition::Paralysis;
    assert_eq!(b.eff_speed(Side::Player,0),18,"202*10/15=134; badge147; brace73; paralysis18");
    b.player[0].mon.held_item=Some("QUICK_CLAW".into());
    assert_eq!(b.turn_order_speed(Side::Player,0),u32::MAX);
}
#[test]
fn live_initial_entry_pages_delay_weather_overwrite_and_block_actions() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    let mut b=shared(&dex,[(100,"DRIZZLE"),(10,"DROUGHT"),(40,"NONE"),(80,"NONE")]);
    b.messages.clear();b.begin_initial_entry();b.advance_initial_entry(&dex);
    assert_eq!(b.phase,DPhase::Entry);assert_eq!(b.weather,1);
    let mut input=InputState::new();let mut saw_sun=false;let mut saw_animation=false;
    for _ in 0..3000 {
        if b.phase!=DPhase::Entry {break;}
        if b.weather==2 {saw_sun=true;}
        saw_animation|=b.live_weather_animation().is_some();
        assert!(b.pending.iter().all(Option::is_none));assert!(b.bounce_t.is_none());
        input.begin_frame();input.press(GbButton::A);b.update_ui(&dex,&chart,&input);
    }
    assert!(saw_sun && saw_animation);assert_eq!(b.phase,DPhase::Choose {slot:0});
    // Weather_Rain's AnimTask_CreateRaindrops (battle_anim_water.c:488-489)
    // spawns 40 raindrops over 80 ticks (interval=2), drawing x and y via Random().
    assert!(b.messages.is_empty());assert_eq!(b.weather,2);assert_eq!(b.rng.calls(),80);
}
#[test]
fn live_initial_intimidate_targets_mutate_on_their_own_pages() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    let mut b=shared(&dex,[(100,"INTIMIDATE"),(80,"NONE"),(40,"TRACE"),(10,"NONE")]);
    b.messages.clear();b.begin_initial_entry();b.advance_initial_entry(&dex);
    assert_eq!(b.enemy[0].stages.attack,-1);assert_eq!(b.enemy[1].stages.attack,0);
    let mut input=InputState::new();let mut saw_second=false;
    for _ in 0..3000 {
        if b.phase!=DPhase::Entry {break;}
        if b.enemy[1].stages.attack==-1 {saw_second=true;}
        input.begin_frame();b.update_ui(&dex,&chart,&input);
    }
    assert!(saw_second);assert_eq!(b.phase,DPhase::Choose {slot:0});assert!(b.messages.is_empty());
}
#[test]
fn live_trace_pause_and_script_wait_cannot_be_skipped_by_menu_input() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    let mut b=shared(&dex,[(100,"TRACE"),(80,"STURDY"),(40,"NONE"),(10,"NONE")]);
    b.messages.clear();b.begin_initial_entry();b.advance_initial_entry(&dex);
    let mut input=InputState::new();
    for _ in 0..96 {
        assert_eq!(b.phase,DPhase::Entry);assert!(b.pending.iter().all(Option::is_none));
        input.begin_frame();input.press(GbButton::A);b.update_ui(&dex,&chart,&input);
    }
    for _ in 0..1000 {if b.phase!=DPhase::Entry {break;}input.begin_frame();b.update_ui(&dex,&chart,&input);}
    assert_eq!(b.phase,DPhase::Choose {slot:0});assert_eq!(b.rng.calls(),0);assert!(b.messages.is_empty());
}

#[test]
fn live_double_actions_wait_for_pages_before_next_pp_and_residuals() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    let mut b=shared(&dex,[(400,"NONE"),(300,"NONE"),(200,"NONE"),(100,"NONE")]);
    for mon in b.player.iter_mut().chain(b.enemy.iter_mut()) {
        mon.mon.moves=vec![("GROWL".into(),40)];mon.party_moves=mon.mon.moves.clone();
    }
    for mon in &mut b.player_party {mon.moves=vec![("GROWL".into(),40)];}
    settle_intro(&mut b,&dex,&chart);b.reflect[0]=3;
    b.choose_action(&dex,&chart,0,"GROWL",0);b.choose_action(&dex,&chart,1,"GROWL",1);
    assert_eq!(b.player[0].mon.moves[0].1,40,"the first attack string precedes its PP controller");
    assert_eq!(b.player[1].mon.moves[0].1,40,"partner's action is still pending");
    assert_eq!(b.enemy[0].mon.moves[0].1,40);assert_eq!(b.enemy[1].mon.moves[0].1,40);
    assert!(b.pending_turn.is_some());assert_eq!(b.turn,0);assert_eq!(b.reflect[0],3);
    // Growl's accuracy command is before attackstring. While the first print
    // controller waits for CB2 there must be no roll for the second target.
    let calls = b.rng.calls();
    for _ in 0..20 {b.update_ui(&dex,&chart,&InputState::new());}
    assert_eq!(b.rng.calls(), calls + 1);
    let before=(b.rng.state(),b.rng.calls());
    for _ in 0..20 {b.update_ui(&dex,&chart,&InputState::new());}
    assert_eq!((b.rng.state(),b.rng.calls()),before,"no later action RNG during this message wait");
    for frame in 0..16000 {
        if b.phase!=DPhase::Resolve {break;}
        let mut input=InputState::new();
        if frame%4==0 {input.press(GbButton::A);}
        b.update_ui(&dex,&chart,&input);
        b.native_present_text_printer(&input,false);
    }
    assert_eq!(b.phase,DPhase::Choose {slot:0});assert_eq!(b.turn,1);assert_eq!(b.reflect[0],2);
    for mon in b.player.iter().chain(b.enemy.iter()) {assert_eq!(mon.mon.moves[0].1,39);}
    assert!(b.messages.is_empty());assert!(b.pending_turn.is_none());
}
#[test]
fn live_double_switch_weather_runs_before_later_selected_action() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    let mut b=shared(&dex,[(400,"NONE"),(300,"NONE"),(200,"NONE"),(100,"NONE")]);
    let mut reserve=Mon::new(&dex,"POLIWAG",30,&["GROWL"]);reserve.ability=Some("DRIZZLE".into());
    b.player_party.push(reserve);settle_intro(&mut b,&dex,&chart);
    let pp=b.player[1].mon.moves[0].1;
    b.choose_switch(&dex,&chart,0,2);b.choose_action(&dex,&chart,1,"TACKLE",1);
    assert_eq!(b.weather,1);
    assert!(b.live_strike.as_ref().is_some_and(|p|p.weather_effect.is_some()));
    assert_eq!(b.player[1].mon.moves[0].1,pp);assert!(b.pending_turn.is_some());
    // The switch-in script prints after pause32, not during admission.
    let mut caption=false;
    for frame in 0..3000 {
        assert_eq!(b.player[1].mon.moves[0].1,pp,"weather script holds the next action");
        if b.box_text().is_some_and(|s|s.contains("DRIZZLE")) {caption=true;break;}
        let mut input=InputState::new();if frame%2==0 {input.press(GbButton::A);}
        b.update_ui(&dex,&chart,&input);
    }
    assert!(caption);
}

#[test]
fn live_double_strike_waits_for_animation_healthbar_and_datahp_before_contact() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    let mut b=shared(&dex,[(400,"NONE"),(300,"STATIC"),(200,"NONE"),(100,"NONE")]);
    settle_intro(&mut b,&dex,&chart);
    b.player[0].mon.moves=vec![("FLAIL".into(),15)];b.player[0].stages.accuracy=6;
    b.player[1].mon.moves=vec![("GROWL".into(),40)];
    b.enemy[0].mon.hp=80;b.enemy[0].mon.max_hp=80;
    let old_hp=b.enemy[0].mon.hp;
    b.choose_action_at(&dex,&chart,0,"FLAIL",Side::Enemy,0);
    b.choose_action_at(&dex,&chart,1,"GROWL",Side::Enemy,0);
    assert_eq!(b.player[0].mon.moves[0].1,14);
    assert_eq!(b.player[1].mon.moves[0].1,40);
    assert_eq!(b.enemy[0].mon.hp,old_hp);assert!(b.live_strike.is_some());
    let before=b.rng.calls();let mut input=InputState::new();
    let mut saw_animation=false;let mut saw_bar=false;let mut animated_calls=0;
    for _ in 0..2500 {
        let page=b.live_strike.as_ref().unwrap();
        if page.phase==DoubleStrikePhase::DataHp {break;}
        assert_eq!(b.enemy[0].mon.hp,old_hp,"true HP waits for datahpupdate");
        assert_eq!(b.player[1].mon.moves[0].1,40,"later action cannot spend PP");
        assert_eq!(b.player[0].status,StatusCondition::None,"contact has not run");
        if page.phase==DoubleStrikePhase::Animation {saw_animation=true;}
        if page.phase==DoubleStrikePhase::Healthbar {
            saw_bar |= page.hp_bar.as_ref().unwrap().shown<old_hp;
            animated_calls=b.rng.calls()-before;
        }
        let was_text=page.phase==DoubleStrikePhase::Text;let rng_before=b.rng.calls();
        input.begin_frame();b.update_ui(&dex,&chart,&input);
        if was_text && b.live_strike.as_ref().is_some_and(|p|p.phase==DoubleStrikePhase::Text) {
            assert_eq!(b.rng.calls(),rng_before,"critical/spread rolls wait for attackstring controller");
        }
    }
    assert!(saw_animation && saw_bar);
    assert_eq!(animated_calls,4,"crit/spread after text, then FLAIL splat two draws before contact");
    assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::DataHp);
    input.begin_frame();b.update_ui(&dex,&chart,&input);
    assert!(b.enemy[0].mon.hp<old_hp);assert_eq!(b.player[1].mon.moves[0].1,40);
    assert_eq!(b.rng.calls(),before+4,"datahpupdate does not run contact rolls");
    assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::CriticalRegister);
    for _ in 0..2000 {
        if b.live_strike.as_ref().is_some_and(|p|p.phase==DoubleStrikePhase::Effects) {break;}
        assert_eq!(b.rng.calls(),before+4,"result messages still precede contact");
        input.begin_frame();b.update_ui(&dex,&chart,&input);
    }
    assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::Effects);
    input.begin_frame();b.update_ui(&dex,&chart,&input);
    assert_eq!(b.rng.calls(),before+4,"the rider phase has not reached STATIC");
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::Contact);
    input.begin_frame();b.update_ui(&dex,&chart,&input);
    assert!(b.rng.calls()>before+4,"STATIC rolls at its own contact phase");
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::AfterHit);
}

fn result_wait_fixture(dex:&Pokedex,seed:u32,name:&str)->DoubleBattle {
    let mut b=shared(dex,[(400,"NONE"),(300,"NONE"),(200,"NONE"),(100,"NONE")]);
    b.messages.clear();b.phase=DPhase::Resolve;b.text_speed=2;
    b.player[0].mon.moves=vec![(name.into(),20)];b.player[0].stages.accuracy=6;
    let mut target=Mon::new(dex,"POLIWAG",30,&["TACKLE"]);
    target.max_hp=500;target.hp=500;target.ability=Some("STATIC".into());
    b.enemy[0]=DoubleBattler::switch_in(target);b.rng=EncounterRng::from_native_state(seed);
    b
}
fn advance_to_strike_phase(b:&mut DoubleBattle,dex:&Pokedex,chart:&TypeChart,phase:DoubleStrikePhase) {
    let mut input=InputState::new();
    for _ in 0..3000 {
        if b.live_strike.as_ref().is_some_and(|p|p.phase==phase) {return;}
        input.begin_frame();
        if b.live_strike.as_ref().is_some_and(|p|matches!(p.phase,DoubleStrikePhase::SubstituteDamageCaption|DoubleStrikePhase::SubstituteFadeCaption|DoubleStrikePhase::FaintCaption|DoubleStrikePhase::PostMessageWait) && p.printer.waiting()) {input.press(GbButton::A);}
        else {input.release(GbButton::A);}
        b.update_ui(dex,chart,&input);
    }
    panic!("strike did not reach {phase:?}");
}
#[test]
fn live_double_multi_boost_movie_then_serial_stats_and_native_waits_all_roles() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    for (name,first,second) in [("COSMIC_POWER",StatKind::Defense,StatKind::SpDef),("BULK_UP",StatKind::Attack,StatKind::Defense),("CALM_MIND",StatKind::SpAtk,StatKind::SpDef),("DRAGON_DANCE",StatKind::Attack,StatKind::Speed)] {
      for actor in 0..4 {for caps in 0..3 {
        let mut b=result_wait_fixture(&dex,1,name);b.live_action_callbacks=true;let (side,slot)=battler_at(actor);
        let set=|stages:&mut StatStages,stat:StatKind,value:i8|match stat {StatKind::Attack=>stages.attack=value,StatKind::Defense=>stages.defense=value,StatKind::Speed=>stages.speed=value,StatKind::SpAtk=>stages.sp_atk=value,StatKind::SpDef=>stages.sp_def=value,_=>unreachable!()};
        b.battler_mut(side,slot).mon.moves=vec![(name.into(),20)];
        if caps>0 {set(&mut b.battler_mut(side,slot).stages,first,6);}
        if caps==2 {set(&mut b.battler_mut(side,slot).stages,second,6);}
        let initial=b.battler(side,slot).stages;let hp:Vec<_>=(0..4).map(|id|{let (s,i)=battler_at(id);b.battler(s,i).mon.hp}).collect();
        let action=Action {side,slot,move_name:name.into(),target_side:side,target:slot,is_switch:false,is_item:false,item:None};b.execute_action(&dex,&chart,&action);
        assert!(b.live_strike.as_ref().unwrap().stat_boost.is_some());assert_eq!(b.battler(side,slot).stages,initial);assert_eq!(b.battler(side,slot).mon.moves[0].1,19);
        let mut input=InputState::new();let mut movie=false;let mut graphical=false;let mut waits=vec![0usize;2];let mut failures=0;let mut applied=0;
        for _ in 0..4000 {
            let page=b.live_strike.as_ref().unwrap();let boost=page.stat_boost.as_ref().unwrap();
            if page.phase==DoubleStrikePhase::ImmunityScan {break;}
            if matches!(page.phase,DoubleStrikePhase::Text|DoubleStrikePhase::UtilityAnimation|DoubleStrikePhase::UtilityAnimationController|DoubleStrikePhase::BoostGraphical|DoubleStrikePhase::BoostGraphicalController) {assert_eq!(b.battler(side,slot).stages,initial);}
            movie|=page.phase==DoubleStrikePhase::UtilityAnimation;graphical|=page.phase==DoubleStrikePhase::BoostGraphical;failures+=usize::from(page.phase==DoubleStrikePhase::UtilityFailurePause);
            if page.phase==DoubleStrikePhase::BoostCaptionWait && page.printer.typed() {waits[boost.cursor.saturating_sub(1)]+=1;}
            assert_eq!(hp,(0..4).map(|id|{let (s,i)=battler_at(id);b.battler(s,i).mon.hp}).collect::<Vec<_>>());
            assert_eq!(b.battler(side,slot).mon.moves[0].1,19);
            let before=b.battler(side,slot).stages;input.begin_frame();b.update_live_strike(&dex,&input);
            if b.battler(side,slot).stages!=before {applied+=1;}
        }
        assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::ImmunityScan);
        assert_eq!((movie,graphical),(caps!=2,caps!=2));assert_eq!(applied,2-caps);
        assert_eq!(failures,if caps==2 {32}else{0});assert_eq!(waits,match caps {0=>vec![65,65],1=>vec![0,65],_=>vec![65,0]});
        assert_eq!(stage_of(&b.battler(side,slot).stages,first),if caps>0 {6}else{1});assert_eq!(stage_of(&b.battler(side,slot).stages,second),if caps==2 {6}else{1});
      }}
    }
}

#[test]
fn live_double_multi_boost_substitute_out_and_back_precede_stats() {
    let dex=Pokedex::load();let chart=TypeChart::load();let mut b=result_wait_fixture(&dex,1,"COSMIC_POWER");b.live_action_callbacks=true;b.player[0].sub_hp=12;
    execute_fixture_hit(&mut b,&dex,&chart,"COSMIC_POWER");advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::AttackSubstituteOut);
    assert!(b.live_strike.as_ref().unwrap().swap_anim.is_some());assert_eq!(b.player[0].stages.defense,0);
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::AttackSubstituteBack);assert_eq!(b.player[0].sub_hp,12);assert_eq!(b.player[0].stages.defense,0);
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::BoostGraphical);assert_eq!(b.player[0].stages.defense,0);assert_eq!(b.player[0].sub_hp,12);
}

#[test]
fn live_double_single_boost_commits_before_movie_all_roles_caps_and_sharp_masks() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    for (name,stat,delta) in [("HARDEN",StatKind::Defense,1),("WITHDRAW",StatKind::Defense,1),("HOWL",StatKind::Attack,1),("MEDITATE",StatKind::Attack,1),("SWORDS_DANCE",StatKind::Attack,2),("AGILITY",StatKind::Speed,2),("AMNESIA",StatKind::SpDef,2),("BARRIER",StatKind::Defense,2),("IRON_DEFENSE",StatKind::Defense,2),("TAIL_GLOW",StatKind::SpAtk,2),("DOUBLE_TEAM",StatKind::Evasion,1),("DEFENSE_CURL",StatKind::Defense,1)] {
      for actor in 0..4 {for old in [-6,0,5,6] {
        let mut b=result_wait_fixture(&dex,1,name);b.live_action_callbacks=true;let (side,slot)=battler_at(actor);b.battler_mut(side,slot).mon.moves=vec![(name.into(),20)];
        let stages=&mut b.battler_mut(side,slot).stages;match stat {StatKind::Attack=>stages.attack=old,StatKind::Defense=>stages.defense=old,StatKind::Speed=>stages.speed=old,StatKind::SpAtk=>stages.sp_atk=old,StatKind::SpDef=>stages.sp_def=old,StatKind::Evasion=>stages.evasion=old,_=>unreachable!()}
        let hp:Vec<_>=(0..4).map(|id|{let (s,i)=battler_at(id);b.battler(s,i).mon.hp}).collect();let action=Action {side,slot,move_name:name.into(),target_side:side,target:slot,is_switch:false,is_item:false,item:None};b.execute_action(&dex,&chart,&action);
        assert_eq!(stage_of(&b.battler(side,slot).stages,stat),old);assert!(b.live_strike.as_ref().unwrap().stat_boost.as_ref().unwrap().precommit);
        let mut input=InputState::new();let mut movie=false;let mut graphical=false;let mut failure_pause=0;let mut typed_wait=0;let mut reached=false;
        for _ in 0..4000 {
            let page=b.live_strike.as_ref().unwrap();if page.phase==DoubleStrikePhase::ImmunityScan {reached=true;break;}
            if page.phase==DoubleStrikePhase::Text {assert_eq!(stage_of(&b.battler(side,slot).stages,stat),old);}
            else {assert_eq!(stage_of(&b.battler(side,slot).stages,stat),(old+delta).min(6));}
            movie|=page.phase==DoubleStrikePhase::UtilityAnimation;graphical|=page.phase==DoubleStrikePhase::BoostGraphical;failure_pause+=usize::from(page.phase==DoubleStrikePhase::UtilityFailurePause);
            if page.phase==DoubleStrikePhase::BoostCaptionWait && page.printer.typed() {typed_wait+=1;}
            if page.phase==DoubleStrikePhase::BoostGraphical {
                if let Some(mask)=page.anim.as_ref().unwrap().drawn_stat_change() {assert_eq!(mask.actor,actor);assert_eq!(mask.sharp,delta==2);assert!(!mask.down);}
            }
            assert_eq!(b.battler(side,slot).mon.moves[0].1,19);assert_eq!(hp,(0..4).map(|id|{let (s,i)=battler_at(id);b.battler(s,i).mon.hp}).collect::<Vec<_>>());
            input.begin_frame();b.update_live_strike(&dex,&input);
        }
        assert!(reached,"{name} actor{actor} old{old}");assert_eq!((movie,graphical),(old!=6,old!=6));assert_eq!(typed_wait,65);assert_eq!(failure_pause,if old==6 && name!="DEFENSE_CURL" {32}else{0});
        if name=="DEFENSE_CURL" {assert!(b.battler(side,slot).defense_curl);}
      }}
    }
}

#[test]
fn minimize_marker_obeys_gate_caps_and_live_stat_controller_all_roles() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    for actor in 0..4 {for cap in [false,true] {
        let mut b=result_wait_fixture(&dex,1,"MINIMIZE");b.live_action_callbacks=true;let (side,slot)=battler_at(actor);
        b.battler_mut(side,slot).mon.moves=vec![("MINIMIZE".into(),20)];b.battler_mut(side,slot).stages.evasion=if cap {6}else{0};
        let a=Action {side,slot,move_name:"MINIMIZE".into(),target_side:side,target:slot,is_switch:false,is_item:false,item:None};b.execute_action(&dex,&chart,&a);
        assert!(b.battler(side,slot).minimized);assert_eq!(b.battler(side,slot).stages.evasion,if cap {6}else{0});
        advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::BoostCaptionWait);assert_eq!(b.battler(side,slot).stages.evasion,if cap {6}else{1});assert!(b.battler(side,slot).minimized);
    }}
    let mut b=result_wait_fixture(&dex,1,"MINIMIZE");b.live_action_callbacks=false;b.current_move_obeyed=false;
    let a=Action {side:Side::Player,slot:0,move_name:"MINIMIZE".into(),target_side:Side::Player,target:0,is_switch:false,is_item:false,item:None};
    b.execute_action_checked(&dex,&chart,&a,true,true);assert!(!b.player[0].minimized);assert_eq!(b.player[0].stages.evasion,1,"called non-obeying move still changes evasion");
    b.execute_action(&dex,&chart,&a);assert!(b.player[0].minimized,"normal new action resets obeyed context");
}

#[test]
fn minimize_marker_survives_haze_but_not_switch_baton_or_faint() {
    let dex=Pokedex::load();let chart=TypeChart::load();let mut b=result_wait_fixture(&dex,1,"MINIMIZE");b.live_action_callbacks=false;
    execute_fixture_hit(&mut b,&dex,&chart,"MINIMIZE");assert!(b.player[0].minimized);
    b.enemy[0].mon.moves=vec![("HAZE".into(),20)];let a=Action {side:Side::Enemy,slot:0,move_name:"HAZE".into(),target_side:Side::Enemy,target:0,is_switch:false,is_item:false,item:None};b.execute_action(&dex,&chart,&a);assert!(b.player[0].minimized);assert_eq!(b.player[0].stages.evasion,0);
    let fresh=DoubleBattler::switch_in(Mon::new(&dex,"POLIWAG",30,&["TACKLE"]));b.install_battler(Side::Player,0,fresh,true);assert!(!b.player[0].minimized,"original Baton status3 mask excludes MINIMIZED");
    b.player[0].minimized=true;b.clear_fainted_battler(&dex,Side::Player,0);assert!(!b.player[0].minimized);
    assert!(!DoubleBattler::switch_in(Mon::new(&dex,"POLIWAG",30,&["TACKLE"])).minimized);
}

#[test]
fn minimize_stomp_multiplier_matches_double_base_damage_without_extra_rng() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    for name in ["STOMP","BODY_SLAM"] {for actor in 0..4 {for seed in 0..32 {
        let (side,slot)=battler_at(actor);let target=actor^1;let (ts,ti)=battler_at(target);
        let action=Action {side,slot,move_name:name.into(),target_side:ts,target:ti,is_switch:false,is_item:false,item:None};let mv=dex.move_(name).unwrap();let mut values=Vec::new();
        for minimized in [false,true] {
            let mut b=result_wait_fixture(&dex,seed,name);b.battler_mut(ts,ti).minimized=minimized;b.battler_mut(ts,ti).mon.ability=Some("SHELL_ARMOR".into());
            let mut matched=b.match_strike(&dex,&chart,&action,ts,ti,mv,false,None,true,None,&mut 0).unwrap();
            matched.dmg=if !minimized && name=="STOMP" {200}else{100};
            let hit=b.calculate_strike(&dex,&chart,matched).unwrap();values.push((hit.dmg,b.rng.state(),b.rng.calls()));
        }
        assert_eq!(values[0],values[1],"{name} actor{actor} seed{seed}");
    }}}
}

fn execute_fixture_hit(b:&mut DoubleBattle,dex:&Pokedex,chart:&TypeChart,name:&str) {
    let action=Action {side:Side::Player,slot:0,move_name:name.into(),target_side:Side::Enemy,target:0,is_switch:false,is_item:false,item:None};
    b.execute_action(dex,chart,&action);
}

#[test]
fn refresh_updates_only_the_users_party_data_and_waits_to_redraw_the_badge() {
    let dex = Pokedex::load();
    let chart = TypeChart::load();
    for actor in 0..4 {
        let (side, slot) = battler_at(actor);
        let mut b = result_wait_fixture(&dex, 1, "REFRESH");
        b.live_action_callbacks = true;
        let mon = b.battler_mut(side, slot);
        mon.mon.moves = vec![("REFRESH".into(), 20)];
        mon.mon.status = Some(StatusCondition::Poison);
        mon.status = StatusCondition::Poison;
        mon.toxic = 3;
        let action = Action { side, slot, move_name: "REFRESH".into(), target_side: side, target: slot,
                              is_switch: false, is_item: false, item: None };
        b.execute_action(&dex, &chart, &action);
        advance_to_strike_phase(&mut b, &dex, &chart, DoubleStrikePhase::RefreshData);
        assert_eq!(b.battler(side, slot).status, StatusCondition::None);
        assert_eq!(b.battler(side, slot).mon.status, Some(StatusCondition::Poison));
        advance_to_strike_phase(&mut b, &dex, &chart, DoubleStrikePhase::UtilityAnimation);
        assert_eq!(b.battler(side, slot).mon.status, Some(StatusCondition::None));
        assert_eq!(b.shown_box_status(side, slot), Some(StatusCondition::Poison));
        assert_eq!(b.battler(side, slot).toxic, 0);
        advance_to_strike_phase(&mut b, &dex, &chart, DoubleStrikePhase::RefreshIcon);
        assert_eq!(b.shown_box_status(side, slot), Some(StatusCondition::Poison));
        advance_to_strike_phase(&mut b, &dex, &chart, DoubleStrikePhase::RefreshIconController);
        assert_eq!(b.shown_box_status(side, slot), Some(StatusCondition::None));
        assert_eq!(b.battler(side, slot).mon.moves[0].1, 19);
    }
}

#[test]
fn live_double_critical_and_result_waits_hold_secondary_contact_rng_and_later_pp() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    let mut b=result_wait_fixture(&dex,7,"THUNDER_PUNCH");
    execute_fixture_hit(&mut b,&dex,&chart,"THUNDER_PUNCH");
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::DataHp);
    assert!(b.live_strike.as_ref().unwrap().prepared.as_ref().unwrap().critical);
    assert_eq!(b.live_strike.as_ref().unwrap().prepared.as_ref().unwrap().eff,20);
    let mut input=InputState::new();input.begin_frame();b.update_ui(&dex,&chart,&input);
    assert!(b.enemy[0].mon.hp<500);let hp=b.enemy[0].mon.hp;let rng=(b.rng.state(),b.rng.calls());
    let mut critical=0;let mut result=0;
    for _ in 0..2000 {
        let page=b.live_strike.as_ref().unwrap();
        if page.phase==DoubleStrikePhase::Effects {break;}
        if page.phase==DoubleStrikePhase::CriticalWait && page.printer.typed() {critical+=1;}
        if page.phase==DoubleStrikePhase::ResultWait && page.printer.typed() {result+=1;}
        assert_eq!((b.rng.state(),b.rng.calls()),rng);
        assert_eq!(b.player[0].status,StatusCondition::None);assert_eq!(b.enemy[0].status,StatusCondition::None);
        assert_eq!(b.player[1].mon.moves[0].1,35);assert_eq!(b.enemy[0].mon.hp,hp);
        assert!(!b.page(),"input cannot pop the active script controller");
        input.begin_frame();input.press(GbButton::A);b.update_ui(&dex,&chart,&input);
    }
    assert_eq!((critical,result),(65,65),"controller return + waitmessage64 for each caption");
    assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::Effects);
    input.begin_frame();b.update_ui(&dex,&chart,&input);
    assert!(b.rng.calls()>rng.1,"secondary status only runs after both waits");
    assert_eq!(b.player[0].status,StatusCondition::None,"STATIC still waits for contact");
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::Contact);
    input.begin_frame();b.update_ui(&dex,&chart,&input);
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::AfterHit);
}

fn finish_post_caption(b:&mut DoubleBattle,dex:&Pokedex,chart:&TypeChart,check:impl Fn(&DoubleBattle))->u32 {
    let mut input=InputState::new();let mut typed=0;
    for _ in 0..2000 {
        let phase=b.live_strike.as_ref().unwrap().phase;
        if phase==DoubleStrikePhase::ImmunityScan && b.next_immunity_cure().is_none() {
            input.begin_frame();b.update_ui(dex,chart,&input);continue;
        }
        if !matches!(phase,DoubleStrikePhase::PostMessageRegister|DoubleStrikePhase::PostMessageWait|DoubleStrikePhase::StatusAnimation|DoubleStrikePhase::StatusAnimationController|DoubleStrikePhase::StatusIcon|DoubleStrikePhase::StatusIconController) {return typed;}
        check(b);
        if phase==DoubleStrikePhase::PostMessageWait && b.live_strike.as_ref().unwrap().printer.typed() {typed+=1;}
        assert!(!b.page());
        input.begin_frame();input.press(GbButton::A);b.update_ui(dex,chart,&input);
    }
    panic!("post-hit caption did not finish");
}

fn queue_status_fixture(b:&mut DoubleBattle,id:usize,label:&'static str,major:bool) {
    let mut page=b.live_strike.take().unwrap();let before=b.begin_live_post_stage();
    let (side,slot)=battler_at(id);
    if major {b.battler_mut(side,slot).status=StatusCondition::Burn;}
    b.messages.push("Synthetic status caption!".into());
    b.record_status_visual(side,slot,label,major);
    b.finish_live_post_stage(&mut page,before,DoubleStrikePhase::UserHp);b.live_strike=Some(page);
}

#[test]
fn live_double_all_major_status_animations_bind_four_roles_and_publish_icon_after_wait() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    for (status,label) in [(StatusCondition::Poison,"Status_Poison"),(StatusCondition::Burn,"Status_Burn"),
        (StatusCondition::Paralysis,"Status_Paralysis"),(StatusCondition::Freeze,"Status_Freeze"),(StatusCondition::Sleep(3),"Status_Sleep")] {
        for id in 0..4 {
            let mut b=result_wait_fixture(&dex,1,"SCRATCH");b.enemy[0].mon.ability=Some("NONE".into());
            execute_fixture_hit(&mut b,&dex,&chart,"SCRATCH");
            advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::Effects);
            let mut page=b.live_strike.take().unwrap();let before=b.begin_live_post_stage();let (side,slot)=battler_at(id);
            b.battler_mut(side,slot).status=status;b.messages.push("Synthetic status caption!".into());
            b.record_major_status_visual(side,slot,status);b.finish_live_post_stage(&mut page,before,DoubleStrikePhase::UserHp);b.live_strike=Some(page);
            assert_eq!(b.shown_box_status(side,slot),None);
            let mut input=InputState::new();input.begin_frame();b.update_ui(&dex,&chart,&input);
            let page=b.live_strike.as_ref().unwrap();assert_eq!(page.phase,DoubleStrikePhase::StatusAnimation);
            assert_eq!(page.status_visual.unwrap().label,label);
            let anim=page.status_anim.as_ref().unwrap();let center=[(32,80),(200,40),(90,88),(152,32)][id];
            assert_eq!((anim.anchor(0).x,anim.anchor(0).y),center);assert_eq!((anim.anchor(1).x,anim.anchor(1).y),center);
            let mut typed=0;let mut saw_animation=false;
            for _ in 0..3000 {
                let page=b.live_strike.as_ref().unwrap();if page.phase==DoubleStrikePhase::StatusIcon {break;}
                saw_animation|=page.phase==DoubleStrikePhase::StatusAnimation;
                assert_eq!(b.shown_box_status(side,slot),None,"logical status is not the shown badge");
                assert_eq!(b.battler(side,slot).status,status);assert_eq!(b.player[1].mon.moves[0].1,35);
                if page.phase==DoubleStrikePhase::PostMessageWait && page.printer.typed() {typed+=1;}
                assert!(!b.page());input.begin_frame();input.press(GbButton::A);b.update_ui(&dex,&chart,&input);
            }
            assert!(saw_animation);assert_eq!(typed,65);assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::StatusIcon);
            input.begin_frame();b.update_ui(&dex,&chart,&input);
            assert_eq!(b.shown_box_status(side,slot),Some(status));assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::StatusIconController);
            input.begin_frame();b.update_ui(&dex,&chart,&input);assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::UserHp);
            assert!(b.status_visual_capture.is_none());
        }
    }
}

#[test]
fn live_double_status_animation_skips_substitute_and_semi_invulnerability_but_updates_badge() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    for semi in [false,true] {
        let mut b=result_wait_fixture(&dex,1,"SCRATCH");
        execute_fixture_hit(&mut b,&dex,&chart,"SCRATCH");advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::Effects);
        if semi {
            b.player[0].charging=true;b.player[0].locked_action=Some(Action {side:Side::Player,slot:0,move_name:"FLY".into(),target_side:Side::Enemy,target:0,is_switch:false,is_item:false,item:None});
        } else {b.player[0].sub_hp=10;}
        queue_status_fixture(&mut b,0,"Status_Burn",true);
        assert_eq!(b.shown_box_status(Side::Player,0),None);
        assert_eq!(finish_post_caption(&mut b,&dex,&chart,|b|assert!(b.live_strike.as_ref().unwrap().status_anim.is_none())),65);
        assert_eq!(b.shown_box_status(Side::Player,0),Some(StatusCondition::Burn));
    }
}

#[test]
fn live_double_volatile_status_animation_preserves_existing_major_badge() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    for label in ["Status_Confusion","Status_Infatuation"] {
        let mut b=result_wait_fixture(&dex,1,"SCRATCH");execute_fixture_hit(&mut b,&dex,&chart,"SCRATCH");
        advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::Effects);
        b.player[1].status=StatusCondition::Burn;
        if label=="Status_Confusion" {b.player[1].confusion=3;} else {b.player[1].infatuated=true;}
        queue_status_fixture(&mut b,2,label,false);
        assert_eq!(finish_post_caption(&mut b,&dex,&chart,|b|assert_eq!(b.shown_box_status(Side::Player,1),Some(StatusCondition::Burn))),65);
        assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::UserHp);
    }
}

#[test]
fn live_double_immune_status_caption_has_no_status_animation_event() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    let mut b=result_wait_fixture(&dex,1,"ZAP_CANNON");b.enemy[0].mon.ability=Some("LIMBER".into());
    execute_fixture_hit(&mut b,&dex,&chart,"ZAP_CANNON");advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::Effects);
    let mut input=InputState::new();input.begin_frame();b.update_ui(&dex,&chart,&input);
    assert_eq!(b.enemy[0].status,StatusCondition::None);assert!(b.live_strike.as_ref().unwrap().post_visuals.iter().all(Option::is_none));
    assert_eq!(finish_post_caption(&mut b,&dex,&chart,|b|assert!(b.live_strike.as_ref().unwrap().status_anim.is_none())),65);
}

#[test]
fn live_double_rider_caption_precedes_target_synchronize_reflection() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    let mut b=result_wait_fixture(&dex,1,"POISON_FANG");
    b.player[0].mon.ability=Some("SERENE_GRACE".into());b.enemy[0].mon.ability=Some("SYNCHRONIZE".into());
    execute_fixture_hit(&mut b,&dex,&chart,"POISON_FANG");
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::Effects);
    let mut input=InputState::new();input.begin_frame();b.update_ui(&dex,&chart,&input);
    assert_eq!(b.enemy[0].status,StatusCondition::Poison);assert_eq!(b.enemy[0].toxic,1);
    assert_eq!(b.player[0].status,StatusCondition::None);assert_eq!(b.live_strike.as_ref().unwrap().synchronize_target.len(),1);
    assert!(b.synchronize_capture.is_none());let rng=(b.rng.state(),b.rng.calls());
    assert_eq!(finish_post_caption(&mut b,&dex,&chart,|b| {
        assert_eq!(b.player[0].status,StatusCondition::None);
        assert_eq!((b.rng.state(),b.rng.calls()),rng);assert_eq!(b.player[1].mon.moves[0].1,35);
    }),65);
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::SynchronizeTarget);
    assert_eq!(b.player[0].status,StatusCondition::None);
    input.begin_frame();b.update_ui(&dex,&chart,&input);
    assert_eq!(b.player[0].status,StatusCondition::Poison);assert_eq!(b.player[0].toxic,0);
    assert_eq!(finish_post_caption(&mut b,&dex,&chart,|b|assert_eq!((b.rng.state(),b.rng.calls()),rng)),65);
    assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::Contact);
}

#[test]
fn live_double_contact_caption_precedes_attacker_synchronize_and_shell_bell() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    let mut b=result_wait_fixture(&dex,0,"SCRATCH");
    b.player[0].mon.ability=Some("SYNCHRONIZE".into());b.enemy[0].mon.ability=Some("FLAME_BODY".into());
    b.player[0].mon.held_item=Some("SHELL_BELL".into());b.player[0].mon.hp-=20;let hp=b.player[0].mon.hp;
    execute_fixture_hit(&mut b,&dex,&chart,"SCRATCH");
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::Contact);
    let before=b.rng.calls();let mut input=InputState::new();input.begin_frame();b.update_ui(&dex,&chart,&input);
    assert_eq!(b.player[0].status,StatusCondition::Burn);assert_eq!(b.enemy[0].status,StatusCondition::None);
    assert_eq!(b.rng.calls(),before+1);assert_eq!(b.live_strike.as_ref().unwrap().synchronize_attacker.len(),1);
    let rng=(b.rng.state(),b.rng.calls());
    assert_eq!(finish_post_caption(&mut b,&dex,&chart,|b| {
        assert_eq!(b.player[0].mon.hp,hp);assert_eq!(b.enemy[0].status,StatusCondition::None);
        assert_eq!((b.rng.state(),b.rng.calls()),rng);assert_eq!(b.player[1].mon.moves[0].1,35);
    }),65);
    assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::SynchronizeAttacker);
    input.begin_frame();b.update_ui(&dex,&chart,&input);
    assert_eq!(b.enemy[0].status,StatusCondition::Burn);assert_eq!(b.player[0].mon.hp,hp);
    assert_eq!(finish_post_caption(&mut b,&dex,&chart,|b|assert_eq!(b.player[0].mon.hp,hp)),65);
    assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::AttackerItem);
    input.begin_frame();b.update_ui(&dex,&chart,&input);
    assert_eq!(b.player[0].mon.hp,hp,"held-item animation/caption still precede healing");
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::PostHpData);
    assert_eq!(b.player[0].mon.hp,hp);input.begin_frame();b.update_ui(&dex,&chart,&input);
    assert!(b.player[0].mon.hp>hp,"Shell Bell commits after its healthbar");
}

#[test]
fn live_double_rough_skin_caption_blocks_shell_bell_healing() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    let mut b=result_wait_fixture(&dex,1,"SCRATCH");
    b.enemy[0].mon.ability=Some("ROUGH_SKIN".into());b.player[0].mon.held_item=Some("SHELL_BELL".into());
    b.player[0].mon.hp-=20;let hp=b.player[0].mon.hp;
    execute_fixture_hit(&mut b,&dex,&chart,"SCRATCH");
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::Contact);
    let mut input=InputState::new();input.begin_frame();b.update_ui(&dex,&chart,&input);
    assert_eq!(b.player[0].mon.hp,hp,"Rough Skin is held before its healthbar");
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::PostHpData);
    input.begin_frame();b.update_ui(&dex,&chart,&input);
    let hurt=b.player[0].mon.hp;assert!(hurt<hp);let rng=(b.rng.state(),b.rng.calls());
    assert_eq!(finish_post_caption(&mut b,&dex,&chart,|b| {
        assert_eq!(b.player[0].mon.hp,hurt);assert_eq!((b.rng.state(),b.rng.calls()),rng);
    }),65);
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::AttackerItem);
    assert_eq!(b.player[0].mon.hp,hurt);
    input.begin_frame();b.update_ui(&dex,&chart,&input);assert_eq!(b.player[0].mon.hp,hurt);
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::PostHpData);
    input.begin_frame();b.update_ui(&dex,&chart,&input);assert!(b.player[0].mon.hp>hurt);
}

#[test]
fn live_double_recoil_drain_and_ooze_scroll_before_hp_tracking_commits() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    for (name,ability,harmful) in [("TAKE_DOWN","NONE",true),("DOUBLE_EDGE","NONE",true),
        ("ABSORB","NONE",false),("ABSORB","LIQUID_OOZE",true),("DREAM_EATER","LIQUID_OOZE",false)] {
        let mut b=result_wait_fixture(&dex,1,name);b.enemy[0].mon.ability=Some(ability.into());
        if name=="DREAM_EATER" {b.enemy[0].status=StatusCondition::Sleep(3);}
        b.player[0].mon.hp-=30;let hp=b.player[0].mon.hp;
        execute_fixture_hit(&mut b,&dex,&chart,name);advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::UserHp);
        b.player[0].bide_phase=1;let mut input=InputState::new();input.begin_frame();b.update_ui(&dex,&chart,&input);
        assert_eq!(b.player[0].mon.hp,hp);assert_eq!(b.player[0].bide_stored,0);
        let target=b.live_strike.as_ref().unwrap().hp_effect.as_ref().unwrap().target;
        assert_eq!(target<hp,harmful);let mut moved=false;
        for _ in 0..1000 {
            let page=b.live_strike.as_ref().unwrap();if page.phase==DoubleStrikePhase::PostHpData {break;}
            moved|=page.post_hp_bar.as_ref().unwrap().shown!=hp;
            assert_eq!(b.player[0].mon.hp,hp);assert_eq!(b.player[0].bide_stored,0);assert_eq!(b.player[1].mon.moves[0].1,35);
            input.begin_frame();b.update_ui(&dex,&chart,&input);
        }
        assert!(moved);assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::PostHpData);
        input.begin_frame();b.update_ui(&dex,&chart,&input);assert_eq!(b.player[0].mon.hp,target);
        if harmful {assert!(b.player[0].bide_stored>0);} else {assert_eq!(b.player[0].bide_stored,0);}
        if ability=="LIQUID_OOZE" && name!="DREAM_EATER" {assert!(b.player[0].took_spec>0);}
        else {assert_eq!((b.player[0].took_phys,b.player[0].took_spec),(0,0));}
    }
}

#[test]
fn live_double_shell_bell_waits_for_item_movie_caption_and_healthbar() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    let mut b=result_wait_fixture(&dex,1,"SCRATCH");b.enemy[0].mon.ability=Some("NONE".into());
    b.player[0].mon.held_item=Some("SHELL_BELL".into());b.player[0].mon.hp-=30;let hp=b.player[0].mon.hp;
    execute_fixture_hit(&mut b,&dex,&chart,"SCRATCH");advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::AttackerItem);
    let mut input=InputState::new();input.begin_frame();b.update_ui(&dex,&chart,&input);
    assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::PostHpAnimation);
    assert_eq!(b.live_strike.as_ref().unwrap().hp_anim.as_ref().unwrap().script_label(),"General_HeldItemEffect");
    let target=b.live_strike.as_ref().unwrap().hp_effect.as_ref().unwrap().target;let mut typed=0;let mut movie=false;let mut bar=false;
    for _ in 0..3000 {
        let page=b.live_strike.as_ref().unwrap();if page.phase==DoubleStrikePhase::PostHpData {break;}
        movie|=page.phase==DoubleStrikePhase::PostHpAnimation;bar|=page.phase==DoubleStrikePhase::PostHpBar;
        if page.phase==DoubleStrikePhase::PostHpCaptionWait && page.printer.typed() {typed+=1;}
        assert_eq!(b.player[0].mon.hp,hp);assert_eq!(b.player[1].mon.moves[0].1,35);
        input.begin_frame();input.press(GbButton::A);b.update_ui(&dex,&chart,&input);
    }
    assert!(movie && bar);assert_eq!(typed,65);assert_eq!(b.player[0].mon.hp,hp);
    input.begin_frame();b.update_ui(&dex,&chart,&input);assert_eq!(b.player[0].mon.hp,target);
    assert_eq!(b.live_strike.as_ref().unwrap().bell_record,0);assert!(b.messages.is_empty(),"no duplicate heal caption after datahpupdate");
    assert_eq!(b.player[0].mon.held_item.as_deref(),Some("SHELL_BELL"));
}

#[test]
fn live_double_rough_skin_overkill_is_tracked_once_and_shell_bell_cannot_revive() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    let mut b=result_wait_fixture(&dex,1,"SCRATCH");b.enemy[0].mon.ability=Some("ROUGH_SKIN".into());
    b.player[0].mon.hp=1;b.player[0].mon.held_item=Some("SHELL_BELL".into());
    execute_fixture_hit(&mut b,&dex,&chart,"SCRATCH");advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::Contact);
    b.player[0].bide_phase=1;b.player[0].took_phys=7;b.player[0].took_spec=9;
    let chip=abilities::rough_skin_damage(b.player[0].mon.max_hp);let mut input=InputState::new();input.begin_frame();b.update_ui(&dex,&chart,&input);
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::PostHpData);
    assert_eq!(b.player[0].mon.hp,1);assert_eq!(b.player[0].bide_stored,0);assert!(!b.player[0].faint_announced);
    input.begin_frame();b.update_ui(&dex,&chart,&input);
    assert_eq!(b.player[0].mon.hp,0);assert_eq!(b.player[0].bide_stored,u32::from(chip));
    assert_eq!((b.player[0].took_phys,b.player[0].took_spec),(7,9));
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::AttackerItem);
    assert_eq!(b.player[0].bide_stored,0,"faint cleanup cancels Bide after the damage was recorded");input.begin_frame();b.update_ui(&dex,&chart,&input);
    assert_eq!(b.player[0].mon.hp,0);assert!(b.live_strike.as_ref().unwrap().hp_effect.is_none());
}

#[test]
fn native_double_faint_clear_removes_field_effects_and_locks_but_keeps_damage_and_party_data() {
    let dex=Pokedex::load();
    for id in 0..4 {
        let mut b=result_wait_fixture(&dex,1,"SCRATCH");let (side,slot)=battler_at(id);
        let mon=b.battler(side,slot).mon.clone();let original_types=mon.type_ids.clone();
        {
            let v=b.battler_mut(side,slot);v.mon.hp=0;v.mon.type_ids=vec![dex.type_id("TYPE_GHOST").unwrap()];
            v.status=StatusCondition::Poison;v.toxic=9;v.stages.attack=6;v.stages.evasion=-6;
            v.confusion=3;v.bound=4;v.wrap_move=Some("WRAP".into());v.bound_by=Some((side.other(),0));
            v.trapped=true;v.trapped_by=Some((side.other(),0));v.charge=2;v.flinched=true;
            v.recharging=true;v.charging=true;v.rampage_left=3;v.uproar=2;v.rollout_count=3;
            v.bide_phase=2;v.bide_stored=99;v.defense_curl=true;v.fury_count=3;
            v.encored=Some(("SCRATCH".into(),3));v.disabled=Some(("SCRATCH".into(),4));v.taunted=2;v.tormented=true;
            v.imprison=true;v.snatch=true;v.magic_coat=true;v.protected=true;v.endured=true;v.helping_hand=true;
            v.sub_hp=22;v.protect_uses=3;v.stockpile=3;v.focus_energy=true;v.mud_sport=true;v.water_sport=true;
            v.rooted=true;v.seeded=true;v.seeded_by=Some((side.other(),0));v.perish=2;v.nightmare=true;v.cursed=true;
            v.grudge=true;v.destiny_bond=true;v.always_hit=2;v.sure_hit_by=Some((side.other(),0));
            v.truant_slack=true;v.truant_late_entry=true;v.foresight=true;v.yawn=2;v.flash_fire=true;
            v.choiced=Some("SCRATCH".into());v.last_move=Some("SCRATCH".into());v.last_printed_move=v.last_move.clone();
            v.last_hit_move=Some("TACKLE".into());v.last_hit_type=Some(0);v.last_hit_by=Some((side.other(),0));
            v.took_phys=7;v.took_spec=9;v.physical_source=Some((side.other(),0));v.special_source=Some((side.other(),1));
        }
        b.clear_fainted_battler(&dex,side,slot);let v=b.battler(side,slot);
        assert_eq!(v.status,StatusCondition::None);assert_eq!((v.stages.attack,v.stages.evasion),(0,0));
        assert_eq!(v.mon.type_ids,original_types);assert_eq!(v.mon.hp,0);assert_eq!(v.mon.moves,mon.moves);
        assert_eq!((v.took_phys,v.took_spec),(7,9));assert_eq!(v.physical_source,Some((side.other(),0)));
        assert_eq!(v.special_source,Some((side.other(),1)));
        assert!(!v.mud_sport && !v.water_sport && !v.rooted && !v.imprison && !v.flash_fire);
        assert_eq!((v.confusion,v.bound,v.charge,v.toxic,v.yawn,v.perish,v.stockpile,v.protect_uses),(0,0,0,0,0,0,0,0));
        assert!(v.encored.is_none() && v.disabled.is_none() && v.choiced.is_none() && v.forced_action().is_none());
        assert!(!v.protected && !v.endured && !v.helping_hand && !v.focus_energy && !v.foresight && !v.tormented);
        assert!(!v.seeded && !v.nightmare && !v.cursed && !v.grudge && !v.destiny_bond && !v.recharging);
        assert_eq!((v.sub_hp,v.bide_stored,v.rollout_count,v.fury_count),(0,0,0,0));
        assert!(v.last_move.is_none() && v.last_hit_move.is_none() && v.last_hit_type.is_none() && v.last_hit_by.is_none());
        assert_eq!(v.first_turn,2);assert!(!v.truant_slack && !v.truant_late_entry);
    }
}

#[test]
fn native_double_faint_clear_only_unlinks_marks_owned_by_the_departing_battler() {
    let dex=Pokedex::load();let mut b=result_wait_fixture(&dex,1,"SCRATCH");
    for slot in 0..2 {
        let v=&mut b.enemy[slot];v.trapped=true;v.trapped_by=Some((Side::Player,slot));
        v.bound=3;v.bound_by=Some((Side::Player,slot));v.infatuated=true;v.infatuated_by=Some((Side::Player,slot));
        v.seeded=true;v.seeded_by=Some((Side::Player,0));v.last_hit_move=Some("TACKLE".into());
    }
    b.player[0].mon.hp=0;b.clear_fainted_battler(&dex,Side::Player,0);
    assert!(!b.enemy[0].trapped && !b.enemy[0].infatuated);assert_eq!(b.enemy[0].bound,0);
    assert!(b.enemy[1].trapped && b.enemy[1].infatuated);assert_eq!(b.enemy[1].bound,3);
    assert!(b.enemy.iter().all(|v|v.seeded && v.seeded_by==Some((Side::Player,0))));
    assert!(b.enemy.iter().all(|v|v.last_hit_move.as_deref()==Some("TACKLE")));
}

#[test]
fn native_double_faint_clear_transform_flag_does_not_persist_temporary_moves_or_pp() {
    let dex=Pokedex::load();let mut b=shared(&dex,[(400,"NONE"),(300,"NONE"),(200,"NONE"),(100,"NONE")]);
    let original=b.player[0].mon.clone();b.player[0].pre_transform=Some(original.clone());
    b.player[0].transformed=true;b.player[0].picture_personality=Some(42);
    b.player[0].mon.moves=vec![(original.moves[0].0.clone(),1)];b.player[0].mon.hp=0;
    b.clear_fainted_battler(&dex,Side::Player,0);assert!(!b.player[0].transformed);
    assert_eq!(b.player[0].persistent_moves(),original.moves);
    b.store_battler(0);assert_eq!(b.player_party[0].moves,original.moves);
    assert_eq!(b.player_party[0].hp,0);assert_eq!(b.player_party[0].status,Some(StatusCondition::None));
}

#[test]
fn native_double_synchronize_paralysis_text_uses_original_party_names_after_transform() {
    let dex=Pokedex::load();let mut b=result_wait_fixture(&dex,1,"SCRATCH");
    b.player[0].pre_transform=Some(Mon::new(&dex,"DITTO",30,&["TRANSFORM"]));
    b.player[0].transformed=true;b.player[0].mon.ability=Some("SYNCHRONIZE".into());
    b.enemy[0].pre_transform=Some(Mon::new(&dex,"POLIWAG",30,&["TACKLE"]));
    b.enemy[0].transformed=true;b.enemy[0].mon.species="PIKACHU".into();
    b.synchronize_reflect(&dex,false,Side::Player,0,Side::Enemy,0,&StatusCondition::Paralysis);
    assert_eq!(b.messages,vec!["DITTO's SYNCHRONIZE\nparalyzed Foe POLIWAG!\\lIt may be unable to move!"]);
}

#[test]
fn live_double_skill_swap_acquires_immunity_and_cures_before_next_action_and_icon() {
    let dex=Pokedex::load();let chart=TypeChart::load();let mut b=result_wait_fixture(&dex,1,"SKILL_SWAP");
    b.player[0].mon.ability=Some("BLAZE".into());b.player[0].status=StatusCondition::Burn;b.player[0].mon.status=Some(StatusCondition::Burn);
    b.player_party[0].status=Some(StatusCondition::Burn);let original_party_hp=b.player_party[0].hp;let original_party_moves=b.player_party[0].moves.clone();
    b.player[1].mon.ability=Some("WATER_VEIL".into());let partner=b.player[1].mon.moves.clone();let hp=b.player[0].mon.hp;
    let action=Action {side:Side::Player,slot:0,move_name:"SKILL_SWAP".into(),target_side:Side::Player,target:1,is_switch:false,is_item:false,item:None};
    b.execute_action(&dex,&chart,&action);assert_eq!(b.player[0].mon.ability.as_deref(),Some("BLAZE"));
    assert_eq!(b.live_strike.as_ref().unwrap().printer.lines().len(),2);
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::UtilityAnimation);
    assert_eq!(b.player[0].mon.ability.as_deref(),Some("WATER_VEIL"));assert_eq!(b.player[1].mon.ability.as_deref(),Some("BLAZE"));
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::ImmunityScan);
    assert_eq!(b.player[0].status,StatusCondition::Burn);let mut input=InputState::new();input.begin_frame();b.update_ui(&dex,&chart,&input);
    assert_eq!(b.player[0].status,StatusCondition::None);assert_eq!(b.player_party[0].status,Some(StatusCondition::Burn));
    assert_eq!(b.shown_box_status(Side::Player,0),Some(StatusCondition::Burn));
    input.begin_frame();b.update_ui(&dex,&chart,&input);assert_eq!(b.player_party[0].status,Some(StatusCondition::None));
    assert_eq!(b.player_party[0].hp,original_party_hp);assert_eq!(b.player_party[0].moves,original_party_moves);
    assert_eq!(b.shown_box_status(Side::Player,0),Some(StatusCondition::Burn));
    let mut typed=0;
    for _ in 0..1000 {
        let p=b.live_strike.as_ref().unwrap();if p.phase==DoubleStrikePhase::ImmunityIcon {break;}
        if p.phase==DoubleStrikePhase::ImmunityCaptionWait && p.printer.typed() {typed+=1;}
        assert_eq!(b.shown_box_status(Side::Player,0),Some(StatusCondition::Burn));assert_eq!(b.player[1].mon.moves,partner);assert_eq!(b.player[0].mon.hp,hp);
        input.begin_frame();input.press(GbButton::A);b.update_ui(&dex,&chart,&input);input.release(GbButton::A);
    }
    assert_eq!(typed,65);input.begin_frame();b.update_ui(&dex,&chart,&input);
    assert!(matches!(b.shown_box_status(Side::Player,0),None|Some(StatusCondition::None)));
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::AfterHit);assert_eq!(b.player[1].mon.moves,partner);
}

#[test]
fn native_double_immunity_scan_clears_seven_ability_states_in_all_four_roles_without_rng_or_hp() {
    let dex=Pokedex::load();
    for id in 0..4 {for (ability,status,reason) in [
        ("IMMUNITY",StatusCondition::Poison,"poison"),("LIMBER",StatusCondition::Paralysis,"paralysis"),
        ("INSOMNIA",StatusCondition::Sleep(3),"sleep"),("VITAL_SPIRIT",StatusCondition::Sleep(2),"sleep"),
        ("WATER_VEIL",StatusCondition::Burn,"burn"),("MAGMA_ARMOR",StatusCondition::Freeze,"ice"),
        ("OWN_TEMPO",StatusCondition::Burn,"confusion"),("OBLIVIOUS",StatusCondition::Paralysis,"love")] {
        let mut b=result_wait_fixture(&dex,1,"SCRATCH");let (side,slot)=battler_at(id);
        {let mon=b.battler_mut(side,slot);mon.mon.ability=Some(ability.into());mon.status=status;mon.mon.status=Some(status);
            mon.toxic=if ability=="IMMUNITY" {5} else {0};mon.nightmare=matches!(status,StatusCondition::Sleep(_));
            mon.confusion=if ability=="OWN_TEMPO" {3} else {0};mon.infatuated=ability=="OBLIVIOUS";mon.infatuated_by=Some((side.other(),0));}
        let hp=b.battler(side,slot).mon.hp;let moves=b.battler(side,slot).mon.moves.clone();let rng=(b.rng.state(),b.rng.calls());
        let cure=b.next_immunity_cure().unwrap();assert_eq!(cure.battler,id);assert_eq!(cure.reason,reason);
        b.apply_immunity_cure(cure);b.write_immunity_status(cure);let mon=b.battler(side,slot);
        assert_eq!(mon.status,if matches!(ability,"OWN_TEMPO"|"OBLIVIOUS") {status} else {StatusCondition::None});
        assert_eq!(mon.toxic,0);assert!(!mon.nightmare);assert_eq!(mon.confusion,0);assert!(!mon.infatuated);
        assert_eq!(mon.mon.hp,hp);assert_eq!(mon.mon.moves,moves);assert_eq!((b.rng.state(),b.rng.calls()),rng);assert!(b.next_immunity_cure().is_none());
    }}
    let mut b=result_wait_fixture(&dex,1,"SCRATCH");b.player[0].mon.ability=Some("IMMUNITY".into());b.player[0].status=StatusCondition::None;b.player[0].toxic=4;b.player[0].mon.hp=0;
    assert_eq!(b.next_immunity_cure().unwrap().battler,0,"native scan has no alive/absent gate and sees toxic counter bits");
    b.apply_immunity_cure(b.next_immunity_cure().unwrap());assert_eq!(b.player[0].mon.hp,0);assert_eq!(b.player[0].toxic,0);
    b.player[0].mon.ability=Some("INSOMNIA".into());b.player[0].status=StatusCondition::Sleep(0);assert!(b.next_immunity_cure().is_none());
}

#[test]
fn live_double_immunity_scan_serializes_native_ids_and_restarts_at_zero_after_each_cure() {
    let dex=Pokedex::load();let chart=TypeChart::load();let mut b=result_wait_fixture(&dex,1,"SCRATCH");
    b.player[0].mon.ability=Some("IMMUNITY".into());b.player[0].status=StatusCondition::Poison;
    b.enemy[0].mon.ability=Some("OWN_TEMPO".into());b.enemy[0].confusion=3;b.enemy[0].status=StatusCondition::Burn;
    b.player[1].mon.ability=Some("INSOMNIA".into());b.player[1].status=StatusCondition::Sleep(3);b.player[1].nightmare=true;
    b.enemy[1].mon.ability=Some("OBLIVIOUS".into());b.enemy[1].infatuated=true;b.enemy[1].status=StatusCondition::Paralysis;
    execute_fixture_hit(&mut b,&dex,&chart,"SCRATCH");advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::ImmunityScan);
    let mut input=InputState::new();let mut order=Vec::new();let mut waits=Vec::new();let mut typed=0;let mut injected=false;
    for _ in 0..5000 {
        let p=b.live_strike.as_ref().unwrap();if p.phase==DoubleStrikePhase::SynchronizeAttacker {break;}
        if p.phase==DoubleStrikePhase::ImmunityDataController {
            order.push(p.immunity.unwrap().battler);
            if order.len()==2 && !injected {b.player[0].status=StatusCondition::Poison;injected=true;}
        }
        if b.live_strike.as_ref().unwrap().phase==DoubleStrikePhase::ImmunityCaptionWait && b.live_strike.as_ref().unwrap().printer.typed() {typed+=1;}
        if b.live_strike.as_ref().unwrap().phase==DoubleStrikePhase::ImmunityIcon {waits.push(typed);typed=0;}
        input.begin_frame();b.update_ui(&dex,&chart,&input);
    }
    assert_eq!(order,vec![0,1,0,2,3]);assert_eq!(waits,vec![65;5]);
    assert_eq!(b.enemy[0].status,StatusCondition::Burn);assert_eq!(b.enemy[1].status,StatusCondition::Paralysis);
    assert_eq!(b.player[1].status,StatusCondition::None);assert!(!b.player[1].nightmare);
    assert_eq!(b.player[1].mon.moves[0].1,35);assert!(!b.enemy[1].infatuated);
}

#[test]
fn live_double_skill_swap_substitute_wrappers_bind_all_four_actual_users() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    for id in 0..4 {
        let mut b=result_wait_fixture(&dex,1,"SKILL_SWAP");let (side,slot)=battler_at(id);
        {let actor=b.battler_mut(side,slot);actor.mon.moves=vec![("SKILL_SWAP".into(),20)];actor.mon.ability=Some("BLAZE".into());actor.sub_hp=20;}
        b.battler_mut(side.other(),0).mon.ability=Some("STATIC".into());
        let action=Action {side,slot,move_name:"SKILL_SWAP".into(),target_side:side.other(),target:0,is_switch:false,is_item:false,item:None};
        b.execute_action(&dex,&chart,&action);advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::AttackSubstituteOut);
        assert_eq!(b.live_strike.as_ref().unwrap().swap_anim.as_ref().unwrap().battlers[id].x,[32,200,90,152][id]);
        advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::UtilityAnimation);
        assert_eq!(b.live_strike.as_ref().unwrap().anim.as_ref().unwrap().drawn_substitute_picture(id),Some(false));
        advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::AttackSubstituteBack);
        advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::UtilityCaptionRegister);
        assert!(b.shown_substitute(side,slot,None));assert_eq!(b.battler(side,slot).sub_hp,20);
        assert_eq!(b.battler(side,slot).mon.ability.as_deref(),Some("STATIC"));
    }
}

#[test]
fn live_double_skill_swap_no_accuracy_check_honors_native_sure_hit_before_airborne_gate() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    for marked in [false,true] {
        let mut b=result_wait_fixture(&dex,1,"SKILL_SWAP");b.player[0].mon.ability=Some("BLAZE".into());
        b.enemy[0].charging=true;b.enemy[0].locked_action=Some(Action {side:Side::Enemy,slot:0,move_name:"FLY".into(),target_side:Side::Player,target:0,is_switch:false,is_item:false,item:None});
        if marked {b.enemy[0].always_hit=2;b.enemy[0].sure_hit_by=Some((Side::Player,0));}
        let rng=(b.rng.state(),b.rng.calls());execute_fixture_hit(&mut b,&dex,&chart,"SKILL_SWAP");
        advance_to_strike_phase(&mut b,&dex,&chart,if marked {DoubleStrikePhase::UtilityAnimation} else {DoubleStrikePhase::UtilityFailurePause});
        assert_eq!(b.player[0].mon.ability.as_deref(),Some(if marked {"STATIC"} else {"BLAZE"}));
        assert_eq!((b.rng.state(),b.rng.calls()),rng);
    }
}

#[test]
fn live_double_role_play_allows_trace_and_none_wonder_guard_fail_without_accuracy_draw_or_skip_pause() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    for ability in [Some("TRACE"),None,Some("NONE"),Some("WONDER_GUARD")] {
        let mut b=result_wait_fixture(&dex,1,"ROLE_PLAY");b.player[0].mon.ability=Some("BLAZE".into());b.enemy[0].mon.ability=ability.map(str::to_string);
        let rng=(b.rng.state(),b.rng.calls());execute_fixture_hit(&mut b,&dex,&chart,"ROLE_PLAY");
        if ability==Some("TRACE") {advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::UtilityAnimation);assert_eq!(b.player[0].mon.ability.as_deref(),Some("TRACE"));}
        else {
            advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::UtilityFailurePause);
            let mut input=InputState::new();for remaining in (1..=32).rev() {assert_eq!(b.live_strike.as_ref().unwrap().utility_failed_wait,remaining);input.begin_frame();input.press(GbButton::A);b.update_ui(&dex,&chart,&input);input.release(GbButton::A);}
            assert_eq!(b.player[0].mon.ability.as_deref(),Some("BLAZE"));assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::UtilityCaptionRegister);
        }
        assert_eq!((b.rng.state(),b.rng.calls()),rng);
    }
}

#[test]
fn native_double_post_hp_strings_use_original_subject_lines_and_party_identity() {
    let dex=Pokedex::load();
    for id in 0..4 {for (mv_name,ooze,expected_hp) in [
        ("TAKE_DOWN",false,75),("DOUBLE_EDGE",false,74),("ABSORB",false,90),("ABSORB",true,70),("DREAM_EATER",true,90)] {
        let mut b=result_wait_fixture(&dex,1,mv_name);let (side,slot)=battler_at(id);let target_side=side.other();
        let mut original=Mon::new(&dex,"DITTO",30,&["TRANSFORM"]);original.nickname="ACTOR".into();
        {let actor=b.battler_mut(side,slot);actor.pre_transform=Some(original);actor.mon.nickname="COPY".into();actor.mon.hp=80;actor.mon.max_hp=160;}
        {let target=b.battler_mut(target_side,0);target.mon.nickname="VICTIM".into();target.mon.ability=Some(if ooze {"LIQUID_OOZE"} else {"NONE"}.into());}
        let action=Action {side,slot,move_name:mv_name.into(),target_side,target:0,is_switch:false,is_item:false,item:None};
        let rng=(b.rng.state(),b.rng.calls());b.user_hp_before_target_faint(&action,target_side,0,dex.move_(mv_name).unwrap(),20);
        let actor=if side==Side::Enemy {"Foe ACTOR"} else {"ACTOR"};let target=if target_side==Side::Enemy {"Foe VICTIM"} else {"VICTIM"};
        let expected=if mv_name=="TAKE_DOWN" || mv_name=="DOUBLE_EDGE" {format!("{actor} is hit\nwith recoil!")}
            else if ooze && mv_name!="DREAM_EATER" {"It sucked up the\nLIQUID OOZE!".into()} else {format!("{target} had its\nenergy drained!")};
        assert_eq!(b.messages,vec![expected]);assert_eq!(b.battler(side,slot).mon.hp,expected_hp);
        assert_eq!((b.rng.state(),b.rng.calls()),rng);
    }}
}

#[test]
fn native_double_rough_skin_and_cute_charm_original_lines_name_actual_battlers() {
    let dex=Pokedex::load();let mut b=result_wait_fixture(&dex,1,"SCRATCH");
    b.player[0].mon.nickname="ACTOR".into();b.player[0].mon.hp=80;b.player[0].mon.max_hp=160;
    b.enemy[0].mon.nickname="VICTIM".into();
    let action=Action {side:Side::Player,slot:0,move_name:"SCRATCH".into(),target_side:Side::Enemy,target:0,is_switch:false,is_item:false,item:None};
    b.commit_rough_skin_hp(&action,Side::Enemy,0,"stale actor","stale defender");
    assert_eq!(b.messages,vec!["Foe VICTIM's ROUGH SKIN\nhurt ACTOR!"]);assert_eq!(b.player[0].mon.hp,70);
    b.messages.clear();b.player[0].mon.female=Some(false);b.enemy[0].mon.female=Some(true);b.enemy[0].mon.ability=Some("CUTE_CHARM".into());
    let seed=(0..10000).find(|seed|EncounterRng::new(*seed).next(3)==0).unwrap();b.rng=EncounterRng::new(seed);
    b.move_end_other_hook(&dex,&action,Side::Enemy,0,dex.move_("SCRATCH").unwrap(),20,"stale actor","stale defender");
    assert_eq!(b.messages,vec!["Foe VICTIM's CUTE CHARM\ninfatuated ACTOR!"]);assert!(b.player[0].infatuated);
}

#[test]
fn live_double_static_scroll_blocks_synchronize_and_icon_until_third_line_and_wait64() {
    let dex=Pokedex::load();let chart=TypeChart::load();let mut b=result_wait_fixture(&dex,0,"SCRATCH");
    b.player[0].mon.ability=Some("SYNCHRONIZE".into());
    execute_fixture_hit(&mut b,&dex,&chart,"SCRATCH");advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::PostMessageWait);
    let mut input=InputState::new();input.begin_frame();input.press(GbButton::A);b.update_ui(&dex,&chart,&input);
    for _ in 0..300 {input.begin_frame();b.update_ui(&dex,&chart,&input);}
    let page=b.live_strike.as_ref().unwrap();assert_eq!(page.phase,DoubleStrikePhase::PostMessageWait);assert!(page.printer.waiting());
    assert_eq!(page.printer.scroll_view(),(0,0,false));assert!(page.printer.visible_lines()[0].contains("STATIC"));
    assert_eq!(b.player[0].status,StatusCondition::Paralysis);assert_eq!(b.enemy[0].status,StatusCondition::None);
    assert!(matches!(b.shown_box_status(Side::Player,0),None|Some(StatusCondition::None)));assert_eq!(b.player[1].mon.moves[0].1,35);
    let rng=b.rng.calls();input.release(GbButton::A);input.begin_frame();b.update_ui(&dex,&chart,&input);
    input.begin_frame();input.press(GbButton::B);b.update_ui(&dex,&chart,&input);input.release(GbButton::B);
    let mut shifted=false;let mut typed=0;
    for _ in 0..2000 {
        let p=b.live_strike.as_ref().unwrap();if p.phase==DoubleStrikePhase::SynchronizeAttacker {break;}
        if p.phase==DoubleStrikePhase::PostMessageWait {
            shifted|=p.printer.scroll_view().0==1;
            if p.printer.typed() {typed+=1;assert_eq!(p.printer.visible_lines()[1],"It may be unable to move!");}
            assert!(matches!(b.shown_box_status(Side::Player,0),None|Some(StatusCondition::None)));
        }
        assert_eq!(b.enemy[0].status,StatusCondition::None);assert_eq!(b.player[1].mon.moves[0].1,35);assert_eq!(b.rng.calls(),rng);
        input.begin_frame();b.update_ui(&dex,&chart,&input);
    }
    assert!(shifted);assert_eq!(typed,65);assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::SynchronizeAttacker);
    assert_eq!(b.shown_box_status(Side::Player,0),Some(StatusCondition::Paralysis));
    input.begin_frame();b.update_ui(&dex,&chart,&input);assert_eq!(b.enemy[0].status,StatusCondition::Paralysis);
}

#[test]
fn live_double_faint_paragraph_waits_for_fresh_confirmation_and_no_extra_wait64() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    for id in 0..4 {
        let mut b=result_wait_fixture(&dex,1,"TAKE_DOWN");let (side,slot)=battler_at(id);let target_side=side.other();
        {let target=b.battler_mut(target_side,0);target.mon.hp=500;target.mon.max_hp=500;target.mon.ability=Some("NONE".into());}
        {let actor=b.battler_mut(side,slot);actor.mon.hp=1;actor.mon.moves=vec![("TAKE_DOWN".into(),20)];actor.stages.accuracy=6;}
        let partner=b.battler(side,slot^1).mon.moves.clone();let experience=b.player_party.iter().map(|m|m.exp).collect::<Vec<_>>();
        let action=Action {side,slot,move_name:"TAKE_DOWN".into(),target_side,target:0,is_switch:false,is_item:false,item:None};
        b.execute_action(&dex,&chart,&action);advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::FaintCaption);
        let mut input=InputState::new();input.begin_frame();input.press(GbButton::A);b.update_ui(&dex,&chart,&input);
        for _ in 0..300 {
            input.begin_frame();b.update_ui(&dex,&chart,&input);
            assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::FaintCaption);
            assert!(b.faint_hidden[id]);assert!(b.fainted_foes.is_empty());
            assert_eq!(b.battler(side,slot^1).mon.moves,partner);
            assert_eq!(b.player_party.iter().map(|m|m.exp).collect::<Vec<_>>(),experience);
        }
        let page=&b.live_strike.as_ref().unwrap().printer;
        assert!(page.waiting());assert_eq!(page.lines().len(),2);assert_eq!(page.lines()[1],"fainted!");
        input.release(GbButton::A);input.begin_frame();b.update_ui(&dex,&chart,&input);
        assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::FaintCaption);
        input.begin_frame();input.press(GbButton::B);b.update_ui(&dex,&chart,&input);input.release(GbButton::B);
        let mut empty=false;
        for _ in 0..24 {
            let phase=b.live_strike.as_ref().unwrap().phase;empty|=phase==DoubleStrikePhase::FaintEmpty;
            if phase==DoubleStrikePhase::FaintReturn {break;}
            input.begin_frame();b.update_ui(&dex,&chart,&input);
        }
        assert!(empty);assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::FaintReturn,"no wait64 after paragraph acknowledgement");
        assert_eq!(b.battler(side,slot^1).mon.moves,partner);
    }
}

#[test]
fn native_double_faint_caption_reads_party_identity_after_transform_cleanup() {
    let dex=Pokedex::load();let mut b=result_wait_fixture(&dex,1,"SCRATCH");
    for id in 0..4 {
        let (side,slot)=battler_at(id);b.battler_mut(side,slot).pre_transform=Some(Mon::new(&dex,"DITTO",30,&["TRANSFORM"]));
        b.battler_mut(side,slot).transformed=false;
        let expected=if side==Side::Enemy {r"Foe DITTO\nfainted!\p"} else {r"DITTO\nfainted!\p"};
        assert_eq!(b.faint_caption(side,slot),expected);
    }
}

#[test]
fn live_double_substitute_damage_caption_precedes_data_and_fade_precedes_critical_for_four_targets() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    for id in 0..4 {for broken in [false,true] {
        let mut b=result_wait_fixture(&dex,1,"SCRATCH");let (side,slot)=battler_at(id);let actor_side=side.other();
        {let target=b.battler_mut(side,slot);target.mon.hp=500;target.mon.max_hp=500;target.sub_hp=if broken {1} else {500};target.mon.ability=Some("STATIC".into());}
        {let actor=b.battler_mut(actor_side,0);actor.mon.moves=vec![("SCRATCH".into(),20)];actor.stages.accuracy=6;}
        let action=Action {side:actor_side,slot:0,move_name:"SCRATCH".into(),target_side:side,target:slot,is_switch:false,is_item:false,item:None};
        b.execute_action(&dex,&chart,&action);advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::SubstituteDamageCaption);
        let sub=b.battler(side,slot).sub_hp;let partner=b.battler(actor_side,1).mon.moves.clone();
        let mut input=InputState::new();
        for _ in 0..300 {input.begin_frame();b.update_ui(&dex,&chart,&input);}
        assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::SubstituteDamageCaption);
        assert_eq!(b.battler(side,slot).sub_hp,sub,r"\p waits for confirmation before sub HP commit");
        advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::DataHp);
        assert_eq!(b.battler(side,slot).sub_hp,sub);assert_eq!(b.battler(side,slot).mon.hp,500);
        input.begin_frame();b.update_ui(&dex,&chart,&input);
        if !broken {assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::CriticalRegister);assert!(b.battler(side,slot).sub_hp>0);continue;}
        assert_eq!(b.battler(side,slot).sub_hp,0);assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::SubstituteFadeAnimation);
        let rng=b.rng.calls();let mut partial=false;let mut empty=false;let mut returned=false;
        for _ in 0..500 {
            let p=b.live_strike.as_ref().unwrap();if p.phase!=DoubleStrikePhase::SubstituteFadeAnimation {break;}
            let a=p.swap_anim.as_ref().unwrap();let alpha=a.drawn_picture_alpha(id);
            partial|=alpha>0 && alpha<16;empty|=alpha==0;returned|=a.drawn_substitute_picture(id)==Some(false);
            assert_eq!(b.battler(side,slot).mon.hp,500);assert_eq!(b.battler(actor_side,1).mon.moves,partner);assert_eq!(b.rng.calls(),rng);
            assert_eq!(b.battler(actor_side,0).status,StatusCondition::None,"contact not yet run");
            input.begin_frame();b.update_ui(&dex,&chart,&input);
        }
        assert!(partial && empty && returned);assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::SubstituteFadeController);
        input.begin_frame();b.update_ui(&dex,&chart,&input);assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::SubstituteFadeCaption);
        for _ in 0..300 {input.begin_frame();b.update_ui(&dex,&chart,&input);}
        assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::SubstituteFadeCaption,r"\p does not advance to crit without confirmation");
        advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::CriticalRegister);
        assert_eq!(b.battler(side,slot).mon.hp,500);assert_eq!(b.battler(actor_side,1).mon.moves,partner);
    }}
}

#[test]
fn live_double_attacker_substitute_returns_before_healthbar_and_damage_commit_for_four_roles() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    for id in 0..4 {
        let mut b=result_wait_fixture(&dex,1,"SCRATCH");let (side,slot)=battler_at(id);let target_side=side.other();
        {let target=b.battler_mut(target_side,0);target.mon.hp=500;target.mon.max_hp=500;target.mon.ability=Some("NONE".into());}
        {let actor=b.battler_mut(side,slot);actor.sub_hp=20;actor.mon.moves=vec![("SCRATCH".into(),20)];actor.stages.accuracy=6;}
        let target_hp=b.battler(target_side,0).mon.hp;let actor_hp=b.battler(side,slot).mon.hp;
        let partner_moves=b.battler(side,slot^1).mon.moves.clone();
        let action=Action {side,slot,move_name:"SCRATCH".into(),target_side,target:0,is_switch:false,is_item:false,item:None};
        b.execute_action(&dex,&chart,&action);
        advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::AttackSubstituteOut);
        let mut input=InputState::new();let mut out=false;let mut attack=false;let mut back=false;
        for _ in 0..3000 {
            let page=b.live_strike.as_ref().unwrap();if page.phase==DoubleStrikePhase::AnimationController {break;}
            assert_eq!(b.battler(target_side,0).mon.hp,target_hp);assert_eq!(b.battler(side,slot).mon.hp,actor_hp);
            assert_eq!(b.battler(side,slot).sub_hp,20);assert_eq!(b.battler(side,slot^1).mon.moves,partner_moves);
            match page.phase {
                DoubleStrikePhase::AttackSubstituteOut=>{out=true;assert_eq!(page.swap_anim.as_ref().unwrap().script_label(),"Special_SubstituteToMon");}
                DoubleStrikePhase::Animation=>{attack=true;assert_eq!(page.anim.as_ref().unwrap().drawn_substitute_picture(id),Some(false));}
                DoubleStrikePhase::AttackSubstituteBack=>{back=true;assert_eq!(page.swap_anim.as_ref().unwrap().script_label(),"Special_MonToSubstitute");}
                _=>{}
            }
            input.begin_frame();b.update_ui(&dex,&chart,&input);
        }
        assert!(out && attack && back);assert!(b.shown_substitute(side,slot,None));
        assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::AnimationController);
        advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::DataHp);
        assert_eq!(b.battler(target_side,0).mon.hp,target_hp);
        input.begin_frame();b.update_ui(&dex,&chart,&input);assert!(b.battler(target_side,0).mon.hp<target_hp);
        assert_eq!(b.battler(side,slot^1).mon.moves,partner_moves);
    }
}

#[test]
fn live_double_substitute_recoil_faint_waits_for_native_swap_before_slide_and_cleanup() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    for id in 0..4 {
        let mut b=result_wait_fixture(&dex,1,"TAKE_DOWN");let (side,slot)=battler_at(id);
        let target_side=side.other();b.battler_mut(target_side,0).mon.hp=500;b.battler_mut(target_side,0).mon.ability=Some("NONE".into());
        {let a=b.battler_mut(side,slot);a.mon.hp=1;a.sub_hp=20;a.mon.moves=vec![("TAKE_DOWN".into(),20)];a.stages.accuracy=6;}
        let partner_pp=b.battler(side,slot^1).mon.moves.clone();
        let action=Action {side,slot,move_name:"TAKE_DOWN".into(),target_side,target:0,is_switch:false,is_item:false,item:None};
        b.execute_action(&dex,&chart,&action);
        advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::FaintSwap);
        assert_eq!(b.battler(side,slot).mon.hp,0);assert_eq!(b.battler(side,slot).sub_hp,20);
        let mut input=InputState::new();let mut doll=false;let mut mon=false;let mut moved=false;
        for _ in 0..200 {
            if b.live_strike.as_ref().unwrap().phase!=DoubleStrikePhase::FaintSwap {break;}
            let anim=b.live_strike.as_ref().unwrap().faint_anim.as_ref().unwrap();
            assert_eq!(anim.script_label(),"Special_SubstituteToMon");
            assert_eq!(anim.battlers[id].x,[32,200,90,152][id]);
            doll|=anim.drawn_substitute_picture(id)==Some(true);mon|=anim.drawn_substitute_picture(id)==Some(false);
            moved|=anim.battlers[id].x2!=0;
            assert!(!b.faint_hidden[id]);assert_eq!(b.battler(side,slot).sub_hp,20);
            assert_eq!(b.battler(side,slot^1).mon.moves,partner_pp);
            assert_eq!(b.live_strike.as_ref().unwrap().faint_visual.as_ref().unwrap().offset,0);
            input.begin_frame();b.update_ui(&dex,&chart,&input);
        }
        assert!(doll && mon && moved);assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::FaintSwapController);
        input.begin_frame();b.update_ui(&dex,&chart,&input);
        assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::FaintSlide);
        assert!(!b.shown_substitute(side,slot,None));assert_eq!(b.battler(side,slot).sub_hp,20);
        advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::FaintCaption);
        assert!(b.faint_hidden[id]);assert_eq!(b.battler(side,slot).sub_hp,0);
    }
}

#[test]
fn native_double_faint_sprite_callbacks_use_enemy_tile_rows_and_player_five_pixel_slide() {
    let mut enemy=FaintVisual {converted:false,battler:1,player:false,center_y:40,offset:0,rows:6,delay:1,initialized:false};
    assert!(!enemy.tick());assert_eq!((enemy.offset,enemy.rows),(0,6));
    for row in (0..6).rev() {
        assert!(!enemy.tick());assert_eq!(enemy.rows,row);assert_eq!(enemy.offset,(6-row)*8);
        assert!(!enemy.tick());
    }
    assert!(enemy.tick());assert_eq!((enemy.offset,enemy.rows),(56,-1));
    let mut player=FaintVisual {converted:false,battler:0,player:true,center_y:80,offset:0,rows:8,delay:1,initialized:false};
    for step in 1..=16 {assert!(!player.tick());assert_eq!(player.offset,step*5);}
    assert!(player.tick());assert_eq!(player.offset,85);
}

#[test]
fn live_double_target_faint_movie_precedes_contact_but_exp_waits_for_moveend() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    let mut b=result_wait_fixture(&dex,1,"SCRATCH");b.enemy[0].mon.hp=1;b.enemy[0].mon.ability=Some("ROUGH_SKIN".into());
    b.player[0].mon.hp-=20;let hp=b.player[0].mon.hp;let exp=b.player_party[0].exp;
    execute_fixture_hit(&mut b,&dex,&chart,"SCRATCH");advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::FaintCry);
    assert!(!b.faint_hidden[1]);assert!(b.fainted_foes.is_empty());assert_eq!(b.player_party[0].exp,exp);
    let mut input=InputState::new();input.begin_frame();b.update_ui(&dex,&chart,&input);
    for remaining in (1..=64).rev() {
        assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::FaintPause);
        assert_eq!(b.live_strike.as_ref().unwrap().faint_pause,remaining);
        assert_eq!(b.player[0].mon.hp,hp);assert_eq!(b.player[1].mon.moves[0].1,35);
        input.begin_frame();input.press(GbButton::A);b.update_ui(&dex,&chart,&input);
    }
    assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::FaintStart);
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::Contact);
    assert!(b.faint_hidden[1]);assert!(b.fainted_foes.is_empty());assert_eq!(b.player_party[0].exp,exp);
    assert_eq!(b.player[1].mon.moves[0].1,35);
    let current=b.player[0].mon.hp;input.begin_frame();b.update_ui(&dex,&chart,&input);
    assert_eq!(b.player[0].mon.hp,current);assert!(b.live_strike.as_ref().unwrap().hp_effect.is_some());
    assert!(b.fainted_foes.is_empty());assert_eq!(b.player_party[0].exp,exp);
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::FaintRegistration);
    assert!(b.fainted_foes.is_empty());assert_eq!(b.player_party[0].exp,exp);
    input.begin_frame();b.update_ui(&dex,&chart,&input);
    assert_eq!(b.fainted_foes.len(),1);assert!(!b.learn_events.is_empty());
    assert_eq!(b.player_party[0].exp,exp,"award remains in the existing EXP controller");
    assert_eq!(b.player[1].mon.moves[0].1,35);
}

#[test]
fn live_double_player_recoil_faint_hides_picture_and_healthbox_then_replacement_restores_them() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    let mut b=result_wait_fixture(&dex,1,"TAKE_DOWN");b.enemy[0].mon.ability=Some("NONE".into());b.player[0].mon.hp=1;b.player[0].status=StatusCondition::Poison;
    execute_fixture_hit(&mut b,&dex,&chart,"TAKE_DOWN");advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::FaintSlide);
    let mut input=InputState::new();let mut offsets=Vec::new();
    for _ in 0..60 {
        if b.live_strike.as_ref().unwrap().phase!=DoubleStrikePhase::FaintSlide {break;}
        let visual=b.live_strike.as_ref().unwrap().faint_visual.as_ref().unwrap();offsets.push(visual.offset);
        input.begin_frame();b.update_ui(&dex,&chart,&input);
    }
    assert!(offsets.len()>5);assert!(offsets.windows(2).all(|pair|pair[1]-pair[0]==5));
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::FaintReturn);
    assert!(b.faint_hidden[0]);assert_eq!(b.player_party[0].hp,0);assert!(!b.faint_hidden[2]);
    assert_eq!(b.player[0].status,StatusCondition::None);assert_eq!(b.player_party[0].status,Some(StatusCondition::None));
    let incoming=DoubleBattler::switch_in(Mon::new(&dex,"PORYGON",30,&["TACKLE"]));
    b.install_battler(Side::Player,0,incoming,false);assert!(!b.faint_hidden[0]);
}

#[test]
fn live_double_neutral_noncritical_hit_skips_both_message_waits() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    let mut b=result_wait_fixture(&dex,1,"SCRATCH");
    b.enemy[0].mon.ability=Some("NONE".into());
    execute_fixture_hit(&mut b,&dex,&chart,"SCRATCH");
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::CriticalRegister);
    let committed=b.live_strike.as_ref().unwrap().committed.as_ref().unwrap();
    assert!(!committed.prepared.critical && committed.results.is_empty());
    let rng=(b.rng.state(),b.rng.calls());let mut input=InputState::new();
    for phase in [DoubleStrikePhase::CriticalRegister,DoubleStrikePhase::CriticalWait,DoubleStrikePhase::ResultRegister,DoubleStrikePhase::ResultWait] {
        assert_eq!(b.live_strike.as_ref().unwrap().phase,phase);
        input.begin_frame();b.update_ui(&dex,&chart,&input);assert_eq!((b.rng.state(),b.rng.calls()),rng);
    }
    assert_eq!(b.live_strike.as_ref().unwrap().phase,DoubleStrikePhase::Effects);
}

#[test]
fn live_double_broken_substitute_preserves_post_hit_guard_after_result_waits() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    let mut b=result_wait_fixture(&dex,7,"THUNDER_PUNCH");b.enemy[0].sub_hp=1;
    execute_fixture_hit(&mut b,&dex,&chart,"THUNDER_PUNCH");
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::CriticalRegister);
    assert_eq!((b.enemy[0].mon.hp,b.enemy[0].sub_hp),(500,0));
    let committed=b.live_strike.as_ref().unwrap().committed.as_ref().unwrap();
    assert_eq!(committed.sub_hp,Some(1));assert!(committed.results.is_empty(),"sub damage and fade captions already ran before critmessage");
    let rng=(b.rng.state(),b.rng.calls());
    advance_to_strike_phase(&mut b,&dex,&chart,DoubleStrikePhase::Effects);
    assert_eq!((b.rng.state(),b.rng.calls()),rng);
    let mut input=InputState::new();input.begin_frame();b.update_ui(&dex,&chart,&input);
    assert_eq!(b.player[0].status,StatusCondition::None,"no STATIC on the doll");
    assert_eq!(b.enemy[0].status,StatusCondition::None,"the broken doll still guards this hit's rider");
    assert_eq!(b.enemy[0].mon.hp,500);
}

#[test]
fn live_double_damage_actions_resume_in_order_and_residual_runs_once() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    let mut b=shared(&dex,[(400,"NONE"),(300,"NONE"),(200,"NONE"),(100,"NONE")]);
    settle_intro(&mut b,&dex,&chart);
    for mon in b.player.iter_mut().chain(b.enemy.iter_mut()) {mon.mon.max_hp=500;mon.mon.hp=500;mon.stages.accuracy=6;}
    b.reflect[0]=3;
    b.choose_action_at(&dex,&chart,0,"TACKLE",Side::Enemy,0);
    b.choose_action_at(&dex,&chart,1,"TACKLE",Side::Enemy,1);
    let mut seen=Vec::new();let mut input=InputState::new();
    for _ in 0..5000 {
        if b.phase!=DPhase::Resolve {break;}
        if let Some(page)=&b.live_strike {if page.phase==DoubleStrikePhase::DataHp {
            let hit=page.prepared.as_ref().unwrap();let id=battler_index(hit.action.side,hit.action.slot);seen.push(id);
            for later in (id+1)..4 {let (side,slot)=battler_at(later);assert_eq!(b.battler(side,slot).mon.moves[0].1,35);}
            assert_eq!(b.turn,0);assert_eq!(b.reflect[0],3);
        }}
        input.begin_frame();input.press(GbButton::A);b.update_ui(&dex,&chart,&input);input.release(GbButton::A);
    }
    assert_eq!(seen,vec![0,1,2,3]);assert_eq!(b.turn,1);assert_eq!(b.reflect[0],2);
    assert_eq!(b.phase,DPhase::Choose {slot:0});assert!(b.live_strike.is_none() && b.pending_turn.is_none());
    for mon in b.player.iter().chain(b.enemy.iter()) {assert_eq!(mon.mon.moves[0].1,34);}
}

#[test]
fn absent_selected_target_matches_original_position_fallback() {
    let dex=Pokedex::load();let mv=dex.move_("SCRATCH").unwrap();let electric=dex.move_("THUNDER_SHOCK").unwrap();
    let csv=include_str!("../../../tests/fixtures/double_absent_target_original.csv");let mut rows=0;
    for line in csv.lines().skip(1) {
        let v:Vec<usize>=line.split(',').map(|x|x.parse().unwrap()).collect();
        let (side,slot)=battler_at(v[0]);let (target_side,target)=battler_at(v[1]);
        let mut b=shared(&dex,[(400,"NONE"),(300,"NONE"),(200,"NONE"),(100,"NONE")]);
        for id in 0..4 {let (ss,sl)=battler_at(id);let mon=b.battler_mut(ss,sl);let dead=v[2]&(1<<id)!=0;mon.fainted=dead;mon.mon.hp=if dead {0}else{100};}
        let action=Action {side,slot,move_name:"SCRATCH".into(),target_side,target,is_switch:false,is_item:false,item:None};
        let calls=b.rng.calls();assert_eq!(b.pick_target(&action,mv),Some(battler_at(v[3])),"original row {line}");assert_eq!(b.rng.calls(),calls);
        // Replacement is after redirect checks in the original function.
        if target_side==side && v[2]&(1<<v[1])!=0 {
            let opposite=side.other();b.followme[side_index(opposite)]=Some(slot^1);
            b.battler_mut(opposite,slot^1).mon.ability=Some("LIGHTNING_ROD".into());
            assert_eq!(b.pick_target(&action,electric),Some(battler_at(v[3])),"no new redirection for {line}");assert_eq!(b.rng.calls(),calls);
        }
        rows+=1;
    }
    assert_eq!(rows,72);
}

#[test]
fn live_double_absent_ally_retargets_and_writes_damage_on_opposite_flank() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    for actor in 0..4 {for opposite_absent in [false,true] {
        let (side,slot)=battler_at(actor);let foe=side.other();let target=if opposite_absent {slot^1}else{slot};
        let mut b=shared(&dex,[(400,"NONE"),(300,"NONE"),(200,"NONE"),(100,"NONE")]);
        b.messages.clear();b.phase=DPhase::Resolve;
        for mon in b.player.iter_mut().chain(b.enemy.iter_mut()) {mon.mon.max_hp=500;mon.mon.hp=500;}
        {let ally=b.battler_mut(side,slot^1);ally.mon.hp=0;ally.fainted=true;}
        if opposite_absent {let mon=b.battler_mut(foe,slot);mon.mon.hp=0;mon.fainted=true;}
        b.battler_mut(side,slot).mon.moves=vec![("SCRATCH".into(),35)];b.battler_mut(side,slot).stages.accuracy=6;
        let action=Action {side,slot,move_name:"SCRATCH".into(),target_side:side,target:slot^1,is_switch:false,is_item:false,item:None};
        b.execute_action(&dex,&chart,&action);
        let page=b.live_strike.as_ref().expect("absent ally does not cancel the attack");
        let hit=page.matched.as_ref().unwrap();assert_eq!((hit.foe_side,hit.target_slot),(foe,target));
        assert_eq!(b.battler(foe,target).mon.hp,500,"prepare must not write HP early");
        let mut input=InputState::new();let mut saw_data=false;
        for _ in 0..2000 {
            if b.live_strike.as_ref().is_some_and(|p|p.phase==DoubleStrikePhase::DataHp) {saw_data=true;assert_eq!(b.battler(foe,target).mon.hp,500);}
            if b.live_strike.as_ref().is_some_and(|p|p.phase==DoubleStrikePhase::AfterHit) {break;}
            input.begin_frame();b.update_ui(&dex,&chart,&input);
        }
        assert!(saw_data);assert!(b.battler(foe,target).mon.hp<500);assert_eq!(b.battler(side,slot).mon.hp,500);assert_eq!(b.battler(side,slot^1).mon.hp,0);
        if !opposite_absent {assert_eq!(b.battler(foe,target^1).mon.hp,500);}
    }}
}

#[test]
fn queued_ally_attack_survives_an_earlier_enemy_knockout_in_the_full_turn() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    for actor in 0..2 {for right_absent in [false,true] {
        let mut b=shared(&dex,[(if actor==0 {300}else{100},"NONE"),(400,"NONE"),(if actor==1 {300}else{100},"NONE"),(200,"NONE")]);
        settle_intro(&mut b,&dex,&chart);
        for mon in b.player.iter_mut().chain(b.enemy.iter_mut()) {mon.mon.max_hp=500;mon.mon.hp=500;}
        let ally=actor^1;b.player[ally].mon.hp=1;
        b.player[actor].mon.moves=vec![("SCRATCH".into(),35)];b.player[actor].stages.accuracy=6;
        b.player[ally].mon.moves=vec![("SPLASH".into(),40)];
        b.enemy[0].mon.moves=vec![("SEISMIC_TOSS".into(),20)];b.enemy[0].stages.accuracy=6;
        b.enemy[1].mon.moves=vec![("SPLASH".into(),40)];
        if right_absent {b.enemy[1].mon.hp=0;b.enemy[1].fainted=true;}
        // A valid native seed whose first AI target draw selects the
        // partner; the turn-start draw comes before that AI draw.
        let seed=(0..65536).find(|&seed| {let mut rng=EncounterRng::from_native_state(seed);rng.next(65536);rng.next(2) as usize==ally}).unwrap();
        b.rng=EncounterRng::from_native_state(seed);
        let mut input=InputState::new();
        for slot in 0..2 {
            assert_eq!(b.phase,DPhase::Choose {slot});assert!(b.action_list);
            for _ in 0..2 {input.begin_frame();input.press(GbButton::A);b.update_ui(&dex,&chart,&input);input.release(GbButton::A);}
            if slot==actor {
                assert!(b.picking_target);
                input.begin_frame();input.press(GbButton::Right);b.update_ui(&dex,&chart,&input);input.release(GbButton::Right);
                assert_eq!(b.target_pick(),(Side::Player,ally));assert_eq!(b.player[ally].mon.hp,1,"partner is still alive when selected");
                input.begin_frame();input.press(GbButton::A);b.update_ui(&dex,&chart,&input);input.release(GbButton::A);
            }
        }
        assert_eq!(b.phase,DPhase::Resolve);
        let expected=if actor==1 && !right_absent {1}else{0};let mut knockout=false;let mut retarget=false;let mut write=false;
        for _ in 0..8000 {
            if b.turn==1 && b.pending_turn.is_none() {break;}
            if let Some(page)=&b.live_strike {
                if let Some(hit)=&page.prepared {
                    if hit.action.side==Side::Enemy && hit.action.slot==0 && page.phase==DoubleStrikePhase::DataHp {
                        assert_eq!((hit.foe_side,hit.target_slot),(Side::Player,ally));assert_eq!(b.player[ally].mon.hp,1);knockout=true;
                    }
                    if hit.action.side==Side::Player && hit.action.slot==actor {
                        assert!(knockout);assert_eq!(b.player[ally].mon.hp,0);assert!(b.player[ally].fainted);
                        assert_eq!((hit.foe_side,hit.target_slot),(Side::Enemy,expected));retarget=true;
                        if page.phase==DoubleStrikePhase::DataHp {assert_eq!(b.enemy[expected].mon.hp,500);write=true;}
                    }
                }
            }
            input.begin_frame();input.press(GbButton::A);b.update_ui(&dex,&chart,&input);input.release(GbButton::A);
        }
        assert_eq!(b.turn,1);assert!(b.pending_turn.is_none());assert!(knockout && retarget && write);
        assert_eq!(b.player[ally].mon.hp,0);assert_eq!(b.player[actor].mon.hp,500);assert!(b.enemy[expected].mon.hp<500);
        assert_eq!(b.player[actor].mon.moves[0].1,34,"retargeted move spends PP once");assert_eq!(b.enemy[0].mon.moves[0].1,19);
        if !right_absent {assert_eq!(b.enemy[expected^1].mon.hp,500);}
    }}
}

fn required_summary_wait(b:&mut DoubleBattle,dex:&Pokedex,chart:&TypeChart) {
    for _ in 0..1000 {if b.required_summary_flow.is_none() {return;}b.update_ui(dex,chart,&InputState::new());}
    panic!("summary callback flow did not finish");
}

fn required_tap(b:&mut DoubleBattle,dex:&Pokedex,chart:&TypeChart,button:GbButton) {
    let mut input=InputState::new();input.begin_frame();input.press(button);b.update_ui(dex,chart,&input);
}

fn required_summary_tasks_wait(b:&mut DoubleBattle,dex:&Pokedex,chart:&TypeChart) {
    for _ in 0..1000 {
        let tasks_busy=b.required_summary.as_ref().is_some_and(|menu|
            menu.summary_flip.is_some() || menu.summary_details_transition.is_some()
            || menu.summary_move_refresh != 0);
        if b.required_summary_flow.is_none() && !tasks_busy {return;}
        b.update_ui(dex,chart,&InputState::new());
    }
    panic!("summary page tasks did not finish");
}

#[test]
fn required_double_party_cannot_cancel_or_select_invalid_rows_and_uses_chosen_bench() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    let mut b=shared(&dex,[(400,"NONE"),(300,"NONE"),(200,"NONE"),(100,"NONE")]);
    settle_intro(&mut b,&dex,&chart);
    for name in ["RATTATA","PIDGEY","MAGIKARP"] {b.player_party.push(Mon::new(&dex,name,20,&["TACKLE"]));}
    b.player_party[2].is_egg=true;b.player[0].mon.hp=0;b.player[0].fainted=true;b.store_battler(0);
    b.player[1].mon.hp=17;
    b.messages.clear();b.phase=DPhase::Resolve;b.replace_fainted(&dex);
    assert_eq!(b.slot_party_index[0],0,"never automatically takes the first bench");b.continue_messages();
    assert_eq!(b.forced_replacement_slot,Some(0));assert!(b.bench_picking);
    assert_eq!(b.player_party[1].hp,17,"required screen synchronizes committed live HP");
    let turn=b.turn;let rng=b.rng.calls();let mut input=InputState::new();
    for button in [GbButton::B,GbButton::A] {
        b.cursor=BENCH_CANCEL;input.begin_frame();input.press(button);b.update_ui(&dex,&chart,&input);input.release(button);
        assert!(b.bench_picking);assert_eq!(b.forced_replacement_slot,Some(0));
    }
    for (cursor,msg) in [(0,"no energy"),(1,"already")] {
        b.cursor=cursor;input.begin_frame();input.press(GbButton::A);b.update_ui(&dex,&chart,&input);input.release(GbButton::A);
        assert!(b.required_action_cursor.is_some());required_tap(&mut b,&dex,&chart,GbButton::A);
        assert!(b.bench_msg.as_ref().unwrap().contains(msg));assert_eq!(b.slot_party_index[0],0);required_tap(&mut b,&dex,&chart,GbButton::B);
    }
    b.cursor=2;required_tap(&mut b,&dex,&chart,GbButton::A);assert_eq!(b.required_action_rows(),&["SUMMARY","CANCEL"]);required_tap(&mut b,&dex,&chart,GbButton::B);
    b.cursor=4;let chosen=b.bench_order()[4];assert_eq!(chosen,4);
    input.begin_frame();input.press(GbButton::A);b.update_ui(&dex,&chart,&input);
    required_tap(&mut b,&dex,&chart,GbButton::A);
    assert_eq!(b.slot_party_index[0],4);assert_eq!(b.player[0].mon.species,"MAGIKARP");assert!(b.forced_replacement_slot.is_none());
    assert!(!b.bench_picking);assert_eq!(b.turn,turn);assert_eq!(b.rng.calls(),rng);
    assert!(b.pending.iter().all(Option::is_none));assert!(b.player[0].truant_late_entry);
}

#[test]
fn required_double_party_orders_two_slots_and_reopens_after_spikes_faint() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    let mut b=shared(&dex,[(400,"NONE"),(300,"NONE"),(200,"NONE"),(100,"NONE")]);settle_intro(&mut b,&dex,&chart);
    for hp in [1,100,100] {let mut mon=Mon::new(&dex,"RATTATA",20,&["TACKLE"]);mon.max_hp=100;mon.hp=hp;b.player_party.push(mon);}
    b.spikes[0]=3;
    for slot in 0..2 {b.player[slot].mon.hp=0;b.player[slot].fainted=true;b.store_battler(slot);}
    b.messages.clear();b.phase=DPhase::Resolve;b.replace_fainted(&dex);b.continue_messages();assert_eq!(b.forced_replacement_slot,Some(0));
    let mut input=InputState::new();
    b.cursor=2;input.begin_frame();input.press(GbButton::A);b.update_ui(&dex,&chart,&input);input.release(GbButton::A);required_tap(&mut b,&dex,&chart,GbButton::A);
    assert_eq!(b.slot_party_index[0],2);assert_eq!(b.player_party[2].hp,0);assert!(b.player[0].fainted);assert!(b.forced_replacement_slot.is_none());
    for _ in 0..100 {if b.forced_replacement_slot.is_some(){break;}b.page();}
    assert_eq!(b.forced_replacement_slot,Some(0),"entry death asks again instead of walking the bench automatically");
    b.cursor=b.bench_order().iter().position(|&i|i==4).unwrap();input.begin_frame();input.press(GbButton::A);b.update_ui(&dex,&chart,&input);input.release(GbButton::A);required_tap(&mut b,&dex,&chart,GbButton::A);
    assert_eq!(b.slot_party_index[0],4);assert_eq!(b.player[0].mon.hp,75);
    for _ in 0..100 {if b.forced_replacement_slot.is_some(){break;}b.page();}
    assert_eq!(b.forced_replacement_slot,Some(1));
    b.cursor=0;input.begin_frame();input.press(GbButton::A);b.update_ui(&dex,&chart,&input);input.release(GbButton::A);required_tap(&mut b,&dex,&chart,GbButton::A);assert!(b.bench_msg.as_ref().unwrap().contains("already"));required_tap(&mut b,&dex,&chart,GbButton::B);
    b.cursor=b.bench_order().iter().position(|&i|i==3).unwrap();input.begin_frame();input.press(GbButton::A);b.update_ui(&dex,&chart,&input);input.release(GbButton::A);required_tap(&mut b,&dex,&chart,GbButton::A);
    assert_eq!(b.slot_party_index,[4,3]);assert_eq!(b.player[1].mon.hp,75);
    for _ in 0..100 {if b.phase==(DPhase::Choose {slot:0}){break;}b.page();}
    assert_eq!(b.phase,DPhase::Choose {slot:0});assert!(b.pending_replacements.iter().all(|p|!*p));
}

#[test]
fn required_double_party_summary_returns_to_last_viewed_actions_and_never_swaps_moves() {
    let dex=Pokedex::load();let chart=TypeChart::load();let mut b=shared(&dex,[(400,"NONE"),(300,"NONE"),(200,"NONE"),(100,"NONE")]);settle_intro(&mut b,&dex,&chart);
    for name in ["RATTATA","PIDGEY"] {b.player_party.push(Mon::new(&dex,name,20,&["TACKLE","GROWL"]));}
    b.player[0].mon.hp=0;b.player[0].fainted=true;b.store_battler(0);b.messages.clear();b.phase=DPhase::Resolve;b.replace_fainted(&dex);b.continue_messages();b.take_sfx_requests();
    required_tap(&mut b,&dex,&chart,GbButton::B);assert_eq!(b.take_sfx_requests(),vec![crate::sfx::SfxRequest::se(firered_data::sfx::SE_FAILURE)]);
    b.cursor=2;required_tap(&mut b,&dex,&chart,GbButton::A);assert_eq!(b.slot_party_index[0],0);assert_eq!(b.required_action_cursor,Some(0));
    if let Ok(path)=std::env::var("FRLG_DOUBLE_PARTY_ACTION_SHOTS") {let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);b.draw(&mut fb);fb.save_png(&std::path::Path::new(&path).join("send-out-popup.png")).unwrap();}
    required_tap(&mut b,&dex,&chart,GbButton::Down);required_tap(&mut b,&dex,&chart,GbButton::A);assert!(b.required_summary.is_some());required_summary_wait(&mut b,&dex,&chart);
    required_tap(&mut b,&dex,&chart,GbButton::Down);required_summary_wait(&mut b,&dex,&chart);assert_eq!(b.required_summary.as_ref().unwrap().party_cursor,3);
    for _ in 0..2 {required_tap(&mut b,&dex,&chart,GbButton::Right);required_summary_tasks_wait(&mut b,&dex,&chart);}
    assert_eq!(b.required_summary.as_ref().unwrap().summary_page,crate::summary::Page::Moves);
    required_tap(&mut b,&dex,&chart,GbButton::A);assert_eq!(b.required_summary.as_ref().unwrap().summary_page,crate::summary::Page::MovesInfo);
    required_summary_tasks_wait(&mut b,&dex,&chart);
    let moves=b.player_party[3].moves.clone();let rng=b.rng.calls();let turn=b.turn;b.take_sfx_requests();
    required_tap(&mut b,&dex,&chart,GbButton::A);assert_eq!(b.take_sfx_requests(),vec![crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT)]);
    required_tap(&mut b,&dex,&chart,GbButton::Down);assert_eq!(b.take_sfx_requests(),vec![crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT)]);
    required_summary_tasks_wait(&mut b,&dex,&chart);assert_eq!(b.required_summary.as_ref().unwrap().summary_cursor_row,1);
    required_tap(&mut b,&dex,&chart,GbButton::A);assert_eq!(b.take_sfx_requests(),vec![crate::sfx::SfxRequest::se(firered_data::sfx::SE_SELECT)]);
    assert_eq!(b.player_party[3].moves,moves);assert!(b.required_summary.as_ref().unwrap().summary_swap.is_none());assert_eq!(b.rng.calls(),rng);assert_eq!(b.turn,turn);
    if let Ok(path)=std::env::var("FRLG_DOUBLE_PARTY_ACTION_SHOTS") {let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);b.draw(&mut fb);fb.save_png(&std::path::Path::new(&path).join("battle-move-detail.png")).unwrap();}
    b.take_sfx_requests();required_tap(&mut b,&dex,&chart,GbButton::B);assert!(b.take_sfx_requests().is_empty());assert_eq!(b.required_summary.as_ref().unwrap().summary_page,crate::summary::Page::Moves);
    required_summary_tasks_wait(&mut b,&dex,&chart);
    required_tap(&mut b,&dex,&chart,GbButton::B);assert!(b.take_sfx_requests().is_empty());required_summary_wait(&mut b,&dex,&chart);assert!(b.required_summary.is_none());assert_eq!(b.cursor,3);assert_eq!(b.required_action_cursor,Some(0));
    required_tap(&mut b,&dex,&chart,GbButton::B);assert_eq!(b.required_action_cursor,None);assert_eq!(b.forced_replacement_slot,Some(0));
}

#[test]
fn required_summary_fades_gate_inputs_and_cry_after_completion_for_normal_weak_and_egg() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    for (hp,status,egg,mode) in [(53,StatusCondition::None,false,Some(firered_data::cries::CryMode::Normal)),(52,StatusCondition::None,false,Some(firered_data::cries::CryMode::Weak)),(100,StatusCondition::Poison,false,Some(firered_data::cries::CryMode::Weak)),(100,StatusCondition::None,true,None)] {
        let mut b=shared(&dex,[(400,"NONE"),(300,"NONE"),(200,"NONE"),(100,"NONE")]);settle_intro(&mut b,&dex,&chart);
        let mut mon=Mon::new(&dex,"RATTATA",20,&["TACKLE"]);mon.hp=hp;mon.max_hp=100;mon.status=Some(status);mon.is_egg=egg;b.player_party.push(mon);
        if egg {b.player_party.push(Mon::new(&dex,"PIDGEY",20,&["TACKLE"]));}
        b.player[0].mon.hp=0;b.player[0].fainted=true;b.store_battler(0);b.messages.clear();b.phase=DPhase::Resolve;b.replace_fainted(&dex);b.continue_messages();b.cursor=2;
        required_tap(&mut b,&dex,&chart,GbButton::A);if !egg {required_tap(&mut b,&dex,&chart,GbButton::Down);}b.take_sfx_requests();
        required_tap(&mut b,&dex,&chart,GbButton::A);b.take_sfx_requests();
        let mut setup=0;let mut cry=Vec::new();let mut mixed_party=false;let mut mixed_summary=false;
        for frame in 0..500 {
            if b.required_summary_flow.is_none() {break;}
            if matches!(b.required_summary_flow,Some(RequiredSummaryFlow::Setup(_))) {setup+=1;}
            if let Some(fade)=&b.required_summary_fade {
                if fade.bg_coeff()!=fade.obj_coeff() {match b.required_summary_flow {Some(RequiredSummaryFlow::PartyOut)=>mixed_party=true,Some(RequiredSummaryFlow::WaitCry)=>mixed_summary=true,_=>{}}}
            }
            if hp==53 && !egg {
                let name=match (b.required_summary_flow,b.required_summary_fade.as_ref().map(|f|(f.bg_coeff(),f.obj_coeff()))) {
                    (Some(RequiredSummaryFlow::PartyOut),Some((8,4)))=>Some("party-out-mixed.png"),
                    (Some(RequiredSummaryFlow::Setup(crate::summary_transition::SummarySetup {step:3,..})),_)=>Some("summary-loader-black.png"),
                    (Some(RequiredSummaryFlow::WaitCry),Some((8,10)))=>Some("summary-in-mixed.png"),_=>None,
                };
                if let (Some(name),Ok(path))=(name,std::env::var("FRLG_DOUBLE_PARTY_ACTION_SHOTS")) {let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);b.draw(&mut fb);fb.save_png(&std::path::Path::new(&path).join(name)).unwrap();}
            }
            let mut input=InputState::new();input.begin_frame();input.press(GbButton::A);input.press(GbButton::Right);b.update_ui(&dex,&chart,&input);
            assert_eq!(b.required_summary.as_ref().unwrap().summary_page,crate::summary::Page::Info,"locked frame {frame}");assert_eq!(b.required_summary.as_ref().unwrap().party_cursor,2);
            let sounds=b.take_sfx_requests();if !sounds.is_empty() {assert!(b.required_summary_flow.is_none(),"cry occurs after inactive palette callback");cry.extend(sounds);}
        }
        assert!(b.required_summary_flow.is_none());assert_eq!(setup,if egg {33}else{36});assert!(mixed_party && mixed_summary);
        let expected:Vec<_>=mode.into_iter().map(|mode|crate::sfx::SfxRequest::cry(cry_id("RATTATA"),mode,0)).collect();assert_eq!(cry,expected);
        required_tap(&mut b,&dex,&chart,GbButton::B);assert!(matches!(b.required_summary_flow,Some(RequiredSummaryFlow::ExitStart)));assert!(b.required_summary.is_some());
        for _ in 0..500 {
            if b.required_summary_flow.is_none() {break;}
            if hp==53 && !egg {
                let name=match (b.required_summary_flow,b.required_summary_fade.as_ref().map(|f|(f.bg_coeff(),f.obj_coeff()))) {
                    (Some(RequiredSummaryFlow::ExitFade),Some((8,6)))=>Some("summary-out-mixed.png"),
                    (Some(RequiredSummaryFlow::PartyIn),Some((8,12)))=>Some("party-in-mixed.png"),_=>None,
                };
                if let (Some(name),Ok(path))=(name,std::env::var("FRLG_DOUBLE_PARTY_ACTION_SHOTS")) {let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);b.draw(&mut fb);fb.save_png(&std::path::Path::new(&path).join(name)).unwrap();}
            }
            let creating_party=matches!(b.required_summary_flow,Some(RequiredSummaryFlow::PartyLoad));
            b.update_ui(&dex,&chart,&InputState::new());
            if creating_party {assert_eq!(b.bench_t,0,"InitPartyMenu recreated icon counters");}
        }
        assert!(b.required_summary.is_none());assert_eq!(b.required_action_cursor,Some(0));assert_eq!(b.forced_replacement_slot,Some(0));assert_eq!(b.slot_party_index[0],0);assert_eq!(b.take_sfx_requests(),vec![crate::sfx::SfxRequest::stop_cry_and_clear(true)]);
    }
}

#[test]
fn required_summary_exit_queues_cry_cleanup_only_at_destroy_resources_callback() {
    let dex=Pokedex::load();let chart=TypeChart::load();let mut b=shared(&dex,[(400,"NONE"),(300,"NONE"),(200,"NONE"),(100,"NONE")]);settle_intro(&mut b,&dex,&chart);
    b.player_party.push(Mon::new(&dex,"CHARIZARD",20,&["SCRATCH"]));b.player[0].mon.hp=0;b.player[0].fainted=true;b.store_battler(0);b.messages.clear();b.phase=DPhase::Resolve;b.replace_fainted(&dex);b.continue_messages();b.cursor=2;
    required_tap(&mut b,&dex,&chart,GbButton::A);required_tap(&mut b,&dex,&chart,GbButton::Down);required_tap(&mut b,&dex,&chart,GbButton::A);required_summary_wait(&mut b,&dex,&chart);b.take_sfx_requests();
    required_tap(&mut b,&dex,&chart,GbButton::B);assert!(b.take_sfx_requests().is_empty());let mut cleanup=0;
    for _ in 0..500 {
        if b.required_summary_flow.is_none() {break;}
        let destroy=matches!(b.required_summary_flow,Some(RequiredSummaryFlow::ExitFade)) && b.required_summary_fade.as_ref().is_some_and(|f|!f.active());
        b.update_ui(&dex,&chart,&InputState::new());let requests=b.take_sfx_requests();
        if destroy {assert_eq!(requests,vec![crate::sfx::SfxRequest::stop_cry_and_clear(true)]);cleanup+=1;}else{assert!(requests.is_empty());}
    }
    assert_eq!(cleanup,1);assert!(b.required_summary.is_none());assert_eq!(b.required_action_cursor,Some(0));assert_eq!(b.slot_party_index[0],0);
}

#[test]
fn required_summary_member_switch_stops_then_buffers_then_cries_without_accepting_input() {
    let dex=Pokedex::load();let chart=TypeChart::load();let mut b=shared(&dex,[(400,"NONE"),(300,"NONE"),(200,"NONE"),(100,"NONE")]);settle_intro(&mut b,&dex,&chart);
    for (name,hp,egg) in [("RATTATA",50,false),("PIDGEY",1,false),("TOGEPI",50,true)] {let mut m=Mon::new(&dex,name,20,&["TACKLE"]);m.hp=hp;m.is_egg=egg;b.player_party.push(m);}
    b.player[0].mon.hp=0;b.player[0].fainted=true;b.store_battler(0);b.messages.clear();b.phase=DPhase::Resolve;b.replace_fainted(&dex);b.continue_messages();b.cursor=2;
    required_tap(&mut b,&dex,&chart,GbButton::A);required_tap(&mut b,&dex,&chart,GbButton::Down);required_tap(&mut b,&dex,&chart,GbButton::A);required_summary_wait(&mut b,&dex,&chart);b.take_sfx_requests();let rng=b.rng.calls();let turn=b.turn;
    for (target,name,cry) in [(3,"PIDGEY",Some(firered_data::cries::CryMode::Weak)),(4,"TOGEPI",None)] {
        let old=b.required_summary.as_ref().unwrap().party_cursor;required_tap(&mut b,&dex,&chart,GbButton::Down);
        assert_eq!(b.take_sfx_requests(),vec![crate::sfx::SfxRequest::stop_cry_and_clear(false)],"case0 runs in newly inserted task this frame, no SE_SELECT");
        assert_eq!(b.required_summary.as_ref().unwrap().party_cursor,old);let mut recreate=0;let mut done=false;
        for _ in 0..20 {
            let Some(RequiredSummaryFlow::Member {task,..})=b.required_summary_flow else {done=true;break;};let before=task.step;
            if target==3 {if let Ok(path)=std::env::var("FRLG_DOUBLE_PARTY_ACTION_SHOTS") {let shot=match before {2=>Some("member-old-text.png"),4=>Some("member-buffered-old-text.png"),11=>Some("member-new-text.png"),12=>Some("member-new-picture.png"),_=>None};if let Some(shot)=shot {let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);b.draw(&mut fb);fb.save_png(&std::path::Path::new(&path).join(shot)).unwrap();}}}
            let mut input=InputState::new();input.begin_frame();input.press(GbButton::B);input.press(GbButton::Down);b.update_ui(&dex,&chart,&input);
            assert_eq!(b.required_summary.as_ref().unwrap().summary_page,crate::summary::Page::Info);
            let requests=b.take_sfx_requests();if before==11 {let expected:Vec<_>=cry.into_iter().map(|mode|crate::sfx::SfxRequest::cry(cry_id(name),mode,0)).collect();assert_eq!(requests,expected);recreate+=1;} else {assert!(requests.is_empty());}
            assert_eq!(b.required_summary.as_ref().unwrap().party_cursor,if before<2 {old}else{target});
        }
        assert!(done);assert_eq!(recreate,1);assert_eq!(b.rng.calls(),rng);assert_eq!(b.turn,turn);assert_eq!(b.forced_replacement_slot,Some(0));
    }
    required_tap(&mut b,&dex,&chart,GbButton::Right);assert_eq!(b.required_summary.as_ref().unwrap().summary_page,crate::summary::Page::Info,"egg only Info");
    required_tap(&mut b,&dex,&chart,GbButton::B);required_summary_wait(&mut b,&dex,&chart);assert_eq!(b.cursor,4);assert_eq!(b.required_action_rows(),&["SUMMARY","CANCEL"]);
}

#[test]
fn live_double_strike_same_side_target_keeps_the_actual_native_role() {
    let dex=Pokedex::load();let chart=TypeChart::load();
    let mut b=shared(&dex,[(400,"NONE"),(300,"NONE"),(200,"NONE"),(100,"NONE")]);
    b.messages.clear();b.phase=DPhase::Resolve;
    let action=Action {side:Side::Player,slot:0,move_name:"SCRATCH".into(),target_side:Side::Player,target:1,is_switch:false,is_item:false,item:None};
    b.player[0].mon.moves=vec![("SCRATCH".into(),35)];b.player[0].stages.accuracy=6;
    let hp=b.player[1].mon.hp;
    b.execute_action(&dex,&chart,&action);
    let page=b.live_strike.as_ref().unwrap();let anim=page.anim.as_ref().unwrap();
    assert_eq!(b.player[1].mon.hp,hp);
    assert_eq!((anim.anchor(0).x,anim.anchor(0).y),(32,80));
    assert_eq!((anim.anchor(1).x,anim.anchor(1).y),(90,88));
    assert_eq!(page.matched.as_ref().unwrap().foe_side,Side::Player);
    let mut input=InputState::new();
    for _ in 0..2000 {if b.live_strike.as_ref().is_some_and(|p|p.phase==DoubleStrikePhase::AfterHit) {break;}input.begin_frame();b.update_ui(&dex,&chart,&input);}
    assert!(b.player[1].mon.hp<hp);
}

#[test]
fn double_healthbar_uses_native_integer_and_q8_steps_before_terminal_callback() {
    let mut bar=DoubleHpBar::new(24,20,10);
    for frame in 1..=20 {assert!(!bar.tick());assert_eq!(bar.shown,20-frame/2);assert_eq!(bar.pixels(),40-frame);}
    assert!(bar.tick());
    let mut bar=DoubleHpBar::new(100,90,85);
    for hp in (85..90).rev() {assert!(!bar.tick());assert_eq!(bar.shown,hp);assert_eq!(bar.pixels(),hp*48/100);}
    assert!(bar.tick());
    let mut growing=DoubleHpBar::new(24,10,20);
    for frame in 1..=20 {assert!(!growing.tick());assert_eq!(growing.shown,10+frame/2);}
    assert!(growing.tick());
    let bar=DoubleHpBar::new(1000,1,1);assert_eq!(bar.pixels(),1,"nonzero endpoint has a one-pixel floor");
}

#[test]
fn double_focus_and_second_intimidate_target_bind_actual_flank_anchors() {
    let dex=Pokedex::load();
    for side in [Side::Player,Side::Enemy] {for slot in 0..2 {
        let mut b=shared(&dex,[(400,"NONE"),(300,"NONE"),(200,"NONE"),(100,"NONE")]);
        b.phase=DPhase::Resolve;b.messages=vec!["Focus setup".into()];b.focus_events=vec![(0,side,slot)];
        assert!(b.start_front_focus_event());
        let anim=&b.focus_page.as_ref().unwrap().anim;
        let player=if slot==0 {(32,80)} else {(90,88)};
        let enemy=if slot==0 {(200,40)} else {(152,32)};
        assert_eq!((anim.battlers[slot*2].x,anim.battlers[slot*2].y),player);
        assert_eq!((anim.battlers[slot*2+1].x,anim.battlers[slot*2+1].y),enemy);
    }}
    let mut b=shared(&dex,[(400,"INTIMIDATE"),(300,"NONE"),(200,"NONE"),(100,"NONE")]);
    b.messages.clear();b.entry_abilities_pending=false;b.phase=DPhase::Entry;
    b.initial_entry_events=vec![InitialEntryEvent::Intimidate(0,1)];b.advance_initial_entry(&dex);
    let page=b.initial_entry_page.as_ref().unwrap();assert_eq!(page.slot,1);assert_eq!(page.side,Side::Enemy);
    let anim=page.anim.as_ref().unwrap();assert_eq!((anim.battlers[3].x,anim.battlers[3].y),(152,32));
}
