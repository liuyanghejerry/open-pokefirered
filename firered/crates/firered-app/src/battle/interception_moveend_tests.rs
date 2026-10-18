//! Legal single-battle action sequences and the original MoveEnd owners.
//!
//! pret/pokefirered 037335f4c725d7c9aecdac87066f2002b4bd7e14:
//! - full Cmd_attackcanceler, battle_script_commands.c:819-911;
//! - full Cmd_moveend, :4056-4344: Choice :4142-4166 precedes the
//!   SWAP_ATTACKER_TARGET/LastMoves stage :4235-4278;
//! - Cmd_swapattackerwithtarget :5416-5428, Cmd_jumptocalledmove :5484-5494,
//!   Cmd_trysetencore :7642-7677, Cmd_snatchsetbattlers :9427-9439;
//! - BattleScript_MagicCoatBounce/SnatchedMove, battle_scripts_1.s:3607-3627,
//!   and SleepTalk's jumptocalledmove TRUE :1307-1330.
//!
//! The actions below are legal selections in their native order: the setup
//! move's +4 priority precedes Growl/Recover/Sleep Talk; the next turn's fast
//! Encore precedes the opponent's already selected Splash. There is no third
//! battler, injected Trick, or manually armed interception flag.
use super::*;

fn board(dex:&Pokedex)->Battle {
    let mut battle=Battle::new(dex,vec![Mon::new(dex,"ALAKAZAM",50,&["GROWL","ENCORE","MAGIC_COAT","SPLASH"])],"GRUMPIG",50,41);
    for mon in [&mut battle.player,&mut battle.enemy] {
        mon.ability=None;mon.held_item=None;mon.traded=false;mon.hp=400;mon.max_hp=400;
        mon.moves=vec![("GROWL".into(),20),("ENCORE".into(),5),("MAGIC_COAT".into(),15),("SPLASH".into(),20)];
    }
    battle.party[0]=battle.player.clone();
    battle.player.speed=1000;battle.enemy.speed=10;
    battle.obedience.exempt=true;
    battle.rng=EncounterRng::from_native_state(41);
    battle
}

fn actor(battle:&Battle,player:bool)->&Mon {if player {&battle.player}else {&battle.enemy}}
fn actor_mut(battle:&mut Battle,player:bool)->&mut Mon {if player {&mut battle.player}else {&mut battle.enemy}}
fn last(battle:&Battle,player:bool)->Option<&str> {if player {battle.player_last_move.as_deref()}else {battle.enemy_last_move.as_deref()}}
fn printed(battle:&Battle,player:bool)->Option<&str> {if player {battle.player_last_printed_move.as_deref()}else {battle.enemy_last_printed_move.as_deref()}}
fn choice(battle:&Battle,player:bool)->Option<&str> {if player {battle.player_choiced.as_deref()}else {battle.enemy_choiced.as_deref()}}
fn pp(mon:&Mon,name:&str)->u8 {mon.moves.iter().find(|(n,_)|n==name).unwrap().1}

/// A native preselected action snapshot, with both actions still deferred
/// in the live variant. The host's actual runner owns replay, animations,
/// HP/stat callbacks, MoveEnd and turn-end; the fixture does not finish a
/// context or mutate an interception flag itself.
fn turn(battle:&mut Battle,dex:&Pokedex,live:bool,actions:&[(bool,&str)])->Vec<Step> {
    let chart=TypeChart::load();
    battle.clear_turn_flags();
    battle.last_player_first=actions[0].0;
    battle.turn_player_move=actions.iter().find(|(player,_)|*player).map(|(_,name)|(*name).to_owned());
    battle.turn_enemy_move=actions.iter().find(|(player,_)|!*player).map(|(_,name)|(*name).to_owned());
    if live {
        let mut steps:Vec<_>=actions.iter().map(|(player,name)|Step::ExecuteSingleAction {player:*player,move_name:(*name).into(),rebound:false,selection:None}).collect();
        if actions.len()==2 {steps.push(Step::FinishSingleTurn);}
        battle.play_steps(steps);
        single_test_tick_until(battle,dex,&chart,|b|matches!(b.phase,BattlePhase::Menu));
        battle.script.clone()
    } else {
        let mut steps=Vec::new();
        for &(player,name) in actions {strike_inner(battle,dex,&chart,&mut steps,player,name.into(),false);}
        if actions.len()==2 {battle.finish_turn(dex,&mut steps);}
        steps
    }
}

