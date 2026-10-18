//! HandleAction_UseMove re-reads Encore at the execution boundary.
//!
//! Original: pret/pokefirered 037335f4c725d7c9aecdac87066f2002b4bd7e14,
//! battle_main.c:3963-4022 (Struggle > locked action > stored Encore slot),
//! battle_script_commands.c:7642-7677 (first LastMoves match owns the slot),
//! battle_util.c:999-1016 (slot validation/PP at end turn), :3054-3132
//! (GetMoveTarget). These tests use actual deferred handlers and update(),
//! including a whole turn planned before the faster Encore has executed.
//! No test injects an Encore, multi-turn or recharge flag.
use super::*;

fn mon(b:&Battle,player:bool)->&Mon {if player {&b.player}else {&b.enemy}}
fn mon_mut(b:&mut Battle,player:bool)->&mut Mon {if player {&mut b.player}else {&mut b.enemy}}
fn lock(b:&Battle,player:bool)->Option<&str> {
    (if player {&b.player_encore}else {&b.enemy_encore}).as_ref().map(|(name,_)|name.as_str())
}
fn last(b:&Battle,player:bool)->Option<&str> {
    if player {b.player_last_move.as_deref()}else {b.enemy_last_move.as_deref()}
}
fn board(d:&Pokedex,caster:bool,prior:&str)->Battle {
    let mut b=Battle::new(d,vec![Mon::new(d,"ALAKAZAM",50,&[prior,"ENCORE","SPLASH","TAUNT"])],"GRUMPIG",50,41);
    for player in [true,false] {
        let m=mon_mut(&mut b,player);
        m.moves=vec![(prior.into(),20),("ENCORE".into(),5),("SPLASH".into(),20),("TAUNT".into(),20)];
        m.ability=None;m.held_item=None;m.traded=false;
        m.hp=1000;m.max_hp=1000;m.attack=100;m.defense=100;m.sp_atk=100;m.sp_def=100;
        m.speed=if player==caster {1000}else {10};
    }
    b.party[0]=b.player.clone();b.obedience.exempt=true;
    b.rng=EncounterRng::from_native_state(41);b
}
fn finish(b:&mut Battle,d:&Pokedex,c:&TypeChart) {
    single_test_tick_until(b,d,c,|b|matches!(b.phase,BattlePhase::Menu));
}
/// Legal preselected previous-turn actions. The normal controller performs
/// all effects/PP/MoveEnd/end-turn; this fixture never supplies LastMoves.
fn prior_turn(b:&mut Battle,d:&Pokedex,c:&TypeChart,actions:&[(bool,&str)]) {
    b.clear_turn_flags();b.last_player_first=actions[0].0;
    b.turn_player_move=actions.iter().find(|(p,_)|*p).map(|(_,n)|(*n).into());
    b.turn_enemy_move=actions.iter().find(|(p,_)|!*p).map(|(_,n)|(*n).into());
    let mut steps:Vec<_>=actions.iter().map(|(p,n)|Step::ExecuteSingleAction {player:*p,move_name:(*n).into(),rebound:false,selection:None}).collect();
    steps.push(Step::FinishSingleTurn);b.play_steps(steps);finish(b,d,c);
}
/// Fix only the wild controller's legal input choice, before any handler.
/// Turn planning consumes the shared Quick Claw roll, then native wild slot
/// rejection draws. Effects below use the resulting RNG without reseeding.
fn controller_seed(b:&Battle,d:&Pokedex,enemy_pick:&str)->u32 {
    (0..65536u32).find(|seed| {
        if b.locked_action_move(false).is_some()||b.all_moves_unusable(d,false) {return true;}
        let mut rng=EncounterRng::from_native_state(*seed);rng.next(65536);
        loop {
            let slot=rng.next(4) as usize;
            if let Some((name,_))=b.enemy.moves.get(slot) {
                if d.move_(name).is_some() {return name==enemy_pick;}
            }
        }
    }).unwrap()
}
fn begin_actual_turn(b:&mut Battle,d:&Pokedex,c:&TypeChart,player_pick:&str,enemy_pick:&str) {
    b.rng=EncounterRng::from_native_state(controller_seed(b,d,enemy_pick));
    let steps=b.begin_live_turn(d,c,player_pick,true);
    let choices:Vec<_>=steps.iter().filter_map(|s|match s {
        Step::ExecuteSingleAction {player,move_name,..}=>Some((*player,move_name.as_str())),_=>None,
    }).collect();
    assert!(choices.contains(&(true,player_pick)),"player input was queued before Encore: {choices:?}");
    assert!(choices.contains(&(false,enemy_pick)),"opponent input was queued before Encore: {choices:?}");
    b.play_steps(steps);
}
fn pending(b:&mut Battle,d:&Pokedex,c:&TypeChart,player:bool) {
    single_test_tick_until(b,d,c,|b|matches!(b.script.get(b.script_pos),Some(Step::ExecuteSingleAction {player:p,..}) if *p==player));
}
fn execute_and_context(b:&mut Battle,d:&Pokedex,c:&TypeChart,player:bool)->native_action::ActionContext {
    assert!(matches!(b.script.get(b.script_pos),Some(Step::ExecuteSingleAction {player:p,..}) if *p==player));
    assert!(b.execute_deferred_single_step(d,c));
    b.script.iter().skip(b.script_pos).find_map(|s|match s {
        Step::FinishChosenAction(ctx) if ctx.player==player=>Some((**ctx).clone()),_=>None,
    }).expect("the actual handler queued its single MoveEnd context")
}
fn assert_encored_context(ctx:&native_action::ActionContext,input:&str,input_slot:usize,effect:&str,slot:usize,target:usize) {
    assert_eq!((ctx.chosen.as_str(),ctx.chosen_slot),(input,Some(input_slot)),"controller input stays stable");
    assert_eq!((ctx.native_chosen.as_deref(),ctx.native_chosen_slot),(Some(effect),Some(slot)),"native ChosenMove/ChosenPos re-read the stored Encore owner");
    assert_eq!((ctx.current.as_str(),ctx.current_slot,ctx.target),(effect,Some(slot),target));
}

