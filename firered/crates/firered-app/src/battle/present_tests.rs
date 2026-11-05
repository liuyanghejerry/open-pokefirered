//! Actual selected Present actions and their called entries.
//!
//! pret/pokefirered 037335f4: EffectPresent runs accuracycheck, attackstring,
//! ppreduce, typecalc, then presentdamagecalculation. A healing result goes
//! directly to PresentHealTarget, never critcalc or adjustnormaldamage.
//! HP/type/status fixtures below are admitted action boundaries; no test
//! installs a Present result, HP-controller phase or movie completion.
use super::*;

fn mon(b:&Battle,p:bool)->&Mon {if p {&b.player}else {&b.enemy}}
fn mon_mut(b:&mut Battle,p:bool)->&mut Mon {if p {&mut b.player}else {&mut b.enemy}}
fn board(d:&Pokedex,p:bool)->Battle {
    let mut b=Battle::new(d,vec![Mon::new(d,if p {"CLEFABLE"}else {"RATTATA"},50,&[if p {"PRESENT"}else {"SPLASH"}])],if p {"RATTATA"}else {"CLEFABLE"},50,41);
    b.enemy.moves=vec![(if p {"SPLASH"}else {"PRESENT"}.into(),10)];
    for side in [false,true] {
        let m=mon_mut(&mut b,side);m.moves[0].1=10;m.ability=None;m.held_item=None;m.traded=false;
        m.hp=if side==p {83}else {34};m.max_hp=if side==p {155}else {148};
        m.attack=100;m.defense=100;m.sp_atk=100;m.sp_def=100;
    }
    b.party[0]=b.player.clone();b.obedience.exempt=true;b
}

/// Find a declared native LCG state for the script's accuracy -> chooser
/// ordering. This does not install either outcome into the live action.
fn selected_seed(bucket:u32,locked:bool)->u32 {
    (0..1_000_000u32).find(|seed| {
        let mut rng=EncounterRng::from_native_state(*seed);
        (locked||rng.next(100)+1<=90)&&rng.next(256)==bucket
    }).expect("native seed reaches requested Present byte")
}
fn expected_rng(seed:u32,draws:usize)->EncounterRng {
    let mut r=EncounterRng::from_native_state(seed);for _ in 0..draws {r.next(65536);}r
}
fn selected(b:&mut Battle,p:bool,name:&str) {
    let selection=b.selected_single_action(p,name);
    b.play_steps(vec![Step::ExecuteSingleAction {player:p,move_name:name.into(),rebound:false,selection:Some(selection)}]);
}

#[derive(Default)]
struct Trace {main:bool,bar:bool,owner:Vec<serde_json::Value>,strings:Vec<(u16,String)>,powers:Vec<u16>,movie_powers:Vec<u8>,miss_ability:Option<u8>}
fn observe(b:&Battle,t:&mut Trace) {
    if t.miss_ability.is_none() && b.present_projection().is_some_and(|p| p["miss_type"] == 3) {
        t.miss_ability = Some(b.native_last_used_ability);
    }
    if let Some(p)=b.move_heal_projection() {
        t.main|=b.move_anim.is_some()&&p["move"]=="PRESENT"&&p["movie"]=="Main";
        t.bar|=p["move"]=="PRESENT"&&b.hp_anim.is_some();
        t.owner.push(p);
    }
    if let Some(text)=&b.native_text {
        let id=text.projection()["string_id"].as_u64().unwrap() as u16;
        let line=b.message.join(" ");
        if !t.strings.iter().any(|old|*old==(id,line.clone())) {t.strings.push((id,line));}
    }
    for s in &b.script {
        if let Step::Attack {move_name,dyn_power:Some(power),..}|Step::MultiAttack {move_name,dyn_power:Some(power),..}=s {
            if move_name=="PRESENT"&&!t.powers.contains(&power.power) {t.powers.push(power.power);}
        }
    }
    if matches!(b.script.get(b.script_pos),Some(Step::Attack {move_name,..}|Step::MultiAttack {move_name,..}) if move_name=="PRESENT") {
        if let Some(movie)=&b.move_anim {
            if !t.movie_powers.contains(&movie.move_power) {t.movie_powers.push(movie.move_power);}
        }
    }
}
fn finish(b:&mut Battle,d:&Pokedex,c:&TypeChart)->Trace {
    let mut t=Trace::default();let mut input=InputState::new();
    for frame in 0..8000 {
        observe(b,&mut t);
        if matches!(b.phase,BattlePhase::Menu)||b.outcome.is_some() {return t;}
        input.begin_frame();if frame%2==0 {input.press(GbButton::A);}else {input.release(GbButton::A);}
        b.update(d,c,&input);
    }
    panic!("actual Present action did not complete: {} {:?}",b.debug_phase(),b.message);
}
fn run(b:&mut Battle,d:&Pokedex,c:&TypeChart,p:bool,live:bool)->Trace {
    if live {selected(b,p,"PRESENT");finish(b,d,c)}else {
        let mut steps=Vec::new();strike_inner(b,d,c,&mut steps,p,"PRESENT".into(),false);
        b.script=steps;let mut t=Trace::default();observe(b,&mut t);t
    }
}
fn assert_pp(b:&Battle,p:bool,expected:u8) {
    assert_eq!(mon(b,p).moves[0].1,expected,"Present physical PP owner");
    if p {assert_eq!(b.party[0].moves[0].1,expected);}
}

