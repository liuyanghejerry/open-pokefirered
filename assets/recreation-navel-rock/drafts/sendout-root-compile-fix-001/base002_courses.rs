// Unregistered Game::tests child. Fixture edits occur before the first update;
// all progression is actual Game.update with physical keys. Original contracts
// are task.c live-next + Player Task31 + native CB2 Sprite/OAM/printer/palette/
// tasks + Intro_DelayAndEnd wrapping3. No 160-frame completion expectation.
use super::*;
use crate::{battle_sendout::TaskFunction,field_tasks::Function};

fn fixture(ball:u8,shiny:bool)->FireRedGame {
    let mut game=game_on("Route1",12,6);
    game.text_speed=2;game.party[0].pokeball=ball;
    game.party[0].ot_id=if shiny{0}else{0x01020304};
    game.party[0].personality=if shiny{0}else{0x11223344};
    game.party[0].shiny=false; // cache must not override native OT/PID.
    game.pending_encounter=Some(("RATTATA".into(),2));game
}
fn update(game:&mut FireRedGame,keys:&[GbButton]) {
    let mut input=InputState::new();input.begin_frame();for &key in keys{input.press(key);}game.update(&input);
}
fn observe(game:&FireRedGame)->Option<serde_json::Value> {game.battle.as_ref()?.native_sendout_debug()}
fn sprites<'a>(view:&'a serde_json::Value,name:&str)->Vec<&'a serde_json::Value> {
    view["sprites"].as_array().unwrap().iter().filter(|s|s["callback"]==name).collect()
}
fn arrive_at_native_handoff(game:&mut FireRedGame) {
    for n in 0..2500 {
        // Drive initialization, slide and the actual wild greeting. Once Go
        // has started, sendout must complete without another key.
        update(game,if n&1==0{&[GbButton::A]}else{&[]});
        if game.battle.as_ref().and_then(|b|b.single_opening_debug())
            .is_some_and(|o|o["stage"]=="PlayerThrow"){return;}
    }panic!("no ordinary-single native handoff: {}",game.debug_server_state());
}
#[test]
fn sendout_game_all_twelve_balls_use_original_task_and_real_sprite_completion() {
    for ball in 1..=12 {
        let mut g=fixture(ball,false);arrive_at_native_handoff(&mut g);
        let mut start_counts=Vec::new();let mut delay_counts=Vec::new();
        let mut do_ball_seen=false;let mut ball_birth=None;let mut first_ball_callback=false;
        let mut queued_then_published=false;let mut ball_id=None;let mut slide_seen=false;let mut completed=false;
        let start_frame=g.sfx.frame();
        for cb in 0..3000u32 {
            update(&mut g,&[]);let view=observe(&g).unwrap();
            for task in &g.native_field_tasks.pool.slots {
                if task.active&&task.function==Function::Battle(TaskFunction::StartPlayerSendout){start_counts.push(task.data[1]);}
                if task.active&&task.function==Function::Battle(TaskFunction::DoBall)&&!do_ball_seen {
                    // Equal priority inserts AFTER the currently running
                    // Start task. Destroy preserves its live next, so DoBall
                    // takes its first data0++ in this SAME RunTasks pass.
                    assert_eq!(task.data[0],1);assert!(sprites(&view,"PlayerBallStart").is_empty());do_ball_seen=true;
                }
            }
            if let Some(sprite)=sprites(&view,"PlayerBallStart").first() {
                assert!(do_ball_seen);assert!(ball_birth.is_none());ball_birth=Some(cb);
                let id=sprite["id"].as_u64().unwrap();ball_id=Some(id);
                assert_eq!(sprite["data"][0],128); // created by task AFTER AnimateSprites.
                for key in ["queued_oam_ids","published_oam_ids"]{assert!(!view[key].as_array().unwrap().iter().any(|v|v.as_u64()==Some(id)));}
            }
            if !first_ball_callback {
                if let Some(sprite)=sprites(&view,"PlayerBallArc").first() {
                    assert_eq!(Some(cb),ball_birth.map(|at|at+1));assert_eq!(sprite["data"][0],25);
                    let id=ball_id.unwrap();assert!(view["queued_oam_ids"].as_array().unwrap().iter().any(|v|v.as_u64()==Some(id)));
                    assert!(!view["published_oam_ids"].as_array().unwrap().iter().any(|v|v.as_u64()==Some(id)));
                    first_ball_callback=true;
                }
            }else if let Some(id)=ball_id {
                queued_then_published|=view["published_oam_ids"].as_array().unwrap().iter().any(|v|v.as_u64()==Some(id));
            }
            if !slide_seen {
                if let Some(hb)=sprites(&view,"HealthboxSlide").into_iter().find(|s|s["id"]==0) {
                    assert_eq!(hb["x2"],110,"Start115 in CB1, first actual Sprite callback subtracts5 before BuildOam");slide_seen=true;
                }
            }
            if view["controllers"][0]=="DelayEnd" {delay_counts.push(view["health"][0]["intro_delay"].as_u64().unwrap());}
            if view["stage"]=="Done" {
                assert_eq!(view["exec"],0);assert_eq!(view["completed"],3);
                assert!(!view["health"][0]["ball"].as_bool().unwrap());
                assert!(!g.sfx.native_cry_primary_active(),"native primary cry must release controller gate");
                assert!(g.battle.as_ref().unwrap().debug_phase()=="menu");completed=true;break;
            }
            assert!(g.battle.as_ref().unwrap().debug_phase()=="intro");
        }
        assert!(completed&&do_ball_seen&&first_ball_callback&&queued_then_published&&slide_seen,"ball{ball}");
        assert_eq!(start_counts,(1..=31).collect::<Vec<i16>>(),"original31 task-only increments, ball{ball}");
        assert_eq!(delay_counts,[3,2,1,0],"original u8 wrapping decrement, ball{ball}");
        // The controller's completion is not a fabricated particle timeout.
        // Native particles/fades may outlive it. Continue actual callbacks and
        // require their real shared tasks/count/fade owners to retire too.
        let mut cleaned=false;
        for _ in 0..500 {
            let view=observe(&g).unwrap();
            if view["num_ball_particles"]==0 && view["palette_active"]==false
                && !g.native_field_tasks.pool.slots.iter().any(|t|t.active&&matches!(t.function,Function::Battle(_))) {
                cleaned=true;break;
            }
            update(&mut g,&[]);
        }
        assert!(cleaned,"ball{ball}: actual particle/fade task lifecycle did not retire");
        let release=g.sfx.recent().iter().filter(|s|s.frame>=start_frame&&s.id==firered_data::sfx::SE_BALL_OPEN&&s.source==crate::sfx::SfxSource::PlaySe).count();
        assert_eq!(release,1,"release owns exactly one synchronous BallOpen cue");
        assert!(!g.sfx.recent().iter().any(|s|s.frame>=start_frame&&s.id==firered_data::sfx::SE_BALL_THROW),"ordinary sendout does not execute the capture-only throw-SFX task");
    }
}
#[test]
fn sendout_game_raw_shiny_ignores_cache_and_draw_cannot_advance_native_owners() {
    let mut g=fixture(4,true);arrive_at_native_handoff(&mut g);
    let mut saw_stars=false;let mut saw_shiny_cue=false;let mut drew=false;let mut completed=false;
    for _ in 0..3000 {
        // Repeated A/B during this owner cannot replace its completion query.
        update(&mut g,&[GbButton::A,GbButton::B]);let view=observe(&g).unwrap();
        saw_stars|=!sprites(&view,"ShinyOrbit").is_empty()||!sprites(&view,"ShinyDiagonal").is_empty();
        saw_shiny_cue|=g.sfx.fired_on(g.sfx.frame()).iter().any(|s|s.id==95&&s.pan==-64&&s.started);
        if !drew&&!sprites(&view,"PlayerBallArc").is_empty(){
            let before=(view.clone(),g.sfx.frame(),g.sfx.total(),g.native_field_tasks.pool.slots.iter().map(|t|(t.active,t.prev,t.next,t.priority,t.data,t.function)).collect::<Vec<_>>());
            let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
            g.draw(&mut fb);let pixels=fb.data.clone();g.draw(&mut fb);assert_eq!(fb.data,pixels);
            assert!(pixels.chunks_exact(4).any(|p|p[..3]!=[0,0,0]));
            let after=(observe(&g).unwrap(),g.sfx.frame(),g.sfx.total(),g.native_field_tasks.pool.slots.iter().map(|t|(t.active,t.prev,t.next,t.priority,t.data,t.function)).collect::<Vec<_>>());
            assert_eq!(after,before,"draw cannot run callbacks, animation, tasks, audio or VBlank");drew=true;
        }
        if view["stage"]=="Done"{completed=true;break;}
        assert!(g.battle.as_ref().unwrap().debug_phase()=="intro");
    }
    assert!(completed&&saw_stars&&saw_shiny_cue&&drew);
}
