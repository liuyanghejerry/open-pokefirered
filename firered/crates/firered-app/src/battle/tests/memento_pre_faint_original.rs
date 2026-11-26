use super::*;
fn fixture()->Battle {
    let dex=Pokedex::shared();
    let mut b=Battle::new(dex,vec![Mon::new(dex,"SNORLAX",30,&["MEMENTO"])],"PIDGEY",24,22);
    b.player.ability=None;b.enemy.ability=None;
    b.enemy.moves=vec![("MEMENTO".into(),10)];b
}
#[test]
fn memento_pre_faint_gate_matches_all_2704_original_command_outputs() {
    let mut b=fixture();let mut count=0;
    for line in include_str!("../../../../../../assets/recreation-memento/oracle/original-gate-001/attempt-001/plain-run1.stdout").lines() {
        let r:serde_json::Value=serde_json::from_str(line).unwrap();
        let player=r["attacker"]==0;
        let target=if player {&mut b.enemy_stages}else {&mut b.player_stages};
        target.attack=r["attack"].as_i64().unwrap() as i8-6;
        target.sp_atk=r["sp_atk"].as_i64().unwrap() as i8-6;
        let protected=r["protected"]==1;
        let allowed=b.memento_pre_faint_allowed(player,protected);
        assert_eq!(allowed,r["failed"]==false,"actual original Cmd_trymemento row{count}");
        assert_eq!(r["emit"],u8::from(allowed));assert_eq!(r["mark"],u8::from(allowed));
        if allowed {assert_eq!(r["drop"],-32768);assert_eq!(r["damage"],r["hp"]);}
        else {assert_eq!(r["damage"],-999);assert_eq!(r["active"],9);}
        count+=1;
    }
    assert_eq!(count,2704);
}
#[test]
fn memento_failed_floor_gate_preserves_both_users_before_substitute_or_ability_handling() {
    let dex=Pokedex::shared();let chart=TypeChart::load();
    for player in [true,false] {for sub in [0,50] {for guarded in [false,true] {
        let mut b=fixture();let hp=(b.player.hp,b.enemy.hp);
        if player {b.enemy_stages.attack=-6;b.enemy_stages.sp_atk=-6;b.enemy_sub=sub;
            b.enemy.ability=guarded.then(||"CLEAR_BODY".into());}
        else {b.player_stages.attack=-6;b.player_stages.sp_atk=-6;b.player_sub=sub;
            b.player.ability=guarded.then(||"CLEAR_BODY".into());}
        let mut steps=Vec::new();strike_inner(&mut b,dex,&chart,&mut steps,player,"MEMENTO".into(),false);
        assert_eq!((b.player.hp,b.enemy.hp),hp,"failure cannot reach setatkhptozero");
        assert!(steps.iter().any(|s|matches!(s,Step::ShowText(t) if t=="But it failed!")));
        assert!(!steps.iter().any(|s|matches!(s,Step::Attack {..}|Step::Faint {..}|Step::FaintNamed {..}|Step::End(_))),
            "failure never opens attack/faint/outcome owner");
        assert_eq!(if player {b.enemy_sub}else {b.player_sub},sub);
    }}}
}
#[test]
fn failed_memento_returns_to_menu_in_real_callbacks_without_weakening_terminal_retirement() {
    let dex=Pokedex::shared();let chart=TypeChart::load();
    for live in [false,true] {
        let mut b=fixture();b.enemy_status=StatusCondition::Sleep(3);
        b.enemy_stages.attack=-6;b.enemy_stages.sp_atk=-6;
        let hp=b.player.hp;let pp=b.player.moves[0].1;
        b.script=if live {b.begin_live_turn(dex,&chart,"MEMENTO",true)}else {b.plan_turn(dex,&chart,"MEMENTO")};
        b.script_pos=0;b.phase=BattlePhase::Resolving {t:0};b.apply_step_text();
        let mut saw_failure=false;let mut menu=false;
        for _ in 0..1500 {
            saw_failure|=b.message.iter().any(|line|line=="But it failed!");
            assert_eq!(b.player.hp,hp,"{live}: a failed Memento cannot kill its user");
            assert!(b.outcome.is_none()&&b.single_faint.is_none());
            assert!(!b.script.iter().any(|s|matches!(s,Step::Attack {move_name,..} if move_name=="MEMENTO")));
            if matches!(b.phase,BattlePhase::Menu) {menu=true;break;}
            b.update(dex,&chart,&InputState::new());
        }
        assert!(saw_failure&&menu,"actual failure owner must retire to action menu, not End: live={live}");
        assert_eq!(b.player.moves[0].1,pp-1,"the failed action still spends native PP");
    }
}

