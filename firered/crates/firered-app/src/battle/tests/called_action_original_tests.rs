//! Actual common-dispatch courses. Initial fixtures may be seeded; after the
//! first update these tests use only the real Battle update and input owner.
use super::*;
#[path = "called_action_original_tests/tests.rs"]
mod immutable_root_six;
const ORIGINAL:&str=include_str!("../../../../../../assets/recreation-battle-pp/drafts/sleep-talk-dispatch-next-002/actual-original-001/plain-1.csv");
fn call_board(called:&str,player:bool)->Battle {
    let d=Pokedex::shared();let mut b=Battle::new(d,vec![Mon::new(d,"SMEARGLE",50,&["SLEEP_TALK",called])],"SMEARGLE",50,23);
    b.player.ability=None;b.enemy.ability=None;
    if player{b.player_status=StatusCondition::Sleep(4);b.enemy_status=StatusCondition::Sleep(6);b.enemy.moves=Mon::new(d,"SMEARGLE",50,&["SPLASH"]).moves;}
    else{b.enemy.moves=b.player.moves.clone();b.player.moves=Mon::new(d,"SMEARGLE",50,&["SPLASH"]).moves;b.party[0].moves=b.player.moves.clone();b.enemy_status=StatusCondition::Sleep(4);b.player_status=StatusCondition::Sleep(6);}
    if player{b.player_lock_enemy=2;b.enemy.hp=500;b.enemy.max_hp=500;}else{b.enemy_lock_player=2;b.player.hp=500;b.player.max_hp=500;}
    b
}
fn actor_moves(b:&Battle,player:bool)->&Vec<(String,u8)>{if player{&b.player.moves}else{&b.enemy.moves}}
fn act(b:&mut Battle,player:bool,live:bool)->Vec<Step> {act_named(b,player,live,"SLEEP_TALK")}
fn act_named(b:&mut Battle,player:bool,live:bool,name:&str)->Vec<Step> {
    let d=Pokedex::shared();let c=TypeChart::load();let mut steps=Vec::new();
    if !live{strike_inner(b,d,&c,&mut steps,player,name.into(),false);return steps;}
    // A real deferred action course, without the unrelated enemy action or
    // end-turn timer decrement hiding the effect's own boundary.
    b.script=vec![Step::ExecuteSingleAction{player,move_name:name.into(),rebound:false,selection:None}];
    b.script_pos=0;b.phase=BattlePhase::Resolving{t:0};b.apply_step_text();
    for _ in 0..16000 {
        if matches!(b.phase,BattlePhase::Menu){return b.script.clone();}
        b.update(d,&c,&InputState::new());
    }
    panic!("actual called action failed to retire");
}
#[test]
fn called_status_and_damage_eager_live_use_the_actual_actor_slots_and_pressure() {
    for called in ["WISH","INGRAIN","PERISH_SONG","TACKLE","DOUBLE_SLAP"] {for player in [true,false] {for live in [false,true] {for pressure in [false,true] {
        let mut b=call_board(called,player);
        if player{b.enemy.ability=pressure.then(||"PRESSURE".into());}else{b.player.ability=pressure.then(||"PRESSURE".into());}
        let pp=actor_moves(&b,player).clone();let hp=if player{b.enemy.hp}else{b.player.hp};
        let steps=act(&mut b,player,live);
        assert_eq!(actor_moves(&b,player)[0].1,pp[0].1-1-u8::from(pressure),"Sleep Talk has DEPENDS target and pays its own original PP: {called}/{player}/{live}");
        assert_eq!(actor_moves(&b,player)[1].1,pp[1].1-u8::from(pressure&&called=="PERISH_SONG"),"called slot pays no base PP; Perish effect charges its own native slot separately");
        assert_eq!(if player{b.player_status}else{b.enemy_status},StatusCondition::Sleep(3),"completed canceller tracker must not decrement sleep twice");
        match called {
            "WISH"=>assert_eq!(if player{b.player_wish}else{b.enemy_wish},2),
            "INGRAIN"=>assert!(if player{b.player_ingrain}else{b.enemy_ingrain}),
            "PERISH_SONG"=>assert_eq!((b.player_perish,b.enemy_perish),(4,4)),
            _=>{assert!(if player{b.enemy.hp<hp}else{b.player.hp<hp});assert!(steps.iter().any(|s|matches!(s,Step::Attack{attacker_is_player,move_name,..}|Step::MultiAttack{attacker_is_player,move_name,..}if *attacker_is_player==player&&move_name==called)),"opponent's unrelated attack cannot satisfy this check");}
        }
        assert_eq!(if player{b.player_last_move.as_deref()}else{b.enemy_last_move.as_deref()},Some("SLEEP_TALK"));
    }}}}
}
#[test]
fn called_zero_pp_slot_is_chosen_but_native_current_slot_cancel_rejects_its_effect() {
    for called in ["WISH","INGRAIN","PERISH_SONG","TACKLE"] {for live in [false,true] {
        let mut b=call_board(called,true);b.player.moves[1].1=0;b.party[0].moves=b.player.moves.clone();
        let before=b.player.moves[0].1;let hp=b.enemy.hp;let steps=act(&mut b,true,live);
        assert_eq!(b.player.moves[0].1,before-1);assert_eq!(b.player.moves[1].1,0);
        assert_eq!((b.player_wish,b.player_ingrain,b.player_perish,b.enemy_perish,b.enemy.hp),(0,false,0,0,hp));
        assert!(steps.iter().any(|s|matches!(s,Step::ShowText(t)if t.contains("no PP left"))));
        assert!(!steps.iter().any(|s|matches!(s,Step::Attack{attacker_is_player:true,move_name,..}|Step::MultiAttack{attacker_is_player:true,move_name,..}if move_name==called)));
    }}
}
#[test]
fn called_choice_band_is_live_pre_move_lock_then_native_chosen_move_end_commit() {
    let d=Pokedex::shared();let c=TypeChart::load();
    for locked in [false,true] {
        let mut b=call_board("INGRAIN",true);b.player.held_item=Some("CHOICE_BAND".into());b.party[0].held_item=b.player.held_item.clone();
        b.player_choiced=locked.then(||"SLEEP_TALK".into());
        assert_eq!(native_action::sleep_talk_mask(&b,d,true),if locked{15}else{13});
        b.script=vec![Step::ExecuteSingleAction{player:true,move_name:"SLEEP_TALK".into(),rebound:false,selection:None}];b.script_pos=0;b.phase=BattlePhase::Resolving{t:0};b.apply_step_text();
        let mut resumed=false;let mut committed=false;
        for _ in 0..16000 {
            if matches!(b.script.get(b.script_pos),Some(Step::ResumeCalledAction(_))) {
                if let Some(Step::ResumeCalledAction(context))=b.script.get(b.script_pos) {
                    assert_eq!(context.current,"SLEEP_TALK");assert_eq!(context.called.as_deref(),Some("INGRAIN"));
                    assert_eq!((context.chosen_slot,context.current_slot),(Some(0),Some(1)));assert_eq!(context.target,0);
                }
                assert!(!locked);assert!(!b.player_ingrain,"caller animation must finish before called effect");assert!(b.player_choiced.is_none(),"first-use ChoiceBand may not lock chooser before move end");resumed=true;
            }
            if matches!(b.script.get(b.script_pos),Some(Step::FinishChosenAction(_))) {committed=true;}
            if matches!(b.phase,BattlePhase::Menu){break;}
            b.update(d,&c,&InputState::new());
        }
        assert_eq!(resumed,!locked);assert!(committed);assert_eq!(b.player_choiced.as_deref(),Some("SLEEP_TALK"));assert_eq!(b.player_ingrain,!locked);
    }
}
#[test]
fn called_temporary_slots_preserve_complete_saved_owner_and_failed_body_has_no_animation() {
    for temp in [false,true] {for live in [false,true] {
        let mut b=call_board("WISH",true);b.player_wish=1;
        if temp{b.player_transformed=true;}else{b.party[0].moves=Mon::new(Pokedex::shared(),"SMEARGLE",50,&["MIMIC","MIMIC"]).moves;}
        let saved=b.party[0].clone();let pp=b.player.moves.clone();let steps=act(&mut b,true,live);
        assert_eq!(b.party[0],saved);assert_eq!(b.player.moves[0].1,pp[0].1-1);assert_eq!(b.player.moves[1].1,pp[1].1);
        assert!(steps.iter().any(|s|matches!(s,Step::ShowTextPage(a,z)if a.ends_with(" used")&&z=="WISH!")),"called failure still has its real attackstring");
        assert!(!steps.iter().any(|s|matches!(s,Step::Attack{attacker_is_player:true,move_name,..}if move_name=="WISH")),"failure before attackanimation must not create an animation gate");
    }}
}
#[test]
fn called_attackstring_marker_is_distinct_from_animation_and_preserves_move_end_identity() {
    let mut b=call_board("INGRAIN",true);let mut ctx=native_action::ActionContext::selected(&b,true,"SLEEP_TALK".into(),false);
    // This isolated attackstring/UPDATE_LAST test has no effect dispatcher.
    // Admit its pass before any command, preserving every produced marker.
    b.native_single_move_begin(Pokedex::shared().move_("SLEEP_TALK").unwrap().type_id);
    ctx.marker=native_pp::NO_ATTACK_STRING;assert!(ctx.attack_string(&b).is_empty());
    ctx.marker=0;let a=ctx.attack_string(&b);assert_eq!(a.len(),1);assert!(ctx.attack_string(&b).is_empty());
    ctx.obeyed=true;ctx.current="INGRAIN".into();
    b.native_single_move_type(Pokedex::shared().move_("INGRAIN").unwrap().type_id);
    ctx.finish(&mut b);assert_eq!(b.player_last_move.as_deref(),Some("SLEEP_TALK"));assert_eq!(b.player_last_printed_move.as_deref(),Some("SLEEP_TALK"));
}
#[test]
fn called_original_commands_all_24704_rows_match_mask_slot_target_rng_pp_and_effects() {
    let d=Pokedex::shared();let c=TypeChart::load();let mut b=call_board("WISH",true);let mut rows=0;
    for line in ORIGINAL.lines().skip(1) {
        let n:Vec<u32>=line.split(',').map(|x|x.parse().unwrap()).collect();assert_eq!(n.len(),31);rows+=1;
        let name=d.move_by_id(n[1]).unwrap().name.clone();let player=n[5]==0;let mask=n[2];let actor=n[5]as usize;
        b.player=Mon::new(d,"SMEARGLE",50,&["SLEEP_TALK",&name,"TACKLE","FOCUS_PUNCH"]);b.enemy=b.player.clone();
        for mon in [&mut b.player,&mut b.enemy] {for(_,pp)in &mut mon.moves{*pp=7;}}
        b.player.ability=(n[4]&1!=0).then(||"PRESSURE".into());b.enemy.ability=(n[4]&2!=0).then(||"PRESSURE".into());
        if player{b.player.moves[1].1=if n[3]!=0{0}else{7};}else{b.enemy.moves[1].1=if n[3]!=0{0}else{7};}
        b.party=vec![b.player.clone()];b.player_status=StatusCondition::None;b.enemy_status=StatusCondition::None;
        b.player_disabled=None;b.enemy_disabled=None;b.player_tormented=false;b.enemy_tormented=false;b.player_taunted=0;b.enemy_taunted=0;b.player_imprison=false;b.enemy_imprison=false;b.player_encore=None;b.enemy_encore=None;b.player_choiced=None;b.enemy_choiced=None;b.player_last_move=None;b.enemy_last_move=None;b.player_last_printed_move=None;b.enemy_last_printed_move=None;
        b.player_wish=0;b.enemy_wish=0;b.player_ingrain=false;b.enemy_ingrain=false;b.player_perish=0;b.enemy_perish=0;b.player_transformed=false;b.enemy_transformed=false;b.native_last_used_ability=99;b.move_cursor=0;
        if mask&1!=0{if player{b.player_disabled=Some((name.clone(),2));}else{b.enemy_disabled=Some((name.clone(),2));}}
        if mask&2!=0{if player{b.player_tormented=true;b.player_last_move=Some(name.clone());}else{b.enemy_tormented=true;b.enemy_last_move=Some(name.clone());}}
        if mask&4!=0{if player{b.player_taunted=2;}else{b.enemy_taunted=2;}}
        if mask&8!=0{if player{b.enemy_imprison=true;b.enemy.moves=vec![(name.clone(),7)];}else{b.player_imprison=true;b.player.moves=vec![(name.clone(),7)];}}
        if mask&16!=0{if player{b.player_encore=Some(("SLEEP_TALK".into(),2));}else{b.enemy_encore=Some(("SLEEP_TALK".into(),2));}}
        if mask&32!=0{if player{b.player.held_item=Some("CHOICE_BAND".into());b.player_choiced=Some("SLEEP_TALK".into());}else{b.enemy.held_item=Some("CHOICE_BAND".into());b.enemy_choiced=Some("SLEEP_TALK".into());}}
        if mask&64!=0{if player{b.player.held_item=Some("CHOICE_BAND".into());b.player_choiced=None;}else{b.enemy.held_item=Some("CHOICE_BAND".into());b.enemy_choiced=None;}}
        if n[7]==1{if player{b.player_transformed=true;}else{b.enemy_transformed=true;}}
        if n[7]==2&&player{b.party[0].moves[0].0="MIMIC".into();b.party[0].moves[1].0="MIMIC".into();}
        b.rng=EncounterRng::from_native_state(n[6]);
        assert_eq!(u32::from(native_action::sleep_talk_mask(&b,d,player)),n[8],"native limitations row{}",n[0]);
        let mut ctx=native_action::ActionContext::selected(&b,player,"SLEEP_TALK".into(),false);ctx.canceller=native_action::Canceller::Complete;ctx.obeyed=true;ctx.marker=native_action::ATTACKSTRING_PRINTED;
        ctx.pp(&mut b,d.move_("SLEEP_TALK").unwrap(),false);ctx.marker|=native_pp::NO_PP;
        let selected=native_action::choose_sleep_talk(&mut b,d,&mut ctx);assert_eq!(u32::from(selected),n[9]);
        assert_eq!(ctx.current,d.move_by_id(n[26]).unwrap().name,"CurrentMove before native jump must still be caller");
        assert_eq!(ctx.called.as_deref(),if n[27]==0{None}else{Some(d.move_by_id(n[27]).unwrap().name.as_str())});
        assert_eq!(ctx.current_slot.unwrap()as u32,n[28]);assert_eq!(ctx.chosen,d.move_by_id(n[29]).unwrap().name);assert_eq!(ctx.target as u32,n[30]);
        if selected{ctx.activate_called();}
        assert_eq!(ctx.current_slot.unwrap()as u32,n[10]);assert_eq!(ctx.current,d.move_by_id(n[11]).unwrap().name);assert_eq!(ctx.chosen,"SLEEP_TALK");assert_eq!(ctx.chosen_slot,Some(0));assert_eq!(ctx.target as u32,n[13]);assert_eq!(b.rng.state(),n[14]);assert_eq!(b.rng.calls()as u32,n[15]);
        if selected {
            ctx.call_pending=false;let current=ctx.current.clone();let mut steps=Vec::new();
            if current=="TACKLE" {let mv=d.move_(&current).unwrap();let blocked=native_action::called_cancel(&mut b,&mut ctx,mv,&mut steps);assert_eq!(u32::from(blocked),n[19]);if !blocked{ctx.pp(&mut b,mv,false);}}
            else {dispatch_effect(&mut b,d,&c,&mut steps,player,current,false,None,&mut ctx);}
        }
        let pp=actor_moves(&b,player);assert_eq!([u32::from(pp[0].1),u32::from(pp[1].1),u32::from(pp[2].1)],[n[16],n[17],n[18]],"actual PP slots row{} actor{}",n[0],actor);
        assert_eq!(if player{u32::from(b.player_wish)}else{u32::from(b.enemy_wish)},n[20]);assert_eq!(u32::from(if player{b.player_ingrain}else{b.enemy_ingrain}),n[21]);assert_eq!(u32::from(b.player_perish!=0),n[22]);assert_eq!(u32::from(b.enemy_perish!=0),n[23]);assert_eq!(u32::from(b.native_last_used_ability),n[24],"native AbilityBattleEffects query producer row{}",n[0]);
    }
    assert_eq!(rows,24704);
}

