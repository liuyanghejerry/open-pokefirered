//! Courses drive actual Game callbacks after immutable initial fixtures.
//! The named lifecycle test explicitly calls resource APIs as a unit boundary.
//! C printer/gfx/window leaves are declared in the oracle README; the Game
//! side runs the real raw MailMessage and renderer, not a parallel state model.
use super::*;
use super::native_script_game::{Mode,Predicate,Status};
use crate::field_tasks::Function;
fn rows(entries:Vec<(&'static str,Vec<&'static str>)>)->Vec<firered_data::object_scripts::Stmt> {
    entries.into_iter().map(|(cmd,args)|firered_data::object_scripts::Stmt {cmd,args}).collect()
}
fn fixture(entries:Vec<(&'static str,Vec<&'static str>)>)->FireRedGame {
    init_keys();
    let mut g=FireRedGame::new("Route1").unwrap();
    for flag in ["oak_intro_seen","pika_intro_seen","starter_chosen"] {g.story_flags.push(flag.into());}
    g.dialogue=None;g.cutscene=None;g.script_run=None;g.movements.clear();
    for n in 0..g.npcs.len() {g.freeze_npc(n);}
    g.native_field_tasks.reset();g.native_init_field_message_box();
    g.text_speed=2;g.vars.set("VAR_TEMP_4",0);g.vars.set("VAR_RESULT",0);
    g.set_var("VAR_TEXT_COLOR",255);g.selected_object_slot=0;
    let script=Box::leak(Box::new(firered_data::object_scripts::Script {runnable:true,
        stmts:std::collections::HashMap::from([("NativeFieldEntry",rows(entries))])}));
    g.native_script.fixture=Some(("NativeFieldRoot",script));
    assert!(g.start_native_script_at("NativeFieldRoot","NativeFieldEntry",None));
    g
}
fn idle(g:&mut FireRedGame) {g.update(&InputState::new());}
fn fresh(g:&mut FireRedGame,button:GbButton) {
    g.update(&InputState::from_explicit_channels(button.bit_mask(),0,button.bit_mask()));
}
fn wait(g:&mut FireRedGame,label:&str,predicate:impl Fn(&FireRedGame)->bool) {
    for _ in 0..1200 {if predicate(g) {return;}idle(g);}
    panic!("{label}: actual callback boundary did not arrive: message={} context={:?}/{:?}",
        g.native_field_message.debug(),g.native_script.primary.mode,g.native_script.status);
}
fn rendered_window(g:&mut FireRedGame)->Vec<Rgba> {
    let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(0,0,0));
    g.draw(&mut fb);
    let mut out=Vec::new();for y in 120..152 {for x in 16..224 {out.push(fb.get_pixel(x,y).unwrap());}}out
}
#[test]
fn actual_game_field_message_and_yes_no_match_720_original_control_phase_rows() {
    let expected=include_str!("../../../../../../assets/recreation-navel-rock/oracle/field-message-task-original-001/attempt-003/plain-run1.stdout")
        .lines().map(|s|serde_json::from_str::<serde_json::Value>(s).unwrap()).collect::<Vec<_>>();
    assert_eq!(expected.len(),720);let mut compared=0;
    for (case,length,kind,full) in [
        ("empty_message_wait",1,0,false),("six_printer_calls_wait",6,0,false),
        ("auto_message_type_not_global_auto",1,5,false),("close_before_draw",1,3,false),
        ("reentrant_message_rejected",6,6,false),("full_task_pool_keeps_normal_waiting",1,0,true),
        ("yes_after_printer",1,4,false),("cancel_after_printer",1,7,false),
        ("down_then_no_after_printer",1,8,false),("simultaneous_ab_prefers_yes",1,9,false),
    ] {
        let text=if length==1 {"gExpandedPlaceholder_Empty"}else {"gText_YesNo"};
        let mut program=vec![(if kind==5 {"messageautoscroll"}else {"message"},vec![text])];
        if kind==6 {program.push(("message",vec!["gText_No"]));}
        if kind==3 {program.push(("closemessage",vec![]));}
        program.push(("waitmessage",vec![]));
        if matches!(kind,4|7|8|9) {program.push(("yesnobox",vec!["20","8"]));}
        program.push(("__oracle_emit_message",vec![]));
        let mut g=fixture(program);g.native_field_message.trace=true;
        if full {for _ in 0..16 {g.native_field_tasks.pool.create(Function::Dummy,20);}}
        for frame in 1..=24 {
            let mask=if frame==10 {match kind {4=>1,7=>2,8=>128,9=>3,_=>0}}
                else if frame==11&&kind==8 {1}else {0};
            g.update(&InputState::from_explicit_channels(mask,0,mask));
        }
        assert_eq!(g.native_script.error,None,"{case}");
        let original=expected.iter().filter(|r|r["case"]==case).collect::<Vec<_>>();
        assert_eq!(original.len(),72);assert_eq!(g.native_field_message.observations.len(),72,"{case}");
        for (actual,original) in g.native_field_message.observations.iter().zip(original) {
            for key in ["phase","mode","status","box_type","printer_active","printer_runs","registrations","expands",
                "task_count","task0_active","task0_function","task0_state","task0_timer","marker","result",
                "map_cpu","map_pending","map_visible","yes_no_cpu","yes_no_visible","cursor","auto_scroll","select_sounds"] {
                assert_eq!(actual[key],original[key],"{case} frame={} phase={} key={key}: {actual}",original["frame"],original["phase"]);
            }compared+=1;
        }
    }
    assert_eq!(compared,720);
}
#[test]
fn actual_field_same_window_registration_defers_clear_to_draw_and_publication_to_vblank() {
    let mut g=fixture(vec![("message",vec!["gText_YesNo"]),("waitmessage",vec![]),
        ("message",vec!["gText_No"]),("waitmessage",vec![]),("__oracle_emit_message",vec![])]);
    wait(&mut g,"first EOS",|g|g.native_field_message.hidden()&&g.native_field_message.debug()["printer"].is_object());
    let first=g.native_field_window_hashes();let old_rendered=rendered_window(&mut g);assert_eq!(first.0,first.1,"the previous glyph request has published by EOS");
    wait(&mut g,"second registration before Draw",|g|g.native_field_message.debug()["registrations"]==2);
    assert_eq!(g.native_field_window_hashes(),first,"registering the new printer neither clears CPU nor old visible page");
    assert_eq!(rendered_window(&mut g),old_rendered,"actual Game.draw keeps the old published page at registration");
    assert_eq!(g.native_field_tasks.pool.slots[0].data[0],1,"actual state0 already ran");
    idle(&mut g);let cleared=g.native_field_window_hashes();
    assert_ne!(cleared.0,first.0);assert_eq!(cleared.1,first.1,"Draw TRUE queues live source; prior pixels remain before VBlank");
    assert_eq!(rendered_window(&mut g),old_rendered,"actual Game.draw does not read the new CPU-only clear");
    idle(&mut g);let first_new=g.native_field_window_hashes();
    assert_eq!(first_new.1,cleared.0,"next actual callback begins with publication");
    assert_ne!(first_new.0,first_new.1,"the first new glyph is still CPU pending until another VBlank");
    let white=firered_data::text_codes::WINDOW_PALETTE[1];
    assert_eq!(rendered_window(&mut g),vec![Rgba::rgb(white[0],white[1],white[2]);208*32],"the actual published empty page, not this callback's pending N glyph");
    wait(&mut g,"second EOS/marker",|g|g.vars.get("VAR_TEMP_4")==1);
    let second=g.native_field_window_hashes();assert_eq!(second.0,second.1);assert_ne!(second.1,first.1);
}
#[test]
fn ordinary_std_msgbox_waits_for_a_new_edge_without_using_dialogue_disappearance() {
    let mut g=fixture(vec![("msgbox",vec!["gText_YesNo","MSGBOX_DEFAULT"]),("__oracle_emit_message",vec![])]);
    // Hold B physically from the message's first callback. Game.read_keys
    // computes its own edges; a supplied synthetic empty NEW mask must not be
    // mistaken for an already-held key on the first physical callback.
    for _ in 0..1200 {
        if g.native_script.primary.native==Some(Predicate::Button) {break;}
        g.update(&InputState::from_explicit_channels(2,0,2));
    }
    assert_eq!(g.native_script.primary.native,Some(Predicate::Button));
    assert!(g.dialogue.is_none());assert!(g.native_field_message.hidden());assert_eq!(g.vars.get("VAR_TEMP_4"),0);
    for _ in 0..4 {g.update(&InputState::from_explicit_channels(2,2,0));}
    assert_eq!(g.vars.get("VAR_TEMP_4"),0,"held B does not release the native predicate");
    idle(&mut g);assert_eq!(g.vars.get("VAR_TEMP_4"),0,"release is not an A/B edge");
    fresh(&mut g,GbButton::B);assert_eq!(g.vars.get("VAR_TEMP_4"),0,"successful native poll only changes mode in this callback");
    assert_eq!(g.native_script.primary.mode,Mode::Bytecode);
    idle(&mut g);assert_eq!(g.vars.get("VAR_TEMP_4"),1);
    assert!(g.native_field_message.debug()["frame_visible"].is_string(),"default std does not release/hide its window");
}
#[test]
fn msgbox_yes_no_stops_global_script_and_real_task80_enables_next_callback() {
    let mut g=fixture(vec![("msgbox",vec!["gText_YesNo","MSGBOX_YESNO"]),("__oracle_emit_message",vec![])]);
    wait(&mut g,"native yesno task ready",|g|g.native_field_tasks.pool.slots.iter()
        .any(|t|t.active&&t.function==Function::FieldYesNo&&t.data[2]==5));
    assert_eq!(g.native_script.status,Status::Waiting);assert_eq!(g.vars.get("VAR_RESULT"),255);
    assert_eq!(g.vars.get("VAR_TEMP_4"),0);assert!(g.dialogue.is_none());
    fresh(&mut g,GbButton::B);
    assert_eq!(g.vars.get("VAR_RESULT"),0);assert_eq!(g.native_script.status,Status::Running);
    assert_eq!(g.vars.get("VAR_TEMP_4"),0,"Task80 Enable cannot retroactively execute this callback's script");
    assert!(!g.native_field_tasks.pool.slots.iter().any(|t|t.active&&t.function==Function::FieldYesNo));
    idle(&mut g);assert_eq!(g.vars.get("VAR_TEMP_4"),1);
    assert_eq!(g.native_field_message.debug()["yes_no"]["visible_shown"],false,"real next VBlank retires the menu pixels");
}
#[test]
fn native_field_hidden_status_is_independent_of_window_lifetime_and_new_graphics_init() {
    let mut g=fixture(vec![("message",vec!["gText_YesNo"]),("waitmessage",vec![]),("waitbuttonpress",vec![])]);
    idle(&mut g);assert!(!g.native_field_message.hidden());
    let tasks=|g:&FireRedGame|g.native_field_tasks.pool.slots.map(|t|(t.active,t.function,t.prev,t.next,t.priority,t.data));
    let before_tasks=tasks(&g);
    g.native_script_stop(); // explicit lifecycle-unit precondition
    g.native_free_field_message_windows(); // explicit resource API, not a runtime driving fixture
    assert!(!g.native_field_message.hidden(),"FreeAllWindowBuffers does not execute InitFieldMessageBox");
    assert_eq!(g.native_script.primary.native,Some(Predicate::FieldMessage));
    g.native_init_field_message_box();
    assert!(g.native_field_message.hidden());assert_eq!(g.native_script.status,Status::Waiting,"Init is not Enable");
    assert_eq!(g.native_script.primary.mode,Mode::Native,"Init does not run or complete a predicate");
    assert_eq!(tasks(&g),before_tasks,"window cleanup/init are not ResetTasks");
}