/// Compare PP to the unchanged original command, then exercise every current
/// early exit on both sides. The command oracle's extra busy/permanence domains
/// remain explicit service fixtures, not falsely attributed to strike_once.
#[test]
fn memento_pp_matches_native_selected_target_before_floor_substitute_guard_and_pass() {
    let dex=Pokedex::shared();let chart=TypeChart::load();
    let rows=include_str!("../../../../../../assets/recreation-memento/oracle/ppreduce-original-001/attempt-002/plain-run1.stdout")
        .lines().map(|s|serde_json::from_str::<serde_json::Value>(s).unwrap()).collect::<Vec<_>>();
    assert_eq!(rows.len(),1280);
    let mut courses=0;
    for player in [true,false] {for pressure in [false,true] {for initial in [1u8,2,10,255] {
        for branch in ["floor","pass","substitute","ability","protect"] {
            // Clear Body and Pressure cannot occupy the same ability slot.
            if branch=="ability" && pressure {continue;}
            for replay in [0,1,2] {
                let mut b=fixture();b.player.moves[0].1=initial;b.party[0].moves[0].1=initial;b.enemy.moves[0].1=initial;
                b.player_last_move=Some("SCRATCH".into());b.enemy_last_move=Some("TACKLE".into());
                let defender=if player {&mut b.enemy}else {&mut b.player};
                defender.ability=if branch=="ability" {Some("CLEAR_BODY".into())}
                    else {pressure.then(||"PRESSURE".into())};
                let stages=if player {&mut b.enemy_stages}else {&mut b.player_stages};
                if branch=="floor" {stages.attack=-6;stages.sp_atk=-6;}
                if player {b.enemy_sub=if branch=="substitute" {50}else{0};b.enemy_protect=branch=="protect";}
                else {b.player_sub=if branch=="substitute" {50}else{0};b.player_protect=branch=="protect";}
                let mut steps=Vec::new();let mut series=HitSeries {index:1,count:2,entered:true,bell_record:0};
                strike_once(&mut b,dex,&chart,&mut steps,player,"MEMENTO".into(),replay==1,
                    if replay==2 {Some(&mut series)}else {None});
                let marker=if replay==0 {0}else {2048};
                let original=rows.iter().find(|r|r["attacker"]==u8::from(!player)
                    &&r["self"]==0&&r["pressure"]==u8::from(pressure)&&r["ignored"]==0
                    &&r["pp_before"]==initial&&r["marker_before"]==marker
                    &&r["permanent"]==1&&r["busy"]==0).unwrap();
                let expected=original["pp_after"].as_u64().unwrap() as u8;
                let mon=if player {&b.player}else {&b.enemy};
                assert_eq!(mon.moves[0].1,expected,"side={player} pressure={pressure} pp={initial} branch={branch} replay={replay}");
                if player {assert_eq!(b.party[0].moves[0].1,expected,"native permanent party PP source");}
                assert_eq!(if player {b.player_last_move.as_deref()}else {b.enemy_last_move.as_deref()},
                    Some(if replay==0 {"MEMENTO"}else if player {"SCRATCH"}else {"TACKLE"}));
                courses+=1;
            }
        }
    }}}
    assert_eq!(courses,216);
}
#[test]
fn memento_zero_pp_attack_cancel_never_enters_the_pre_faint_command() {
    let dex=Pokedex::shared();let chart=TypeChart::load();
    for player in [true,false] {
        let mut b=fixture();b.player.moves[0].1=0;b.party[0].moves[0].1=0;b.enemy.moves[0].1=0;
        let hp=(b.player.hp,b.enemy.hp);let mut steps=Vec::new();
        strike_once(&mut b,dex,&chart,&mut steps,player,"MEMENTO".into(),false,None);
        assert_eq!((b.player.hp,b.enemy.hp),hp);assert_eq!(b.player.moves[0].1,0);assert_eq!(b.enemy.moves[0].1,0);
        assert!(!steps.iter().any(|s|matches!(s,Step::Faint {..}|Step::FaintNamed {..}|Step::End(_))));
    }
}

#[test]
fn memento_permanent_pp_copies_the_active_result_instead_of_subtracting_stale_party_pp() {
    let mut count=0;
    for pressure in [false,true] {for active in [0u8,1,2,10] {for party in [0u8,1,254] {
        for temporary in [0,1,2] {
            let mut b=fixture();b.enemy_stages.attack=-6;b.enemy_stages.sp_atk=-6;
            b.player.moves[0].1=active;b.party[0].moves[0].1=party;
            b.enemy.ability=pressure.then(||"PRESSURE".into());
            if temporary==1 {b.player_transformed=true;}
            if temporary==2 {b.party[0].moves[0].0="MIMIC".into();}
            let original_party=b.party[0].moves.clone();let hp=b.player.hp;
            // Exercise the actual leaf directly as well as the216 branch
            // courses above: pp0 must not rely on attackcanceler hiding it.
            b.memento_reduce_pp(true,"MEMENTO");
            let remaining=active.saturating_sub(if pressure {2}else {1});
            assert_eq!(b.player.moves[0].1,remaining);assert_eq!(b.player.hp,hp);
            if temporary==0 && active!=0 {assert_eq!(b.party[0].moves[0].1,remaining,"native permanent controller assigns its source PP byte");}
            else {assert_eq!(b.party[0].moves,original_party,"temporary battle move must not replace party PP");}
            count+=1;
        }
    }}}
    assert_eq!(count,72);
}

// Test-only adapter for the original direct effect-command boundary. It uses
// the same production context and dispatcher. Fresh actions then execute the
// represented chosen-move finish owner; replay/series cases retain their source.
fn strike_once(b:&mut Battle,pokedex:&Pokedex,chart:&TypeChart,steps:&mut Vec<Step>,
    player:bool,move_name:String,replay:bool,series:Option<&mut HitSeries>) {
    let mut context=native_action::ActionContext::selected(b,player,move_name.clone(),replay);
    let finish_chosen=!replay&&series.is_none();
    if finish_chosen {b.native_single_move_begin(pokedex.move_(&move_name).unwrap().type_id);}
    dispatch_effect(b,pokedex,chart,steps,player,move_name,replay,series,&mut context);
    if finish_chosen {context.finish(b);}
}
