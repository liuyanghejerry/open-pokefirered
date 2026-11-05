//! Native healing script prefixes, not preview healing calculators.
//!
//! pret/pokefirered 037335f4c725d7c9aecdac87066f2002b4bd7e14:
//! data/battle_scripts_1.s:735 (Rest), :1357 (party cures), :1726
//! (all three sunlight heals), :2080 (Stockpile), :2115 (Swallow),
//! :2353/:2372 (Wish/Ingrain); battle_script_commands.c:6480-6569,
//! :6570-6643, :7995-8100, :8478-8504. These scripts place ppreduce
//! after attackcanceler and before eligibility/full-HP checks. Metronome
//! (:1143) has no ppreduce: the called script bills its original physical
//! caller slot. Sleep Talk (:1307) instead pays first and sets NO_PPDEDUCT.
//!
//! Each effect snapshot below is a legal, already selected action boundary.
//! The live variant executes ExecuteSingleAction, native continuations,
//! animations, and MoveEnd via update(). It deliberately stops before EOT:
//! rain/sand damage, Wish ticks and Rest's next sleep gate are not healing
//! script prefixes. Raw HP=60000 is separately labelled a command-domain
//! arithmetic boundary, not a naturally obtainable species stat.
use super::*;

fn mon(b:&Battle,p:bool)->&Mon {if p {&b.player}else {&b.enemy}}
fn mon_mut(b:&mut Battle,p:bool)->&mut Mon {if p {&mut b.player}else {&mut b.enemy}}
fn status(b:&Battle,p:bool)->StatusCondition {if p {b.player_status}else {b.enemy_status}}
fn set_status(b:&mut Battle,p:bool,s:StatusCondition) {if p {b.player_status=s;}else {b.enemy_status=s;}}
fn stock(b:&Battle,p:bool)->u8 {if p {b.player_stockpile}else {b.enemy_stockpile}}

fn board(d:&Pokedex,p:bool,name:&str)->Battle {
    let mut b=Battle::new(d,vec![Mon::new(d,"CLEFABLE",50,&[name,"SPLASH"])],"CLEFABLE",50,41);
    for side in [false,true] {
        let m=mon_mut(&mut b,side);
        m.moves=vec![(if side==p {name}else {"SPLASH"}.into(),10),("SPLASH".into(),20)];
        m.hp=100;m.max_hp=601;m.ability=None;m.held_item=None;m.traded=false;
        m.attack=100;m.defense=100;m.sp_atk=100;m.sp_def=100;m.speed=100;
    }
    b.party[0]=b.player.clone();b.obedience.exempt=true;
    b.rng=EncounterRng::from_native_state(41);b
}

#[derive(Default)]
struct Trace {animations:Vec<String>,text:Vec<String>}
impl Trace {
    fn observe(&mut self,steps:&[Step]) {
        for s in steps {
            match s {
                Step::Attack {move_name,..}|Step::CallerAnimation {move_name,..}=> {
                    if !self.animations.contains(move_name) {self.animations.push(move_name.clone());}
                }
                Step::ShowText(t)=>if !self.text.contains(t) {self.text.push(t.clone());},
                _=>{},
            }
        }
    }
    fn animated(&self,name:&str)->bool {self.animations.iter().any(|n|n==name)}
    fn contains(&self,s:&str)->bool {self.text.iter().any(|t|t.contains(s))}
}

