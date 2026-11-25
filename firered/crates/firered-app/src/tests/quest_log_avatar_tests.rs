use super::*;

fn input() -> AvatarInputs {AvatarInputs {playback_state:1,avatar_flags:0x21,facing_direction:3,movement_direction:2,vs_effect_active:true}}

#[test]
fn all_nine_graphics_dispatches_use_native_states_and_ordered_leaf_effects() {
    for state in 0..=9 {
        let mut q=QuestLogAvatar::new();q.transition(state,input());
        let expected=match state {
            0=>vec![Effect::SetGraphicsByState(0),Effect::TurnToMovementDirection,Effect::SetAvatarStateMask(1)],
            1=>vec![Effect::SetGraphicsByState(1),Effect::TurnToMovementDirection,Effect::SetAvatarStateMask(2),Effect::BikeClearState],
            2=>vec![Effect::LockFieldControls,Effect::SetPreventStep(true)],
            3=>vec![Effect::SetGraphicsByState(2),Effect::TurnToMovementDirection,Effect::SetAvatarStateMask(8),Effect::StartSurfBlob,Effect::BobPlayerAndMon],
            4..=7=>vec![Effect::CreateStopSurfingNoMusic {direction:state-3}],
            8=>vec![Effect::StartVsSeekerFieldEffect],
            _=>vec![],
        };
        assert_eq!(q.take_effects(),expected,"source dispatch{state}");
    }
    let mut q=QuestLogAvatar::new();q.transition(3,AvatarInputs {avatar_flags:8,..input()});
    assert!(q.take_effects().is_empty(),"already surfing does not duplicate blob/turn/state");
}

#[test]
fn fishing_only_playback_running_or_action_end_creates_task_and_other_states_are_immediate() {
    for playback_state in 0..5 {
        let mut q=QuestLogAvatar::new();q.transition(2,AvatarInputs {playback_state,..input()});
        assert_eq!(q.has_tasks(),matches!(playback_state,1|3));
        if matches!(playback_state,1|3) {
            assert_eq!(q.take_effects(),vec![Effect::LockFieldControls,Effect::SetPreventStep(true)]);
        } else {
            assert_eq!(q.take_effects(),vec![Effect::SetGraphicsByState(4),Effect::StartSpriteAnimation(2)]);
        }
    }
}

#[test]
fn fishing_task_keeps_sixty_plus_one_alignment_calls_and_checks_post_alignment_end() {
    for surfing in [false,true] {
        let mut q=QuestLogAvatar::new();let input=AvatarInputs {avatar_flags:if surfing {0x28}else{0x21},..input()};
        q.transition(2,input);q.take_effects();
        let mut aligns=0;let mut not_ended=||{aligns+=1;false};
        q.run_task_priority(0,input,&mut not_ended);assert!(q.take_effects().is_empty());
        q.run_task_priority(255,input,&mut not_ended);
        assert_eq!(q.take_effects(),vec![Effect::ClearHeldMovement,Effect::EnableAnimation,Effect::SetGraphicsByState(4),Effect::StartSpriteAnimation(2)]);
        for timer in 1..=60 {q.run_task_priority(255,input,&mut not_ended);assert_eq!((q.fishing[0].state,q.fishing[0].timer),(1,timer));}
        q.run_task_priority(255,input,&mut not_ended);assert_eq!(q.fishing[0].state,2);
        q.run_task_priority(255,input,&mut not_ended);assert_eq!(q.fishing[0].state,3);
        assert_eq!(q.take_effects(),vec![Effect::StartSpriteAnimation(6)]);
        q.run_task_priority(255,input,&mut not_ended);assert!(q.has_tasks());assert!(q.take_effects().is_empty());
        assert_eq!(aligns,62);
        let mut ended_after_alignment=||true;
        q.run_task_priority(255,input,&mut ended_after_alignment);
        assert!(!q.has_tasks());
        assert_eq!(q.take_effects(),vec![Effect::SetGraphicsByState(if surfing {2}else{0}),Effect::TurnToMovementDirection,Effect::ResetSpriteOffsets,Effect::UnlockFieldControls]);
        // The source does not clear preventStep or change the avatar mask here.
    }
}

#[test]
fn vs_seeker_waits_at_priority_zero_for_real_field_effect_completion() {
    let mut q=QuestLogAvatar::new();q.transition(8,input());q.take_effects();
    let mut no_align=||panic!("VS Seeker must not call fishing alignment");
    for _ in 0..128 {q.run_task_priority(0,input(),&mut no_align);assert!(q.has_tasks());assert!(q.take_effects().is_empty());}
    q.run_task_priority(255,AvatarInputs {vs_effect_active:false,..input()},&mut no_align);
    assert!(q.has_tasks(),"priority255 cannot run priority0 task");
    q.run_task_priority(0,AvatarInputs {vs_effect_active:false,..input()},&mut no_align);
    assert!(!q.has_tasks());assert_eq!(q.take_effects(),vec![Effect::UnfreezeObjects,Effect::UnlockFieldControls]);
}

#[test]
fn original_fishing_direction_tables_include_diagonal_aliases() {
    for (d,n) in [0,0,1,2,3,0,0,1,1].into_iter().enumerate() {
        assert_eq!(fishing_animation(d as u8,false),n);
        assert_eq!(fishing_animation(d as u8,true),n+4);
    }
    assert_eq!(fishing_animation(255,false),0,"explicit corrupt-direction safety");
}

