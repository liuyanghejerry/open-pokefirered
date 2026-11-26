use super::*;

fn idle() -> InputState { InputState::new() }
fn press(buttons: &[GbButton]) -> InputState {
    let mut input = InputState::new();
    for &button in buttons { input.press(button); }
    input
}
fn owner(start_types: [u8; 4]) -> QuestLogPlayback {
    let mut p = QuestLogPlayback::new(start_types).unwrap();
    p.take_effects();
    p.install_scene_commands(&[Command::Action {
        header: 2, duration: 0xffff, data: [0, 0, 0, 1],
    }]).unwrap();
    p.scene_started();
    p
}
fn fixed_text(_: &Command, _: u8) -> Result<Vec<u8>, String> { Ok(vec![0xbb, 0xff]) }
fn cb(p: &mut QuestLogPlayback) {
    p.actions_before_field_input(&idle(), false);
    p.run_quest_log_callback(false, &mut fixed_text);
    p.clear_field_input();
}
fn install_event(p: &mut QuestLogPlayback, header: u16, action_index: u16) {
    p.install_scene_commands(&[
        Command::Action { header: 2, duration: 0xffff, data: [0, 0, 0, 1] },
        Command::Event { header, action_index, payloads: vec![vec![]] },
    ]).unwrap();
}

#[test]
fn no_scene_bypasses_and_raw_holes_are_not_compacted() {
    assert!(QuestLogPlayback::new([0; 4]).is_none());
    let mut p = owner([1, 0, 2, 0]);
    assert_eq!(p.num_scenes, 2);
    p.draw_header_if_playback();
    assert_eq!(p.take_effects(), vec![Effect::Graphics(GraphicsEvent::Header { scene_num: 2 })]);
    p.actions.as_mut().unwrap().stop();
    p.run_quest_log_callback(false, &mut fixed_text);
    assert_eq!(p.callback, Callback::AdvancePlayhead);
    assert_eq!(p.phase(), Phase::Scene);
    assert!(p.take_effects().contains(&Effect::FadeToBlack { delay: 0 }));
    p.run_quest_log_callback(true, &mut fixed_text);
    assert_eq!(p.current_scene, 0);
    p.run_quest_log_callback(false, &mut fixed_text);
    assert_eq!(p.current_scene, 1);
    assert_eq!(p.phase(), Phase::LoadingSavedField);
    assert!(p.take_effects().contains(&Effect::LoadSavedField));
}

#[test]
fn native_byte_timer_thresholds_and_scan_bound_are_exact() {
    for (n, want) in [(0,95),(19,95),(20,127),(35,127),(36,191),(45,191),(46,255),(1024,255)] {
        let mut bytes=vec![0xbb;n];bytes.push(0xff);
        assert_eq!(text_display_duration(&bytes), want, "native length {n}");
    }
    let mut bytes=vec![0xfe;2000];bytes.extend([0xbb;60]);
    assert_eq!(text_display_duration(&bytes),95,"only first1024 bytes scanned, all newline");
    let mut bytes=vec![0xbb;19];bytes.extend([0xfe,0xfc,0x01,0xff]);
    assert_eq!(text_display_duration(&bytes),127,"control opcode/parameter count, newline does not");
    assert_eq!(text_display_duration(&[0xff,0xbb,0xbb]),95,"EOS ends scan");
}

#[test]
fn event_due_gate_pauses_actions_then_exactly_fifteen_overlap_callbacks() {
    let mut p=owner([1,0,0,0]);install_event(&mut p,11,1);
    cb(&mut p);assert_eq!(p.control.state,0);assert!(p.take_effects().is_empty());
    install_event(&mut p,11,0);
    cb(&mut p);
    assert_eq!(p.control.timer,95);assert_eq!(p.action_state(),PlaybackState::ActionEnd);
    assert_eq!(p.control.cursor,1);
    assert_eq!(p.take_effects(),vec![Effect::Graphics(GraphicsEvent::Description {native_bytes:vec![0xbb,0xff]})]);
    for remaining in (1..95).rev() {
        cb(&mut p);assert_eq!(p.control.timer,remaining);assert_eq!(p.action_state(),PlaybackState::ActionEnd);
    }
    cb(&mut p);
    assert_eq!(p.control.timer,0);assert_eq!(p.control.overlap_timer,1);
    assert!(p.control.playing_event);assert_eq!(p.action_state(),PlaybackState::Running);
    for n in 2..=15 {cb(&mut p);assert_eq!(p.control.overlap_timer,n);assert!(p.take_effects().is_empty());}
    cb(&mut p);
    assert!(!p.control.playing_event);assert_eq!(p.control.overlap_timer,0);
    assert_eq!(p.take_effects(),vec![Effect::Graphics(GraphicsEvent::CloseDescription)]);
}