fn reflected_growl(battle:&mut Battle,dex:&Pokedex,live:bool,coater:bool) {
    turn(battle,dex,live,&[(coater,"MAGIC_COAT"),(!coater,"GROWL")]);
    assert_eq!(if coater {battle.enemy_stages.attack}else {battle.player_stages.attack},-1);
    assert_eq!(if coater {battle.player_stages.attack}else {battle.enemy_stages.attack},0);
    assert_eq!(pp(actor(battle,coater),"MAGIC_COAT"),14);
    assert_eq!(pp(actor(battle,!coater),"GROWL"),19);
    assert_eq!(pp(actor(battle,coater),"GROWL"),20);
    assert!(!battle.player_magic_coat&&!battle.enemy_magic_coat);
}

#[test]
fn magic_coat_moveend_records_the_coater_and_keeps_the_dispossessed_users_history() {
    let dex=Pokedex::load();
    for live in [false,true] {for coater in [false,true] {
        let mut battle=board(&dex);
        reflected_growl(&mut battle,&dex,live,coater);
        assert_eq!(last(&battle,coater),Some("GROWL"),"current attacker owns LastMoves, live={live}, coater={coater}");
        assert_eq!(printed(&battle,coater),Some("GROWL"));
        assert_eq!(last(&battle,!coater),None,"the original user never reaches its own MoveEnd");
        assert_eq!(printed(&battle,!coater),None);
    }}
}

#[test]
fn encore_on_the_next_turn_locks_the_move_magic_coats_user_actually_finished() {
    let dex=Pokedex::load();
    for live in [false,true] {
        let mut battle=board(&dex);
        reflected_growl(&mut battle,&dex,live,false);
        // Stop after the faster Encore: the slower opponent's selected
        // Splash has not executed and cannot overwrite LastMoves yet.
        turn(&mut battle,&dex,live,&[(true,"ENCORE")]);
        assert_eq!(battle.enemy_encore.as_ref().map(|(name,_)|name.as_str()),Some("GROWL"),
            "Encore reads the coater's post-reflection LastMoves, live={live}");
        assert_eq!(pp(&battle.player,"ENCORE"),4);
    }
}

#[test]
fn a_band_does_not_lock_the_original_users_first_move_when_magic_coat_takes_ownership() {
    let dex=Pokedex::load();
    for live in [false,true] {for coater in [false,true] {
        let mut battle=board(&dex);
        actor_mut(&mut battle,!coater).held_item=Some("CHOICE_BAND".into());
        battle.party[0]=battle.player.clone();
        reflected_growl(&mut battle,&dex,live,coater);
        assert_eq!(choice(&battle,!coater),None,"Choice reads the current coater, not the original Band holder, live={live}, coater={coater}");
        assert_eq!(choice(&battle,coater),None);
    }}
}

#[test]
fn snatched_recover_finishes_on_the_thief_without_locking_the_original_band_holder() {
    let dex=Pokedex::load();
    for live in [false,true] {for thief in [false,true] {
        let mut battle=board(&dex);
        for mon in [&mut battle.player,&mut battle.enemy] {mon.moves=vec![("SNATCH".into(),10),("RECOVER".into(),20)];mon.hp=100;}
        actor_mut(&mut battle,!thief).held_item=Some("CHOICE_BAND".into());
        battle.party[0]=battle.player.clone();
        turn(&mut battle,&dex,live,&[(thief,"SNATCH"),(!thief,"RECOVER")]);
        assert_eq!(actor(&battle,thief).hp,300);
        assert_eq!(actor(&battle,!thief).hp,100);
        assert_eq!(pp(actor(&battle,thief),"SNATCH"),9);
        assert_eq!(pp(actor(&battle,thief),"RECOVER"),20);
        assert_eq!(pp(actor(&battle,!thief),"RECOVER"),19);
        assert_eq!(last(&battle,thief),Some("RECOVER"),"self-target Snatch leaves both native ids on the thief, live={live}");
        assert_eq!(printed(&battle,thief),Some("RECOVER"));
        assert_eq!(last(&battle,!thief),None);
        assert_eq!(choice(&battle,!thief),None,"Choice precedes the LastMoves swap stage");
    }}
}