#[test]
fn called_actual_slot_and_perish_separate_first_matching_slot_are_not_name_aliases() {
    for live in [false,true] {
        let d=Pokedex::shared();let mut b=call_board("PERISH_SONG",true);
        b.player.moves=vec![("SLEEP_TALK".into(),10),("PERISH_SONG".into(),7),("PERISH_SONG".into(),2)];
        b.party[0].moves=b.player.moves.clone();b.enemy.ability=Some("PRESSURE".into());
        // Original Random(1) first high16=16838, so (&3)==2. Both Perish slots
        // are legal; choosing slot2 must not redirect ppreduce or the separate
        // native PressurePPLoseOnUsingPerishSong first-match scan to a name alias.
        b.rng=EncounterRng::from_native_state(1);
        let _=act(&mut b,true,live);
        assert_eq!(b.player.moves.iter().map(|(_,pp)|*pp).collect::<Vec<_>>(),vec![8,6,2]);
        assert_eq!(b.party[0].moves,b.player.moves);assert_eq!((b.player_perish,b.enemy_perish),(4,4));
        let mut b=call_board("WISH",true);b.player.moves=vec![("SLEEP_TALK".into(),10),("WISH".into(),7),("SLEEP_TALK".into(),4)];b.party[0].moves=b.player.moves.clone();b.move_cursor=2;
        let _=act(&mut b,true,live);
        assert_eq!(b.player.moves.iter().map(|(_,pp)|*pp).collect::<Vec<_>>(),vec![10,7,3]);assert_eq!(b.player_wish,2);
        let _=d;
    }
}