/// No FinishSingleTurn is supplied: only this actual action is under test.
fn run(b:&mut Battle,d:&Pokedex,c:&TypeChart,p:bool,name:&str,live:bool)->Trace {
    let mut trace=Trace::default();
    if live {
        let input=b.selected_single_action(p,name);
        b.play_steps(vec![Step::ExecuteSingleAction {player:p,move_name:name.into(),rebound:false,selection:Some(input)}]);
        let mut buttons=InputState::new();
        for frame in 0..8000 {
            trace.observe(&b.script);
            // Successful heals now own a native script tail instead of a
            // preview Step::Attack. Record only its actual main VM, never an
            // Arm/intent step or a Substitute wrapper movie.
            if b.move_anim.is_some() {
                if let Some(p)=b.move_heal_projection().filter(|p|p["movie"]=="Main") {
                    let name=p["move"].as_str().expect("actual healing move");
                    if !trace.animations.iter().any(|n|n==name) {trace.animations.push(name.into());}
                }
            }
            if matches!(b.phase,BattlePhase::Menu) {return trace;}
            buttons.begin_frame();
            if frame%2==0 {buttons.press(GbButton::A);}else {buttons.release(GbButton::A);}
            b.update(d,c,&buttons);
        }
        panic!("healing action did not return: {} / {:?}",b.debug_phase(),b.message);
    } else {
        let mut steps=Vec::new();strike_inner(b,d,c,&mut steps,p,name.into(),false);
        trace.observe(&steps);
    }
    trace
}
fn rng(b:&Battle)->(u32,u64) {(b.rng.state(),b.rng.calls() as u64)}
/// Original animation callbacks share Random with the command interpreter.
/// Literal C reproduction: single-healing/original-animation-rng/trace.jsonl.
/// Wish creates 21 MiniTwinklingStars (2 draws each); MorningSun creates
/// 15 GreenStar parents (1 draw each). Eager script planning has no movie.
fn animated_rng(before:(u32,u64),name:&str,live:bool,animated:bool)->(u32,u64) {
    let count=if live&&animated {match name {"WISH"=>42,"MORNING_SUN"=>15,_=>0}}else {0};
    let mut r=EncounterRng::from_native_state(before.0);for _ in 0..count {r.next(65536);}
    (r.state(),before.1+count)
}
fn assert_pp(b:&Battle,p:bool,slot:usize,pp:u8) {
    assert_eq!(mon(b,p).moves[slot].1,pp,"active physical slot");
    if p {assert_eq!(b.party[0].moves[slot].1,pp,"native permanent party slot");}
}

#[test]
fn all_weather_heals_pay_once_before_success_and_full_hp_failure_even_against_pressure() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for p in [false,true] {for name in ["MORNING_SUN","SYNTHESIS","MOONLIGHT"] {
        for full in [false,true] {for pp in [1,10] {
            let mut b=board(&d,p,name);mon_mut(&mut b,p).moves[0].1=pp;
            mon_mut(&mut b,!p).ability=Some("PRESSURE".into());
            if full {mon_mut(&mut b,p).hp=601;}
            b.party[0]=b.player.clone();let before=rng(&b);
            let t=run(&mut b,&d,&c,p,name,live);
            assert_pp(&b,p,0,pp-1);
            assert_eq!(mon(&b,p).hp,if full {601}else {400});
            assert_eq!(t.animated(name),!full,"full-HP branch skips PresentHealTarget");
            assert_eq!(rng(&b),animated_rng(before,name,live,!full),"only original animation draws; no accuracy, duration, or target draw");
        }}
    }}}
}

#[test]
fn sunlight_fraction_is_shared_by_all_three_moves_and_all_alive_suppressors() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for p in [false,true] {for name in ["MORNING_SUN","SYNTHESIS","MOONLIGHT"] {
        for weather in 0..=4 {for suppress in 0..5 {
            let mut b=board(&d,p,name);b.weather=weather;b.weather_turns=5;
            if suppress!=0 {
                let side=if suppress<=2 {p}else {!p};
                mon_mut(&mut b,side).ability=Some(if suppress%2==1 {"CLOUD_NINE"}else {"AIR_LOCK"}.into());
            }
            b.party[0]=b.player.clone();let before=rng(&b);
            run(&mut b,&d,&c,p,name,live);
            let amount=if weather==0||suppress!=0 {300}else if weather==2 {400}else {150};
            assert_eq!(mon(&b,p).hp,100+amount,"{live}/{p}/{name}/weather={weather}/suppress={suppress}");
            assert_eq!((b.weather,b.weather_turns),(weather,5),"suppression does not erase host weather");
            assert_eq!(mon(&b,!p).hp,100,"recovery target is the user");
            assert_eq!(rng(&b),animated_rng(before,name,live,true));assert_pp(&b,p,0,9);
        }}
    }}}
}