#[test]
fn selected_healing_present_uses_the_target_controller_and_keeps_both_body_hp_old_until_its_bar() {
    let d=Pokedex::load();let c=TypeChart::load();
    for actor in [false,true] {for actor_doll in [false,true] {for target_doll in [false,true] {
        let mut b=board(&d,actor);
        if actor {b.player_sub=if actor_doll {20}else {0};b.enemy_sub=if target_doll {20}else {0};}
        else {b.enemy_sub=if actor_doll {20}else {0};b.player_sub=if target_doll {20}else {0};}
        let before=[b.player.hp,b.enemy.hp];let party_hp=b.party[0].hp;
        let seed=selected_seed(204,false);b.rng=EncounterRng::from_native_state(seed);selected(&mut b,actor,"PRESENT");
        single_test_tick_until(&mut b,&d,&c,|b|b.move_anim.is_some());
        assert!(b.single_move_heal.is_some(),"a successful Present heal must enter the actual target-healing owner");
        let mut main=false;let mut callbacks=0;
        loop {
            let p=b.move_heal_projection().expect("real target-healing owner");
            if p["pc"]!="WaitAnimation" {break;}
            assert_eq!([b.player.hp,b.enemy.hp],before,"neither body is updated while the actual animation controller is busy");
            assert_eq!(b.party[0].hp,party_hp);assert!(b.hp_anim.is_none()&&b.hit_anim.is_none());
            assert_eq!(p["actor"],actor);assert_eq!(p["target"],!actor);assert_eq!(p["raw_damage"],-37);
            main|=b.move_anim.is_some()&&p["movie"]=="Main";
            assert_pp(&b,actor,9);b.update(&d,&c,&InputState::new());callbacks+=1;assert!(callbacks<4000);
        }
        assert!(main,"the test must observe the actual Present Main VM");
        single_test_tick_until(&mut b,&d,&c,|b|b.hp_anim.is_some());
        assert_eq!(b.hp_anim,Some((actor,34,71)),"the target's bar, not the attacker's, receives the raw healing packet");
        while b.hp_anim.is_some() {
            assert_eq!([b.player.hp,b.enemy.hp],before);assert_eq!(b.party[0].hp,party_hp);
            b.update(&d,&c,&InputState::new());
        }
        assert_eq!([b.player.hp,b.enemy.hp],before,"bar-closing callback still precedes datahpupdate");
        b.update(&d,&c,&InputState::new());assert_eq!(mon(&b,!actor).hp,71);assert_eq!(mon(&b,actor).hp,83);
        if !actor {assert_eq!(b.party[0].hp,71);}
        let t=finish(&mut b,&d,&c);
        assert!(t.strings.iter().any(|(id,line)|*id==75&&line.contains("RATTATA")&&line.contains("regained")),"native STRINGID_PKMNREGAINEDHEALTH belongs to the target: {:?}",t.strings);
        assert_eq!((b.player_sub,b.enemy_sub),if actor {(u16::from(actor_doll)*20,u16::from(target_doll)*20)}else {(u16::from(target_doll)*20,u16::from(actor_doll)*20)});
        let expected=expected_rng(seed,2);assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()),"accuracy and chooser only; no crit, spread or substitute/movie draw");
    }}}
}

#[test]
fn healing_present_never_enters_crit_or_spread_and_reflect_cannot_create_one_damage() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for actor in [false,true] {for reflect in [false,true] {for bucket in [204,255] {
        let mut b=board(&d,actor);if reflect {if actor {b.enemy_reflect=5;}else {b.player_reflect=5;}}
        let seed=selected_seed(bucket,false);b.rng=EncounterRng::from_native_state(seed);
        run(&mut b,&d,&c,actor,live);
        assert_eq!(mon(&b,!actor).hp,71,"{live}/{actor}/{reflect}/{bucket}: only native quarter healing");
        assert_eq!(mon(&b,actor).hp,83);assert_pp(&b,actor,9);
        let expected=expected_rng(seed,2);assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()),"healing branch bypasses critcalc and adjustnormaldamage");
    }}}}
}

#[test]
fn present_accuracy_miss_and_protect_stop_the_chooser_while_lock_on_bypasses_only_accuracy() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for actor in [false,true] {for gate in 0..3 {
        let mut b=board(&d,actor);
        let seed=match gate {
            0=>(0..65536u32).find(|s|EncounterRng::from_native_state(*s).next(100)+1>90).unwrap(),
            1=>{if actor {b.enemy_protect=true;}else {b.player_protect=true;}selected_seed(204,false)},
            _=>{if actor {b.player_lock_enemy=2;b.player_stages.accuracy=-6;b.enemy_stages.evasion=6;}
                else {b.enemy_lock_player=2;b.enemy_stages.accuracy=-6;b.player_stages.evasion=6;}selected_seed(204,true)},
        };
        b.rng=EncounterRng::from_native_state(seed);let t=run(&mut b,&d,&c,actor,live);
        assert_eq!(mon(&b,!actor).hp,if gate==2 {71}else {34});assert_eq!(mon(&b,actor).hp,83);assert_pp(&b,actor,9);
        if gate<2 {assert!(!t.main&&!t.bar&&t.owner.is_empty(),"failed accuracy/Protect branches before the Present chooser and healing owner");}
        let expected=expected_rng(seed,if gate==1 {0}else {1});
        assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()),"only ordinary misses consume accuracy; Lock-On consumes the chooser draw instead");
    }}}
}

#[test]
fn present_ghost_immunity_is_cleared_by_healing_but_wonder_guard_missed_is_retained() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for actor in [false,true] {for ghost in [false,true] {for wonder in [false,true] {
        let mut b=board(&d,actor);
        if ghost {
            mon_mut(&mut b,!actor).species="GENGAR".into();
            mon_mut(&mut b,!actor).type_ids=Mon::new(&d,"GENGAR",50,&["SPLASH"]).type_ids;
        }
        if wonder {mon_mut(&mut b,!actor).ability=Some("WONDER_GUARD".into());}
        b.party[0]=b.player.clone();let seed=selected_seed(204,false);b.rng=EncounterRng::from_native_state(seed);
        let t=run(&mut b,&d,&c,actor,live);
        assert_eq!(mon(&b,!actor).hp,if wonder {34}else {71},"native typecalc flags: Ghost8 clears to0; WG1 and Ghost+WG9 retain MISSED1");
        assert_eq!(mon(&b,actor).hp,83);assert_pp(&b,actor,9);
        if live&&wonder {assert!(!t.bar,"NO_EFFECT prevents the healthbar/data writes even after Present selects healing");}
        let expected=expected_rng(seed,2);assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
    }}}}
}