#[test]
fn champion_repeat_keeps_pointer_until_all_three_descriptions() {
    let mut p=owner([1,0,0,0]);install_event(&mut p,33|(2<<12),0);
    let mut observed=vec![];
    let mut source=|_:&Command,i:u8| {observed.push(i);Ok(vec![0xbb,0xff])};
    p.run_quest_log_callback(false,&mut source);
    assert_eq!(p.repeat.counter,1);assert_eq!(p.control.cursor,0);
    for _ in 0..95 {p.run_quest_log_callback(false,&mut source);}
    assert_eq!(p.repeat.counter,2);assert_eq!(p.control.cursor,0);
    for _ in 0..95 {p.run_quest_log_callback(false,&mut source);}
    assert_eq!(p.repeat,RepeatTracker::default());assert_eq!(p.control.cursor,1);
    assert_eq!(observed,vec![0,1,2]);
}

#[test]
fn physical_a_wins_b_advances_one_scene_and_stops_only_once() {
    let mut p=owner([2,1,1,0]);
    p.actions_before_field_input(&press(&[GbButton::A,GbButton::B]),false);
    assert_eq!(p.action_state(),PlaybackState::Stopped);assert_eq!(p.control.end_mode,EndMode::Scene);
    assert_eq!(p.take_effects(),vec![Effect::FadeToBlack{delay:-3}]);
    p.actions_before_field_input(&press(&[GbButton::B]),false);
    assert!(p.take_effects().is_empty());
    p.run_quest_log_callback(true,&mut fixed_text);assert_eq!(p.current_scene,0);
    p.run_quest_log_callback(false,&mut fixed_text);
    assert_eq!(p.current_scene,1);assert_eq!(p.num_scenes,2);assert_eq!(p.phase(),Phase::LoadingScene);
    assert_eq!(p.take_effects(),vec![Effect::LockFieldControls,Effect::LoadScene{index:1,start_type:1}]);
    // Loading replaces CB2. Neither another field tick nor final task is run.
    p.run_tasks(&idle(),false,false);p.actions_before_field_input(&idle(),false);
    assert!(p.take_effects().is_empty());
}

#[test]
fn b_skip_reads_remaining_contiguous_scene_headers_before_real_save_reload() {
    let mut p=owner([1,2,1,0]);
    p.actions_before_field_input(&press(&[GbButton::B]),false);p.take_effects();
    p.run_quest_log_callback(true,&mut fixed_text);assert!(p.take_effects().is_empty());
    p.run_quest_log_callback(false,&mut fixed_text);
    assert_eq!(p.current_scene,3);assert_eq!(p.num_scenes,3);assert_eq!(p.quest_state(),3);
    assert_eq!(p.take_effects(),vec![Effect::LockFieldControls,
        Effect::ReadSkippedScene{index:0},Effect::ReadSkippedScene{index:1},Effect::ReadSkippedScene{index:2},Effect::LoadSavedField]);
    p.set_saved_location_text(vec![0xcc,0xff]);p.saved_field_started();p.take_effects();
    p.run_tasks(&idle(),false,false);p.take_effects();
    p.run_tasks(&idle(),false,true);
    assert!(!p.take_effects().iter().any(|e|matches!(e,Effect::Graphics(GraphicsEvent::Description{..}))));
    p.run_tasks(&idle(),false,true);
    assert_eq!(p.quest_state(),0);assert_eq!(p.final_task,Some(FinalTask::End{state:0,timer:0}));
}