#[test]
fn sunlight_recovery_clamps_to_missing_hp_and_never_rounds_to_zero() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for p in [false,true] {for weather in 0..=4 {
        for (hp,max,expected) in [(600,601,601),(1,3,if weather==2 {3}else {2})] {
            let mut b=board(&d,p,"MOONLIGHT");b.weather=weather;
            mon_mut(&mut b,p).hp=hp;mon_mut(&mut b,p).max_hp=max;b.party[0]=b.player.clone();
            let before=rng(&b);run(&mut b,&d,&c,p,"MOONLIGHT",live);
            assert_eq!(mon(&b,p).hp,expected,"{live}/{p}/{weather}/{max}");
            assert_pp(&b,p,0,9);assert_eq!(rng(&b),before);
        }
    }}}
}

#[test]
fn original_sunlight_command_promotes_multiplication_before_the_u16_hp_assignment() {
    let d=Pokedex::load();let c=TypeChart::load();
    let mut b=board(&d,true,"SYNTHESIS");b.weather=2;b.player.hp=1;b.player.max_hp=60000;
    b.party[0]=b.player.clone();run(&mut b,&d,&c,true,"SYNTHESIS",false);
    assert_eq!(b.player.hp,40001,"original C: 20 * maxHP / 30, not overflowing u16 multiplication");
    assert_pp(&b,true,0,9);
}

#[test]
fn healing_prefix_uses_the_frozen_physical_duplicate_slot() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for name in ["SYNTHESIS","REST","STOCKPILE","SWALLOW","HEAL_BELL","AROMATHERAPY"] {
        let mut b=board(&d,true,name);
        b.player.moves=vec![(name.into(),7),("SPLASH".into(),20),("SPLASH".into(),20),(name.into(),1)];
        b.move_cursor=3;b.party[0]=b.player.clone();
        run(&mut b,&d,&c,true,name,live);
        assert_eq!((b.player.moves[0].1,b.player.moves[3].1),(7,0),"{live}/{name}");
        assert_eq!((b.party[0].moves[0].1,b.party[0].moves[3].1),(7,0));
    }}
}

#[test]
fn primary_cancellation_stops_the_native_healing_prefix_before_pp_or_effect() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for p in [false,true] {for name in ["SYNTHESIS","REST","STOCKPILE","SWALLOW","HEAL_BELL","AROMATHERAPY"] {for gate in 0..3 {
        let mut b=board(&d,p,name);
        match gate {
            0=>set_status(&mut b,p,StatusCondition::Sleep(2)),
            1=>if p {b.player_disabled=Some((name.into(),4));}else {b.enemy_disabled=Some((name.into(),4));},
            _=>if p {b.player_taunted=4;}else {b.enemy_taunted=4;},
        }
        let before=rng(&b);let t=run(&mut b,&d,&c,p,name,live);
        assert_pp(&b,p,0,10);assert_eq!(mon(&b,p).hp,100);assert_eq!(stock(&b,p),0);
        assert!(!t.animated(name));assert_eq!(rng(&b),before);
        if gate==0 {assert_eq!(status(&b,p),StatusCondition::Sleep(1));}
    }}}}
}

