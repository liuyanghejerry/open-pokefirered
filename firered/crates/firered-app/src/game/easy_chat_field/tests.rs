use super::*;
use crate::field_tasks::Function;

#[test]
fn easy_chat_missing_live_editor_task_cannot_initialize_or_accept_input() {
    for editing in [false, true] {
        let mut g = FireRedGame::easy_chat_opening_fixture(0);
        if editing {
            g.update(&dotzuki_renderer::input::InputState::new());
            g.update(&dotzuki_renderer::input::InputState::new());
            assert!(g.profile_chat.as_ref().unwrap().ready_for_input());
        }
        let id = g.profile_chat.as_ref().unwrap().task;
        // Declared resource-loss fault, independent of ordinary save playbacks.
        g.native_field_tasks.pool.destroy(id);
        let before = g.profile_chat.as_ref().unwrap().screen.debug_snapshot()["owner"].clone();
        let pc = g.script_run.as_ref().unwrap().frames.clone();
        let mut b = dotzuki_renderer::input::InputState::new();
        b.press(dotzuki_renderer::input::GbButton::B);
        for _ in 0..40 { g.update(&b); }
        assert_eq!(g.profile_chat.as_ref().unwrap().screen.debug_snapshot()["owner"], before);
        assert_eq!(g.script_run.as_ref().unwrap().frames, pc);
        assert!(g.profile_chat.as_ref().unwrap().screen.debug_snapshot()["yes_no"].is_null());
    }
}

#[test]
fn easy_chat_field_return_matches_original_loader_weather_task_and_palette_callbacks() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!(
        "../../../../../assets/easy_chat_field_native.json")).unwrap();
    let rows=fixture["rows"].as_array().unwrap();assert_eq!(rows.len(),30);
    let mut g=FireRedGame::new("PewterCity_PokemonCenter_1F").unwrap();
    g.script_lock=false;g.native_script_stop();
    let music=g.sfx.current_bgm();
    let mut returning=FieldReturn::continue_script_without_music(ScriptEngine::Native);
    let mut task_id=None;
    for (index,row) in rows.iter().enumerate() {
        let r:Vec<u64>=row.as_array().unwrap().iter().map(|v|v.as_u64().unwrap()).collect();
        // Row0 is CB2_ReturnToField's dispatch-only callback. The following
        // rows run the actual loader, RunTasks gate, palette and VBlank.
        let done=if index==0 {false}else {
            returning.vblank(&mut g);returning.step(&mut g)
        };
        assert_eq!(u64::from(returning.state),r[1],"loader {row}");
        assert_eq!(u64::from(returning.fade.as_ref().is_some_and(|f|f.active())),r[2],"palette {row}");
        assert_eq!(u64::from(returning.weather_fading_in),r[3],"weather {row}");
        assert_eq!(done,r[5]!=0,"ContinueScript {row}");
        assert_eq!(g.script_lock,r[6]!=0,"lock {row}");
        assert_eq!(g.sfx.current_bgm(),music,"ContinueScript must not restart map music");
        assert_eq!(r[7],0);
        assert_eq!(returning.continue_script_task_id().is_some(),r[4]!=255);
        if let Some(id)=returning.continue_script_task_id() {
            assert_eq!(*task_id.get_or_insert(id),id);
            let task=&g.native_field_tasks.pool.slots[usize::from(id)];
            assert!(task.active&&task.function==Function::ContinueScript);assert_eq!(task.priority,10);
        }
        // Weather still has the existing FieldReturn owner, so this asserts
        // the real continuation task's lifetime/priority, not global slot IDs.
        let cpu=returning.fade.as_ref().map_or((16,16),|f|(f.bg_coeff(),f.obj_coeff()));
        let color=|coefficient|u64::from(crate::fade::blend5(255,0,coefficient)>>3);
        assert_eq!([color(cpu.0),color(cpu.1),color(returning.visible.0),color(returning.visible.1)],
            [r[8],r[9],r[10],r[11]],"CPU/VBlank {row}");
    }
    assert!(g.native_script.status==super::super::native_script_game::Status::Running);
}

#[test]
fn easy_chat_missing_return_task_cannot_infer_success_from_resource_absence() {
    let mut g=FireRedGame::new("PewterCity_PokemonCenter_1F").unwrap();
    g.native_script_stop();
    let mut returning=FieldReturn::continue_script_without_music(ScriptEngine::Native);
    for _ in 0..5 {assert!(!returning.step(&mut g));}
    let id=returning.continue_script_task_id().unwrap();
    // Explicit resource-loss fault at a declared return boundary.
    g.native_field_tasks.pool.destroy(id);
    for _ in 0..90 {returning.vblank(&mut g);assert!(!returning.step(&mut g));}
    assert!(g.native_script.status==super::super::native_script_game::Status::Waiting);
}