#[test]
fn faster_encore_replaces_the_slower_preselected_move_at_the_deferred_handler_both_sides() {
    let d=Pokedex::load();let c=TypeChart::load();
    for caster in [false,true] {
        let mut b=board(&d,caster,"GROWL");
        prior_turn(&mut b,&d,&c,&[(caster,"SPLASH"),(!caster,"GROWL")]);
        assert_eq!(last(&b,!caster),Some("GROWL"));
        let before=if caster {b.player_stages.attack}else {b.enemy_stages.attack};
        if !caster {b.move_cursor=2;}
        begin_actual_turn(&mut b,&d,&c,if caster {"ENCORE"}else {"SPLASH"},if caster {"SPLASH"}else {"ENCORE"});
        assert_eq!(b.last_player_first,caster);
        assert_eq!(lock(&b,!caster),None,"planning cannot execute the faster Encore");
        let planned=(b.turn_player_move.clone(),b.turn_enemy_move.clone());
        pending(&mut b,&d,&c,!caster);
        assert_eq!(lock(&b,!caster),Some("GROWL"));
        assert_eq!(mon(&b,!caster).moves[0].1,19,"pending action has not paid PP");
        let ctx=execute_and_context(&mut b,&d,&c,!caster);
        assert_encored_context(&ctx,"SPLASH",2,"GROWL",0,usize::from(!caster));
        assert_eq!(if caster {b.player_stages.attack}else {b.enemy_stages.attack},before-1);
        assert_eq!((mon(&b,!caster).moves[0].1,mon(&b,!caster).moves[2].1),(18,20));
        assert_eq!((b.turn_player_move.clone(),b.turn_enemy_move.clone()),planned,"no replan/order replacement");
        finish(&mut b,&d,&c);
        assert_eq!(last(&b,!caster),Some("GROWL"));
        if !caster {assert_eq!((b.party[0].moves[0].1,b.party[0].moves[2].1),(18,20));}
    }
}