#[test]
fn npc_and_sign_std_return_hides_the_published_field_window_only_after_real_release_vblank() {
    for kind in ["MSGBOX_NPC","MSGBOX_SIGN"] {
        let mut g=fixture(vec![("msgbox",vec!["gText_YesNo",kind]),("__oracle_emit_message",vec![])]);
        if kind=="MSGBOX_SIGN" {g.msg_signpost=true;}
        wait(&mut g,"std native button predicate",|g|g.native_script.primary.native==Some(Predicate::Button));
        assert!(g.native_field_message.debug()["frame_visible"].is_string());
        fresh(&mut g,GbButton::B);assert_eq!(g.vars.get("VAR_TEMP_4"),0);
        idle(&mut g);assert_eq!(g.vars.get("VAR_TEMP_4"),1);
        assert!(g.native_field_message.hidden());
        assert!(g.native_field_message.debug()["frame_visible"].is_string(),"release clears queued tilemap, not already visible VRAM");
        idle(&mut g);assert!(g.native_field_message.debug()["frame_visible"].is_null());
        assert_eq!(g.native_script.error,None);
    }
}

#[test]
fn actual_native_field_font_selection_samples_the_full_text_color_var_before_u8_return() {
    for (raw,font) in [(0u16,4),(1,5),(2,2),(3,2),(256,4),(257,5),(511,2),(65535,2)] {
        let mut g=fixture(vec![("message",vec!["gText_YesNo"]),("waitmessage",vec![]),("__oracle_emit_message",vec![])]);
        // Immutable pre-first state. ContextNpcGetTextColor compares the full
        // halfword to255 before its u8 return. Raw511 must not take fallback.
        g.vars.set("VAR_TEXT_COLOR",raw);g.selected_object_slot=1;
        idle(&mut g);assert_eq!(g.native_field_message.debug()["printer"]["glyph_font"],font,"raw {raw}");
        wait(&mut g,"native gender/neutral printer EOS",|g|g.vars.get("VAR_TEMP_4")==1);
        assert_eq!(g.native_script.error,None);
    }
}