#[test]
fn final_tasks_preserve_field_unlock_fade_127wait_16rows_and_32hold_boundaries() {
    let mut p=owner([1,0,0,0]);p.control.end_mode=EndMode::Scene;p.start_final_scene();p.take_effects();
    p.set_saved_location_text(vec![0xbb,0xff]);p.saved_field_started();
    assert_eq!(p.take_effects(),vec![Effect::Graphics(GraphicsEvent::Header{scene_num:0})]);
    p.run_tasks(&idle(),false,true);
    assert_eq!(p.final_task,Some(FinalTask::WaitFieldUnlock));
    p.run_tasks(&idle(),true,false);
    assert_eq!(p.final_task,Some(FinalTask::SavedGame));
    assert_eq!(p.take_effects(),vec![Effect::FreezeObjects,Effect::StopPlayerAndEnforceLookDirection,Effect::LockFieldControls]);
    p.run_tasks(&idle(),true,true);assert!(p.take_effects().is_empty());
    p.run_tasks(&idle(),false,true);
    assert_eq!(p.final_task,Some(FinalTask::WaitAtEnd{timer:0}));
    assert_eq!(p.take_effects(),vec![Effect::Graphics(GraphicsEvent::Description{native_bytes:vec![0xbb,0xff]}),Effect::FreezeObjects,Effect::LockFieldControls]);
    for timer in 1..=127 {p.run_tasks(&idle(),false,true);assert_eq!(p.final_task,Some(FinalTask::WaitAtEnd{timer}));}
    assert_eq!(p.quest_state(),3);
    p.run_tasks(&idle(),false,true);assert_eq!(p.quest_state(),0);assert_eq!(p.final_task,Some(FinalTask::End{state:0,timer:0}));p.take_effects();
    p.run_tasks(&idle(),false,true);
    assert_eq!(p.take_effects(),vec![Effect::SetMapMusicChangesDisabled(false),Effect::RestoreMapMusic,Effect::SlightlyDarkenSomePals,Effect::Graphics(GraphicsEvent::FillTopBar)]);
    for row in 0..16 {
        p.run_tasks(&idle(),false,true);
        assert_eq!(p.take_effects(),vec![Effect::RestorePaletteTint{tone:15-row},Effect::Graphics(GraphicsEvent::RestoreRow{row})]);
    }
    p.run_tasks(&idle(),false,true);
    assert_eq!(p.take_effects(),vec![Effect::Graphics(GraphicsEvent::RemoveWindows)]);
    for timer in 1..=32 {p.run_tasks(&idle(),false,true);assert_eq!(p.final_task,Some(FinalTask::End{state:2,timer}));assert!(p.take_effects().is_empty());}
    p.run_tasks(&idle(),false,true);assert_eq!(p.final_task,Some(FinalTask::End{state:3,timer:32}));assert!(!p.is_done());
    p.run_tasks(&idle(),false,true);assert!(p.is_done());
    assert_eq!(p.take_effects(),vec![Effect::RestoreUnfadedPaletteBackup,Effect::ClearPlayerHeldMovementAndUnfreezeObjects,
        Effect::UnlockFieldControls,Effect::SetAutoScroll(false),Effect::SetTintMode(0),Effect::SetWildEncountersDisabled(false),Effect::SetHelpEnabled(true)]);
}

#[test]
fn avoided_display_has_priority80_127task_calls_and_one_cleanup_after_fade() {
    let mut p=owner([1,0,0,0]);p.actions.as_mut().unwrap().stop();
    assert!(p.avoid_display(true));assert_eq!(p.action_state(),PlaybackState::ActionEnd);
    for n in 1..127 {p.run_task_priority(80,&idle(),false,false);assert_eq!(p.avoid_tasks[0].timer,n);assert!(p.take_effects().is_empty());}
    p.run_task_priority(80,&idle(),false,false);
    assert_eq!(p.take_effects(),vec![Effect::BeginNormalFadeToBlack]);
    assert_eq!(p.control.end_mode,EndMode::Scene);assert_eq!(p.avoid_tasks[0].state,1);
    p.run_task_priority(80,&idle(),true,false);assert!(!p.avoid_tasks.is_empty());
    p.run_task_priority(80,&idle(),false,false);
    assert!(p.avoid_tasks.is_empty());assert_eq!(p.action_state(),PlaybackState::Stopped);
    assert_eq!(p.take_effects(),vec![Effect::DestroyAbortedDisplay]);
    p.run_quest_log_callback(false,&mut fixed_text);assert_eq!(p.phase(),Phase::LoadingSavedField);
}

#[test]
fn field_input_is_clearable_and_unknown_action_is_rejected_without_bank_rewrite() {
    let mut p=owner([1,0,0,0]);
    p.install_scene_commands(&[Command::Action {header:0,duration:0,data:[0xf3,0,4,0]}]).unwrap();
    p.actions_before_field_input(&idle(),false);
    assert_eq!(p.field_input(),[0xf3,0,4,0]);p.clear_field_input();assert_eq!(p.field_input(),[0;4]);
    let old=p.actions.as_ref().unwrap().cursor();
    let err=p.install_scene_commands(&[Command::Action {header:2,duration:0,data:[64,0,0,1]}]);
    assert_eq!(err,Err(ActionError::InvalidLocalId(64)));
    assert_eq!(p.actions.as_ref().unwrap().cursor(),old);
    assert_eq!(p.start_types,[1,0,0,0]);
    assert!(p.take_effects().is_empty());
}

