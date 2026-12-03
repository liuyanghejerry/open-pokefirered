//! Actual Game window0/printer resource courses. These do not install or
//! prove the complete SELECT/registered-item task parent or all32 printers.
use super::*;
use dotzuki_engine::render_config::RenderConfig;

fn game()->FireRedGame {
    let mut g=FireRedGame::new("PalletTown").unwrap();
    g.script_run=None;g.dialogue=None;
    g.native_script_stop();
    g.script_lock=true;g.script_lock_all=true;
    g
}
fn raw(text:&str)->Vec<u8> {firered_data::field_text_native::literal(text).unwrap()}
fn show(g:&mut FireRedGame,text:&str,font:u8) {
    g.native_item_message_load_std_frame();
    g.native_item_message_draw_and_print(raw(text),font).unwrap();
    g.native_item_message_copy_window().unwrap();
}
fn tasks(g:&FireRedGame)->Vec<(bool,String,[i16;16])> {
    g.native_field_tasks.pool.slots.iter()
        .map(|t|(t.active,format!("{:?}",t.function),t.data)).collect()
}
fn pixels(g:&FireRedGame,quest_log:bool)->Vec<u8> {
    let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::rgb(11,22,33));
    if quest_log {g.draw_quest_log_playback(&mut fb);}else {g.draw_native_field_message(&mut fb);}
    fb.data
}

#[test]
fn item_message_uses_requested_font_neutral_colors_and_corrects_saved_text_speed() {
    let mut g=game();g.text_speed=255;g.msg_signpost=true;g.vars.set("VAR_TEXT_COLOR",0);
    let prior_type=g.native_field_message.box_type;
    let prior_tasks=tasks(&g);
    show(&mut g,"A",4);
    let owner=&g.native_field_message;
    let p=owner.printer.as_ref().unwrap();
    assert_eq!(g.text_speed,1,"original GetTextSpeedSetting writes MID back to the saved option");
    assert_eq!(p.debug_snapshot()["glyph_font"],4);
    assert_eq!(p.battle_projection()["colors"],serde_json::json!([1,2,3]),
        "item FONT_MALE is not the NPC male foreground8");
    assert_eq!(p.debug_snapshot()["speed"],3);
    assert_eq!(p.debug_snapshot()["copies"],2,"Draw(TRUE) and final COPYWIN_FULL");
    assert_eq!(owner.cpu_frame,Some(Frame::Dialogue));
    assert_eq!(owner.cpu_gfx,Some(Frame::Dialogue));
    assert_eq!(owner.visible_frame,None);
    assert_eq!(owner.box_type,prior_type);
    assert_eq!(tasks(&g),prior_tasks,"item resources do not create Task_DrawFieldMessageBox");
}

#[test]
fn item_replacement_retains_visible_window_until_vblank_and_copy_reads_live_cpu() {
    let mut g=game();g.text_speed=2;
    assert!(g.native_show_field_message(raw("OLD"),false).unwrap());
    let id=g.native_field_tasks.pool.slots.iter().position(|t|
        t.active&&t.function==Function::DrawFieldMessage).unwrap() as u8;
    g.native_run_field_message_task(id);g.native_run_field_message_task(id);
    g.native_item_message_run_printer(0).unwrap();
    g.native_field_message_vblank();
    let old_visible=g.native_field_window_hashes().1;
    let old_pixels=pixels(&g,false);
    show(&mut g,"NEW",4);
    assert_eq!(g.native_field_window_hashes().1,old_visible);
    assert_eq!(pixels(&g,false),old_pixels,"a CPU replacement cannot publish before VBlank");
    let white=g.native_field_window_hashes().0;
    assert!(g.native_item_message_run_printer(0).unwrap());
    let painted=g.native_field_window_hashes().0;
    assert_ne!(painted,white);
    assert_eq!(g.native_field_window_hashes().1,old_visible);
    g.native_field_message_vblank();
    assert_eq!(g.native_field_window_hashes(),(painted,painted),
        "queued copy retains the actual CPU window, not a white snapshot");
    let state=g.native_field_message.debug();let before=g.native_field_window_hashes();
    assert_eq!(pixels(&g,false),pixels(&g,false));
    assert_eq!(g.native_field_message.debug(),state,"drawing must not advance the printer");
    assert_eq!(g.native_field_window_hashes(),before);
}