#[test]
fn present_full_hp_uses_native_failure_text_and_no_success_movie_or_bar() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for actor in [false,true] {
        let mut b=board(&d,actor);mon_mut(&mut b,!actor).hp=148;b.party[0]=b.player.clone();
        let seed=selected_seed(255,false);b.rng=EncounterRng::from_native_state(seed);
        let t=run(&mut b,&d,&c,actor,live);assert_eq!(mon(&b,!actor).hp,148);assert_eq!(mon(&b,actor).hp,83);assert_pp(&b,actor,9);
        if live {assert!(!t.main&&!t.bar);assert!(t.strings.iter().any(|(id,line)|*id==76&&line.contains("RATTATA")),"native full-HP target message: {:?}",t.strings);}
        let expected=expected_rng(seed,2);assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
    }}
}

#[test]
fn present_boundary_bytes_power_and_raw_healing_match_independent_native_c_command_rows() {
    let d=Pokedex::load();let c=TypeChart::load();
    let original:Vec<serde_json::Value>=include_str!("../../../../assets/recreation-battle-pp/present-branch-native-004/trace.jsonl")
        .lines().map(|line|serde_json::from_str(line).expect("original compiled Present row")).collect();
    assert_eq!(original.len(),16608);
    let mut cases=0;
    for live in [false,true] {for actor in [false,true] {for bucket in [101u32,102,177,178,203,204,255] {
        // Each damage threshold runs against a wounded, high-defense target;
        // the four raw HP profiles are separately exercised on healing draws.
        for profile in 0..if bucket<204 {1}else {5} {
            let id=usize::from(!actor);
            let native=original.iter().find(|r|r["suite"]=="all-low-byte-buckets"&&r["actor"]==id&&r["profile"]==profile&&r["bucket"]==bucket&&r["flags_before"]==0).unwrap();
            let hp=native["hp"].as_u64().unwrap() as u16;let max=native["max_hp"].as_u64().unwrap() as u16;
            let mut b=board(&d,actor);mon_mut(&mut b,!actor).hp=hp;mon_mut(&mut b,!actor).max_hp=max;
            mon_mut(&mut b,actor).attack=1;mon_mut(&mut b,!actor).defense=999;b.party[0]=b.player.clone();
            let seed=selected_seed(bucket,false);b.rng=EncounterRng::from_native_state(seed);
            let t=run(&mut b,&d,&c,actor,live);
            let p=b.present_trace.as_ref().expect("actual Present chooser observation");
            assert_eq!(p["draw"],bucket);assert_eq!(p["target"],1-id);assert_eq!(p["flags"],native["flags_after"]);
            let expected_power=if bucket<204 {native["dynamic_power"].as_u64().unwrap()}else {0};
            assert_eq!(p["power"],expected_power,"native threshold buckets 101/102/177/178/203/204/255");
            assert_eq!(p["branch"],if bucket<204 {"Damage"}else if hp==max {"FullHp"}else {"Heal"});
            if bucket>=204 {
                let raw=native["damage_after"].as_i64().unwrap();assert_eq!(p["raw_damage"],raw,"raw native quarter/min1 survives full/clamp checks");
                assert_eq!(mon(&b,!actor).hp,(i32::from(hp)-raw as i32).min(i32::from(max)) as u16);
                if live&&hp!=max {
                    assert!(t.main&&t.bar);assert!(t.owner.iter().any(|o|o["raw_damage"]==raw));
                }
            }else {
                assert!(mon(&b,!actor).hp<hp);assert!(t.powers.contains(&(expected_power as u16)),"damage animation receives native dynamic power");
            }
            assert_eq!(mon(&b,actor).hp,83);assert_pp(&b,actor,9);
            let expected=expected_rng(seed,if bucket<204 {4}else {2});
            assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()),"exact original prefix plus damage-only crit/adjust RNG");
            cases+=1;
        }
    }}}
    assert_eq!(cases,60);
}

fn called_seed(d:&Pokedex,actor:bool)->(u32,EncounterRng) {
    let id=usize::from(!actor);
    for seed in 0..1_000_000u32 {
        let mut rng=EncounterRng::from_native_state(seed);
        let called=loop {let move_id=rng.next(512)+1;if move_id>=d.moves_count() {continue;}
            if let Some(m)=d.move_by_id(move_id) {if !firered_data::battle::metronome_forbidden(&m.name) {break m.name.as_str();}}
        };
        if called!="PRESENT" {continue;}
        // Full native GetMoveTarget SELECTED single rejection loop, after the
        // actual Metronome chooser and before Present's own accuracy command.
        while rng.next(2) as usize==id {}
        if rng.next(100)+1>90 {continue;}
        if rng.next(256)>=204 {return (seed,rng);}
    }
    panic!("a native Metronome seed must reach a healing Present");
}

#[test]
fn actual_metronome_called_present_retargets_and_bills_the_frozen_later_caller_slot_once() {
    let d=Pokedex::load();let c=TypeChart::load();
    for actor in [false,true] {for pressure in [false,true] {
        let mut b=board(&d,actor);
        mon_mut(&mut b,actor).moves=vec![("PRESENT".into(),9),("METRONOME".into(),11),("SPLASH".into(),20),("METRONOME".into(),7)];
        if actor {b.move_cursor=3;}else {b.enemy_selected_move_slot=Some(3);}
        if pressure {mon_mut(&mut b,!actor).ability=Some("PRESSURE".into());}
        b.party[0]=b.player.clone();let (seed,expected)=called_seed(&d,actor);b.rng=EncounterRng::from_native_state(seed);
        selected(&mut b,actor,"METRONOME");let t=finish(&mut b,&d,&c);
        assert!(t.main&&t.bar,"Metronome's actual called Present must enter the target-healing movie/bar");
        assert_eq!(mon(&b,!actor).hp,71);assert_eq!(mon(&b,actor).hp,83);
        let moves=&mon(&b,actor).moves;
        assert_eq!((moves[0].1,moves[1].1,moves[2].1,moves[3].1),(9,11,20,if pressure {5}else {6}),"the known Present copy and earlier Metronome duplicate are not the caller's physical PP owner");
        if actor {assert_eq!(b.party[0].moves,*moves);}
        assert_eq!(if actor {b.player_last_move.as_deref()}else {b.enemy_last_move.as_deref()},Some("METRONOME"));
        let p=b.present_trace.as_ref().expect("actual called chooser trace");assert_eq!(p["target"],usize::from(actor));
        assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()),"native call chooser/target/accuracy/Present draws only, with no second prefix or healing crit/spread");
    }}
}