#[test]
fn rest_pays_once_then_replaces_poison_with_native_three_sleep_ticks() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for p in [false,true] {for poisoned in [false,true] {
        let mut b=board(&d,p,"REST");mon_mut(&mut b,!p).ability=Some("PRESSURE".into());
        if poisoned {set_status(&mut b,p,StatusCondition::Poison);}
        let before=rng(&b);let t=run(&mut b,&d,&c,p,"REST",live);
        assert_eq!(status(&b,p),StatusCondition::Sleep(3),"trysetrest writes STATUS1_SLEEP_TURN(3)");
        assert_eq!(mon(&b,p).hp,601);assert_pp(&b,p,0,9);
        assert!(t.animated("REST"));assert_eq!(rng(&b),before);
    }}}
}

#[test]
fn rest_full_hp_still_pays_but_does_not_cure_existing_poison() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for p in [false,true] {
        let mut b=board(&d,p,"REST");mon_mut(&mut b,p).hp=601;set_status(&mut b,p,StatusCondition::Poison);
        let before=rng(&b);let t=run(&mut b,&d,&c,p,"REST",live);
        assert_pp(&b,p,0,9);assert_eq!(status(&b,p),StatusCondition::Poison);
        assert_eq!(mon(&b,p).hp,601);assert!(!t.animated("REST"));assert!(t.contains("HP is full"));
        assert_eq!(rng(&b),before);
    }}
}

#[test]
fn rest_sleep_immunity_precedes_the_full_hp_exit() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for p in [false,true] {for ability in ["INSOMNIA","VITAL_SPIRIT"] {for full in [false,true] {
        let mut b=board(&d,p,"REST");mon_mut(&mut b,p).ability=Some(ability.into());
        if full {mon_mut(&mut b,p).hp=601;}
        let hp=mon(&b,p).hp;let before=rng(&b);let t=run(&mut b,&d,&c,p,"REST",live);
        assert_eq!((mon(&b,p).hp,status(&b,p)),(hp,StatusCondition::None));
        assert!(!t.animated("REST"));assert!(!t.contains("HP is full"),"jumpifcantmakeasleep precedes trysetrest");
        assert_pp(&b,p,0,9);assert_eq!(rng(&b),before);
    }}}}
}

#[test]
fn rest_respects_an_existing_foe_uproar_unless_the_rest_user_has_soundproof() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for p in [false,true] {for soundproof in [false,true] {for full in [false,true] {
        let mut b=board(&d,p,"REST");
        // Explicit native active-lock snapshot, not a claim that this
        // fixture executed the whole preceding turn. Uproar is known in
        // slot0, has paid its setup PP, and is the stored previous choice.
        // Its user is the other battler, so Rest has no forced move.
        mon_mut(&mut b,!p).moves[0]=("UPROAR".into(),9);
        b.native_chosen_move_positions[usize::from(p)]=Some(0);
        if p {b.enemy_last_move=Some("UPROAR".into());}else {b.player_last_move=Some("UPROAR".into());}
        if p {b.enemy_uproar=2;}else {b.player_uproar=2;}
        if soundproof {mon_mut(&mut b,p).ability=Some("SOUNDPROOF".into());}
        if full {mon_mut(&mut b,p).hp=601;}
        b.party[0]=b.player.clone();
        let hp=mon(&b,p).hp;let before=rng(&b);let t=run(&mut b,&d,&c,p,"REST",live);
        let succeeds=soundproof&&!full;
        assert_eq!(mon(&b,p).hp,if succeeds {601}else {hp});
        assert_eq!(status(&b,p),if succeeds {StatusCondition::Sleep(3)}else {StatusCondition::None});
        assert_eq!(t.animated("REST"),succeeds);
        if !soundproof {assert!(!t.contains("HP is full"),"Uproar rejection occurs first");assert!(t.contains("UPROAR kept"));}
        assert_pp(&b,p,0,9);assert_eq!(rng(&b),before);
    }}}}
}