#[test]
fn same_turn_encore_retargets_a_pending_opponent_move_to_the_actual_recover_user() {
    let d=Pokedex::load();let c=TypeChart::load();
    for caster in [false,true] {
        let mut b=board(&d,caster,"RECOVER");mon_mut(&mut b,!caster).hp=100;
        prior_turn(&mut b,&d,&c,&[(caster,"SPLASH"),(!caster,"RECOVER")]);
        assert_eq!(mon(&b,!caster).hp,600);
        if !caster {b.move_cursor=1;}
        begin_actual_turn(&mut b,&d,&c,"ENCORE","ENCORE");
        pending(&mut b,&d,&c,!caster);
        let ctx=execute_and_context(&mut b,&d,&c,!caster);
        assert_encored_context(&ctx,"ENCORE",1,"RECOVER",0,usize::from(caster));
        finish(&mut b,&d,&c);
        assert_eq!(mon(&b,!caster).hp,1000,"the encored heal targets its user");
        assert_eq!((mon(&b,!caster).moves[0].1,mon(&b,!caster).moves[1].1),(18,5));
    }
}

#[test]
fn encore_owns_the_first_duplicate_slot_even_when_the_previous_growl_used_the_last_slot() {
    let d=Pokedex::load();let c=TypeChart::load();let mut b=board(&d,false,"GROWL");
    b.player.moves=vec![("GROWL".into(),1),("ENCORE".into(),5),("SPLASH".into(),20),("GROWL".into(),20)];
    b.party[0]=b.player.clone();b.move_cursor=3;
    prior_turn(&mut b,&d,&c,&[(false,"SPLASH"),(true,"GROWL")]);
    assert_eq!((b.player.moves[0].1,b.player.moves[3].1),(1,19));
    b.move_cursor=2;
    begin_actual_turn(&mut b,&d,&c,"SPLASH","ENCORE");pending(&mut b,&d,&c,true);
    assert_eq!(lock(&b,true),Some("GROWL"));
    let ctx=execute_and_context(&mut b,&d,&c,true);
    assert_encored_context(&ctx,"SPLASH",2,"GROWL",0,1);
    assert_eq!((b.player.moves[0].1,b.player.moves[2].1,b.player.moves[3].1),(0,20,19));
    finish(&mut b,&d,&c);
    assert_eq!(lock(&b,true),None,"PP0 at the recorded slot ends Encore despite another duplicate having PP");
    assert_eq!((b.party[0].moves[0].1,b.party[0].moves[3].1),(0,19));
}

#[test]
fn first_duplicate_with_zero_pp_rejects_encore_instead_of_searching_a_later_usable_duplicate() {
    let d=Pokedex::load();let c=TypeChart::load();let mut b=board(&d,false,"GROWL");
    b.player.moves=vec![("GROWL".into(),0),("ENCORE".into(),5),("SPLASH".into(),20),("GROWL".into(),20)];
    b.party[0]=b.player.clone();b.move_cursor=3;
    prior_turn(&mut b,&d,&c,&[(false,"SPLASH"),(true,"GROWL")]);
    b.move_cursor=2;begin_actual_turn(&mut b,&d,&c,"SPLASH","ENCORE");pending(&mut b,&d,&c,true);
    assert_eq!(lock(&b,true),None);
    let ctx=execute_and_context(&mut b,&d,&c,true);
    assert_encored_context(&ctx,"SPLASH",2,"SPLASH",2,0);
    finish(&mut b,&d,&c);
    assert_eq!((b.player.moves[0].1,b.player.moves[2].1,b.player.moves[3].1),(0,19,19));
    assert_eq!(b.enemy.moves[1].1,4,"failed Encore still pays once");
}

#[test]
fn encore_selected_target_draws_happen_at_execution_before_the_moves_own_accuracy() {
    let d=Pokedex::load();let c=TypeChart::load();
    assert_eq!(d.move_("TICKLE").unwrap().target,0,"native selected-target class");
    for caster in [false,true] {
        let mut b=board(&d,caster,"TICKLE");
        prior_turn(&mut b,&d,&c,&[(caster,"SPLASH"),(!caster,"TICKLE")]);
        if !caster {b.move_cursor=2;}
        begin_actual_turn(&mut b,&d,&c,if caster {"ENCORE"}else {"SPLASH"},if caster {"SPLASH"}else {"ENCORE"});
        pending(&mut b,&d,&c,!caster);
        assert_eq!(lock(&b,!caster),Some("TICKLE"));
        let mut expected=b.rng.clone();
        while expected.next(2) as usize==usize::from(caster) {}
        expected.next(100); // EffectTickle accuracycheck, no damage/secondary roll.
        let ctx=execute_and_context(&mut b,&d,&c,!caster);
        assert_encored_context(&ctx,"SPLASH",2,"TICKLE",0,usize::from(!caster));
        assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()),"GetMoveTarget is re-run once at the real handler");
        finish(&mut b,&d,&c);
        assert_eq!((mon(&b,!caster).moves[0].1,mon(&b,!caster).moves[2].1),(18,20));
    }
}