fn sleeping_caller(dex:&Pokedex,called:&str)->Battle {
    let mut battle=board(dex);
    battle.player.moves=vec![("SLEEP_TALK".into(),10),(called.into(),20),("ENCORE".into(),5)];
    battle.party[0]=battle.player.clone();
    battle.player_status=StatusCondition::Sleep(2);
    // Literal native state 4: first Random()&3 is slot one. Encore was
    // known before the battle, and is never injected between the turns.
    battle.rng=EncounterRng::from_native_state(4);
    battle
}

#[test]
fn reflected_sleep_talk_keeps_the_chosen_identity_distinct_from_its_growl_effect() {
    let dex=Pokedex::load();
    for live in [false,true] {
        let mut battle=sleeping_caller(&dex,"GROWL");
        turn(&mut battle,&dex,live,&[(false,"MAGIC_COAT"),(true,"SLEEP_TALK")]);
        assert_eq!(battle.player_stages.attack,-1,"the resulting effect is reflected Growl");
        assert_eq!(battle.enemy_stages.attack,0);
        assert_eq!(pp(&battle.player,"SLEEP_TALK"),9);
        assert_eq!(pp(&battle.player,"GROWL"),20);
        assert_eq!(last(&battle,false),Some("SLEEP_TALK"),"gChosenMove survives the replay, live={live}");
        assert_eq!(printed(&battle,false),Some("SLEEP_TALK"));
        assert_eq!(last(&battle,true),None);
    }
}

#[test]
fn encore_after_reflected_sleep_talk_fails_if_the_coater_only_knows_the_called_move() {
    let dex=Pokedex::load();
    for live in [false,true] {
        let mut battle=sleeping_caller(&dex,"GROWL");
        turn(&mut battle,&dex,live,&[(false,"MAGIC_COAT"),(true,"SLEEP_TALK")]);
        assert_eq!(battle.player_stages.attack,-1);
        // The first Sleep Talk left the native sleep counter at one;
        // the next action's actual canceller wakes the caller before Encore.
        assert_eq!(battle.player_status,StatusCondition::Sleep(1));
        assert!(!battle.enemy.moves.iter().any(|(name,_)|name=="SLEEP_TALK"));
        let steps=turn(&mut battle,&dex,live,&[(true,"ENCORE")]);
        assert!(battle.enemy_encore.is_none(),"LastMoves=SLEEP_TALK has no slot on the coater, live={live}");
        assert!(steps.iter().any(|step|matches!(step,Step::ShowText(text) if text=="But it failed!")));
    }
}

#[test]
fn snatched_sleep_talk_recover_keeps_the_callers_chosen_move_on_the_thief() {
    let dex=Pokedex::load();
    for live in [false,true] {
        let mut battle=sleeping_caller(&dex,"RECOVER");
        battle.enemy.moves=vec![("SNATCH".into(),10),("RECOVER".into(),20)];
        battle.player.hp=100;battle.enemy.hp=100;
        turn(&mut battle,&dex,live,&[(false,"SNATCH"),(true,"SLEEP_TALK")]);
        assert_eq!(battle.enemy.hp,300);assert_eq!(battle.player.hp,100);
        assert_eq!(pp(&battle.player,"SLEEP_TALK"),9);
        assert_eq!(pp(&battle.player,"RECOVER"),20);
        assert_eq!(pp(&battle.enemy,"RECOVER"),20);
        assert_eq!(last(&battle,false),Some("SLEEP_TALK"));
        assert_eq!(last(&battle,true),None);
    }
}

#[test]
fn an_existing_magic_coat_band_lock_survives_the_reflected_move() {
    let dex=Pokedex::load();
    for live in [false,true] {for coater in [false,true] {
        let mut battle=board(&dex);
        actor_mut(&mut battle,coater).held_item=Some("CHOICE_BAND".into());
        battle.party[0]=battle.player.clone();
        reflected_growl(&mut battle,&dex,live,coater);
        assert_eq!(choice(&battle,coater),Some("MAGIC_COAT"));
        assert_eq!(choice(&battle,!coater),None);
    }}
}