#[test]
fn selected_present_keeps_the_later_duplicate_slot_and_pressure_saturation_for_heal_and_failure() {
    let d=Pokedex::load();let c=TypeChart::load();
    for actor in [false,true] {for full in [false,true] {for pp in [1,7] {
        let mut b=board(&d,actor);
        mon_mut(&mut b,actor).moves=vec![("PRESENT".into(),7),("SPLASH".into(),20),("SPLASH".into(),20),("PRESENT".into(),pp)];
        if actor {b.move_cursor=3;}else {b.enemy_selected_move_slot=Some(3);}
        mon_mut(&mut b,!actor).ability=Some("PRESSURE".into());if full {mon_mut(&mut b,!actor).hp=148;}
        b.party[0]=b.player.clone();b.rng=EncounterRng::from_native_state(selected_seed(204,false));
        selected(&mut b,actor,"PRESENT");let t=finish(&mut b,&d,&c);
        assert_eq!((mon(&b,actor).moves[0].1,mon(&b,actor).moves[3].1),(7,pp.saturating_sub(2)));
        assert_eq!(mon(&b,!actor).hp,if full {148}else {71});assert_eq!(t.main,!full);assert_eq!(t.bar,!full);
        if actor {assert_eq!(b.party[0].moves,b.player.moves);}
    }}}
}

#[test]
fn present_used_move_printer_blocks_pp_until_its_native_opcode_then_party_pp_commits_in_that_cb1() {
    let d=Pokedex::load();let c=TypeChart::load();
    for actor in [false,true] {
        let mut b=board(&d,actor);mon_mut(&mut b,actor).moves=vec![("PRESENT".into(),9),("SPLASH".into(),20),("SPLASH".into(),20),("PRESENT".into(),7)];
        if actor {b.move_cursor=3;}else {b.enemy_selected_move_slot=Some(3);}
        mon_mut(&mut b,!actor).ability=Some("PRESSURE".into());b.party[0]=b.player.clone();
        let seed=selected_seed(204,false);b.rng=EncounterRng::from_native_state(seed);selected(&mut b,actor,"PRESENT");
        single_test_tick_until(&mut b,&d,&c,|b|b.native_text.as_ref().is_some_and(|t|t.projection()["string_id"]==4)
            &&b.present_projection().is_some_and(|p|p["pc"]=="Pp"&&p["exec"]!=0));
        assert!(!b.native_text.as_ref().unwrap().complete(),"must observe the actual incomplete used-move printer");
        let after_accuracy=expected_rng(seed,1);let mut busy_callbacks=0;
        loop {
            let p=b.present_projection().unwrap();assert_eq!(p["pc"],"Pp");
            assert_eq!((mon(&b,actor).moves[0].1,mon(&b,actor).moves[3].1),(9,7));
            if actor {assert_eq!(b.party[0].moves[3].1,7);}
            assert!(b.present_trace.is_none());assert_eq!((b.rng.state(),b.rng.calls()),(after_accuracy.state(),after_accuracy.calls()));
            if p["exec"]==0 {break;}
            b.update(&d,&c,&InputState::new());busy_callbacks+=1;assert!(busy_callbacks<4000);
        }
        assert!(busy_callbacks>1,"the real text printer must have blocked more than an arm event");
        // The printer's closing callback does not also execute ppreduce.
        assert_eq!(mon(&b,actor).moves[3].1,7);
        b.update(&d,&c,&InputState::new());
        let p=b.present_projection().unwrap();assert_eq!(p["pc"],"TypeCalc");assert_eq!(p["exec"],0);
        assert_eq!((mon(&b,actor).moves[0].1,mon(&b,actor).moves[3].1),(9,5));
        if actor {assert_eq!(b.party[0].moves[3].1,5,"actual permanent PP packet is consumed by the ascending controller callback in the same CB1");}
        assert_eq!((b.rng.state(),b.rng.calls()),(after_accuracy.state(),after_accuracy.calls()));assert!(b.present_trace.is_none());
        b.update(&d,&c,&InputState::new());assert_eq!(b.present_projection().unwrap()["pc"],"Choice");assert!(b.present_trace.is_none());
        b.update(&d,&c,&InputState::new());let p=b.present_trace.as_ref().expect("only native Choice opcode publishes the result");
        assert_eq!(p["draw"],204);assert_eq!(p["rng_calls"],2);
        finish(&mut b,&d,&c);assert_eq!(mon(&b,!actor).hp,71);assert_eq!(mon(&b,actor).moves[3].1,5);
    }
}