#[test]
fn a_legally_preselected_struggle_stays_struggle_when_fast_encore_arms_endure() {
    let d=Pokedex::load();let c=TypeChart::load();
    for caster in [false,true] {
        let mut b=board(&d,caster,"ENDURE");
        // +4 Endure is usable before the faster opponent's ordinary Taunt.
        // At the next selection all four known moves are status moves.
        prior_turn(&mut b,&d,&c,&[(!caster,"ENDURE"),(caster,"TAUNT")]);
        assert_eq!(last(&b,!caster),Some("ENDURE"));
        assert!(b.all_moves_unusable(&d,!caster));
        begin_actual_turn(&mut b,&d,&c,if caster {"ENCORE"}else {"STRUGGLE"},if caster {"STRUGGLE"}else {"ENCORE"});
        pending(&mut b,&d,&c,!caster);
        assert_eq!(lock(&b,!caster),Some("ENDURE"),"Encore itself succeeds despite the existing Taunt");
        let before=mon(&b,!caster).moves.clone();
        let ctx=execute_and_context(&mut b,&d,&c,!caster);
        assert_eq!(ctx.current,"STRUGGLE");assert_eq!(ctx.native_chosen.as_deref(),Some("STRUGGLE"));
        assert_eq!((ctx.current_slot,ctx.native_chosen_slot),(None,None));
        finish(&mut b,&d,&c);
        assert_eq!(mon(&b,!caster).moves,before,"Struggle never spends the newly encored slot's PP");
        assert_eq!(last(&b,!caster),Some("STRUGGLE"));
    }
}

/// Seed the original native Metronome draw (including rejection), not a
/// replacement move or an injected charged/recharge state.
fn metronome_seed(d:&Pokedex,wanted:&str)->u32 {
    (0..1_000_000u32).find(|seed| {
        let mut rng=EncounterRng::from_native_state(*seed);
        loop {
            let id=rng.next(512)+1;
            if id>=d.moves_count() {continue;}
            if let Some(mv)=d.move_by_id(id) {
                if !firered_data::battle::metronome_forbidden(&mv.name) {return mv.name==wanted;}
            }
        }
    }).unwrap()
}
fn called_locked_move(d:&Pokedex,c:&TypeChart,caster:bool,called:&str)->Battle {
    let mut b=board(d,caster,"METRONOME");
    // Deliberately do not know the called move. The original locked action
    // retains the physical Metronome slot while gLockedMoves stores its ID.
    b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
    b.rng=EncounterRng::from_native_state(metronome_seed(d,called));
    prior_turn(&mut b,d,c,&[(caster,"SPLASH"),(!caster,"METRONOME")]);
    assert_eq!(last(&b,!caster),Some("METRONOME"));
    if called=="HYPER_BEAM" {assert!(if caster {b.enemy_recharging}else {b.player_recharging});}
    assert_eq!(b.locked_action_move(!caster),Some(called));b
}

#[test]
fn an_actual_metronome_skull_bash_release_has_priority_over_same_turn_encore() {
    let d=Pokedex::load();let c=TypeChart::load();
    for caster in [false,true] {
        let mut b=called_locked_move(&d,&c,caster,"SKULL_BASH");
        let pp=mon(&b,!caster).moves[0].1;
        begin_actual_turn(&mut b,&d,&c,if caster {"ENCORE"}else {"SKULL_BASH"},if caster {"SKULL_BASH"}else {"ENCORE"});
        pending(&mut b,&d,&c,!caster);
        assert_eq!(lock(&b,!caster),Some("METRONOME"));
        let ctx=execute_and_context(&mut b,&d,&c,!caster);
        assert_eq!((ctx.current.as_str(),ctx.native_chosen.as_deref()),("SKULL_BASH",Some("SKULL_BASH")));
        finish(&mut b,&d,&c);
        assert!(b.locked_action_move(!caster).is_none());
        assert_eq!(mon(&b,!caster).moves[0].1,pp,"the release never bills Metronome again");
        assert!(mon(&b,caster).hp<1000,"the actual called Skull Bash releases instead of another Metronome call");
    }
}