#[test]
fn called_outer_snatch_and_protection_still_run_after_the_completed_tracker() {
    for live in [false,true] {for player in [false,true] {
        let mut b=call_board("INGRAIN",player);if player{b.enemy_snatch=true;}else{b.player_snatch=true;}
        let pp=actor_moves(&b,player).clone();let _=act(&mut b,player,live);
        assert!(!(if player{b.player_ingrain}else{b.enemy_ingrain}));assert!(if player{b.enemy_ingrain}else{b.player_ingrain});
        assert_eq!(actor_moves(&b,player)[0].1,pp[0].1-1);assert_eq!(actor_moves(&b,player)[1].1,pp[1].1);
        let mut b=call_board("TACKLE",player);if player{b.enemy_protect=true;}else{b.player_protect=true;}
        let hp=if player{b.enemy.hp}else{b.player.hp};let steps=act(&mut b,player,live);
        assert_eq!(if player{b.enemy.hp}else{b.player.hp},hp);
        assert!(!steps.iter().any(|s|matches!(s,Step::Attack{attacker_is_player,move_name,..}|Step::MultiAttack{attacker_is_player,move_name,..}if *attacker_is_player==player&&move_name=="TACKLE")),"called protection branches before attackanimation");
    }}
}
#[test]
fn called_common_dispatch_is_shared_with_other_original_caller_families() {
    let d=Pokedex::shared();
    for caller in ["METRONOME","ASSIST","MIRROR_MOVE","NATURE_POWER"] {for live in [false,true] {
        let mut b=call_board("WISH",true);b.player_status=StatusCondition::None;b.enemy_status=StatusCondition::None;
        b.player.moves=Mon::new(d,"SMEARGLE",50,&[caller]).moves;b.party[0].moves=b.player.moves.clone();b.enemy.ability=Some("PRESSURE".into());
        if caller=="ASSIST"{b.party.push(Mon::new(d,"SMEARGLE",50,&["WISH"]));}
        if caller=="METRONOME"{b.rng=EncounterRng::from_native_state(439);} // unchanged Random: high16=51984, (&511)+1=273 WISH
        if caller=="MIRROR_MOVE"{b.single_history.mirror.last[0]=Some("LEECH_SEED".into());}
        if caller=="NATURE_POWER"{b.terrain=firered_data::battle::TERRAIN_GRASS;}
        let before=b.player.moves[0].1;let _=act_named(&mut b,true,live,caller);
        if matches!(caller,"METRONOME"|"ASSIST"){assert_eq!(b.player_wish,2);assert_eq!(b.player.moves[0].1,before-1);}
        else if caller=="MIRROR_MOVE"{assert!(b.enemy_seeded);assert_eq!(b.player.moves[0].1,before-2);}
        else {assert_eq!(b.enemy_status,StatusCondition::Paralysis);assert_eq!(b.player.moves[0].1,before-2);}
        assert_eq!(b.player_last_move.as_deref(),Some(caller));
    }}
}