#[test]
fn stockpile_and_swallow_pay_for_every_success_and_native_failure() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for p in [false,true] {for banks in 0..=4 {for full in [false,true] {
        let mut b=board(&d,p,"STOCKPILE");
        mon_mut(&mut b,p).moves.push(("SWALLOW".into(),10));b.party[0]=b.player.clone();
        for turn in 0..banks {
            run(&mut b,&d,&c,p,"STOCKPILE",live);
            assert_eq!(stock(&b,p),(turn+1).min(3));assert_pp(&b,p,0,9-turn);
        }
        if full {mon_mut(&mut b,p).hp=601;}
        if p {b.move_cursor=2;}
        let before=rng(&b);let t=run(&mut b,&d,&c,p,"SWALLOW",live);
        let count=banks.min(3);let succeeds=count!=0&&!full;
        let expected=if full {601}else if count==0 {100}else {(100+601/(1u16<<(3-count))).min(601)};
        assert_eq!(mon(&b,p).hp,expected,"{live}/{p}/{banks}/{full}");
        assert_eq!(stock(&b,p),0);assert_pp(&b,p,2,9);
        assert_eq!(t.animated("SWALLOW"),succeeds);assert_eq!(rng(&b),before);
    }}}}
}

#[test]
fn swallow_rounds_a_nonempty_tiny_bank_up_to_one_hp() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for p in [false,true] {
        let mut b=board(&d,p,"STOCKPILE");mon_mut(&mut b,p).moves.push(("SWALLOW".into(),10));b.party[0]=b.player.clone();
        run(&mut b,&d,&c,p,"STOCKPILE",live);
        mon_mut(&mut b,p).hp=1;mon_mut(&mut b,p).max_hp=3;if p {b.move_cursor=2;}
        run(&mut b,&d,&c,p,"SWALLOW",live);
        assert_eq!((mon(&b,p).hp,stock(&b,p)),(2,0));assert_pp(&b,p,2,9);
    }}
}

#[test]
fn party_cures_pay_even_when_no_status_exists_and_only_bell_obeys_soundproof() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for p in [false,true] {for name in ["HEAL_BELL","AROMATHERAPY"] {for sick in [false,true] {for blocked in [false,true] {
        let mut b=board(&d,p,name);
        let mut bench=Mon::new(&d,"LOUDRED",50,&["SPLASH"]);bench.ability=Some("SOUNDPROOF".into());
        if sick {set_status(&mut b,p,StatusCondition::Poison);bench.status=Some(StatusCondition::Burn);}
        if blocked {mon_mut(&mut b,p).ability=Some("SOUNDPROOF".into());}
        if p {b.party.push(bench);}else {b.admit_test_enemy(bench);b.is_trainer=true;}
        b.party[0]=b.player.clone();let before=rng(&b);let t=run(&mut b,&d,&c,p,name,live);
        assert_eq!(status(&b,p),if sick&&blocked&&name=="HEAL_BELL" {StatusCondition::Poison}else {StatusCondition::None});
        let bench=if p {&b.party[1]}else {&b.enemy_queue[0]};
        assert_eq!(bench.status,if sick&&name=="HEAL_BELL" {Some(StatusCondition::Burn)}else {None});
        assert_pp(&b,p,0,9);assert!(t.animated(name));assert_eq!(rng(&b),before);
    }}}}}
}

fn metronome_seed(d:&Pokedex,wanted:&str)->u32 {
    (0..1_000_000u32).find(|seed| {
        let mut r=EncounterRng::from_native_state(*seed);
        loop {let id=r.next(512)+1;if id>=d.moves_count() {continue;}
            if let Some(m)=d.move_by_id(id) {if !firered_data::battle::metronome_forbidden(&m.name) {return m.name==wanted;}}
        }
    }).unwrap()
}