#[test]
fn an_actual_hyper_beam_recharge_has_priority_over_same_turn_encore() {
    let d=Pokedex::load();let c=TypeChart::load();
    for caster in [false,true] {
        let mut b=board(&d,caster,"HYPER_BEAM");
        b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;
        prior_turn(&mut b,&d,&c,&[(caster,"SPLASH"),(!caster,"HYPER_BEAM")]);
        assert_eq!(last(&b,!caster),Some("HYPER_BEAM"));
        assert!(if caster {b.enemy_recharging}else {b.player_recharging});
        let pp=mon(&b,!caster).moves.clone();
        let hp=(b.player.hp,b.enemy.hp);
        begin_actual_turn(&mut b,&d,&c,if caster {"ENCORE"}else {"HYPER_BEAM"},if caster {"HYPER_BEAM"}else {"ENCORE"});
        pending(&mut b,&d,&c,!caster);
        assert_eq!(lock(&b,!caster),Some("HYPER_BEAM"));
        let ctx=execute_and_context(&mut b,&d,&c,!caster);
        assert_eq!((ctx.current.as_str(),ctx.native_chosen.as_deref()),("HYPER_BEAM",Some("HYPER_BEAM")));
        finish(&mut b,&d,&c);
        assert!(b.script.iter().any(|s|matches!(s,Step::ShowText(text) if text=="It's recharging!")));
        assert!(!if caster {b.enemy_recharging}else {b.player_recharging});
        assert_eq!(mon(&b,!caster).moves,pp);assert_eq!((b.player.hp,b.enemy.hp),hp);
    }
}

#[test]
fn metronomes_actual_recharge_lock_keeps_the_called_id_before_same_turn_encore() {
    // Cmd_metronome:7519-7547 changes CurrentMove but not ChosenMove.
    // SetMoveEffect(MOVE_EFFECT_RECHARGE):2599-2605 separately stores
    // gLockedMoves=CurrentMove. Reading LastMoves here loses that identity.
    let d=Pokedex::load();let c=TypeChart::load();
    for caster in [false,true] {
        let mut b=called_locked_move(&d,&c,caster,"HYPER_BEAM");
        let before=(b.player.hp,b.enemy.hp,mon(&b,!caster).moves.clone());
        begin_actual_turn(&mut b,&d,&c,if caster {"ENCORE"}else {"HYPER_BEAM"},if caster {"HYPER_BEAM"}else {"ENCORE"});
        pending(&mut b,&d,&c,!caster);assert_eq!(lock(&b,!caster),Some("METRONOME"));
        let ctx=execute_and_context(&mut b,&d,&c,!caster);
        assert_eq!((ctx.current.as_str(),ctx.native_chosen.as_deref()),("HYPER_BEAM",Some("HYPER_BEAM")));
        finish(&mut b,&d,&c);
        assert!(!if caster {b.enemy_recharging}else {b.player_recharging});
        assert_eq!((b.player.hp,b.enemy.hp,mon(&b,!caster).moves.clone()),before,"recharge blocks a second call and PP charge");
    }
}

/// Reach the real trysetencore result first: only physical slot2 contains
/// Growl, and input Splash at slot0 is still pending. Subsequent slot writes
/// below are explicit native battle-state snapshots of changed move cells;
/// they do not claim a fabricated third battler or whole-turn Mimic sequence.
fn installed_slot_two(d:&Pokedex,c:&TypeChart)->Battle {
    let mut b=board(d,false,"GROWL");
    b.player.moves=vec![("SPLASH".into(),20),("ENCORE".into(),5),("GROWL".into(),20),("RECOVER".into(),20)];
    b.party[0]=b.player.clone();b.move_cursor=2;
    prior_turn(&mut b,d,c,&[(false,"SPLASH"),(true,"GROWL")]);
    assert_eq!(b.player.moves[2].1,19);b.move_cursor=0;
    begin_actual_turn(&mut b,d,c,"SPLASH","ENCORE");pending(&mut b,d,c,true);
    assert_eq!(lock(&b,true),Some("GROWL"));
    assert_eq!(b.player_encore_pos,2,"the real trysetencore installed this physical cell");
    assert_eq!(b.player_encore_timer_start,b.player_encore.as_ref().unwrap().1);b
}

