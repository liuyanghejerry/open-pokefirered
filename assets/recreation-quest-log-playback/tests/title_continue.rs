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

fn seeded_save() -> firered_data::SaveState {
    let mut save=FireRedGame::new("PalletTown").unwrap().to_save();
    let dex=firered_data::Pokedex::load();
    save.player_name="LEAF".into();
    save.rival_name="BLUE".into();
    save.player_female=true;
    save.trainer_id=0x12345678;
    save.party=vec![firered_data::Mon::new(&dex,"HORSEA",12,&["BUBBLE"])];
    save.bag=Default::default();
    assert!(save.bag.add("POTION",9));
    save.pc_boxes=(0..14).map(firered_data::save::PcBox::new_default).collect();
    save.pc_boxes[13].name="MEADOW".into();
    assert!(save.pc_boxes[13].insert_slot(29,
        firered_data::Mon::new(&dex,"PIDGEY",8,&["TACKLE"])).is_ok());
    save.pc_items=firered_data::Bag::pc();
    assert!(save.pc_items.add("ESCAPE_ROPE",3));
    save.money=98765;
    save.play_frames=678901;
    save.story_flags.extend(["oak_intro_seen","pika_intro_seen","starter_chosen"].map(str::to_string));
    save.flags.push("FLAG_SYS_POKEMON_GET".into());
    save
}

#[test]
fn quest_log_natural_title_continue_linux_private_fixed_slot_roundtrips() {
    const CHILD:&str="FIRERED_QUEST_LOG_TITLE_CHILD";
    if let Ok(case)=std::env::var(CHILD) {
        let out=std::env::current_dir().unwrap();
        let before=std::fs::read("save.json").unwrap();
        let saved=firered_data::SaveState::from_json(std::str::from_utf8(&before).unwrap()).unwrap();
        assert!(!saved.party.is_empty()&&!saved.bag.slots.is_empty());
        assert!(saved.pc_boxes.iter().any(|b|!b.mons.is_empty()));
        assert!(!saved.pc_items.slots.is_empty());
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
    let mut base=serde_json::to_value(seeded_save()).unwrap();
    let bytes=include_bytes!("../../../firered/docs/regression-quest-log-rom/pallet_scene.bin");
    let stage=std::env::var_os("FIRERED_QUEST_LOG_TITLE_OUTPUT").map(PathBuf::from)
        .unwrap_or_else(||crate::regression_scratch_dir().join("firered-quest-log-title"));
    let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let directory=stage.join(format!("native-title-{}-{stamp}",std::process::id()));std::fs::create_dir_all(&directory).unwrap();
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