#[test]
fn present_global_controller_busy_blocks_every_prefix_opcode_without_extra_random_or_early_pp() {
    let d=Pokedex::load();let c=TypeChart::load();
    for actor in [false,true] {
        let mut b=board(&d,actor);
        // Admitted completed-opening resource boundary: only this test injects
        // an unrelated battler's busy input into the shared native exec word.
        b.enable_native_single_sendout(0);b.request_native_single_sendout();
        b.native_sendout.as_mut().unwrap().stage=battle_bridge::Stage::Done;
        b.rng=EncounterRng::from_native_state(selected_seed(204,false));selected(&mut b,actor,"PRESENT");
        let other=usize::from(actor);let mask=1<<other;
        for phase in ["Accuracy","AttackString","Pp","TypeCalc","Choice"] {
            single_test_tick_until(&mut b,&d,&c,|b|b.present_projection().is_some_and(|p|p["pc"]==phase&&p["exec"]==0));
            let rng=(b.rng.state(),b.rng.calls());let pp=mon(&b,actor).moves[0].1;let party_pp=b.party[0].moves[0].1;
            b.native_sendout.as_mut().unwrap().owner.state.exec_mask|=mask;
            for _ in 0..4 {
                b.update(&d,&c,&InputState::new());let p=b.present_projection().unwrap();
                assert_eq!(p["pc"],phase,"outer RunBattleScriptCommands guard covers every opcode");assert_eq!(p["exec"],mask);
                assert!(b.present_trace.is_none()&&b.move_anim.is_none()&&b.hp_anim.is_none());
                assert_eq!((b.rng.state(),b.rng.calls()),rng);assert_eq!(mon(&b,actor).moves[0].1,pp);assert_eq!(b.party[0].moves[0].1,party_pp);
                assert_eq!(mon(&b,actor).hp,83);assert_eq!(mon(&b,!actor).hp,34);
            }
            b.native_sendout.as_mut().unwrap().owner.state.exec_mask&=!mask;
            b.update(&d,&c,&InputState::new());
        }
        assert_eq!(b.present_trace.as_ref().unwrap()["draw"],204);
        finish(&mut b,&d,&c);assert_eq!(mon(&b,!actor).hp,71);assert_pp(&b,actor,9);
    }
}

#[test]
fn present_semi_invulnerable_wonder_guard_miss_keeps_plain_miss_while_a_failed_random_check_uses_wonder_guard_text() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for actor in [false,true] {for gate in 0..3 {
        let mut b=board(&d,actor);mon_mut(&mut b,!actor).ability=Some("WONDER_GUARD".into());
        match gate {
            0=>if actor {b.enemy_chargeup=Some("FLY".into());}else {b.invuln_lock=Some("FLY".into());b.invuln_phase=1;},
            1=>{},
            _=>if actor {b.enemy_protect=true;}else {b.player_protect=true;},
        }
        b.party[0]=b.player.clone();let seed=(0..65536u32).find(|s|EncounterRng::from_native_state(*s).next(100)+1>90).unwrap();
        b.rng=EncounterRng::from_native_state(seed);let t=run(&mut b,&d,&c,actor,live);
        assert_eq!(mon(&b,!actor).hp,34);assert_eq!(mon(&b,actor).hp,83);assert_pp(&b,actor,9);assert!(b.present_trace.is_none());
        let id=match gate {0=>23,1=>26,_=>24};
        if live {
            assert!(t.strings.iter().any(|(string,_)|*string==id),"native miss channel {gate} must use STRINGID {id}: {:?}",t.strings);
            if gate!=1 {assert!(!t.strings.iter().any(|(string,_)|*string==26),"only CheckWonderGuardAndLevitate after an ordinary failed accuracy roll chooses AvoidedDmg");}
        }
        if gate==1 {
            if live {
                assert_eq!(t.miss_ability,Some(25),"CheckWonderGuardAndLevitate records the ability before MoveEnd scans overwrite LastUsedAbility");
            } else {
                // Planning returns after MoveEnd. Check its shared accuracy
                // command separately at the same declared input boundary.
                let mut prefix=board(&d,actor);mon_mut(&mut prefix,!actor).ability=Some("WONDER_GUARD".into());
                prefix.rng=EncounterRng::from_native_state(seed);
                let mut ctx=native_action::ActionContext::selected(&prefix,actor,"PRESENT".into(),false);
                let mut prefix_steps=vec![];prefix.eager_present(&d,&c,&mut prefix_steps,&mut ctx);
                assert!(prefix_steps.iter().any(|s|matches!(s,Step::NativeText {string_id:26,..})));
                assert_eq!(prefix.native_last_used_ability,25);
            }
        }
        let expected=expected_rng(seed,usize::from(gate==1));assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
    }}}
}