#[test]
fn a_new_earlier_duplicate_cannot_steal_the_already_installed_encore_slot() {
    let d=Pokedex::load();let c=TypeChart::load();let mut b=installed_slot_two(&d,&c);
    // Preserve the queued controller input and the actual installation owner;
    // changing another cell must not cause a fresh name-to-slot search.
    b.player.moves[0]=("GROWL".into(),20);
    let ctx=execute_and_context(&mut b,&d,&c,true);
    assert_encored_context(&ctx,"SPLASH",0,"GROWL",2,1);
    assert_eq!((b.player.moves[0].1,b.player.moves[2].1),(20,18));
    finish(&mut b,&d,&c);assert_eq!(lock(&b,true),Some("GROWL"));
}

#[test]
fn overwritten_encore_slot_executes_its_new_move_and_clears_the_lock_despite_a_duplicate_elsewhere() {
    let d=Pokedex::load();let c=TypeChart::load();let mut b=installed_slot_two(&d,&c);
    let start=b.player_encore_timer_start;
    b.player.moves[0]=("GROWL".into(),20);
    b.player.moves[2]=("RECOVER".into(),20);b.player.hp=100;
    let ctx=execute_and_context(&mut b,&d,&c,true);
    assert_encored_context(&ctx,"SPLASH",0,"RECOVER",2,0);
    assert_eq!(lock(&b,true),None,"the recorded cell was overwritten; another Growl cannot preserve Encore");
    assert_eq!(b.player_encore_pos,0,"execution's overwritten branch clears the position byte");
    assert_eq!(b.player_encore_timer_start,start,"encoreTimerStartValue survives the execution expiry");
    assert_eq!((b.player.moves[0].1,b.player.moves[2].1,b.player.moves[3].1),(20,19,20));
    finish(&mut b,&d,&c);assert_eq!(b.player.hp,600);
    assert_eq!(last(&b,true),Some("RECOVER"));
}

#[test]
fn endturn_overwritten_encore_slot_expires_silently_and_keeps_position_and_start_timer() {
    let d=Pokedex::load();let c=TypeChart::load();let mut b=installed_slot_two(&d,&c);
    let start=b.player_encore_timer_start;
    b.player.moves[0]=("GROWL".into(),20);b.player.moves[2]=("SPLASH".into(),20);
    let mut steps=Vec::new();b.ent_encore(true,&mut steps);
    assert_eq!(lock(&b,true),None);assert!(steps.is_empty(),"slot replacement is the silent end-turn branch");
    assert_eq!((b.player_encore_pos,b.player_encore_timer_start),(2,start));
}

#[test]
fn endturn_uses_the_installed_slots_pp_and_preserves_position_and_start_when_it_ends() {
    let d=Pokedex::load();let c=TypeChart::load();let mut b=installed_slot_two(&d,&c);
    let start=b.player_encore_timer_start;
    b.player.moves[0]=("GROWL".into(),20);b.player.moves[2].1=0;
    let mut steps=Vec::new();b.ent_encore(true,&mut steps);
    assert_eq!(lock(&b,true),None);
    assert!(steps.iter().any(|s|matches!(s,Step::ShowText(text) if text.ends_with("'s ENCORE ended!"))));
    assert_eq!((b.player_encore_pos,b.player_encore_timer_start),(2,start));
}

#[test]
fn already_active_encore_retargets_once_even_when_the_selected_name_already_matches() {
    let d=Pokedex::load();let c=TypeChart::load();let mut b=board(&d,false,"TICKLE");
    prior_turn(&mut b,&d,&c,&[(false,"SPLASH"),(true,"TICKLE")]);
    b.move_cursor=2;begin_actual_turn(&mut b,&d,&c,"SPLASH","ENCORE");finish(&mut b,&d,&c);
    assert_eq!(lock(&b,true),Some("TICKLE"));
    begin_actual_turn(&mut b,&d,&c,"TICKLE","SPLASH");pending(&mut b,&d,&c,true);
    let mut expected=b.rng.clone();while expected.next(2)==0 {}expected.next(100);
    let ctx=execute_and_context(&mut b,&d,&c,true);
    assert_encored_context(&ctx,"TICKLE",0,"TICKLE",0,1);
    assert_eq!((b.rng.state(),b.rng.calls()),(expected.state(),expected.calls()));
    finish(&mut b,&d,&c);
}