#[test]
fn item_eos_and_clear_do_not_retire_script_message_task_status_or_control_lock() {
    let mut g=game();g.text_speed=2;
    assert!(g.native_show_field_message(raw("SCRIPT"),false).unwrap());
    let id=g.native_field_tasks.pool.slots.iter().position(|t|
        t.active&&t.function==Function::DrawFieldMessage).unwrap() as u8;
    g.native_run_field_message_task(id);g.native_run_field_message_task(id);
    let player=g.object_slot_for(ObjectSlotOwner::Player).unwrap();
    assert!(!g.native_set_held_action(player,firered_data::movement_native::Action::from_id(0).unwrap()));
    let owner_tasks=tasks(&g);
    let held=g.object_held;
    let status=g.native_script.status;let mode=g.native_script.primary.mode;
    show(&mut g,"A",4);
    assert!(g.native_item_message_run_printer(0).unwrap());
    assert!(!g.native_item_message_run_printer(0).unwrap(),"EOS alone returns inactive, with no extra A/B stage");
    assert_eq!(g.native_field_message.box_type,BoxType::Normal);
    assert_eq!(tasks(&g),owner_tasks);
    g.native_field_message_vblank();let visible=pixels(&g,false);
    g.native_item_message_clear_window();
    assert_eq!(g.native_field_message.cpu_frame,None);
    assert_eq!(g.native_field_message.box_type,BoxType::Normal);
    assert_eq!(tasks(&g),owner_tasks);
    assert_eq!(g.native_script.status,status);assert_eq!(g.native_script.primary.mode,mode);
    assert!(g.script_lock&&g.script_lock_all);
    assert_eq!(g.object_held,held);assert!(g.native_held_actions[player].is_some());
    assert_eq!(pixels(&g,false),visible,"clear publishes at VBlank");
    g.native_field_message_vblank();assert_ne!(pixels(&g,false),visible);
    // ClearDialogWindowAndFrame also does not deactivate a still-running printer.
    show(&mut g,"LONG",2);
    assert!(g.native_item_message_run_printer(0).unwrap());
    g.native_item_message_clear_window();
    assert!(g.native_field_message.printer.as_ref().unwrap().active());
    assert_eq!(tasks(&g),owner_tasks);
}

#[test]
fn quest_log_item_uses_dialogue_geometry_and_clear_commits_the_real_bottom_bar() {
    let mut g=game();
    // Controlled actual playback state with the existing QuestLogGraphics bank.
    // This is not a whole recorded-scene or callback scheduling course.
    g.quest_log_playback=crate::quest_log_playback::QuestLogPlayback::new([1,0,0,0]).map(Box::new);
    assert_eq!(g.quest_log_state(),2);
    let before=pixels(&g,true);
    show(&mut g,"A",4);
    assert_eq!(g.native_field_message.cpu_frame,Some(Frame::Dialogue));
    assert_eq!(g.native_field_message.cpu_gfx,Some(Frame::QuestLog));
    assert!(g.native_text_flags().auto_scroll);
    assert_eq!(g.native_field_message.printer.as_ref().unwrap().battle_projection()["auto_scroll"],true);
    g.native_item_message_clear_window();
    assert_eq!(pixels(&g,true),before,"Quest Log bottom map copy is pending until VBlank");
    g.quest_log_playback_vblank();let after=pixels(&g,true);
    assert_eq!(&after[..144*240*4],&before[..144*240*4]);
    assert_ne!(&after[144*240*4..],&before[144*240*4..],
        "CommitQuestLogWindow1 must reach the existing bottom-bar graphics owner");
    assert!(g.native_text_flags().auto_scroll);
}

#[test]
fn invalid_item_message_window_never_runs_the_field_printer() {
    let mut g=game();show(&mut g,"A",2);
    let before=g.native_field_message.debug();
    assert!(g.native_item_message_run_printer(1).is_err());
    assert_eq!(g.native_field_message.debug(),before);
}

#[test]
fn item_message_reaches_actual_overworld_draw_without_a_script_message_task() {
    let mut g=game();g.text_speed=2;
    show(&mut g,"READY",4);
    for _ in 0..32 {
        if !g.native_item_message_run_printer(0).unwrap() {break;}
    }
    assert!(!g.native_field_message.printer.as_ref().unwrap().active());
    assert!(g.native_field_tasks.pool.slots.iter().all(|t|!t.active),
        "this item resource course never installs script DrawTask80");
    g.native_field_message_vblank();
    let expected=pixels(&g,false);
    let before=g.native_field_message.debug();
    let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
    g.draw(&mut fb);
    for y in 120..152 {
        let range=(y*240+16)*4..(y*240+224)*4;
        assert_eq!(&fb.data[range.clone()],&expected[range],
            "actual Game::draw must publish the same window0 row{y} while BoxType is Hidden");
    }
    assert_eq!(g.native_field_message.debug(),before);
    if let Some(dir)=std::env::var_os("FIRERED_ITEM_MESSAGE_QA_DIR") {
        let dir=std::path::PathBuf::from(dir);std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("overworld-item.rgba"),&fb.data).unwrap();
        std::fs::write(dir.join("overworld-item.json"),serde_json::to_vec_pretty(&serde_json::json!({
            "width":240,"height":160,"map":g.map.name(),"font":4,
            "classification":"Actual Game draw after item-window helper; no SELECT/Task8/screen callback proof",
            "field_message":before})).unwrap()).unwrap();
    }
}