#[test]
fn natural_metronome_called_heals_bill_the_caller_slot_using_the_called_user_target() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for p in [false,true] {for called in ["SYNTHESIS","MOONLIGHT","REST","SWALLOW"] {
        let mut b=board(&d,p,"METRONOME");b.weather=2;
        mon_mut(&mut b,p).moves=vec![(called.into(),9),("SPLASH".into(),20),("METRONOME".into(),7),("SPLASH".into(),20)];
        if p {b.move_cursor=2;}
        mon_mut(&mut b,!p).ability=Some("PRESSURE".into());
        if called=="SWALLOW" {
            mon_mut(&mut b,p).moves[3]=("STOCKPILE".into(),10);b.party[0]=b.player.clone();if p {b.move_cursor=3;}
            run(&mut b,&d,&c,p,"STOCKPILE",live);if p {b.move_cursor=2;}
        }
        // Independent compiled original Cmd_metronome cases: first three
        // seeds are frozen C outputs, not synthesized Rust expectations.
        let seed=match called {"SYNTHESIS"=>981,"REST"=>134,"SWALLOW"=>107,_=>metronome_seed(&d,called)};
        b.party[0]=b.player.clone();b.rng=EncounterRng::from_native_state(seed);
        let mut expected=b.rng.clone();
        loop {let id=expected.next(512)+1;if id>=d.moves_count() {continue;}
            if d.move_by_id(id).is_some_and(|m|!firered_data::battle::metronome_forbidden(&m.name)) {break;}
        }
        let t=run(&mut b,&d,&c,p,"METRONOME",live);
        assert_pp(&b,p,2,6);assert_pp(&b,p,0,9);assert_eq!(mon(&b,p).moves[1].1,20);
        assert_eq!(if p {b.player_last_move.as_deref()}else {b.enemy_last_move.as_deref()},Some("METRONOME"));
        assert_eq!(mon(&b,p).hp,match called {"REST"=>601,"SWALLOW"=>250,_=>500});
        if called=="REST" {assert_eq!(status(&b,p),StatusCondition::Sleep(3));}
        assert!(t.animated("METRONOME")&&t.animated(called));
        assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()),"chooser only; called user-target heal has no draw");
    }}}
}

#[test]
fn natural_sleep_talk_called_heals_preserve_no_pp_and_rest_rejects_existing_sleep() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for p in [false,true] {for called in ["SYNTHESIS","REST","SWALLOW"] {
        let mut b=board(&d,p,"SLEEP_TALK");b.weather=2;
        mon_mut(&mut b,p).moves=vec![("SLEEP_TALK".into(),10),(called.into(),10),("SPLASH".into(),20),("SPLASH".into(),20)];
        // A valid stocked snapshot established by Stockpile's own handler.
        if called=="SWALLOW" {
            mon_mut(&mut b,p).moves[3]=("STOCKPILE".into(),10);if p {b.move_cursor=3;}
            b.party[0]=b.player.clone();run(&mut b,&d,&c,p,"STOCKPILE",live);
            if p {b.move_cursor=0;}
        }
        set_status(&mut b,p,StatusCondition::Sleep(2));b.party[0]=b.player.clone();
        let seed=(0..65536).find(|seed|EncounterRng::from_native_state(*seed).next(4)==1).unwrap();
        b.rng=EncounterRng::from_native_state(seed);let mut expected=b.rng.clone();assert_eq!(expected.next(4),1);
        let t=run(&mut b,&d,&c,p,"SLEEP_TALK",live);
        assert_eq!(mon(&b,p).hp,match called {"REST"=>100,"SWALLOW"=>250,_=>500});
        assert_eq!(status(&b,p),StatusCondition::Sleep(1),"RestIsAlreadyAsleep exits before trysetrest");
        assert_pp(&b,p,0,9);assert_pp(&b,p,1,10);
        assert_eq!(t.animated("REST"),false,"asleep Rest has no heal animation");
        if called=="REST" {
            // Literal sText_PkmnAlreadyAsleep2, battle_message.c:86.
            // The real caller remains asleep and must not print a heal,
            // Uproar, immunity, or full-HP failure in its place.
            let expected=if p {"CLEFABLE is\nalready asleep!"}else {"Wild CLEFABLE is\nalready asleep!"};
            assert!(t.text.iter().any(|line|line==expected),"original failure text and line break: {:?}",t.text);
        }
        assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
    }}}
}