#[test]
fn selected_recover_pays_once_before_success_or_full_hp_failure_with_self_target_pressure() {
    let d=Pokedex::load();let c=TypeChart::load();
    for healer in [false,true] {for full in [false,true] {for initial_pp in [1,20] {for pressure in 0..3 {for live in [false,true] {
        let mut b=board(&d,!healer,"RECOVER");
        mon_mut(&mut b,healer).hp=if full {1000}else {100};
        mon_mut(&mut b,healer).moves[0].1=initial_pp;
        if pressure!=0 {mon_mut(&mut b,if pressure==1 {healer}else {!healer}).ability=Some("PRESSURE".into());}
        b.party[0]=b.player.clone();
        let rng=(b.rng.state(),b.rng.calls());
        let animated=if live {
            // Observe the actual native healing VM. Its Arm step is an
            // intention; a successful live heal no longer leaves Step::Attack.
            b.clear_turn_flags();b.last_player_first=!healer;
            b.turn_player_move=Some(if healer {"RECOVER"}else {"SPLASH"}.into());
            b.turn_enemy_move=Some(if healer {"SPLASH"}else {"RECOVER"}.into());
            b.play_steps(vec![
                Step::ExecuteSingleAction {player:!healer,move_name:"SPLASH".into(),rebound:false,selection:None},
                Step::ExecuteSingleAction {player:healer,move_name:"RECOVER".into(),rebound:false,selection:None},
                Step::FinishSingleTurn,
            ]);
            let mut input=InputState::new();let mut animated=false;let mut returned=false;
            for frame in 0..8000 {
                animated|=b.move_anim.is_some()&&b.move_heal_projection().is_some_and(|p|p["actor"]==healer&&p["move"]=="RECOVER"&&p["movie"]=="Main");
                if matches!(b.phase,BattlePhase::Menu) {returned=true;break;}
                input.begin_frame();if frame%2==0 {input.press(GbButton::A);}else {input.release(GbButton::A);}
                b.update(&d,&c,&input);
            }
            assert!(returned,"actual Recover turn must complete");animated
        }else {
            let mut steps=Vec::new();strike_inner(&mut b,&d,&c,&mut steps,healer,"RECOVER".into(),false);
            b.script=steps;
            b.script.iter().any(|s|matches!(s,Step::Attack {attacker_is_player,move_name,..} if *attacker_is_player==healer&&move_name=="RECOVER"))
        };
        assert_eq!(mon(&b,healer).hp,if full {1000}else {600});
        assert_eq!(mon(&b,healer).moves[0].1,initial_pp-1,"one native PP bill, healer={healer}, full={full}, pressure={pressure}, live={live}");
        if healer {assert_eq!(b.party[0].moves[0].1,initial_pp-1);}
        assert_eq!((b.rng.state(),b.rng.calls()),rng,"self-target Recover never draws accuracy or target RNG");
        assert_eq!(animated,!full,
            "the full-HP failure pays PP but does not start the healing animation");
    }}}}}
}

fn terminal_board(d:&Pokedex,c:&TypeChart,attacker:bool,attack:&str)->Battle {
    let mut b=board(d,attacker,"TICKLE");
    mon_mut(&mut b,attacker).moves[3]=(attack.into(),d.move_(attack).unwrap().pp);
    b.player_stages.accuracy=6;b.enemy_stages.accuracy=6;b.party[0]=b.player.clone();
    prior_turn(&mut b,d,c,&[(attacker,"SPLASH"),(!attacker,"TICKLE")]);
    if !attacker {b.move_cursor=2;}
    begin_actual_turn(&mut b,d,c,if attacker {"ENCORE"}else {"SPLASH"},if attacker {"SPLASH"}else {"ENCORE"});
    finish(&mut b,d,c);assert_eq!(lock(&b,!attacker),Some("TICKLE"));
    // The only HP precondition for the new ordinary KO turn is one remaining
    // HP. Explosion instead actually ends the attacker's own last party mon.
    if attack=="TACKLE" {mon_mut(&mut b,!attacker).hp=1;}
    b.move_cursor=if attacker {3}else {0};
    let enemy_pick=if attacker {"TICKLE"}else {attack};
    b.rng=EncounterRng::from_native_state(controller_seed(&b,d,enemy_pick));b
}

