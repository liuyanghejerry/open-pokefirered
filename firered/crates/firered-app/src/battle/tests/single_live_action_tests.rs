use super::*;
fn board(d:&Pokedex)->Battle {
    let mut b=Battle::new(d,vec![Mon::new(d,"CHARIZARD",63,&["MINIMIZE"])],"PIDGEY",3,19);
    b.enemy.moves=vec![("TACKLE".into(),35)];b.player.speed=1000;b.enemy.speed=1;
    b.player.ability=Some("SHELL_ARMOR".into());b.enemy.ability=Some("SHELL_ARMOR".into());
    b.obedience.exempt=true;b.player.hp=177;b.player.max_hp=180;b
}
fn advance_command(b:&mut Battle,d:&Pokedex,c:&TypeChart) {
    // Wait through the actual current script and its MM/AF/faint/EXP
    // children. Jumping script_pos to the next selection would bypass
    // ActionFinished and leave the preceding selected ticket pending.
    single_test_tick_until(b,d,c,|b|matches!(b.script.get(b.script_pos),
        Some(Step::ExecuteSingleAction {..}|Step::ExecuteSingleTryFinishSlot {..}
            |Step::FinishSingleTurn|Step::ExecutePursuitSingle {..}
            |Step::ExecutePlayerSwitch {..}|Step::ExecuteSingleRun)));
    assert!(b.execute_deferred_single_step(d,c));
}
#[test]
fn single_live_action_minimize_holds_enemy_hp_pp_and_rng_until_its_handler() {
    let d=Pokedex::load();let c=TypeChart::load();let mut b=board(&d);
    b.script=b.begin_live_turn(&d,&c,"MINIMIZE",true);b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};
    assert_eq!(b.player.hp,177);assert_eq!(b.player.moves[0].1,20);assert_eq!(b.enemy.moves[0].1,35);assert!(!b.player_minimized);
    let rng=(b.rng.state(),b.rng.calls());
    assert!(matches!(b.script[0],Step::ExecuteSingleAction {player:true,..}));advance_command(&mut b,&d,&c);
    assert!(b.player_minimized);assert_eq!(b.player_stages.evasion,1);assert_eq!(b.player.moves[0].1,19);
    let idle=InputState::new();let mut saw=false;
    for _ in 0..300 {
        b.update(&d,&c,&idle);
        if b.move_anim.as_ref().is_some_and(|a|a.script_label()=="Move_MINIMIZE" && a.frame>=24) {saw=true;break;}
    }
    assert!(saw);assert_eq!(b.player.hp,177);assert_eq!(b.enemy.moves[0].1,35);assert_eq!((b.rng.state(),b.rng.calls()),rng);
    advance_command(&mut b,&d,&c);
    single_test_tick_until(&mut b,&d,&c,|b|b.pending_single_damage.is_some());
    assert_eq!(b.enemy.moves[0].1,34);assert_eq!(b.player.hp,177,"preparing damage cannot change actual HP");assert!(b.pending_single_damage.is_some());
    single_test_tick_until(&mut b,&d,&c,|b|b.pending_single_damage.is_none());
    assert!(b.player.hp<177);assert!(b.rng.calls()>rng.1);
}
#[test]
fn single_live_action_turn_end_poison_waits_and_enemy_haze_observes_prior_boost() {
    let d=Pokedex::load();let c=TypeChart::load();let mut b=board(&d);b.player_status=StatusCondition::Poison;b.enemy.moves=vec![("HAZE".into(),30)];
    b.script=b.begin_live_turn(&d,&c,"MINIMIZE",true);b.script_pos=0;advance_command(&mut b,&d,&c);
    assert_eq!(b.player_stages.evasion,1);assert_eq!(b.player.hp,177);assert_eq!(b.enemy.moves[0].1,30);
    advance_command(&mut b,&d,&c);assert_eq!(b.player_stages.evasion,0);assert!(b.player_minimized);assert_eq!(b.player.hp,177);
    advance_command(&mut b,&d,&c);assert_eq!(b.player.hp,177,"turn-end preparation cannot apply poison damage");
    single_test_tick_until(&mut b,&d,&c,|b|b.single_residual.is_some());
    assert_eq!(b.player.hp,177);assert_eq!(b.player_stages.evasion,0);assert!(b.player_minimized);
    single_test_tick_until(&mut b,&d,&c,|b|b.single_residual.as_ref().is_some_and(|p|p.phase==5));
    assert_eq!(b.player.hp,177,"poison healthbar endpoint still precedes datahpupdate");
    let idle=InputState::new();b.update(&d,&c,&idle);assert_eq!(b.player.hp,155);
}
#[test]
fn single_live_action_pursuit_hits_outgoing_and_switch_happens_after_its_steps() {
    let d=Pokedex::load();let c=TypeChart::load();
    for hp in [177,1] {
        let mut b=board(&d);b.party.push(Mon::new(&d,"ODDISH",30,&["SPLASH"]));b.enemy.moves=vec![("PURSUIT".into(),20)];b.pending_switch=Some(1);b.player.hp=hp;
        b.script=b.begin_live_turn(&d,&c,"STRUGGLE",true);b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};
        assert_eq!(b.player.species,"CHARIZARD");assert_eq!(b.enemy.moves[0].1,20);
        assert!(b.script.iter().any(|s|matches!(s,Step::ExecutePursuitSingle {slot:1,..})));advance_command(&mut b,&d,&c);
        assert_eq!(b.player.species,"CHARIZARD");assert_eq!(b.player.hp,hp,"Pursuit animation precedes actual HP commit");assert_eq!(b.enemy.moves[0].1,19);
        single_test_tick_until(&mut b,&d,&c,|b|b.pending_single_damage.is_none());
        assert!(b.player.hp<hp);
        if hp==1 {
            assert!(b.live_switch_cancelled);
            single_test_tick_until(&mut b,&d,&c,|b|b.pending_single_post.is_none());
            assert_eq!(b.player.species,"CHARIZARD");assert_eq!(b.player.hp,0);
            let outgoing_origin=b.origin.clone();
            assert!(b.live_switch_cancelled);advance_command(&mut b,&d,&c);
            assert!(!b.live_switch_cancelled,"the cancelled voluntary-switch command is consumed");
            assert_eq!(b.player.species,"CHARIZARD");assert_eq!(b.origin,outgoing_origin,
                "consuming the cancelled voluntary switch cannot swap the party");
            // Original TryFinish admits the compulsory party controller
            // after the faint/MM and the cancelled switch child return.
            single_test_tick_until(&mut b,&d,&c,|b|b.single_required_switch
                && matches!(b.phase,BattlePhase::SwitchMenu));
            assert_eq!(b.single_action_owner.completed(),0);
            crate::battle::party::tests::choose(&mut b,&d,&c,1);
            assert_eq!(b.player.species,"CHARIZARD","the party response precedes GetMonData and sendout");
            single_test_tick_until(&mut b,&d,&c,|b|b.player.species=="ODDISH" && !b.single_replacement_active());
            assert_eq!(b.player.species,"ODDISH");
            assert_eq!(b.party[1].species,"CHARIZARD");assert_eq!(b.party[1].hp,0);
            let before=(b.player.hp,b.origin.clone());
            advance_command(&mut b,&d,&c); // the pursuing battler's later TRY_FINISH slot
            single_test_tick_until(&mut b,&d,&c,|b|b.single_action_owner.completed()==2);
            assert_eq!(b.player.species,"ODDISH");assert_eq!((b.player.hp,b.origin.clone()),before);
        }
        else {
            advance_command(&mut b,&d,&c);
            assert!(b.single_replacement_active());
            assert_eq!(b.player.species,"CHARIZARD","recall still owns the outgoing member");
            single_test_tick_until(&mut b,&d,&c,|b|!b.single_replacement_active());
            assert_eq!(b.player.species,"ODDISH");
            single_test_tick_until(&mut b,&d,&c,|b|b.single_action_owner.completed()==2);
        }
        assert_eq!(b.enemy.moves[0].1,19,"the child never repeats Pursuit's PP charge");
    }
}