#[test]
fn actual_tutor_saved_field_return_enables_stopped_native_script_before_next_callback_message() {
    let mut g=fixture(vec![("setvar",vec!["VAR_0x8005","0"]),
        ("special",vec!["ChooseMonForMoveTutor"]),("waitstate",vec![]),
        ("message",vec!["gText_No"]),("waitmessage",vec![]),("__oracle_emit_message",vec![])]);
    g.party=vec![Mon::new(&g.pokedex,"BLASTOISE",50,&["TACKLE"])];
    let party_before=g.party.clone();
    idle(&mut g);
    assert_eq!(g.native_script.status,Status::Waiting,"the original waitstate executes after special setup in the same ScriptContext call");
    assert_eq!(g.vars.get("VAR_TEMP_4"),0);
    wait(&mut g,"actual tutor picker ready",|g|g.native_field_tutor.as_ref().is_some_and(|h| {
        let d=h.debug();d["task"]=="Task_HandleChooseMonInput"&&d["ready"]==true
    }));
    fresh(&mut g,GbButton::B);
    wait(&mut g,"actual Party close/field loader",|g|g.native_field_tutor.as_ref()
        .is_some_and(|h|h.debug()["scene"]=="FieldReturn"));
    let mut field_callbacks=0;
    while g.native_field_tutor.is_some()&&field_callbacks<1200 {
        assert_eq!(g.native_script.status,Status::Waiting,"neither menu retirement nor a loader stage enables the script");
        assert_eq!(g.vars.get("VAR_TEMP_4"),0);
        assert_eq!(g.native_field_message.debug()["registrations"],0);
        idle(&mut g);field_callbacks+=1;
    }
    assert!(g.native_field_tutor.is_none(),"actual weather/palette/preview gate must retire its owner");
    assert!(field_callbacks>0,"the saved field callback does not instantly return");
    assert_eq!(g.native_script.status,Status::Running,"the actual Task_ContinueScript gate calls Enable");
    assert_eq!(g.vars.get("VAR_TEMP_4"),0,"Enable cannot execute this callback's already-passed ScriptContext");
    assert_eq!(g.native_field_message.debug()["registrations"],0);
    idle(&mut g);
    assert_eq!(g.native_field_message.debug()["registrations"],1,"the next actual callback decodes message and creates the same-pool task80");
    assert!(!g.native_field_message.hidden());
    assert_eq!(g.native_script.primary.native,Some(Predicate::FieldMessage));
    wait(&mut g,"post-return actual field printer EOS",|g|g.vars.get("VAR_TEMP_4")==1);
    assert_eq!(g.party,party_before,"cancel leaves the full Mon payload unchanged");
    assert_eq!(g.native_script.error,None);
}