#[test]
fn ghost_random_accuracy_failure_keeps_native_immunity_flags_without_running_typecalc() {
    let d=Pokedex::load();let c=TypeChart::load();
    let original:Vec<serde_json::Value>=include_str!("../../../../assets/recreation-battle-pp/present-branch-native-004/prefix/trace.jsonl")
        .lines().map(|line|serde_json::from_str(line).unwrap()).collect();
    for actor in [false,true] {for profile in [1,2,4] {for gate in [2,3,4] {for live in [false,true] {
        let native=original.iter().find(|r|r["stage"]=="after-native-accuracy"
            &&r["actor"]==usize::from(!actor)&&r["profile"]==profile&&r["gate"]==gate&&r["full"]==0).unwrap();
        let mut b=board(&d,actor);mon_mut(&mut b,!actor).species="GENGAR".into();
        mon_mut(&mut b,!actor).type_ids=Mon::new(&d,"GENGAR",50,&["SPLASH"]).type_ids;
        if profile==2 {mon_mut(&mut b,!actor).ability=Some("WONDER_GUARD".into());}
        b.single_history.landed[usize::from(actor)]=Some("EMBER".into());
        b.single_history.source[usize::from(actor)]=Some(usize::from(!actor));
        if actor {
            b.enemy_foresight=profile==4;b.enemy_protect=gate==3;
            b.enemy_last_hit_type=Some(10);
            if gate==4 {b.enemy_chargeup=Some("FLY".into());}
        }else {
            b.player_foresight=profile==4;b.player_protect=gate==3;
            b.player_last_hit_type=Some(10);
            if gate==4 {b.invuln_lock=Some("FLY".into());b.invuln_phase=1;}
        }
        b.party[0]=b.player.clone();
        let seed=native["seed"].as_u64().unwrap() as u32;b.rng=EncounterRng::from_native_state(seed);
        let expected_id=if gate==3 {24}else if gate==4 {23}else if profile==2 {26}else if profile==1 {27}else {23};
        if live {
            selected(&mut b,actor,"PRESENT");
            single_test_tick_until(&mut b,&d,&c,|b|b.present_projection().is_some_and(|p|p["pc"]=="AttackString"));
            let p=b.present_projection().unwrap();
            assert_eq!(p["flags"],native["flags"]);assert_eq!(p["miss_type"],native["miss_type"]);
            assert_eq!(p["target_not_affected"],native["target_not_affected"]==1);
            assert_eq!(if actor {b.enemy_last_hit_type}else {b.player_last_hit_type},None,"whole Cmd_accuracycheck includes JumpIfMoveFailed's incoming-pair clear");
            assert!(b.single_history.landed[usize::from(actor)].is_none(),"the accuracy command clears LastLanded before MoveEnd");
            let t=finish(&mut b,&d,&c);
            assert!(t.strings.iter().any(|(id,_)|*id==expected_id),"native failure message {expected_id}: {:?}",t.strings);
            assert!(!t.main&&!t.bar&&t.owner.is_empty());
        }else {
            run(&mut b,&d,&c,actor,false);
            assert!(b.script.iter().any(|s|matches!(s,Step::NativeText {string_id,..} if *string_id==expected_id)),
                "native failure id{expected_id}, actor{actor}/profile{profile}/gate{gate}, eager strings {:?}",
                b.script.iter().filter_map(|s|if let Step::NativeText {string_id,..}=s {Some(*string_id)}else{None}).collect::<Vec<_>>());
            assert_eq!(if actor {b.enemy_last_hit_type}else {b.player_last_hit_type},None,"failed accuracy clears the pair; MoveEnd must not manufacture Normal0");
            assert_eq!(b.single_history.landed[usize::from(actor)].as_deref(),Some("UNAVAILABLE"),"failed eager MoveEnd records the unavailable sentinel");
        }
        assert_eq!(mon(&b,!actor).hp,34);assert_pp(&b,actor,9);assert!(b.present_trace.is_none());
        assert_eq!(b.rng.state(),native["rng_state"].as_u64().unwrap() as u32);
        assert_eq!(b.rng.calls(),native["rng_calls"].as_u64().unwrap());
    }}}}
}

fn damage_seed(bucket:u32,critical:bool)->u32 {
    (0..1_000_000u32).find(|seed| {
        let mut rng=EncounterRng::from_native_state(*seed);
        rng.next(100)+1<=90&&rng.next(256)==bucket
            &&(rng.next(65536)%16==0)==critical&&rng.next(16)==0
    }).expect("native accuracy/Present/critical/100-percent spread seed")
}
fn damage_board(d:&Pokedex,actor:bool)->Battle {
    let mut b=Battle::new(d,vec![Mon::new(d,"DELIBIRD",37,&[if actor {"PRESENT"}else {"SPLASH"}])],"DELIBIRD",37,41);
    b.enemy.moves=vec![(if actor {"SPLASH"}else {"PRESENT"}.into(),10)];
    for side in [false,true] {
        let m=mon_mut(&mut b,side);m.moves[0].1=10;m.ability=None;m.held_item=None;m.traded=false;
        m.attack=103;m.defense=73;m.hp=if side==actor {83}else {500};m.max_hp=if side==actor {155}else {1000};
    }
    // These are admitted raw battle stats, as in the C oracle. Delibird's
    // actual Ice/Flying types make Normal Present neutral and give no STAB.
    b.party[0]=b.player.clone();b.obedience.exempt=true;b
}

#[test]
fn a_real_present_critical_ignores_negative_attack_and_positive_defense_stages_and_reflect() {
    let d=Pokedex::load();let c=TypeChart::load();
    // Full original CalculateBaseDamage C rows,
    // assets/recreation-battle-pp/present-damage-native/trace.jsonl,
    // suite all-native-stages, profile plain:
    // Delibird37, Atk103/Def73, stages -3/+4, no item/ability/status/badges.
    // Native base goldens are 20/38/56 with Reflect either0 or1. Actual
    // Cmd_damagecalc multiplies those by its critical multiplier2; the seed
    // below makes native adjustnormaldamage use 100-percent spread.
    for live in [false,true] {for actor in [false,true] {for reflect in [false,true] {for (bucket,power,base) in [(101,40,20),(102,80,38),(178,120,56)] {
        let mut b=damage_board(&d,actor);
        if actor {b.player_stages.attack=-3;b.enemy_stages.defense=4;b.enemy_reflect=if reflect {5}else {0};}
        else {b.enemy_stages.attack=-3;b.player_stages.defense=4;b.player_reflect=if reflect {5}else {0};}
        let seed=damage_seed(bucket,true);b.rng=EncounterRng::from_native_state(seed);
        let t=run(&mut b,&d,&c,actor,live);let damage=base*2;
        assert_eq!(mon(&b,!actor).hp,500-damage,"native critical base ignores adverse stages and Reflect; {live}/{actor}/{power}/{reflect}");
        assert_eq!(mon(&b,actor).hp,83);assert_pp(&b,actor,9);
        if !actor&&live {assert_eq!(b.party[0].hp,500-damage);}
        assert!(t.powers.contains(&power));
        if live {assert!(t.movie_powers.contains(&(power as u8)),"the actual Main movie packet carries selected power {power}");}
        let expected=expected_rng(seed,4);assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()),"exactly accuracy, chooser, critical and adjustment; no second damage calculation");
    }}}}
}