#[test]
fn ordinary_sleep_talk_still_records_and_locks_its_selected_move() {
    let dex=Pokedex::load();
    for live in [false,true] {
        let mut battle=sleeping_caller(&dex,"GROWL");
        battle.player.held_item=Some("CHOICE_BAND".into());battle.party[0]=battle.player.clone();
        turn(&mut battle,&dex,live,&[(true,"SLEEP_TALK"),(false,"SPLASH")]);
        assert_eq!(battle.enemy_stages.attack,-1);
        assert_eq!(last(&battle,true),Some("SLEEP_TALK"));
        assert_eq!(printed(&battle,true),Some("SLEEP_TALK"));
        assert_eq!(choice(&battle,true),Some("SLEEP_TALK"));
        assert_eq!(pp(&battle.player,"SLEEP_TALK"),9);assert_eq!(pp(&battle.player,"GROWL"),20);
    }
}

fn encore_target_with_prior_growl(dex:&Pokedex,caster:bool)->Battle {
    let mut battle=board(dex);
    battle.player.speed=if caster {1000}else {10};
    battle.enemy.speed=if caster {10}else {1000};
    turn(&mut battle,dex,false,&[(caster,"GROWL"),(!caster,"GROWL")]);
    assert_eq!(last(&battle,!caster),Some("GROWL"));
    battle
}

fn no_encore_animation(steps:&[Step])->bool {
    !steps.iter().any(|step|matches!(step,
        Step::Attack{move_name,..}|Step::CallerAnimation{move_name,..} if move_name=="ENCORE"))
}

#[test]
fn encore_success_rolls_accuracy_then_duration_and_pays_pressure_once() {
    let dex=Pokedex::load();
    for caster in [false,true] {for pressure in [false,true] {
        let mut battle=encore_target_with_prior_growl(&dex,caster);
        actor_mut(&mut battle,!caster).ability=pressure.then(||"PRESSURE".into());
        battle.rng=EncounterRng::from_native_state(4);
        let mut expected=battle.rng.clone();assert!(expected.next(100)<100);
        let duration=3+expected.next(4) as u8;

        let steps=turn(&mut battle,&dex,false,&[(caster,"ENCORE")]);

        let lock=if caster {&battle.enemy_encore}else {&battle.player_encore};
        assert_eq!(lock.as_ref().map(|(name,turns)|(name.as_str(),*turns)),Some(("GROWL",duration)));
        assert_eq!(pp(actor(&battle,caster),"ENCORE"),if pressure {3}else {4});
        if caster {assert_eq!(pp(&battle.party[0],"ENCORE"),if pressure {3}else {4});}
        assert_eq!((battle.rng.state(),battle.rng.calls()),(expected.state(),expected.calls()),
            "one accuracy draw precedes the native duration draw");
        assert_eq!(steps.iter().filter(|step|matches!(step,Step::ShowTextPage(_,line) if line=="ENCORE!")).count(),1);
        assert!(steps.iter().any(|step|matches!(step,Step::CallerAnimation{move_name,..} if move_name=="ENCORE")));
    }}
}

#[test]
fn encore_invalid_last_move_pays_after_accuracy_without_duration_or_animation() {
    let dex=Pokedex::load();
    for caster in [false,true] {for pressure in [false,true] {
        let mut battle=board(&dex);
        battle.player.speed=if caster {1000}else {10};
        battle.enemy.speed=if caster {10}else {1000};
        actor_mut(&mut battle,!caster).ability=pressure.then(||"PRESSURE".into());
        battle.rng=EncounterRng::from_native_state(4);
        let mut expected=battle.rng.clone();expected.next(100);

        let steps=turn(&mut battle,&dex,false,&[(caster,"ENCORE")]);

        assert!(battle.player_encore.is_none()&&battle.enemy_encore.is_none());
        assert_eq!(pp(actor(&battle,caster),"ENCORE"),if pressure {3}else {4});
        assert_eq!((battle.rng.state(),battle.rng.calls()),(expected.state(),expected.calls()));
        assert!(no_encore_animation(&steps));
        assert!(steps.iter().any(|step|matches!(step,Step::ShowText(text) if text=="But it failed!")));
    }}
}