#[test]
fn all_original_c_avatar_transition_task_rows_match_ordered_services_and_state() {
    // Complete original quest_log_player.c plus original task.c. These are
    // controlled graphics/field/Align services, not world pixels or task-slot
    // capacity claims. In particular, the source Align return is post-call.
    #[derive(Default)]
    struct World {
        gender:u8,playback:u8,flags:u8,facing:u8,direction:u8,
        prevent:u8,enable:u8,locked:u8,offsets:[i32;2],anim:u8,
        surf_args:[i32;3],blob:u8,vs_active:bool,events:Vec<serde_json::Value>,
    }
    impl World {
        fn input(&self)->AvatarInputs {AvatarInputs {playback_state:self.playback,avatar_flags:self.flags,
            facing_direction:self.facing,movement_direction:self.direction,vs_effect_active:self.vs_active}}
        fn event(&mut self,name:&str,a:i32,b:i32) {self.events.push(serde_json::json!([name,a,b]));}
        fn apply(&mut self,q:&mut QuestLogAvatar) {
            for effect in q.take_effects() {
                match effect {
                    Effect::SetGraphicsByState(n)=>self.event("gfx",i32::from(n+16*self.gender),0),
                    Effect::TurnToMovementDirection=>{self.event("turn",i32::from(self.direction),0);self.facing=self.direction;},
                    Effect::SetAvatarStateMask(n)=>{self.event("mask",i32::from(n),0);self.flags=(self.flags&0xe0)|n;},
                    Effect::BikeClearState=>self.event("bike",0,0),
                    Effect::LockFieldControls=>{self.event("lock",0,0);self.locked=1;},
                    Effect::UnlockFieldControls=>{self.event("unlock",0,0);self.locked=0;},
                    Effect::SetPreventStep(v)=>self.prevent=u8::from(v),
                    Effect::ClearHeldMovement=>self.event("clearheld",0,0),
                    Effect::EnableAnimation=>self.enable=1,
                    Effect::StartSpriteAnimation(n)=>{self.event("anim",i32::from(n),0);self.anim=n;},
                    Effect::ResetSpriteOffsets=>self.offsets=[0,0],
                    Effect::StartSurfBlob=>{self.surf_args=[21,37,3];self.event("field",8,0);self.blob=17;},
                    Effect::BobPlayerAndMon=>self.event("bob",i32::from(self.blob),1),
                    Effect::StartVsSeekerFieldEffect=>{self.event("field",65,0);self.vs_active=true;},
                    Effect::UnfreezeObjects=>self.event("unfreeze",0,0),
                    Effect::CreateStopSurfingNoMusic{direction}=>self.event("stopsurf",i32::from(direction),0),
                }
            }
        }
    }
    let cases:Vec<serde_json::Value>=serde_json::from_str(include_str!("../../../../../assets/recreation-quest-log-playback/oracle/avatar-host-002/cases.json")).unwrap();
    assert_eq!(cases.len(),892);
    let mut q=QuestLogAvatar::new();let mut world=World::default();let mut current=usize::MAX;let mut checked=0;
    for line in include_str!("../../../../../assets/recreation-quest-log-playback/oracle/avatar-host-002/trace.jsonl").lines() {
        let row:serde_json::Value=serde_json::from_str(line).unwrap();
        let case=row["case"].as_u64().unwrap() as usize;
        let frame=row["frame"].as_u64().unwrap();
        if current!=case {
            current=case;let c=&cases[case];
            world=World {gender:c["gender"].as_u64().unwrap() as u8,
                playback:c["playback_state"].as_u64().unwrap() as u8,
                flags:c["avatar_flags"].as_u64().unwrap() as u8,
                facing:c["facing_direction"].as_u64().unwrap() as u8,
                direction:c["movement_direction"].as_u64().unwrap() as u8,
                offsets:[7,-8],..Default::default()};
            q=QuestLogAvatar::new();
            q.transition(c["transition"].as_u64().unwrap() as u8,world.input());world.apply(&mut q);
            if c["kind"]=="mixed" {q.transition(8,world.input());world.apply(&mut q);}
        } else {
            world.events.clear();world.vs_active=frame<4;
            // Native FieldEffectActiveListContains is the explicit predicate
            // input. Log its read at each priority0 task before any writes.
            for _ in 0..q.vs_tasks {world.event("effectactive",65,i32::from(world.vs_active));}
            let input=world.input();q.run_task_priority(0,input,&mut ||unreachable!());world.apply(&mut q);
            let input=world.input();
            q.run_task_priority(255,input,&mut ||{
                world.event("align",i32::from(frame>=66),0);world.offsets=[9,-4];frame>=66
            });world.apply(&mut q);
        }
        let actual=serde_json::json!({"case":case,"frame":frame,"events":world.events,
            "fish":q.fishing.iter().map(|t|vec![u32::from(t.state),u32::from(t.timer),0]).collect::<Vec<_>>(),
            "vs_tasks":q.vs_tasks,"flags":world.flags,"prevent_step":world.prevent,"enable_anim":world.enable,
            "locked":world.locked,"offsets":world.offsets,"anim":world.anim,"surf_args":world.surf_args,"blob_id":world.blob});
        assert_eq!(actual,row,"original avatar C case{case} frame{frame}");
        checked+=1;
    }
    assert_eq!(checked,63332);
}