fn run_terminal_turn(b:&mut Battle,d:&Pokedex,c:&TypeChart,attacker:bool,attack:&str,live:bool,first_action_only:bool) {
    let player_pick=if attacker {attack}else {"TICKLE"};
    if !live&&!first_action_only {
        // Actual eager production route, including the already-active Encore
        // menu path's plan_turn_action loop and its unconditional second call.
        b.script=b.plan_turn(d,c,player_pick);
    } else {
        let mut steps=b.begin_live_turn(d,c,player_pick,true);
        let action_positions:Vec<_>=steps.iter().enumerate().filter_map(|(i,s)|matches!(s,Step::ExecuteSingleAction {..}).then_some(i)).collect();
        assert_eq!(action_positions.len(),2);
        assert!(matches!(steps[action_positions[0]],Step::ExecuteSingleAction {player,..} if player==attacker));
        if first_action_only {
            // Source-derived terminal prefix: RunTurnActionsFunctions
            // (battle_main.c:3704-3710) dispatches FINISHED, not USE_MOVE,
            // once this first real attack has exhausted a team. Suppressing
            // only that no-longer-dispatched action gives a complete expected
            // RNG prefix without modelling any damage/accuracy/PP leaf here.
            steps.truncate(action_positions[0]+1);steps.push(Step::FinishSingleTurn);
        }
        if live {
            b.play_steps(steps);single_test_tick_until(b,d,c,|b|b.is_over());
        } else {
            let Step::ExecuteSingleAction {player,move_name,rebound,selection}=steps[action_positions[0]].clone() else {unreachable!()};
            let mut prefix=Vec::new();
            strike_selected_inner(b,d,c,&mut prefix,player,move_name,rebound,selection);
            b.finish_turn(d,&mut prefix);b.script=prefix;
        }
    }
    assert_eq!(b.last_player_first,attacker,"this was the actual frozen faster attack");
    assert!(b.script.iter().any(|s|matches!(s,Step::End(_))),"the real attack exhausted a party");
}

fn check_terminal_prefix(attack:&str) {
    let d=Pokedex::load();let c=TypeChart::load();
    for attacker in [false,true] {for live in [false,true] {
        let mut full=terminal_board(&d,&c,attacker,attack);
        let mut prefix=terminal_board(&d,&c,attacker,attack);
        let target_pp=mon(&full,!attacker).moves[0].1;
        let attack_pp=mon(&full,attacker).moves[3].1;
        run_terminal_turn(&mut full,&d,&c,attacker,attack,live,false);
        run_terminal_turn(&mut prefix,&d,&c,attacker,attack,live,true);
        assert_eq!((full.rng.state(),full.rng.calls()),(prefix.rng.state(),prefix.rng.calls()),
            "a terminal {attack} must not enter the skipped Encore action's GetMoveTarget, attacker={attacker}, live={live}");
        assert_eq!((full.player.hp,full.enemy.hp),(prefix.player.hp,prefix.enemy.hp));
        assert_eq!(mon(&full,!attacker).moves[0].1,target_pp,"the skipped encored move never spends PP");
        assert_eq!(mon(&full,attacker).moves[3].1,attack_pp-1,"only the actual terminal attack is billed");
        assert_eq!(lock(&full,!attacker),lock(&prefix,!attacker),"a skipped entry cannot mutate Encore");
    }}
}

#[test]
fn terminal_ko_does_not_prepare_the_skipped_encore_action_eager_or_live_both_sides() {
    check_terminal_prefix("TACKLE");
}

#[test]
fn terminal_explosion_does_not_prepare_the_skipped_encore_action_eager_or_live_both_sides() {
    check_terminal_prefix("EXPLOSION");
}