#[test]
fn snatch_replays_a_healing_prefix_without_a_second_pp_bill_or_primary_gate() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for user in [false,true] {for name in ["SYNTHESIS","REST"] {
        let mut b=board(&d,user,name);mon_mut(&mut b,!user).moves=vec![("SNATCH".into(),10),("SPLASH".into(),20)];
        b.last_player_first=!user; // +4 Snatch executes before the pending heal.
        b.party[0]=b.player.clone();b.weather=2;
        run(&mut b,&d,&c,!user,"SNATCH",live);
        assert!(if user {b.enemy_snatch}else {b.player_snatch});
        let before=rng(&b);run(&mut b,&d,&c,user,name,live);
        assert_eq!(mon(&b,user).hp,100);assert_eq!(mon(&b,!user).hp,if name=="REST" {601}else {500});
        if name=="REST" {assert_eq!(status(&b,!user),StatusCondition::Sleep(3));}
        assert_pp(&b,user,0,9);assert_pp(&b,!user,0,9);
        assert!(!(if user {b.enemy_snatch}else {b.player_snatch}));assert_eq!(rng(&b),before);
    }}}
}

#[test]
fn wish_ingrain_and_half_heal_keep_their_existing_success_failure_prefixes() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for p in [false,true] {for name in ["WISH","INGRAIN","RECOVER"] {
        let mut b=board(&d,p,name);mon_mut(&mut b,!p).ability=Some("PRESSURE".into());
        let before=rng(&b);run(&mut b,&d,&c,p,name,live);assert_pp(&b,p,0,9);
        if name=="RECOVER" {mon_mut(&mut b,p).hp=601;}
        let t=run(&mut b,&d,&c,p,name,live);assert_pp(&b,p,0,8);
        assert!(!t.animated(name),"existing-state/full-HP failure skips effect animation");
        assert_eq!(rng(&b),animated_rng(before,name,live,true));
    }}}
}

#[test]
fn wish_live_animation_uses_the_original_forty_two_random_draws() {
    let d=Pokedex::load();let c=TypeChart::load();
    for p in [false,true] {
        let mut b=board(&d,p,"WISH");let before=rng(&b);
        run(&mut b,&d,&c,p,"WISH",true);
        assert_eq!(rng(&b),(69522499,42),"literal original WishStar/MiniTwinklingStar+Random, seed41");
        assert_eq!(rng(&b),animated_rng(before,"WISH",true,true));assert_pp(&b,p,0,9);
    }
}

#[test]
fn morning_sun_live_animation_uses_the_original_fifteen_green_star_draws() {
    let d=Pokedex::load();let c=TypeChart::load();
    for p in [false,true] {
        let mut b=board(&d,p,"MORNING_SUN");
        run(&mut b,&d,&c,p,"MORNING_SUN",true);
        assert_eq!(rng(&b),(1922107742,15),"15 original AnimGreenStar initializers, seed41; no script/target RNG");
        assert_eq!(mon(&b,p).hp,400);
    }
}

#[test]
fn fainted_weather_suppressors_are_absent_from_the_original_alive_field_query() {
    let d=Pokedex::load();
    for p in [false,true] {for ability in ["CLOUD_NINE","AIR_LOCK"] {
        let mut b=board(&d,p,"SYNTHESIS");b.weather=2;
        mon_mut(&mut b,!p).ability=Some(ability.into());mon_mut(&mut b,!p).hp=0;
        // Isolated CHECK_ON_FIELD command domain: this is not a claim
        // that a finished KO turn dispatches another healing action.
        assert_eq!(b.eff_weather(),2,"native AbilityBattleEffects case19 skips HP0");
        mon_mut(&mut b,!p).hp=1;assert_eq!(b.eff_weather(),0);
    }}
}