#[test]
fn a_real_noncritical_present_applies_reflect_inside_the_original_base_before_its_plus_two() {
    let d=Pokedex::load();let c=TypeChart::load();
    // Independent complete CalculateBaseDamage C rows with neutral stages:
    // same Delibird37/Atk103/Def73, base20/38/56 without Reflect and
    // base11/20/29 with Reflect. Halving a completed hit would instead give
    // 10/19/28 and is observably different even at 100-percent spread.
    for live in [false,true] {for actor in [false,true] {for reflect in [false,true] {for (bucket,power,clear,shielded) in [(101,40,20,11),(102,80,38,20),(178,120,56,29)] {
        let mut b=damage_board(&d,actor);if actor {b.enemy_reflect=if reflect {5}else {0};}else {b.player_reflect=if reflect {5}else {0};}
        let seed=damage_seed(bucket,false);b.rng=EncounterRng::from_native_state(seed);let t=run(&mut b,&d,&c,actor,live);
        let damage=if reflect {shielded}else {clear};
        assert_eq!(mon(&b,!actor).hp,500-damage,"native Reflect is before CalculateBaseDamage's trailing +2; {live}/{actor}/{power}/{reflect}");
        assert_eq!(mon(&b,actor).hp,83);assert_pp(&b,actor,9);
        if !actor&&live {assert_eq!(b.party[0].hp,500-damage);}
        assert!(t.powers.contains(&power));if live {assert!(t.movie_powers.contains(&(power as u8)));}
        let expected=expected_rng(seed,4);assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
    }}}}
}

#[test]
fn selected_present_animation_keeps_native_raw32_overkill_and_survival_zero() {
    let d=Pokedex::load();let c=TypeChart::load();
    // Complete native CalculateBaseDamage, high-packet-trace.jsonl: the
    // admitted diagnostic Delibird100/Atk999/Def1 stat line gives 100701.
    // This proves the real animation packet's width, not a natural stat line
    // or the shared HP/Bide accumulator's still-u16 damage adapter.
    for actor in [false,true] {for (sub,endure,hp,expected) in [(0,false,500,100701),(20,true,500,100701),(0,true,1,0)] {
        let mut b=damage_board(&d,actor);
        mon_mut(&mut b,actor).level=100;mon_mut(&mut b,actor).attack=999;
        mon_mut(&mut b,!actor).defense=1;mon_mut(&mut b,!actor).hp=hp;
        if actor {b.enemy_sub=sub;b.enemy_endure=endure;}else {b.player_sub=sub;b.player_endure=endure;}
        b.party[0]=b.player.clone();
        b.rng=EncounterRng::from_native_state(damage_seed(178,false));selected(&mut b,actor,"PRESENT");
        single_test_tick_until(&mut b,&d,&c,|b|b.move_anim.as_ref().is_some_and(|movie|movie.script_label()=="Move_PRESENT"));
        let movie=b.move_anim.as_ref().unwrap();
        assert_eq!(movie.move_damage,expected,"raw native packet: actor={actor}, substitute={sub}, endure={endure}");
        assert_eq!(movie.move_power,120);assert_eq!(mon(&b,!actor).hp,hp,"packet precedes datahpupdate");
        let expected_rng=expected_rng(damage_seed(178,false),4);
        assert_eq!((b.rng.state(),b.rng.calls()),(expected_rng.state(),expected_rng.calls()));
        assert_pp(&b,actor,9);
    }}
}

fn owned_present_dex(outgoing:u32,incoming:u32)->Pokedex {
    let mut d=Pokedex::shared().clone();
    let rules=serde_json::json!([
        {"kind":"damage_dealt","move_type":"TYPE_NORMAL","category":"physical","hp_at_most":100,"percent":outgoing},
        {"kind":"damage_taken","move_type":"TYPE_NORMAL","category":"physical","hp_at_most":100,"percent":incoming}
    ]);
    d.set_preview_abilities(&serde_json::json!({
        "STUDIO_PRESENT_RULE":{"name":"PRESENT RULE","description":"Owned Present damage rules.","rules":rules.clone()},
        "CUSTOM_PRESENT_TRIGGER":{"display":"GIFT BOOST","description":"Owned Present damage effects.","on_entry":[],"damage_rules":[
            {"direction":"outgoing","move_type":"TYPE_NORMAL","category":"physical","hp_at_most_percent":100,"multiplier_percent":outgoing},
            {"direction":"incoming","move_type":"TYPE_NORMAL","category":"physical","hp_at_most_percent":100,"multiplier_percent":incoming}
        ]}
    }).to_string()).unwrap();
    d.set_preview_held_items(&serde_json::json!({
        "STUDIO_PRESENT_HELD":{"display":"PRESENT CHARM","consume":false,"rules":rules}
    }).to_string()).unwrap();
    d
}
fn install_present_modifier(b:&mut Battle,owner:bool,schema:usize) {
    let m=mon_mut(b,owner);
    match schema {
        0=>m.ability=Some("STUDIO_PRESENT_RULE".into()),
        1=>m.ability=Some("CUSTOM_PRESENT_TRIGGER".into()),
        2=>m.held_item=Some("STUDIO_PRESENT_HELD".into()),
        _=>panic!("unknown owned schema"),
    }
}

#[test]
fn selected_present_owned_damage_rules_apply_once_in_all_three_schemas_and_directions() {
    let d=owned_present_dex(200,50);let c=TypeChart::load();
    for live in [false,true] {for actor in [false,true] {for owner_is_actor in [false,true] {for schema in 0..3 {
        let mut b=damage_board(&d,actor);
        install_present_modifier(&mut b,if owner_is_actor {actor}else{!actor},schema);
        // Full C native-modifiers profile huge, Atk103/Def73/level37/power80
        // gives base74; the other two ability schemas use native plain base38.
        // The held extension must not apply HUGE_POWER a second time.
        let base=if schema==2 {mon_mut(&mut b,actor).ability=Some("HUGE_POWER".into());74}else{38};
        b.party[0]=b.player.clone();
        let seed=damage_seed(102,false);b.rng=EncounterRng::from_native_state(seed);
        run(&mut b,&d,&c,actor,live);
        let damage=if owner_is_actor {base*2}else {base/2};
        assert_eq!(mon(&b,!actor).hp,500-damage,"owned schema{schema}, actor{actor}, owner_is_actor{owner_is_actor}, live{live}");
        assert_eq!(mon(&b,actor).hp,83);assert_pp(&b,actor,9);
        let expected=expected_rng(seed,4);assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()),"owned multipliers add no Random or repeated calculation");
        if schema==2 {assert_eq!(mon(&b,if owner_is_actor {actor}else{!actor}).held_item.as_deref(),Some("STUDIO_PRESENT_HELD"),"damage rules do not consume the held identity");}
    }}}}
    assert!(firered_data::studio_abilities::get("STUDIO_PRESENT_RULE").is_none());
    assert!(firered_data::authored_abilities::get("CUSTOM_PRESENT_TRIGGER").is_none());
}