#[test]
fn malformed_event_never_fabricates_a_description_or_writes_save() {
    let mut p=owner([1,0,0,0]);install_event(&mut p,11,0);
    let mut bad=|_:&Command,_:u8|->Result<Vec<u8>,String>{Err("invalid payload".into())};
    p.run_quest_log_callback(false,&mut bad);
    assert_eq!(p.callback,Callback::AdvancePlayhead);assert_eq!(p.action_state(),PlaybackState::Stopped);
    assert!(matches!(&p.take_effects()[..],[Effect::UnreadableEvent{..},Effect::LockFieldControls,Effect::FadeToBlack{delay:0}]));
}

#[test]
fn first_event_departure_read_side_effect_survives_action_only_skipped_scene() {
    use crate::quest_log::{EventAdmission,EventContext,EventPolicy,EventRequest};
    let context=EventContext {map:"PalletTown",playback:false,actions_stopped:true,
        game_clear:false,can_link_with_rs:false,link_active:false,union_room:false,wild_record_present:false};
    let event=EventRequest {id:35,departure_location:7,..Default::default()};
    let departure=Command::Event {header:35,action_index:0,payloads:vec![vec![88,7]]};
    let mut policy=EventPolicy::default();
    policy.update_last_departed_from_commands(&[departure.clone()]);
    assert_eq!(policy.admit(context,event),EventAdmission::Ignore);
    policy.update_last_departed_from_commands(&[Command::Action {header:39,duration:0,data:[0;4]}]);
    assert_eq!(policy.admit(context,event),EventAdmission::Ignore,"no event does not call native update leaf");
    policy.update_last_departed_from_commands(&[Command::Event {header:11,action_index:0,payloads:vec![vec![]]},departure]);
    assert_eq!(policy.admit(context,event),EventAdmission::Start {start_type:2},"only first normal event contributes");
}