#[test]
fn weather_heal_native_field_query_preserves_short_circuits_and_last_used_ability() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for (weather,full,ability,expected) in [
        (0,false,"STATIC",43),(2,false,"STATIC",9),(2,true,"STATIC",43),
        (2,false,"CLOUD_NINE",13),(2,false,"AIR_LOCK",77),
    ] {
        let mut b=board(&d,false,"SYNTHESIS");b.weather=weather;
        b.player.ability=Some(ability.into());b.enemy.ability=Some("SOUNDPROOF".into());
        if full {b.enemy.hp=601;}
        b.party[0]=b.player.clone();
        // Observe recoverbasedonsunlight before MoveEnd's later ability calls.
        // In particular case5 then reads the attacker's SOUNDPROOF, even if
        // there is no pending Synchronize effect. That is a different command.
        b.live_strike_execution=live;
        let selected=b.selected_single_action(false,"SYNTHESIS");
        let mut context=native_action::ActionContext::selected_input(&b,false,"SYNTHESIS".into(),selected);
        context.begin_selected_execution(&mut b,&d,selected);
        b.native_single_move_begin(d.move_("SYNTHESIS").unwrap().type_id);
        b.native_single_move_context(&context);
        let mut steps=Vec::new();
        dispatch_effect(&mut b,&d,&c,&mut steps,false,"SYNTHESIS".into(),false,None,&mut context);
        assert_eq!(b.native_last_used_ability,expected,"{live}/{weather}/{full}/{ability}: original AbilityBattleEffects prologue and case19, before MoveEnd");
        assert_pp(&b,false,0,9);
        // The actual action's exit must retain the *later* command's value.
        let mut complete=board(&d,false,"SYNTHESIS");complete.weather=weather;
        complete.player.ability=Some(ability.into());complete.enemy.ability=Some("SOUNDPROOF".into());
        if full {complete.enemy.hp=601;}
        complete.party[0]=complete.player.clone();
        run(&mut complete,&d,&c,false,"SYNTHESIS",live);
        assert_eq!(complete.native_last_used_ability,43,"MoveEnd case5 queries the actual attacker");
        assert_pp(&complete,false,0,9);
    }}
}

#[test]
fn natural_weather_setup_scripts_pay_before_success_and_already_active_failure() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for p in [false,true] {for (name,weather) in [("RAIN_DANCE",1),("SUNNY_DAY",2),("SANDSTORM",3),("HAIL",4)] {
        let mut b=board(&d,p,name);run(&mut b,&d,&c,p,name,live);
        assert_pp(&b,p,0,9);assert_eq!((b.weather,b.weather_turns,b.weather_permanent),(weather,5,false));
        b.weather_turns=3;run(&mut b,&d,&c,p,name,live);
        assert_pp(&b,p,0,8);assert_eq!((b.weather,b.weather_turns,b.weather_permanent),(weather,3,false));
    }}}
}

#[test]
fn an_actual_sunny_day_action_supplies_moonlights_shared_sun_fraction() {
    let d=Pokedex::load();let c=TypeChart::load();
    for live in [false,true] {for p in [false,true] {
        let mut b=board(&d,p,"SUNNY_DAY");
        mon_mut(&mut b,p).hp=38;mon_mut(&mut b,p).max_hp=155;
        mon_mut(&mut b,p).moves=vec![("SUNNY_DAY".into(),5),("SPLASH".into(),20),("MOONLIGHT".into(),5)];
        b.party[0]=b.player.clone();run(&mut b,&d,&c,p,"SUNNY_DAY",live);
        assert_eq!(b.weather,2);if p {b.move_cursor=2;}
        run(&mut b,&d,&c,p,"MOONLIGHT",live);
        assert_eq!(mon(&b,p).hp,141,"38 + 20*155/30; matches immutable native QA initial stats");
        assert_pp(&b,p,0,4);assert_pp(&b,p,2,4);
    }}
}