#[test]
fn encore_accuracy_miss_pays_once_and_never_runs_trysetencores_duration_roll() {
    let dex=Pokedex::load();
    for caster in [false,true] {for pressure in [false,true] {
        let mut battle=encore_target_with_prior_growl(&dex,caster);
        actor_mut(&mut battle,!caster).ability=pressure.then(||"PRESSURE".into());
        if caster {battle.player_stages.accuracy=-6;}else {battle.enemy_stages.accuracy=-6;}
        battle.rng=EncounterRng::from_native_state(1);
        let mut expected=battle.rng.clone();assert_eq!(expected.next(100),38);

        let steps=turn(&mut battle,&dex,false,&[(caster,"ENCORE")]);

        assert!(battle.player_encore.is_none()&&battle.enemy_encore.is_none());
        assert_eq!(pp(actor(&battle,caster),"ENCORE"),if pressure {3}else {4});
        assert_eq!((battle.rng.state(),battle.rng.calls()),(expected.state(),expected.calls()));
        assert!(no_encore_animation(&steps));
        assert!(steps.iter().any(|step|matches!(step,Step::ShowTextPage(_,line) if line=="attack missed!")));
    }}
}

#[test]
fn protected_encore_pays_pressure_without_accuracy_duration_or_move_animation() {
    let dex=Pokedex::load();
    for caster in [false,true] {
        let fixture=|| {
            let mut battle=board(&dex);
            let target=actor_mut(&mut battle,!caster);
            target.moves[2]=("PROTECT".into(),10);target.ability=Some("PRESSURE".into());
            battle.party[0]=battle.player.clone();battle
        };
        let mut battle=fixture();let mut control=fixture();

        let steps=turn(&mut battle,&dex,false,&[(!caster,"PROTECT"),(caster,"ENCORE")]);
        turn(&mut control,&dex,false,&[(!caster,"PROTECT"),(caster,"SPLASH")]);

        assert!(battle.player_encore.is_none()&&battle.enemy_encore.is_none());
        assert_eq!(pp(actor(&battle,caster),"ENCORE"),3);
        assert_eq!((battle.rng.state(),battle.rng.calls()),(control.rng.state(),control.rng.calls()),
            "the Protect setup consumes its own draw; Encore consumes neither accuracy nor duration");
        assert!(no_encore_animation(&steps));
        assert!(steps.iter().any(|step|matches!(step,Step::ShowTextPage(_,line) if line=="protected itself!")));
    }
}

#[test]
fn sleep_talk_called_encore_keeps_no_pp_until_after_its_own_accuracy_check() {
    let dex=Pokedex::load();
    for pressure in [false,true] {
        let mut battle=board(&dex);
        battle.player.moves=vec![("SLEEP_TALK".into(),10),("ENCORE".into(),5),("SPLASH".into(),20)];
        battle.party[0]=battle.player.clone();battle.player_status=StatusCondition::Sleep(3);
        // Prior legal turn: Splash is blocked by sleep, then the target
        // uses Growl. Sleep Talk next turn can legally call the known Encore.
        turn(&mut battle,&dex,false,&[(true,"SPLASH"),(false,"GROWL")]);
        assert_eq!(battle.player_status,StatusCondition::Sleep(2));
        assert_eq!(battle.enemy_last_move.as_deref(),Some("GROWL"));
        battle.enemy.ability=pressure.then(||"PRESSURE".into());
        battle.rng=EncounterRng::from_native_state(4);
        let mut expected=battle.rng.clone();assert_eq!(expected.next(4),1);
        while expected.next(2)!=1 {} // GetMoveTarget(SELECTED), original rejection draws.
        expected.next(100);let duration=3+expected.next(4) as u8;

        turn(&mut battle,&dex,false,&[(true,"SLEEP_TALK")]);

        assert_eq!(pp(&battle.player,"SLEEP_TALK"),if pressure {8}else {9});
        assert_eq!(pp(&battle.player,"ENCORE"),5,"the called script consumes NO_PP instead of billing Encore");
        assert_eq!(battle.enemy_encore.as_ref().map(|(name,turns)|(name.as_str(),*turns)),Some(("GROWL",duration)));
        assert_eq!((battle.rng.state(),battle.rng.calls()),(expected.state(),expected.calls()));
        assert_eq!(battle.player_last_move.as_deref(),Some("SLEEP_TALK"));
    }
}