#[test]
fn selected_healing_present_ignores_all_owned_damage_schemas() {
    let d=owned_present_dex(200,50);let c=TypeChart::load();
    for live in [false,true] {for actor in [false,true] {for owner_is_actor in [false,true] {for schema in 0..3 {
        let mut b=board(&d,actor);
        install_present_modifier(&mut b,if owner_is_actor {actor}else{!actor},schema);
        b.party[0]=b.player.clone();
        let seed=selected_seed(204,false);b.rng=EncounterRng::from_native_state(seed);
        let t=run(&mut b,&d,&c,actor,live);
        assert_eq!(mon(&b,!actor).hp,71,"native148/4=37 healing remains independent of schema{schema} owner{owner_is_actor}");
        assert_eq!(mon(&b,actor).hp,83);assert_pp(&b,actor,9);
        if live {assert!(t.main&&t.bar,"actual target movie and bar still execute");}
        let expected=expected_rng(seed,2);assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
    }}}}
}

#[test]
fn selected_present_owned_schema_order_keeps_integer_floors_and_type_immunity() {
    let d=owned_present_dex(150,150);let c=TypeChart::load();
    for live in [false,true] {for actor in [false,true] {for ghost in [false,true] {
        let mut b=damage_board(&d,actor);
        install_present_modifier(&mut b,actor,1);install_present_modifier(&mut b,!actor,0);install_present_modifier(&mut b,actor,2);
        if ghost {mon_mut(&mut b,!actor).type_ids=vec![d.type_id("TYPE_GHOST").unwrap()];}
        b.party[0]=b.player.clone();let seed=damage_seed(102,false);b.rng=EncounterRng::from_native_state(seed);
        let t=run(&mut b,&d,&c,actor,live);
        // Native base38 → authored amount floor(38*150/100)=57;
        // rule percentage150 then held percentage225 → floor(57*225/100)=128.
        // Applying the amount rule after both percentages would produce127.
        assert_eq!(mon(&b,!actor).hp,if ghost {500}else{372});
        assert_eq!(mon(&b,actor).hp,83);assert_pp(&b,actor,9);
        if ghost {
            assert_eq!(b.present_trace.as_ref().unwrap()["animation_damage"],0,"owned rules cannot create damage through native Ghost immunity");
            assert!(!t.main&&t.movie_powers.is_empty(),"immune damage does not launch an animation");
        }
        let expected=expected_rng(seed,4);assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
    }}}
}

#[test]
fn present_matrix_immunity_preserves_the_old_pair_until_moveend_while_wonder_guard_clears_it() {
    let d=Pokedex::load();let c=TypeChart::load();
    for actor in [true,false] {for (wonder,full) in [(false,false),(true,false),(false,true)] {
        let mut b=board(&d,actor);let target=usize::from(actor);
        let victim=mon_mut(&mut b,!actor);victim.species="GENGAR".into();
        victim.type_ids=Mon::new(&d,"GENGAR",50,&["SPLASH"]).type_ids;
        victim.ability=wonder.then(||"WONDER_GUARD".into());if full {victim.hp=victim.max_hp;}
        b.single_history.landed[target]=Some("EMBER".into());b.single_history.source[target]=Some(target);
        if actor {b.enemy_last_hit_type=Some(10);}else {b.player_last_hit_type=Some(10);}
        b.party[0]=b.player.clone();b.rng=EncounterRng::from_native_state(202);
        selected(&mut b,actor,"PRESENT");
        single_test_tick_until(&mut b,&d,&c,|b|b.present_projection().is_some_and(|p|p["pc"]=="Choice"));
        assert_eq!(b.present_projection().unwrap()["flags"],if wonder {9}else {8});
        assert_eq!(b.single_history.landed[target].as_deref(),if wonder {None}else {Some("EMBER")},"pure matrix typecalc cannot write or clear incoming history");
        assert_eq!(if actor {b.enemy_last_hit_type}else {b.player_last_hit_type},if wonder {None}else {Some(10)});
        assert_eq!(b.single_history.source[target],Some(target),"prefix clear leaves the source bank alone");
        assert_eq!(b.single_move_end.as_ref().unwrap().flags,if wonder {9}else {8},"actual typecalc flags reach the same MoveEnd pass");
        b.update(&d,&c,&InputState::new());
        let flags=if full {8}else if wonder {1}else {0};
        assert_eq!(b.present_trace.as_ref().unwrap()["flags"],flags);
        assert_eq!(b.single_move_end.as_ref().unwrap().flags,flags,"only wounded healing clears the original immunity bit");
        finish(&mut b,&d,&c);
        assert_eq!(b.single_history.landed[target].as_deref(),if flags==0 {Some("PRESENT")}else {Some("UNAVAILABLE")});
        assert_eq!(if actor {b.enemy_last_hit_type}else {b.player_last_hit_type},if wonder {None}else if full {Some(10)}else {Some(0)},"only actual successful MoveEnd produces Normal0; a matrix full-HP exit preserves the old type");
        assert_eq!(b.single_history.source[target],Some(target^1));
        assert_pp(&b,actor,9);
    }}
}
