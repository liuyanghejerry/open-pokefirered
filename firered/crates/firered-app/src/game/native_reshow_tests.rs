//! True update/key/Summary/return courses. Fixture writes end before the first
//! update. This exercises a real KO/EXP lesson and never installs a picker or
//! changes fade/state/answer through a runtime setter. Not NPC/whole MoveEnd.
use super::*;
fn step(g:&mut FireRedGame,key:Option<GbButton>){let mut input=InputState::new();input.begin_frame();if let Some(k)=key{input.press(k);}g.update(&input);}
fn tap_key(g:&mut FireRedGame,key:GbButton){step(g,Some(key));step(g,None);}
fn fixture()->FireRedGame{
    let mut g=FireRedGame::new("Route1").unwrap();g.story_flags.extend(["oak_intro_seen".into(),"pika_intro_seen".into(),"starter_chosen".into()]);
    g.player_name="RED".into();g.rival_name="BLUE".into();g.set_flag("FLAG_SYS_POKEMON_GET");g.teleport(12,6);g.text_speed=2;
    let mut mon=Mon::new(Pokedex::shared(),"CHARMANDER",18,&["SCRATCH","GROWL","EMBER","METAL_CLAW"]);
    mon.exp=firered_data::Growth::shared().exp_for_level("CHARMANDER",19)-1;mon.pp_ups=[3,1,2,3];mon.ot_id=0x01020304;mon.personality=0x11223344;
    g.party=vec![mon];g.bag=firered_data::Bag::starter();g.pending_encounter=Some(("RATTATA".into(),1));g.vars.set("VAR_0x8005",16);g
}
fn reach_summary(g:&mut FireRedGame,trainer:bool){
    let mut ready = false;
    for n in 0..8000 {
        if let Some(b) = &g.battle {
            let resources_ready = b.native_sendout_debug().is_some_and(|v|
                v["stage"] == "Done" && v["palette_active"] == false);
            if b.debug_phase() == "menu" && resources_ready
                && !g.native_field_tasks.pool.slots.iter().any(|t| t.active) {
                ready = true;
                break;
            }
        }
        // Both ordinary openings now use native text, including terminal
        // paragraphs. A held key/idle-only loop cannot dismiss those pages.
        let selecting = g.battle.as_ref().is_some_and(|b| b.debug_phase() == "menu");
        step(g, if !selecting && n & 1 == 0 { Some(GbButton::A) } else { None });
    }
    assert!(ready, "real opening/ball/cry/palette/task owners did not retire");
    assert_eq!(g.battle.as_ref().unwrap().native_sendout_debug().unwrap()["flags"].as_u64().unwrap() & 8,
        if trainer { 8 } else { 0 });
    step(g, None); // release the paragraph's confirmation before FIGHT
    // Physical FIGHT then slot0. Scratch at level18 defeats level1 Rattata.
    tap_key(g,GbButton::A);tap_key(g,GbButton::A);
    for n in 0..6000{
        if g.battle_move_learning{break;}step(g,if n&1==0{Some(GbButton::A)}else{None});
    }
    assert!(g.battle_move_learning,"real KO/EXP did not request full-set learning");assert_eq!(g.pending_learns,[(0,"SMOKESCREEN".into())]);
    for n in 0..2000{
        if g.menu.as_ref().is_some_and(|m|m.state==crate::battle::MenuState::Summary){break;}
        step(g,if n&1==0{Some(GbButton::A)}else{None});
    }
    for _ in 0..2000{if g.menu.as_ref().and_then(|m|m.summary_selection_task.as_ref()).is_some_and(|t|t.input_ready()){return;}step(g,None);}
    panic!("real Summary input did not become ready");
}
fn course(cancel:bool,trainer:bool){
    let mut g=fixture();
    if trainer {g.pending_encounter=None;g.start_trainer_battle("BUG_CATCHER_RICK");}
    reach_summary(&mut g,trainer);let old_moves=g.party[0].moves.clone();let old_bonus=g.party[0].pp_ups;
    assert_eq!(g.vars.get("VAR_0x8005"),16);
    if !cancel{
        tap_key(&mut g,GbButton::Down);
        for _ in 0..50{if g.menu.as_ref().and_then(|m|m.summary_selection_task.as_ref()).is_some_and(|t|t.input_ready()){break;}step(&mut g,None);}
        assert_eq!(g.menu.as_ref().unwrap().summary_cursor_row,1);
    }
    step(&mut g,Some(if cancel{GbButton::B}else{GbButton::A}));
    assert_eq!(g.vars.get("VAR_0x8005"),if cancel{4}else{1},"original input callback latch precedes exit fade");
    assert_eq!(g.party[0].moves,old_moves,"accepted input has not returned through fade/Destroy");
    for _ in 0..2000{if g.native_battle_reshow.is_some(){break;}step(&mut g,None);}
    assert!(g.native_battle_reshow.is_some(),"Summary Destroy did not select native saved callback");assert!(g.menu.is_none());
    assert_eq!(g.native_battle_reshow.as_ref().unwrap().video.help_context,
        if trainer {"HELPCONTEXT_TRAINER_BATTLE_SINGLE"}else{"HELPCONTEXT_WILD_BATTLE"});
    assert_eq!(g.battle.as_ref().unwrap().native_sendout_debug().unwrap()["flags"].as_u64().unwrap()&8,if trainer{8}else{0});
    let before=g.battle.as_ref().unwrap().native_reshow_probe();
    step(&mut g,None);let after=g.battle.as_ref().unwrap().native_reshow_probe();
    assert_eq!(g.native_battle_reshow.as_ref().unwrap().owner.main_state,1);
    assert_eq!(before["object_vram"],after["object_vram"],"state0 resets CPU Sprite data, not physical OBJ VRAM");
    assert_eq!(after["sprites"],0);assert_eq!(after["matrices"],0);
    step(&mut g,None);assert_eq!(g.battle.as_ref().unwrap().native_reshow_probe()["windows"],25);
    step(&mut g,None);let cleared=g.battle.as_ref().unwrap().native_reshow_probe();
    for name in["object_vram","bg_vram"]{assert!(cleared[name].as_array().unwrap().iter().all(|v|v==0),"state2 real VRAM clear: {name}");}
    for _ in 0..100{if g.native_battle_reshow.as_ref().unwrap().returned_to_battle{break;}step(&mut g,None);}
    assert!(g.native_battle_reshow.as_ref().unwrap().returned_to_battle);assert_eq!(g.native_battle_reshow.as_ref().unwrap().owner.main_state,21);
    let restored=g.battle.as_ref().unwrap().native_reshow_probe();assert_eq!(restored["fade_active"],true);assert_eq!(restored["hardware"][1],16);
    assert_eq!(restored["sprites"],8,"one live Mon + six healthbox children + one shadow");assert_eq!(restored["matrices"],1);
    assert_eq!(g.party[0].moves,old_moves);
    step(&mut g,None);let active=g.battle.as_ref().unwrap().native_reshow_probe();
    assert_eq!(active["bldcnt"],0xff);assert_eq!(active["bldy"],16);assert_eq!(active["hardware"][1],15,"CB2 advances control after update-start VB published coefficient16");
    let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);let audio=(g.sfx.frame(),g.sfx.total());
    g.draw(&mut fb);let first=fb.data.clone();g.draw(&mut fb);assert_eq!(first,fb.data);assert_eq!(g.battle.as_ref().unwrap().native_reshow_probe(),active);assert_eq!((g.sfx.frame(),g.sfx.total()),audio);
    assert!(first.chunks_exact(4).all(|p|p[..3]==[0,0,0]),"actual hardware coefficient16 affects BG and OBJ");
    for _ in 0..200{
        if g.native_battle_reshow.is_none(){break;}
        assert_eq!(g.party[0].moves,old_moves);
        if trainer&&g.battle.as_ref().unwrap().native_reshow_probe()["hardware"][1]==8 {
            if let Ok(dir)=std::env::var("FIRERED_SINGLE_RESHOW_CAPTURE") {
                let dir=std::path::Path::new(&dir);std::fs::create_dir_all(dir).unwrap();
                let mut frame=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
                g.draw(&mut frame);frame.save_png(&dir.join(if cancel{"trainer-cancel.png"}else{"trainer-replace.png"})).unwrap();
            }
        }
        step(&mut g,None);
    }
    assert!(g.native_battle_reshow.is_none(),"return must use real palette inactive, not end frame");assert!(g.menu.is_none());
    if cancel{assert_eq!(g.party[0].moves,old_moves);assert_eq!(g.party[0].pp_ups,old_bonus);assert_eq!(g.native_battle_learn.as_ref().unwrap().projection()["phase"],"Decline");}
    else {
        assert_eq!(g.party[0].moves[1],("SMOKESCREEN".into(),20));
        assert_eq!(g.party[0].pp_ups,[3,0,2,3]);
        assert!(g.battle_move_learning, "Summary commits before the result script returns");
        assert_eq!(g.native_battle_learn.as_ref().unwrap().projection()["phase"], "Poof");
        for _ in 0..400 { step(&mut g,None); }
        let prompt=g.native_battle_learn.as_ref().unwrap().projection();
        assert_eq!(prompt["text"]["string_id"],219);
        assert_eq!(prompt["text"]["waiting_new_ab"],true,"idle time cannot dismiss Poof");
        let mut pages=Vec::new();
        for n in 0..4000 {
            if !g.battle_move_learning { break; }
            let prompt=g.native_battle_learn.as_ref().unwrap().projection();
            if prompt["text"]["waiting_new_ab"]==true {
                let id=prompt["text"]["string_id"].as_u64().unwrap();
                if pages.last()!=Some(&id) { pages.push(id); }
            }
            step(&mut g,if n&1==0 {Some(GbButton::A)} else {None});
        }
        assert_eq!(pages,vec![219,19,220,15],"all original result paragraphs precede resuming EXP");
        assert!(!g.battle_move_learning);
        assert!(g.pending_learns.is_empty());
        assert_eq!(g.party[0].moves[1],("SMOKESCREEN".into(),20));
        assert_eq!(g.party[0].pp_ups,[3,0,2,3]);
    }
}
#[test]fn reshow_game_real_summary_replace_waits_for_loader_hardware_vblank_and_preserves_sibling_ppups(){course(false,false);}
#[test]fn reshow_game_real_summary_cancel_returns_before_stop_learning_question(){course(true,false);}
#[test]fn trainer_summary_replace_rebuilds_actual_battle_resources_before_applying_the_answer(){course(false,true);}
#[test]fn trainer_summary_cancel_waits_for_hardware_fade_before_stop_learning_question(){course(true,true);}
