//! Real title callbacks in a fresh Linux test process and a private fixed-slot
//! cwd. Inputs are physical edges; no playback/controller state is injected.
use super::*;
use std::path::{Path, PathBuf};

fn frame(title:&mut TitleScreen,input:&mut InputState,fb:&mut FrameBuffer,keys:&[GbButton]) {
    input.begin_frame();
    for key in [GbButton::A,GbButton::B,GbButton::Start,GbButton::Select,GbButton::Up,GbButton::Down,GbButton::Left,GbButton::Right,GbButton::L,GbButton::R] {
        if keys.contains(&key) {input.press(key);} else {input.release(key);}
    }
    title.update(input);
    // Like the Linux --title --frames capture path, render only checkpoints.
    // Controller clocks and VBlank transfers run in update, never in draw.
    let _=fb;
}
fn idle(title:&mut TitleScreen,input:&mut InputState,fb:&mut FrameBuffer,n:usize) {
    for _ in 0..n {frame(title,input,fb,&[]);}
}
fn enter(title:&mut TitleScreen,input:&mut InputState,fb:&mut FrameBuffer) {
    idle(title,input,fb,350);
    frame(title,input,fb,&[GbButton::Start]);
    idle(title,input,fb,180);
    assert!(title.menu.is_some(),"natural title START must reach the main menu");
    frame(title,input,fb,&[GbButton::A]);
    for _ in 0..250 {if title.started {return;}idle(title,input,fb,1);}
    panic!("ordinary CONTINUE did not hand off");
}
fn snapshot(title:&mut TitleScreen,fb:&mut FrameBuffer,out:&Path,label:&str) {
    title.draw(fb);fb.save_png(&out.join(format!("{label}.png"))).unwrap();
    std::fs::write(out.join(format!("{label}.json")),serde_json::to_vec_pretty(&title.game.debug_state()).unwrap()).unwrap();
}

#[test]
fn quest_log_natural_title_continue_linux_private_fixed_slot_roundtrips() {
    const CHILD:&str="FIRERED_QUEST_LOG_TITLE_CHILD";
    if let Ok(case)=std::env::var(CHILD) {
        let out=std::env::current_dir().unwrap();
        let before=std::fs::read("save.json").unwrap();
        let saved=firered_data::SaveState::from_json(std::str::from_utf8(&before).unwrap()).unwrap();
        let mut title=TitleScreen::new(FireRedGame::new("PalletTown").unwrap());
        let mut input=InputState::new();
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
        enter(&mut title,&mut input,&mut fb);
        snapshot(&mut title,&mut fb,&out,"continue-handoff");
        let mut reached_recap=false;let mut saw_description=false;let mut skipped=false;let mut saw_scene_two=false;
        let mut trace=Vec::new();
        for index in 0..4000 {
            let state=title.game.debug_state();
            let q=&state["quest_log_playback"];
            assert!(q["error"].is_null(),"{}",q);
            if !q["controller"].is_null() {
                reached_recap=true;
                let c=&q["controller"];
                if c["playing_event"]==true && !saw_description {
                    snapshot(&mut title,&mut fb,&out,"event-description");saw_description=true;
                }
                if c["scene_index"]==1 && !saw_scene_two {
                    snapshot(&mut title,&mut fb,&out,"second-scene");saw_scene_two=true;
                }
                if case=="skip" && index==80 && !skipped {
                    frame(&mut title,&mut input,&mut fb,&[GbButton::B]);skipped=true;
                } else if case=="scene" && index==80 && !skipped {
                    frame(&mut title,&mut input,&mut fb,&[GbButton::A]);skipped=true;
                } else {idle(&mut title,&mut input,&mut fb,1);}
                if index%10==0 {trace.push(q.clone());}
            } else {break;}
        }
        let final_state=title.game.debug_state();
        assert!(final_state["quest_log_playback"]["controller"].is_null(),"replay must terminate: {}",final_state["quest_log_playback"]);
        assert_eq!(reached_recap,case!="zero");
        if case=="scene" {assert!(saw_scene_two,"A must advance to the second occupied scene");}
        assert_eq!(std::fs::read("save.json").unwrap(),before,"replay must never write the fixed slot");
        let after=title.game.to_save();
        assert_eq!(after.party,saved.party);assert_eq!(after.bag,saved.bag);
        assert_eq!(after.pc_boxes,saved.pc_boxes);assert_eq!(after.pc_items,saved.pc_items);
        assert_eq!(after.money,saved.money);assert_eq!(after.player_name,saved.player_name);
        assert_eq!(after.map,saved.map);assert_eq!((after.x,after.y),(saved.x,saved.y));
        snapshot(&mut title,&mut fb,&out,"restored-field");
        std::fs::write(out.join("trace.json"),serde_json::to_vec_pretty(&trace).unwrap()).unwrap();
        return;
    }
    let root=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let seed=root.join("assets/recreation-pokedex-native/runtime/native-tools/fixtures-001/national-male.json");
    let mut base:serde_json::Value=serde_json::from_str(&std::fs::read_to_string(seed).unwrap()).unwrap();
    let bytes=include_bytes!("../../../firered/docs/regression-quest-log-rom/pallet_scene.bin");
    let stage=root.join("assets/recreation-quest-log-playback/runtime");
    let directory=stage.join(format!("native-title-{}",std::process::id()));std::fs::create_dir_all(&directory).unwrap();
    for case in ["zero","natural","skip","scene"] {
        let path=directory.join(case);std::fs::create_dir(&path).unwrap();
        let mut scenes=vec![0u8;4*firered_data::quest_log::SCENE_BYTES];
        if case!="zero" {scenes[..bytes.len()].copy_from_slice(bytes);}
        if case=="scene" {scenes[bytes.len()..bytes.len()*2].copy_from_slice(bytes);}
        base["quest_log"]=serde_json::json!(scenes);
        std::fs::write(path.join("save.json"),serde_json::to_vec(&base).unwrap()).unwrap();
        let result=std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact","title::quest_log_continue_tests::quest_log_natural_title_continue_linux_private_fixed_slot_roundtrips","--nocapture"])
            .current_dir(&path).env(CHILD,case).output().unwrap();
        std::fs::write(path.join("process.log"),[result.stdout,result.stderr].concat()).unwrap();
        assert!(result.status.success(),"case {case}: {:?}; read {}",result.status,path.display());
    }
}
