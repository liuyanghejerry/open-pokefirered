//! Actual production admission and input courses. Only initial fixtures write
//! state; after first callback, progress uses Game.update physical channels.
use super::*;
use super::native_script_entry_game::FieldPlan;

fn fixture(map:&str)->FireRedGame {
    init_keys();let mut g=FireRedGame::new(map).unwrap();
    g.story_flags.extend(["oak_intro_seen".into(),"pika_intro_seen".into(),"starter_chosen".into()]);
    g.script_run=None;g.cutscene=None;g.dialogue=None;g.menu=None;g.script_overlay=None;
    g.script_lock=false;g.script_lock_all=false;g.script_lock_owner=None;
    g.movements.clear();g.native_field_tasks.reset();g.native_init_field_message_box();
    for i in 0..g.npcs.len() {g.freeze_npc(i);}
    g.text_speed=2;g.vars.set("VAR_TEXT_COLOR",255);g
}
fn idle(g:&mut FireRedGame) {g.update(&InputState::new());}
fn press(g:&mut FireRedGame,button:GbButton) {g.update(&InputState::from_explicit_channels(button.bit_mask(),0,button.bit_mask()));}
fn wait(g:&mut FireRedGame,label:&str,ready:impl Fn(&FireRedGame)->bool) {
    for _ in 0..2400 {
        if ready(g) {return;}
        let p=g.native_field_message.debug();
        if p["printer"]["active"]==true&&matches!(p["printer"]["state"].as_str(),Some("Wait"|"Clear"|"ScrollStart")) {
            press(g,GbButton::B);idle(g);
        }else{idle(g);}
    }panic!("{label}: field={} error={:?}",g.native_field_message.debug(),g.native_script.error);
}
fn raw(g:&FireRedGame)->serde_json::Value {g.native_field_message.debug()["printer"]["raw"].clone()}
fn expected(label:&str)->serde_json::Value {serde_json::json!(firered_data::field_text_native::source(label).unwrap())}
fn complete_message(g:&mut FireRedGame) {
    wait(g,"real standard waitbuttonpress",|g|g.native_script.primary.native==Some(native_script_game::Predicate::Button));
    press(g,GbButton::B);idle(g);idle(g);
    assert!(g.script_run.is_none());assert!(!g.script_lock);
    assert!(g.dialogue.is_none());assert!(g.pending_choice.is_none());
    assert!(g.native_field_message.debug()["frame_visible"].is_null());
    assert_eq!(g.native_script.error,None);
}
#[test]
fn actual_original_town_sign_physical_a_selects_native_engine_before_legacy_branch_shortcut() {
    let mut g=fixture("PalletTown");
    let label="PalletTown_EventScript_TownSign";
    let sign=g.events.bg_events.iter().find(|b|b.script==label).unwrap();let pos=(sign.x,sign.y);
    g.teleport(pos.0,pos.1+1);g.set_player_facing(Direction::Up);
    assert!(matches!(g.native_field_interaction_plan(label),FieldPlan::Native));
    press(&mut g,GbButton::A);
    assert_eq!(g.script_run.as_ref().map(|r|r.engine),Some(ScriptEngine::Native),"real background-event A admission, not test-start API");
    assert!(g.dialogue.is_none());assert_eq!(g.native_field_message.debug()["registrations"],0,"queues PC at the existing late producer; no second decode pass");
    wait(&mut g,"actual sign source printer",|g|g.native_field_message.debug()["registrations"]==1);
    assert_eq!(raw(&g),expected("PalletTown_Text_TownSign"));
    complete_message(&mut g);
}
#[test]
fn actual_original_yesno_npc_whole_closure_preserves_both_native_result_and_reply_branches() {
    for (button,result,reply) in [
        (GbButton::A,1,"PewterCity_Text_ThatsRightItsHardWork"),
        (GbButton::B,0,"PewterCity_Text_SprayingRepelToKeepWildMonsOut"),
    ] {
        let mut g=fixture("PewterCity");let label="PewterCity_EventScript_BugCatcher";
        let i=g.npcs.iter().position(|n|n.script==label).unwrap();let pos=g.npcs[i].tile();
        g.teleport(pos.0,pos.1+1);g.set_player_facing(Direction::Up);
        assert!(matches!(g.native_field_interaction_plan(label),FieldPlan::Native));
        press(&mut g,GbButton::A);
        assert_eq!(g.script_run.as_ref().map(|r|r.engine),Some(ScriptEngine::Native));
        wait(&mut g,"source question/actual timer5 menu",|g|g.native_field_tasks.pool.slots.iter()
            .any(|t|t.active&&t.function==crate::field_tasks::Function::FieldYesNo&&t.data[2]==5)
            &&g.native_field_message.debug()["yes_no"]["visible_shown"]==true);
        assert_eq!(raw(&g),expected("PewterCity_Text_DoYouKnowWhatImDoing"));
        assert_eq!(g.vars.get("VAR_RESULT"),255);assert!(g.pending_choice.is_none());
        press(&mut g,button);assert_eq!(g.vars.get("VAR_RESULT"),result);idle(&mut g);
        wait(&mut g,"exact original answer body",|g|g.native_field_message.debug()["registrations"]==2);
        assert_eq!(raw(&g),expected(reply));
        complete_message(&mut g);assert_eq!(g.vars.get("VAR_RESULT"),result);
    }
}
fn script_fixture(text:&'static str,producer:bool)->FireRedGame {
    let mut g=fixture("Route1");let mut entries=Vec::new();
    if producer {entries.push(("bufferpartymonnick",vec!["STR_VAR_1","0"]));}
    entries.extend([("message",vec![text]),("waitmessage",vec![]),("closemessage",vec![]),("end",vec![])]);
    let stmts=entries.into_iter().map(|(cmd,args)|firered_data::object_scripts::Stmt{cmd,args}).collect();
    let script=Box::leak(Box::new(firered_data::object_scripts::Script{runnable:true,
        stmts:std::collections::HashMap::from([("NativeAdmissionFixture",stmts)])}));
    g.native_script.fixture=Some(("NativeAdmissionFixture",script));g
}
#[test]
fn whole_source_admission_rejects_unowned_encoded_buffers_keypad_and_producers_before_start() {
    for (text,producer,reason) in [
        ("gText_BButtonCancel",false,"glyph code f8"),
        ("SevenIsland_House_Room1_Text_StrVar1_1",false,"buffer producer 2"),
        ("gText_YesNo",true,"bufferpartymonnick"),
        ("MissingOriginalFieldText",false,"unqualified original field text"),
    ] {
        let mut g=script_fixture(text,producer);
        let FieldPlan::Legacy(missing)=g.native_field_interaction_plan("NativeAdmissionFixture") else {panic!("unsupported {text} admitted");};
        assert!(missing.iter().any(|s|s.contains(reason)),"{missing:?}");
        assert!(!g.try_native_field_interaction("NativeAdmissionFixture",None));
        assert!(g.script_run.is_none());assert!(g.dialogue.is_none());
        assert_eq!(g.native_field_message.debug()["registrations"],0);assert_eq!(g.native_script.error,None);
    }
    // Actual unmigrated UI closure remains explicitly Legacy before running;
    // its old NPC question is not reported as a successful native Stop owner.
    let label="Route4_EventScript_MegaPunchTutor";
    let mut legacy=fixture("Route4");assert!(legacy.start_script(label,None));
    assert_eq!(legacy.script_run.as_ref().map(|r|r.engine),Some(ScriptEngine::Legacy));
    let mut g=fixture("Route4");
    let i=g.npcs.iter().position(|n|n.script==label).unwrap();let pos=g.npcs[i].tile();
    g.teleport(pos.0,pos.1+1);g.set_player_facing(Direction::Up);
    assert!(matches!(g.native_field_interaction_plan(label),FieldPlan::Legacy(_)));
    press(&mut g,GbButton::A);
    assert_ne!(g.script_run.as_ref().map(|r|r.engine),Some(ScriptEngine::Native),"the existing high-level question or Legacy script keeps this unmigrated entry");
    assert_eq!(g.script_run.as_ref().map(|r|r.engine),Some(ScriptEngine::Legacy),"real physical A selects the existing compiled tutor owner");
    assert_eq!(g.script_run.as_ref().map(|r|r.label.as_str()),Some(label));
    // Original move_tutors.inc:105-109 starts with lock. Its real freeze task
    // must finish before the existing compiled owner may reach the question.
    // The compiled script now shares FieldMessageBox/Task80; it must not
    // create a second Dialogue or execute this closure in the Native VM.
    wait(&mut g,"compiled tutor question pages",|g| {
        g.native_field_tasks.pool.slots.iter().any(|t|t.active
            &&t.function==crate::field_tasks::Function::FieldYesNo&&t.data[2]>=5)
    });
    assert_eq!(raw(&g),expected("Text_MegaPunchTeach"));
    assert!(g.dialogue.is_none());assert_eq!(g.native_script.primary.native,None);
    assert_eq!(g.native_field_message.debug()["script_owner"],"Legacy");
    assert_eq!(g.native_field_message.debug()["registrations"],1);
    press(&mut g,GbButton::B);idle(&mut g);
    wait(&mut g,"original tutor decline branch",|g|raw(g)==expected("Text_MegaPunchDeclined"));
    assert!(!g.has_flag("FLAG_TUTOR_MEGA_PUNCH"));
    for _ in 0..2400 {
        if g.script_run.is_none()&&!g.script_lock{break;}
        let p=g.native_field_message.debug();
        let page=p["printer"]["active"]==true&&matches!(p["printer"]["state"].as_str(),Some("Wait"|"Clear"|"ScrollStart"));
        let button=g.script_run.as_ref().is_some_and(|r|r.wait==ScriptWait::Button);
        if page||button{press(&mut g,GbButton::A);idle(&mut g);}else{idle(&mut g);}
    }
    assert!(g.script_run.is_none()&&!g.script_lock,"decline returns physical field control");
    assert_eq!(g.native_field_message.debug()["registrations"],2);
    assert_eq!(g.legacy_field_text.fault,None);

}
#[test]
fn explicitly_native_runtime_failure_never_retries_legacy_dialogue_or_marks_completion() {
    let mut g=script_fixture("MissingOriginalFieldText",false);
    // Deliberately unresolved native source, fixed before first update.
    // Keypad F8 now has a renderer; a missing text source remains an actual
    // runtime failure when this test bypasses automatic admission.
    assert!(g.start_native_script("NativeAdmissionFixture",None));
    for _ in 0..240 {if g.native_script.error.is_some(){break;}idle(&mut g);}
    assert!(g.native_script.error.is_some());assert!(g.script_run.is_none());
    assert!(g.dialogue.is_none());assert!(g.pending_choice.is_none());
    assert_eq!(g.native_field_message.debug()["registrations"],0,"unresolved source must fail before installing a printer");
}