#[test]
fn complete_original_c_playback_calls_match_all_native_trace_columns() {
    // Complete original control/action/task functions. World loads, formatter
    // output, palette-active and field lock are explicit independent services.
    // Rows are API events, not claimed ARM/video frames. No hidden tick/clear.
    let cases:serde_json::Value=serde_json::from_str(include_str!("../../../../../assets/recreation-quest-log-playback/oracle/controller-host-002/cases.json")).unwrap();
    let mut rows=include_str!("../../../../../assets/recreation-quest-log-playback/oracle/controller-host-002/trace-a.csv").lines();
    let columns:Vec<_>=rows.next().unwrap().split(',').collect();
    assert_eq!(columns.len(),40);
    let mut current=usize::MAX;
    let mut p:Option<QuestLogPlayback>=None;
    let mut commands=vec![];
    let mut texts:Vec<Vec<u8>>=vec![];
    let mut help=1u32;let mut wild=0u32;let mut saved_loads=0u32;let mut cleanups=0u32;let mut popups=0u32;
    let mut checked=0;
    for row in rows {
        let want:Vec<u32>=row.split(',').map(|v|v.parse().unwrap()).collect();
        let case=want[0] as usize;let op=want[2];
        if current!=case {
            current=case;
            let c=&cases["cases"][case];
            let starts=std::array::from_fn(|i|c["start_types"][i].as_u64().unwrap() as u8);
            p=QuestLogPlayback::new(starts);
            commands=c["commands"].as_array().unwrap().iter().map(|v| {
                let header=v["header"].as_u64().unwrap() as u16;
                if v["kind"]=="action" {Command::Action {header,duration:v["duration"].as_u64().unwrap() as u16,
                    data:std::array::from_fn(|i|v["data"][i].as_u64().unwrap() as u8)}}
                else {Command::Event {header,action_index:v["action_index"].as_u64().unwrap() as u16,
                    payloads:v["payloads"].as_array().unwrap().iter().map(|p|p.as_array().unwrap().iter().map(|b|b.as_u64().unwrap() as u8).collect()).collect()}}
            }).collect();
            texts=c["controlled_texts"].as_array().unwrap().iter().map(|t|t.as_array().unwrap().iter().map(|b|b.as_u64().unwrap() as u8).collect()).collect();
            if let Some(p)=&mut p {p.set_saved_location_text(texts[7].clone());}
            help=1;wild=0;saved_loads=0;cleanups=0;popups=0;
        }
        let keys=press(&[GbButton::A,GbButton::B].into_iter().enumerate()
            .filter_map(|(i,b)|((want[3]&(1<<i))!=0).then_some(b)).collect::<Vec<_>>());
        let fade=want[4]!=0;let lock=want[5]!=0;
        if let Some(p)=&mut p {
            match op {
                0=>{},
                1=>p.install_scene_commands(&commands).unwrap(),
                2=>p.scene_started(),
                3=>p.draw_header_if_playback(),
                4=>p.actions_before_field_input(&keys,lock),
                5=>{
                    let mut formatter=|c:&Command,i:u8| {
                        let Command::Event {payloads,..}=c else {unreachable!()};
                        let index=u16::from_le_bytes(payloads[usize::from(i)][..2].try_into().unwrap()) as usize%7;
                        Ok(texts[index].clone())
                    };
                    p.run_quest_log_callback(fade,&mut formatter);
                }
                6=>p.run_tasks(&keys,fade,lock),
                7=>p.saved_field_started(),
                8=>{assert!(p.avoid_display(want[6]!=0));},
                9=>p.on_disabled_map_change(fade),
                10=>p.commit_bottom_window(),
                _=>panic!("unknown original API event {op}"),
            }
        }
        let mut actual=want[..7].to_vec();
        let mut mask=0u32;let mut restore_row=u32::MAX;let mut lock_out=u32::from(lock);let mut fade_delay=99u32;
        if let Some(p)=&mut p {
            for effect in p.take_effects() {
                match effect {
                    Effect::SetHelpEnabled(v)=>help=u32::from(v),
                    Effect::SetWildEncountersDisabled(v)=>wild=u32::from(v),
                    Effect::LoadSavedField=>saved_loads+=1,
                    Effect::LockFieldControls=>lock_out=1,
                    Effect::UnlockFieldControls=>lock_out=0,
                    Effect::DestroyAbortedDisplay=>cleanups+=1,
                    Effect::ShowMapNamePopup=>popups+=1,
                    Effect::FadeToBlack{delay}=>fade_delay=delay as i32 as u32,
                    Effect::BeginNormalFadeToBlack=>fade_delay=0,
                    Effect::Graphics(g)=>match g {
                        GraphicsEvent::Header{..}=>mask|=1,
                        GraphicsEvent::Description{..}=>mask|=2,
                        GraphicsEvent::CloseDescription=>mask|=4,
                        GraphicsEvent::FillTopBar=>mask|=8,
                        GraphicsEvent::RestoreRow{row}=>{mask|=16;restore_row=u32::from(row);},
                        GraphicsEvent::RemoveWindows=>mask|=32,
                        GraphicsEvent::CommitBottomBar=>mask|=64,
                    },
                    Effect::UnreadableEvent{reason,..}=>panic!("unexpected format error {reason}"),
                    _=>{},
                }
            }
            let (kind,state,timer)=match p.final_task {
                None=>(0,0,0),Some(FinalTask::WaitFieldUnlock)=>(1,0,0),Some(FinalTask::SavedGame)=>(2,0,0),
                Some(FinalTask::WaitAtEnd{timer})=>(3,u32::from(timer),0),
                Some(FinalTask::End{state,timer})=>(4,u32::from(state),u32::from(timer)),
            };
            actual.extend([u32::from(p.current_scene),u32::from(p.num_scenes),u32::from(p.quest_state),
                match p.callback {Callback::None=>0,Callback::Playing=>1,Callback::AdvancePlayhead=>2,Callback::WaitFadeAndCancel=>3},
                u32::from(p.control.state),u32::from(p.control.playing_event),p.control.end_mode as u32,
                u32::from(p.control.cursor),u32::from(p.control.timer),u32::from(p.control.overlap_timer),
                u32::from(p.repeat.id),u32::from(p.repeat.num_repeats),u32::from(p.repeat.counter),
                u32::from(p.action_state().native_code()),u32::from(p.action_cursor()),
                u32::from(p.actions.as_ref().map_or(0,ActionPlayer::delay)),u32::from_le_bytes(p.field_input()),
                kind,state,timer,p.avoid_tasks.len() as u32,
                p.avoid_tasks.first().map_or(0,|t|u32::from(t.timer)),p.avoid_tasks.first().map_or(0,|t|u32::from(t.state)),
                mask,restore_row,lock_out,saved_loads,help,wild,cleanups,popups,fade_delay,u32::from(p.trainer_sight_disabled())]);
        } else {
            actual.extend([0u32;23]);
            actual.extend([mask,restore_row,lock_out,saved_loads,help,wild,cleanups,popups,fade_delay,0]);
        }
        assert_eq!(actual.len(),want.len());
        for i in 7..want.len() {
            assert_eq!(actual[i],want[i],"original C case{case} step{} op{op} column{}",want[1],columns[i]);
        }
        checked+=1;
    }
    assert_eq!(checked,18319);
}
