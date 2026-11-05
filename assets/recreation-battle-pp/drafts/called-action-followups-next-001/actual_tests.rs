//! Original command producers plus real eager/live action execution. Only
//! pre-update fixtures are seeded; the live courses use actual Battle.update.
use super::*;
fn board(name:&str,player:bool)->Battle {
    let d=Pokedex::shared();let mut b=Battle::new(d,vec![Mon::new(d,"SMEARGLE",50,&[name])],"SMEARGLE",50,5);
    b.player.ability=None;b.enemy.ability=None;b.obedience.exempt=true;
    if !player {b.enemy.moves=b.player.moves.clone();b.player.moves=vec![("SPLASH".into(),40)];b.party[0].moves=b.player.moves.clone();}
    b.player.hp=500;b.player.max_hp=500;b.enemy.hp=500;b.enemy.max_hp=500;
    if player {b.enemy_last_move=Some("EMBER".into());b.enemy_last_printed_move=Some("EMBER".into());b.enemy.moves=vec![("EMBER".into(),25)];}
    else {b.player_last_move=Some("EMBER".into());b.player_last_printed_move=Some("EMBER".into());b.player.moves=vec![("EMBER".into(),25)];b.party[0].moves=b.player.moves.clone();}
    b
}
fn action(b:&mut Battle,player:bool,name:&str,live:bool)->Vec<Step> {
    let d=Pokedex::shared();let c=TypeChart::load();let mut steps=Vec::new();
    if !live {strike_inner(b,d,&c,&mut steps,player,name.into(),false);return steps;}
    b.script=vec![Step::ExecuteSingleAction{player,move_name:name.into(),rebound:false,selection:None}];b.script_pos=0;b.phase=BattlePhase::Resolving{t:0};b.apply_step_text();
    for _ in 0..16000 {if matches!(b.phase,BattlePhase::Menu){return b.script.clone();}b.update(d,&c,&InputState::new());}
    panic!("real followup action did not retire");
}
#[test]
fn followup_bide_release_retargets_before_actual_protection_eager_and_live(){
    for player in [true,false] {for live in [false,true] {for protected in [false,true] {
        let mut b=board("BIDE",player);
        if player {b.bide_phase=3;b.bide_stored=37;b.bide_lock=Some("BIDE".into());b.player.moves[0].1=0;b.enemy_protect=protected;}
        else {b.enemy_bide_phase=3;b.enemy_bide_stored=37;b.enemy_bide_lock=Some("BIDE".into());b.enemy.moves[0].1=0;b.player_protect=protected;}
        let steps=action(&mut b,player,"BIDE",live);
        assert_eq!(if player{b.enemy.hp}else{b.player.hp},if protected{500}else{426},"source Bide recipient {player}/{live}/{protected}");
        assert_eq!(if player{b.player.moves[0].1}else{b.enemy.moves[0].1},0,"continuation does not pay PP again");
        assert_eq!(if player{(b.bide_phase,b.bide_stored,b.bide_lock.is_none())}else{(b.enemy_bide_phase,b.enemy_bide_stored,b.enemy_bide_lock.is_none())},(0,0,true));
        if protected {assert!(steps.iter().any(|s|matches!(s,Step::ShowTextPage(_,line)if line=="protected itself!")));assert!(!steps.iter().any(|s|matches!(s,Step::Attack{move_name,..}if move_name=="BIDE")));}
    }}}
}
#[test]
fn followup_copy_transform_mutable_native_chosen_has_exact_command_entry_boundary(){
    let d=Pokedex::shared();let c=TypeChart::load();
    for name in ["MIMIC","SKETCH","TRANSFORM"] {for player in [true,false] {for kind in 0..5 {
        let mut b=board(name,player);
        if kind==1 {if name=="TRANSFORM" {if player{b.enemy_transformed=true;}else{b.player_transformed=true;}}else if player{b.player_transformed=true;}else{b.enemy_transformed=true;}}
        if kind==2 {if player{b.enemy_sub=30;}else{b.player_sub=30;}}
        if kind==3 {if player{b.enemy_protect=true;}else{b.player_protect=true;}}
        if kind==4 {if player{b.enemy_chargeup=Some("FLY".into());}else{b.invuln_lock=Some("FLY".into());b.invuln_phase=0;}}
        let mut context=native_action::ActionContext::selected(&b,player,name.into(),false);let mut steps=Vec::new();
        // Admit this direct command test at the real MoveEnd pass boundary;
        // finish itself must not invent a selected/script owner.
        b.native_single_move_begin(d.move_(name).unwrap().type_id);
        dispatch_effect(&mut b,d,&c,&mut steps,player,name.into(),false,None,&mut context);
        let command_reached=name=="TRANSFORM" || (kind!=2 && (name=="SKETCH" || !matches!(kind,3|4)));
        assert_eq!(context.chosen,name,"input-selected identity never changes");assert_eq!(context.chosen_slot,Some(0));assert_eq!(context.current_slot,Some(0));
        assert_eq!(context.native_chosen.as_deref(),if command_reached{None}else{Some(name)},"original native ChosenMove command {name}/{player}/{kind}");
        context.finish(&mut b);
        assert_eq!(if player{b.player_last_move.as_deref()}else{b.enemy_last_move.as_deref()},Some(if command_reached{"UNAVAILABLE"}else{name}));
        assert_eq!(if player{b.player_last_printed_move.as_deref()}else{b.enemy_last_printed_move.as_deref()},Some(if command_reached{"UNAVAILABLE"}else{name}));
    }}}
}
#[test]
fn followup_actual_copy_transform_finish_after_animation_uses_native_unavailable(){
    for name in ["MIMIC","SKETCH","TRANSFORM"] {for player in [true,false] {for live in [false,true] {
        let mut b=board(name,player);if player{b.player.held_item=Some("CHOICE_BAND".into());}else{b.enemy.held_item=Some("CHOICE_BAND".into());}
        let steps=action(&mut b,player,name,live);
        if live && name=="TRANSFORM" {
            assert!(steps.iter().any(|s|matches!(s,Step::SingleTransform{player:p}if *p==player)));
        } else {
            assert!(steps.iter().any(|s|matches!(s,Step::Attack{attacker_is_player,move_name,..}if *attacker_is_player==player&&move_name==name)));
        }
        assert_eq!(if player{b.player_last_move.as_deref()}else{b.enemy_last_move.as_deref()},Some("UNAVAILABLE"));
        assert_eq!(if player{b.player_last_printed_move.as_deref()}else{b.enemy_last_printed_move.as_deref()},Some("UNAVAILABLE"));
        assert_eq!(if player{b.player_choiced.as_deref()}else{b.enemy_choiced.as_deref()},None,"native unavailable choice fails active-moveset validation");
        if name=="MIMIC" {assert_eq!(if player{&b.player.moves[0]}else{&b.enemy.moves[0]},&("EMBER".into(),5));}
        if name=="SKETCH" {assert_eq!(if player{&b.player.moves[0]}else{&b.enemy.moves[0]},&("EMBER".into(),25));}
        if player&&name=="MIMIC" {assert_eq!(b.party[0].moves[0],("MIMIC".into(),9),"temporary copy never replaces permanent PP owner");}
    }}}
}
#[test]
fn followup_prior_move_is_unavailable_after_the_faster_targets_sleeping_move_end(){
    let d=Pokedex::shared();let c=TypeChart::load();
    for name in ["MIMIC","SPITE"] {
        let mut b=board(name,true);b.player.speed=1;b.enemy.speed=999;b.enemy_status=StatusCondition::Sleep(8);
        b.enemy.moves=vec![("EMBER".into(),25)];b.enemy_last_move=Some("EMBER".into());
        let steps=b.plan_turn(d,&c,name);
        assert_eq!(b.enemy_last_move.as_deref(),Some("UNAVAILABLE"),"sleep exits before OBEYS; MoveEnd writes native FFFF, not MOVE_NONE");
        assert!(steps.iter().any(|s|matches!(s,Step::ShowText(t)if t=="But it failed!")));
        assert_eq!(b.player.moves[0].0,name);assert_eq!(b.enemy.moves[0].1,25);
    }
}
#[test]
fn followup_replay_records_the_current_attackers_move_end_eager_and_live(){
    let d=Pokedex::shared();let c=TypeChart::load();
    for (setup,stolen) in [("SNATCH","REST"),("MAGIC_COAT","GROWL")] {for live in [false,true] {
        let mut b=board(setup,true);b.player.speed=999;b.enemy.speed=1;b.player.hp=250;b.enemy.moves=vec![(stolen.into(),if stolen=="REST"{10}else{40})];b.player_last_move=Some("TACKLE".into());
        if !live {b.plan_turn(d,&c,setup);}else{
            b.script=vec![Step::ExecuteSingleAction{player:true,move_name:setup.into(),rebound:false,selection:None},Step::ExecuteSingleAction{player:false,move_name:stolen.into(),rebound:false,selection:None}];b.script_pos=0;b.phase=BattlePhase::Resolving{t:0};b.apply_step_text();
            for _ in 0..16000 {if matches!(b.phase,BattlePhase::Menu){break;}b.update(d,&c,&InputState::new());}
            assert!(matches!(b.phase,BattlePhase::Menu));
        }
        // pret/pokefirered 037335f4, Cmd_moveend:4235-4258:
        // Magic Coat keeps the current coater; self-target REST's
        // Cmd_snatchsetbattlers:9427-9439 leaves both ids on its thief.
        assert_eq!(b.player_last_move.as_deref(),Some(stolen),"the replay's current attacker owns LastMoves after the native swap stage");
        assert_eq!(b.enemy.moves[0].1,if stolen=="REST"{9}else{39});
        if stolen=="REST" {assert_eq!(b.player.hp,500);}else{assert_eq!(b.enemy_stages.attack,-1);}
    }}
}
