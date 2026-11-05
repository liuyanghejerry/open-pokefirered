
    #[test]
    fn waitmovement_selects_object_and_zero_keeps_last_failed_request() {
        use firered_data::movement::Instruction;
        let mut g = game_on("PalletTown", 10, 10);
        g.movements.push(MovementTask::new(Some(1), vec![Instruction::Delay(60)]));
        let mut run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy, label: "BirthIsland_Harbor_EventScript_Sailor".into(), owner: None,
            frames: vec![("EventScript_ReleaseEnd".into(), 0)], last_trainer: None, text_pointer: None,
            wait: ScriptWait::None, delay: 0 };
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {cmd: "waitmovement", args: vec!["1"]});
        assert!(matches!(g.step_script(&mut run), ScriptFlow::Wait));
        assert_eq!(run.wait, ScriptWait::Movement {map: "PalletTown".into(), local_id: 1});
        assert!(!g.object_movement_pending("PalletTown", 1), "other NPC's task does not block target 1");
        assert!(g.object_movement_pending("PalletTown", 2));
        assert!(g.object_movement_pending("PalletTown", 258), "native lookup consumes low byte");
        assert!(!g.object_movement_pending("Route1", 2));
        g.script_run = Some(run);
        g.tick_script_run_budget(1);
        assert!(g.script_run.as_ref().is_none_or(|r| r.wait == ScriptWait::None));
        assert_eq!(g.movements.len(), 1);
        g.remove_object("1");
        g.start_movement(Some("1"), "Common_Movement_WalkInPlaceFasterDown");
        assert_eq!(g.last_movement_local_id, 1);
        let mut run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy, label: "BirthIsland_Harbor_EventScript_Sailor".into(), owner: None,
            frames: vec![("EventScript_ReleaseEnd".into(), 0)], last_trainer: None, text_pointer: None,
            wait: ScriptWait::None, delay: 0 };
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {cmd: "waitmovement", args: vec!["0"]});
        assert!(matches!(g.step_script(&mut run), ScriptFlow::Wait));
        assert_eq!(run.wait, ScriptWait::Movement {map: "PalletTown".into(), local_id: 1});
        assert!(!g.object_movement_pending("PalletTown", 1));
        g.start_cutscene(vec![CutsceneStep::Move {who: Some("1".into()),
            label: "Common_Movement_WalkInPlaceFasterDown", wait: true}]);
        g.tick_cutscene();
        assert!(!g.movements[0].waited, "failed scene movement does not wait for an unrelated task");
        g.start_cutscene(vec![CutsceneStep::Wait(None)]);
        g.tick_cutscene();
        assert!(!g.movements[0].waited);
        g.start_cutscene(vec![CutsceneStep::Wait(Some("2".into()))]);
        g.tick_cutscene();
        assert!(g.movements[0].waited, "explicit scene wait selects the active NPC's own task");
    }

    #[test]
    fn script_movement_finished_registrations_survive_and_reuse_their_original_order() {
        use firered_data::movement::Instruction as I;
        let mut g = game_on("TrainerTower_Lobby", 9, 8);
        idle_frames(&mut g, 1);
        g.script_lock_all = true;
        let first = g.scene_object("LOCALID_TOWER_RECEPTIONIST").unwrap();
        let second = g.scene_object("LOCALID_TOWER_NURSE").unwrap();
        let first_slot = g.object_slot_for(ObjectSlotOwner::Npc(first)).unwrap();
        assert!(g.queue_script_movement(MovementTask::new(Some(first), vec![I::StepEnd])));
        idle_frames(&mut g, 1);
        assert_eq!(g.native_movement_channel(first_slot), Some(0));
        assert_eq!(g.native_movement_registered_finished(Some(first_slot)), Some(true));
        assert!(!g.object_movement_pending(g.map.name(), g.npcs[first].local_id_num));
        assert!(g.queue_script_movement(MovementTask::new(Some(second), vec![I::Delay(60), I::StepEnd])));
        let second_slot = g.object_slot_for(ObjectSlotOwner::Npc(second)).unwrap();
        assert_eq!(g.native_movement_channel(second_slot), Some(1));
        assert!(g.queue_script_movement(MovementTask::new(Some(first), vec![I::Delay(60), I::StepEnd])));
        assert_eq!(g.native_movement_channel(first_slot), Some(0));
        assert_eq!(g.native_movement_channel(second_slot), Some(1));
        assert_eq!(g.native_movement_registered_finished(Some(first_slot)), Some(false));
        assert_eq!(g.native_movement_registered_finished(Some(second_slot)), Some(false));
        assert!(!g.queue_script_movement(MovementTask::new(Some(first), vec![I::StepEnd])));
        g.release_script_movements();
        assert_eq!(native_observer_registration_count(&g), 0, "unissued scripts are dropped on driver destruction");
        assert_eq!(g.object_held[first_slot], None);
        assert_eq!(g.object_held[second_slot], None);
        assert!(g.queue_script_movement(MovementTask::new(Some(second), vec![I::StepEnd])));
        assert_eq!(g.native_movement_channel(second_slot), Some(0));
        g.enter_map("PalletTown", 5, 6);
        assert_eq!(native_observer_registration_count(&g), 0);
    }

    #[test]
    fn native_npc_clock_inanimate_keeps_live_program_and_continue_recreates_phase() {
        use firered_data::movement::{Dir,Instruction as I,Speed};
        let mut g = game_on("PalletTown",8,10);
        g.script_lock_all = true;
        let i = g.scene_object("LOCALID_PALLET_SIGN_LADY").unwrap();
        assert!(g.queue_script_movement(MovementTask::new(Some(i),vec![
            I::Walk { dir:Dir::Right,speed:Speed::Normal },I::Inanimate(true),
            I::Slide(Dir::Down),I::Slide(Dir::Down),I::Inanimate(false),I::StepEnd])));
        idle_frames(&mut g,16);
        let landed = g.npcs[i].animation;
        assert_eq!((landed.number,landed.command,landed.delay,landed.paused),(7,1,1,true));
        idle_frames(&mut g,1); // disable_anim: writes ObjectEvent only
        assert!(g.npcs[i].inanimate);
        assert_eq!(g.npcs[i].animation,landed);
        idle_frames(&mut g,1); // SlideDown changes coords/direction, skips SetStep
        assert_eq!(g.npcs[i].facing,Direction::Down);
        assert_eq!((g.npcs[i].animation.number,g.npcs[i].animation.delay,g.npcs[i].animation.paused),(7,0,false));
        idle_frames(&mut g,2); // next slide starts: previous right program resumes its next leg
        assert_eq!((g.npcs[i].animation.number,g.npcs[i].animation.image,g.npcs[i].animation.h_flip),(7,8,true));
        assert_eq!(g.npcs[i].animation_error,None);
        let saved = g.to_save();
        let mut restored = game_on("Route1",12,6);restored.load_save(&saved);
        let j = restored.scene_object("LOCALID_PALLET_SIGN_LADY").unwrap();
        assert!(!restored.npcs[j].inanimate);
        assert!(restored.npcs[j].animation.beginning);
        assert_eq!((restored.npcs[j].animation.command,restored.npcs[j].animation.delay),(0,0));
        assert_ne!(restored.npcs[j].animation,g.npcs[i].animation,"Continue rebuilds sprite phase");
    }

    #[test]
    fn native_npc_clock_face_respects_inanimate_and_freeze_restores_pause() {
        let mut g = game_on("PalletTown",8,10);
        let i = g.scene_object("LOCALID_PALLET_SIGN_LADY").unwrap();
        g.tick_npcs(); // Execute the native initial face/dock before overriding its animation.
        g.npcs[i].inanimate = true;
        g.npcs[i].animation.start(3);
        g.npcs[i].advance_animation(&g.vars);
        let previous = g.npcs[i].animation;
        g.npcs[i].set_facing(Direction::Up);g.npcs[i].face_animation(&g.vars);
        assert_eq!((g.npcs[i].animation.number,g.npcs[i].animation.image),(previous.number,previous.image));
        assert!(g.npcs[i].animation.paused);
        g.npcs[i].animation.paused = false;
        g.freeze_npc(i);
        let frozen = g.npcs[i].animation;
        idle_frames(&mut g,20);
        assert_eq!(g.npcs[i].animation,frozen);
        g.unfreeze_npcs();
        assert!(!g.npcs[i].animation.paused);
        let delay = g.npcs[i].animation.delay;
        idle_frames(&mut g,1);
        assert_eq!(g.npcs[i].animation.delay,delay-1);
    }

    #[test]
    fn native_npc_clock_nurse_waits_for_end_on_the_following_callback() {
        use firered_data::movement::Instruction as I;
        let mut g = game_on("ViridianCity_PokemonCenter_1F",6,5);
        g.script_lock_all = true;
        let nurse = g.npcs.iter().position(|n|n.is_nurse).unwrap();
        assert!(g.queue_script_movement(MovementTask::new(Some(nurse),vec![I::NurseBow,I::StepEnd])));
        let mut images=Vec::new();
        for frame in 1..=50 {
            idle_frames(&mut g,1);
            let n=&g.npcs[nurse];let a=n.animation;
            images.push(a.image);
            assert_eq!(n.animation_error,None);
            if frame<=48 {assert!(!a.ended);}
            if frame==49 {assert!(a.ended && !a.paused);assert_eq!(g.held_state(ObjectSlotOwner::Npc(nurse)),Some(HeldMovement::Running));}
            if frame==50 {assert!(a.ended && a.paused);assert_eq!(g.held_state(ObjectSlotOwner::Npc(nurse)),Some(HeldMovement::Finished));}
        }
        assert_eq!(&images[..8],&[0;8]);assert_eq!(&images[8..40],&[9;32]);assert_eq!(&images[40..],&[0;10]);
    }

    #[test]
    fn native_player_clock_wall_bump_matches_scripted_slow_action_at_every_callback() {
        use firered_data::movement::{Instruction as I,Dir,Speed};
        let mut free=game_on("Route1",10,6);let (x,y)=free.actor.tile();
        let (d,b)= [(Direction::Up,GbButton::Up,(x,y-1)),(Direction::Down,GbButton::Down,(x,y+1)),
            (Direction::Left,GbButton::Left,(x-1,y)),(Direction::Right,GbButton::Right,(x+1,y))].into_iter()
            .find(|(d,_,(nx,ny))|free.map.is_blocked(*nx,*ny)&&!free.facing_warp_tile(*d))
            .map(|(d,b,_)|(d,b)).unwrap();
        let mut scripted=game_on("Route1",10,6);
        free.set_player_facing(d);scripted.set_player_facing(d);
        idle_frames(&mut free,1);idle_frames(&mut scripted,1);
        scripted.script_lock=true;scripted.script_lock_all=true;
        let dir=match d {Direction::Up=>Dir::Up,Direction::Down=>Dir::Down,Direction::Left=>Dir::Left,Direction::Right=>Dir::Right};
        assert!(scripted.queue_script_movement(MovementTask::new(None,vec![I::WalkInPlace{dir,speed:Speed::Slow},I::StepEnd])));
        let mut input=InputState::new();input.press(b);
        for frame in 1..=32 {input.begin_frame();free.update(&input);idle_frames(&mut scripted,1);
            assert_eq!(free.player_animation,scripted.player_animation,"slow held callback {frame}");
            assert_eq!(free.actor.tile(),(x,y));
        }
        // FRAME loading in ContinueAnim uses duration-1; last Slow callback
        // adds one before pausing, retaining delay1 rather than zero.
        assert_eq!((free.player_animation.paused,free.player_animation.delay),(true,1));
    }

    #[test]
    fn native_surf_clock_matches_original_mount_and_dismount_callbacks() {
        let rows:Vec<Vec<i32>>=include_str!("../../../../../docs/regression-surf-animation-rom/trace.csv")
            .lines().skip(1).map(|row|row.split(',').map(|v|v.parse().unwrap()).collect()).collect();
        for case in 0..8 {
            let dir=[Direction::Down,Direction::Up,Direction::Left,Direction::Right][case%4];
            let (dx,dy)=[(0,1),(0,-1),(-1,0),(1,0)][case%4];
            let (map,home)=if case<4 {("Route19",(15,16))} else {("PalletTown",(8,10))};
            let mut g=game_on(map,home.0,home.1);g.set_player_facing(dir);
            let origin=(g.actor.px(),g.actor.py());let dest=(home.0+dx,home.1+dy);
            if case<4 {
                g.surfing=true;g.player_riding=false;
                g.surf_effect=Some(SurfFieldEffect {step:3,hold:0,wait:0,toss:0,mon:0,dest,jump:0,fade:0});
            } else {
                g.surfing=false;g.player_riding=true;g.surf_blob=Some(SurfBlob {tile:home,t:0});
                g.start_player_surf_jump_animation(dir);
                g.stop_surf=Some(StopSurf {left:32,dir,dest});
            }
            for v in rows.iter().filter(|v|v[0]==case as i32 && v[1]<=32) {
                if case<4 {assert!(g.tick_surf_effect());} else {assert!(g.tick_stop_surf());}
                g.advance_player_animation();let a=g.player_animation;
                let finished=if case<4 {g.surf_effect.as_ref().unwrap().step==5} else {g.stop_surf.as_ref().unwrap().left==0};
                let actual=[i32::from(a.number),i32::from(a.command),i32::from(a.delay),i32::from(a.loop_counter),
                    a.beginning as i32,a.ended as i32,a.paused as i32,i32::from(a.image),a.h_flip as i32,a.v_flip as i32,
                    finished as i32,if finished {2} else {1},(g.actor.px()-origin.0) as i32,(g.actor.py()-origin.1) as i32,g.player_jump_z];
                assert_eq!(actual.as_slice(),&v[2..],"original Surf case {case} callback {}",v[1]);
                assert_eq!(g.player_animation_error,None);
            }
            assert!(g.player_riding,"ride survives completed jump until next task callback");
            assert_eq!(g.actor.tile(),dest);
            if case<4 {assert!(!g.tick_surf_effect());assert!(g.player_riding);} else {
                assert!(g.tick_stop_surf());assert!(!g.player_riding,"case {case}: cleanup at {dest:?}, behavior {}",g.map.behavior_at(dest.0,dest.1));assert!(g.surf_blob.is_none());assert!(g.stop_surf.is_none());
            }
            g.advance_player_animation();
            assert_eq!(g.player_animation.number,4+(case%4) as u8);
            assert!(g.player_animation.paused);
        }
    }

    #[test]
    fn native_player_clock_matches_original_common_held_animation_timeline() {
        let mut g=game_on("PalletTown",14,14);g.script_lock_all=true;g.script_lock=true;
        let seq=firered_data::movement::MovementSet::shared()
            .sequence("PalletTown","PalletTown_Movement_OakWalkToPlayersDoor").unwrap().to_vec();
        let tables=firered_data::object_animation::ObjectAnimations::shared();
        let oak=firered_data::object_graphics::ObjectGraphics::shared().num("OBJ_EVENT_GFX_PROF_OAK").unwrap();
        for n in 0..20 {assert_eq!(tables.program(tables.table_for_graphics(oak,&g.vars),n),
            tables.program(tables.table_for_graphics(g.player_graphics_id(),&g.vars),n));}
        assert!(g.queue_script_movement(MovementTask::new(None,seq)));
        for row in include_str!("../../../../../docs/regression-npc-animation-rom/oak-animation.csv").lines().skip(1) {
            let v:Vec<u32>=row.split(',').map(|x|x.parse().unwrap()).collect();idle_frames(&mut g,1);
            let a=g.player_animation;
            assert_eq!([u32::from(a.number),u32::from(a.command),u32::from(a.delay),u32::from(a.loop_counter),
                a.beginning as u32,a.ended as u32,a.paused as u32,a.h_flip as u32,a.v_flip as u32],
                [v[12],v[13],v[14],v[15],v[16],v[17],v[18],v[19],v[20]],"common original callback {}",v[0]);
            assert_eq!(g.player_animation_error,None);
        }
        assert_eq!(g.actor.tile(),(6,9));assert!(g.player_animation_pause_before_freeze.is_some());
    }

    #[test]
    fn native_player_clock_running_uses_original_five_three_picture_program() {
        use firered_data::movement::{Instruction as I,Dir};
        let mut g=game_on("PalletTown",8,10);g.script_lock_all=true;
        assert!(g.queue_script_movement(MovementTask::new(None,vec![I::PlayerRun(Dir::Down),I::StepEnd])));
        let mut pics=Vec::new();
        for _ in 0..8 {idle_frames(&mut g,1);pics.push(g.player_animation.image);assert_eq!(g.player_animation_error,None);}
        assert_eq!(pics,[9,9,9,9,9,10,10,10]);
        assert_eq!((g.actor.tile(),g.player_animation.paused),((8,11),true));
        assert_eq!(g.player_frame().0,10,"rendered picture comes from the clock");
        let pic=firered_data::object_pictures::ObjectPictures::shared().get(g.player_graphics_id(),&g.vars,10).unwrap();
        let mut rendered=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(0,0,0,0));g.draw_player(&mut rendered,0,8*MT);
        let (w,h)=pic.frame_size();let y=3*MT-pic.lift();
        for py in 0..h {for px in 0..w {let c=pic.pixel(0,px,py);if c.a!=0 {
            assert_eq!(rendered.get_pixel((8*MT) as u32+px as u32,(y as u32)+py as u32),Some(c));
        }}}
    }

    #[test]
    fn native_player_clock_inanimate_slide_and_continue_rebuild_phase() {
        use firered_data::movement::{Instruction as I,Dir,Speed};
        let mut g=game_on("PalletTown",8,10);g.script_lock_all=true;
        assert!(g.queue_script_movement(MovementTask::new(None,vec![I::Walk{dir:Dir::Right,speed:Speed::Normal},
            I::Inanimate(true),I::Slide(Dir::Down),I::Slide(Dir::Down),I::StepEnd])));
        idle_frames(&mut g,16);let landed=g.player_animation;
        assert_eq!((landed.number,landed.command,landed.delay,landed.paused),(7,1,1,true));
        idle_frames(&mut g,1);assert!(g.player_inanimate);assert_eq!(g.player_animation,landed);
        idle_frames(&mut g,1);assert_eq!(g.actor.facing(),Direction::Down);
        assert_eq!((g.player_animation.number,g.player_animation.delay,g.player_animation.paused),(7,0,false));
        idle_frames(&mut g,2);assert_eq!((g.player_animation.number,g.player_animation.image,g.player_animation.h_flip),(7,8,true));
        let save=g.to_save();let mut restored=game_on("Route1",12,6);restored.load_save(&save);
        assert!(!restored.player_inanimate && !restored.player_animation.beginning);
        assert_eq!((restored.player_animation.number,restored.player_animation.image,
            restored.player_animation.command,restored.player_animation.delay,
            restored.player_animation.paused,restored.player_animation.h_flip),(0,0,0,16,false,false));
        assert_ne!(restored.player_animation,g.player_animation);
    }

    #[test]
    fn native_camera_clock_matches_original_common_held_animation_timeline() {
        let mut g = game_on("PalletTown",14,14);
        g.script_lock_all = true;
        g.spawn_camera_object();
        let i = g.camera_event.unwrap();
        let seq = firered_data::movement::MovementSet::shared()
            .sequence("PalletTown","PalletTown_Movement_OakWalkToPlayersDoor").unwrap().to_vec();
        assert!(g.queue_script_movement(MovementTask::camera(seq)));
        // Native Oak and Youngster use the same standard object animation
        // table. Compare the common held callback animation fields, not an
        // assertion that the original Oak CPU trace depicts a camera scene.
        let graphics = firered_data::object_graphics::ObjectGraphics::shared();
        let tables = firered_data::object_animation::ObjectAnimations::shared();
        assert_eq!(tables.table_for_graphics(graphics.num("OBJ_EVENT_GFX_PROF_OAK").unwrap(),&g.vars),
            tables.table_for_graphics(graphics.num("OBJ_EVENT_GFX_YOUNGSTER").unwrap(),&g.vars));
        for row in include_str!("../../../../../docs/regression-npc-animation-rom/oak-animation.csv").lines().skip(1) {
            let v:Vec<u32> = row.split(',').map(|x|x.parse().unwrap()).collect();
            idle_frames(&mut g,1);
            let a = g.camera_events[i].animation;
            assert_eq!([u32::from(a.number),u32::from(a.command),u32::from(a.delay),u32::from(a.loop_counter),
                a.beginning as u32,a.ended as u32,a.paused as u32,a.h_flip as u32,a.v_flip as u32],
                [v[12],v[13],v[14],v[15],v[16],v[17],v[18],v[19],v[20]],"common native callback frame {}",v[0]);
            assert_eq!(g.camera_events[i].animation_error,None);
        }
        assert_eq!(g.camera_events[i].current,(6,9));
        assert_eq!(g.actor.tile(),(14,14));
        assert!(g.camera_events[i].animation_pause_before_freeze.is_some());
    }

    #[test]
    fn native_camera_clock_inanimate_slide_preserves_program_and_continue_rebuilds_phase() {
        use firered_data::movement::{Instruction as I,Dir,Speed};
        let mut g = game_on("PalletTown",8,10);g.script_lock_all=true;g.spawn_camera_object();
        let i=g.camera_event.unwrap();
        assert!(g.queue_script_movement(MovementTask::camera(vec![
            I::Walk{dir:Dir::Right,speed:Speed::Normal},I::Inanimate(true),
            I::Slide(Dir::Down),I::Slide(Dir::Down),I::StepEnd])));
        idle_frames(&mut g,16);
        let landed=g.camera_events[i].animation;
        assert_eq!((landed.number,landed.command,landed.delay,landed.paused),(7,1,1,true));
        idle_frames(&mut g,1);assert!(g.camera_events[i].inanimate);
        assert_eq!(g.camera_events[i].animation,landed);
        idle_frames(&mut g,1);
        assert_eq!(g.camera_events[i].facing,Direction::Down);
        assert_eq!((g.camera_events[i].animation.number,g.camera_events[i].animation.delay,g.camera_events[i].animation.paused),(7,0,false));
        idle_frames(&mut g,2);
        assert_eq!((g.camera_events[i].animation.number,g.camera_events[i].animation.image,g.camera_events[i].animation.h_flip),(7,8,true));
        let save=g.to_save();let mut restored=game_on("Route1",12,6);restored.load_save(&save);
        let j=restored.camera_event.unwrap();let c=&restored.camera_events[j];
        assert!(!c.inanimate && c.animation.beginning);
        assert_eq!((c.animation.number,c.animation.command,c.animation.delay),(0,0,0));
        assert_ne!(c.animation,g.camera_events[i].animation);
        assert!(!restored.camera_locked);
    }

    #[test]
    fn native_camera_clock_idle_freeze_and_slow_in_place_use_callback_state() {
        use firered_data::movement::{Instruction as I,Dir,Speed};
        let mut g=game_on("PalletTown",8,10);g.spawn_camera_object();let i=g.camera_event.unwrap();
        idle_frames(&mut g,1);
        assert_eq!((g.camera_events[i].animation.number,g.camera_events[i].animation.paused),(4,true));
        g.camera_events[i].animation.paused=false;
        g.freeze_camera_event(i);let frozen=g.camera_events[i].animation;
        idle_frames(&mut g,5);assert_eq!(g.camera_events[i].animation,frozen);
        g.unfreeze_npcs();assert!(!g.camera_events[i].animation.paused);
        assert!(g.queue_script_movement(MovementTask::camera(vec![I::WalkInPlace{dir:Dir::Up,speed:Speed::Slow},I::StepEnd])));
        let at=g.camera_events[i].current;let mut images=Vec::new();
        for _ in 0..32 {idle_frames(&mut g,1);images.push(g.camera_events[i].animation.image);}
        assert_eq!(g.camera_events[i].current,at);
        // GoNorth FRAME(6,8) follows the paused cmd1 -> cmd2 alternation.
        assert_eq!(&images[..16],&[6;16]);assert_eq!(&images[16..],&[1;16]);
        assert!(g.camera_events[i].animation.paused);
        idle_frames(&mut g,1);
        assert!(g.camera_events[i].animation_pause_before_freeze.is_some());
        assert_eq!(g.camera_events[i].animation_error,None);
    }

    #[test]
    fn native_npc_clock_matches_original_oak_sprite_callback_timeline() {
        let mut g = game_on("PalletTown", 14, 14);
        g.script_lock_all = true;
        g.record_template_write("LOCALID_PALLET_PROF_OAK", ObjectTemplateWrite::Position(14,14));
        g.add_object("LOCALID_PALLET_PROF_OAK");
        let oak = g.live_scene_object("LOCALID_PALLET_PROF_OAK").unwrap();
        g.start_movement(Some("LOCALID_PALLET_PROF_OAK"), "PalletTown_Movement_OakWalkToPlayersDoor");
        for row in include_str!("../../../../../docs/regression-npc-animation-rom/oak-animation.csv").lines().skip(1) {
            let v: Vec<u32> = row.split(',').map(|x| x.parse().unwrap()).collect();
            idle_frames(&mut g, 1);
            let a = g.npcs[oak].animation;
            assert_eq!([u32::from(a.number),u32::from(a.command),u32::from(a.delay),u32::from(a.loop_counter),
                a.beginning as u32,a.ended as u32,a.paused as u32,a.h_flip as u32,a.v_flip as u32],
                [v[12],v[13],v[14],v[15],v[16],v[17],v[18],v[19],v[20]],"original Oak sprite at frame {}",v[0]);
            assert_eq!(g.npcs[oak].animation_error, None);
        }
    }

    #[test]
    fn scripted_oak_actions_match_native_held_and_finished_frame_boundaries() {
        let mut g = game_on("PalletTown", 14, 14);
        g.script_lock_all = true;
        g.record_template_write("LOCALID_PALLET_PROF_OAK", ObjectTemplateWrite::Position(14, 14));
        g.add_object("LOCALID_PALLET_PROF_OAK");
        let oak = g.live_scene_object("LOCALID_PALLET_PROF_OAK").unwrap();
        g.start_movement(Some("LOCALID_PALLET_PROF_OAK"), "PalletTown_Movement_OakWalkToPlayersDoor");
        let slot = g.object_slot_for(ObjectSlotOwner::Npc(oak)).unwrap();
        let rows = include_str!("../../../../../docs/regression-driver-timeline-rom/oak-timeline.csv");
        for row in rows.lines().skip(1) {
            let values: Vec<i32> = row.split(',').map(|v| v.parse().unwrap()).collect();
            idle_frames(&mut g, 1);
            let native_frame = values[0];
            let current = g.snapshot_field_objects().into_iter().find(|n| n.local_id == 3).unwrap().current;
            assert_eq!(current, (values[4] - 7, values[5] - 7), "currentCoords at native frame {native_frame}");
            let held = if values[2] & 64 == 0 { None }
                else if values[2] & 128 == 0 { Some(HeldMovement::Running) }
                else { Some(HeldMovement::Finished) };
            assert_eq!(g.object_held[slot], held, "held state at native frame {native_frame}");
            let registered = g.script_movement_slots.iter().flatten().find(|entry| entry.object_slot == slot).unwrap();
            assert_eq!(registered.finished, values[11] == 1, "finished mask at native frame {native_frame}");
            assert_eq!(g.npcs[oak].frozen_frame.is_some(), values[2] & 256 != 0,
                "freeze state at native frame {native_frame}");
        }
    }

    #[test]
    fn script_movement_inactive_sprite_cannot_finish_but_slot_reuse_keeps_next_instruction() {
        use firered_data::movement::{Dir, Instruction as I, Speed};
        let mut g = game_on("TrainerTower_Lobby", 9, 8);
        idle_frames(&mut g, 1);
        g.script_lock_all = true;
        let first = g.scene_object("LOCALID_TOWER_RECEPTIONIST").unwrap();
        let slot = g.object_slot_for(ObjectSlotOwner::Npc(first)).unwrap();
        let local = g.npcs[first].local_id_num;
        let start = g.npcs[first].tile();
        assert!(g.queue_script_movement(MovementTask::new(Some(first), vec![
            I::Walk { dir: Dir::Right, speed: Speed::Normal },
            I::Walk { dir: Dir::Left, speed: Speed::Normal }, I::StepEnd])));
        g.deactivate_object(first);
        idle_frames(&mut g, 40);
        assert_eq!(g.npcs[first].tile(), start, "removed sprite receives no interpolation callbacks");
        assert_eq!(g.object_held[slot], Some(HeldMovement::Running));
        let channel = g.native_movement_channel(slot).unwrap();
        let issued = g.native_movement_programs.pointers[channel];
        assert!(!g.native_movement_channel_finished(channel));
        assert!(!g.object_movement_pending(g.map.name(), local), "native lookup of an inactive ID returns finished");
        g.script_lock_all = false;
        g.actor.set_facing(Direction::Down);
        press(&mut g, GbButton::Down);
        assert!(g.actor.is_moving(), "an inactive registration cannot swallow the unlocked player's keypad");
        g.actor.place(9, 8, Direction::Down);
        g.script_lock_all = true;
        let mut object = g.npcs[first].clone();
        object.active = true;
        object.hidden = false;
        let replacement = g.spawn_runtime_npc(object).unwrap();
        assert_eq!(g.object_slot_for(ObjectSlotOwner::Npc(replacement)), Some(slot));
        assert!(g.object_movement_pending(g.map.name(), local));
        assert!(!g.queue_script_movement(MovementTask::new(Some(replacement), vec![I::StepEnd])));
        idle_frames(&mut g, 1);
        assert_ne!(g.native_movement_programs.pointers[channel], issued, "the inactive driver already consumed RIGHT, so now issues LEFT");
        let (_, _, x, y, _, _) = native_observer_held(&g, ObjectSlotOwner::Npc(replacement)).unwrap().lerp.unwrap();
        assert_eq!((x as i32 / MT, y as i32 / MT), (start.0 - 1, start.1));
        idle_frames(&mut g, 40);
        assert_eq!(g.npcs[replacement].tile(), (start.0 - 1, start.1));
        assert!(g.native_movement_channel_finished(channel));
    }

    #[test]
    fn waitmovement_zero_remembers_engine_set_last_talked_without_script_owner() {
        let mut g = game_on("Route4_PokemonCenter_1F", 7, 4);
        g.last_talked_object = Some("LOCALID_ROUTE4_NURSE".into());
        let nurse = g.live_scene_object("LOCALID_ROUTE4_NURSE").unwrap();
        let local_id = g.npcs[nurse].local_id_num;
        let mut run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy, label: "BirthIsland_Harbor_EventScript_Sailor".into(), owner: None,
            frames: vec![("EventScript_ReleaseEnd".into(), 0)], last_trainer: None, text_pointer: None,
            wait: ScriptWait::None, delay: 0 };
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {
            cmd: "applymovement", args: vec!["VAR_LAST_TALKED", "Movement_Bow"] });
        assert!(matches!(g.step_script(&mut run), ScriptFlow::Continue));
        assert_eq!(g.last_movement_local_id, local_id);
        assert!(g.object_movement_pending(g.map.name(), local_id));
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {cmd: "waitmovement", args: vec!["0"]});
        assert!(matches!(g.step_script(&mut run), ScriptFlow::Wait));
        assert_eq!(run.wait, ScriptWait::Movement {map: g.map.name().into(), local_id});
        g.script_run = Some(run);
        g.tick_script_run_budget(1);
        assert!(matches!(g.script_run.as_ref().unwrap().wait, ScriptWait::Movement {..}),
            "the engine-set nurse's bow actually blocks the callback");
    }

    #[test]
    fn object_removal_keeps_other_movement_and_effect_indices_stable() {
        use firered_data::movement::{Dir, Instruction};
        let mut g = game_on("PalletTown", 10, 10);
        assert!(g.npcs.len() >= 3);
        let scripts: Vec<_> = g.npcs.iter().map(|n| n.script.clone()).collect();
        let local = g.npcs[0].local_id_num.to_string();
        let count = g.npcs.len();
        g.npcs[1].facing = Direction::Down;
        g.npcs[2].facing = Direction::Up;
        let mut task = MovementTask::new(Some(1), vec![Instruction::Face(Dir::Right)]);
        g.script_lock_owner = Some(1);
        g.npc_emote = Some((Some(1), firered_data::emotes::Emote::Exclamation, 0));
        g.remove_object(&local);
        assert_eq!(g.npcs.len(), count);
        assert!(!g.npcs[0].active && g.npcs[0].hidden);
        assert_eq!(g.npcs[1].script, scripts[1]);
        assert_eq!(g.npcs[2].script, scripts[2]);
        task.tick(&mut g);
        assert_eq!(g.npcs[1].facing, Direction::Right, "queued target index still names the same object");
        assert_eq!(g.npcs[2].facing, Direction::Up);
        assert_eq!(g.script_lock_owner, Some(1));
        assert_eq!(g.npc_emote.as_ref().unwrap().0, Some(1));
        assert!(!g.to_save().field_objects.as_ref().unwrap().iter()
            .any(|n| n.local_id == local.parse::<u16>().unwrap()));
    }

    #[test]
    fn object_add_after_removal_rebuilds_template_without_shifting_other_slots() {
        let mut g = game_on("PalletTown", 10, 10);
        let i = g.scene_object("1").unwrap();
        let other_script = g.npcs[1].script.clone();
        g.npcs[i].px = (20 * MT) as f32;
        g.npcs[i].py = (18 * MT) as f32;
        g.npcs[i].walking_to = Some((21, 18));
        g.npcs[i].jump_z = -8;
        g.npcs[i].walk_parity = true;
        g.npcs[i].route_idx = 3;
        g.remove_object("1");
        let local = g.npcs[i].local_id.clone().unwrap();
        g.record_template_write(&local, ObjectTemplateWrite::Position(8, 8));
        g.record_template_write(&local, ObjectTemplateWrite::Movement("MOVEMENT_TYPE_FACE_RIGHT".into()));
        g.add_object("1");
        assert_eq!(g.scene_object("1"), Some(i));
        assert!(g.npcs[i].active && !g.npcs[i].hidden);
        assert_eq!(g.npcs[i].tile(), (8, 8));
        assert_eq!(g.npcs[i].home, (8, 8));
        assert_eq!(g.npcs[i].facing, Direction::Right);
        assert!(g.npcs[i].walking_to.is_none());
        assert_eq!(g.npcs[i].jump_z, 0);
        assert!(!g.npcs[i].walk_parity);
        assert_eq!(g.npcs[i].route_idx, 0);
        assert_eq!(g.npcs[1].script, other_script);
        g.remove_object("1");
        g.record_template_write(&local, ObjectTemplateWrite::Position(9, 8));
        g.start_cutscene(vec![CutsceneStep::Add("1".into())]);
        g.tick_cutscene();
        assert_eq!(g.npcs[i].tile(), (9, 8), "scene mirror uses the same fresh template spawn");
        assert_eq!(g.scene_object("1"), Some(i));
        // Existing active invisible instances are not recreated by addobject.
        g.npcs[i].hidden = true;
        g.add_object("1");
        assert!(g.npcs[i].hidden);
    }

    // Continue rebuilds sprites and runs OnSpawn, which refreshes the two
    // metatile behavior bytes (event_object_movement.c:8023,8062). All other
    // saved ObjectEvent fields and their slot/update order must survive.
    // The native_ground_behavior tests separately verify both refreshed bytes
    // against changed terrain, connected grids, and the saved map view.
    fn assert_continue_preserves_field_objects(restored: &FireRedGame, saved: &SaveState) {
        let mut actual = restored.to_save().field_objects;
        let mut expected = saved.field_objects.clone();
        for object in actual.iter_mut().flatten() {
            if let Some(elevation) = &mut object.elevation {
                assert!(elevation.behaviors.is_some(),
                    "Continue OnSpawn must sample terrain for {}:{}",
                    object.map, object.local_id);
                elevation.behaviors = None;
            }
        }
        for object in expected.iter_mut().flatten() {
            if let Some(elevation) = &mut object.elevation {
                elevation.behaviors = None;
            }
        }
        assert_eq!(actual, expected,
            "Continue preserves live objects and order; only terrain caches refresh");
    }

    #[test]
    fn native_picture_bank_invisible_journal_retains_interaction_and_visibility_override() {
        let mut g = game_on("VermilionCity_PokemonCenter_1F", 2, 2);
        g.clear_flag("FLAG_HIDE_FAME_CHECKER_LT_SURGE_JOURNAL");
        g.enter_map("VermilionCity_PokemonCenter_1F", 2, 2);
        let i = g.npcs.iter().position(|n| n.script.contains("PokemonJournalLtSurge")).unwrap();
        assert!(g.npcs[i].active && !g.npcs[i].hidden && g.npcs[i].sprite_invisible);
        let bg = Rgba::new(17,23,31,255);
        let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160), bg);
        g.draw_npc(&mut fb, i, 0, 0);
        assert!(fb.data.chunks_exact(4).all(|p| p == [17,23,31,255]));
        let saved = g.to_save();
        let mut continued = game_on("Route1", 12, 6); continued.load_save(&saved);
        let j = continued.npcs.iter().position(|n| n.script.contains("PokemonJournalLtSurge")).unwrap();
        assert!(!continued.npcs[j].hidden && continued.npcs[j].sprite_invisible);
        let task = MovementTask::new(Some(j), vec![firered_data::movement::Instruction::SetVisible(true)]);
        assert!(continued.queue_script_movement(task));
        let tasks=std::mem::take(&mut continued.movements);continued.tick_native_field_tasks();continued.movements=continued.tick_movement_sprite_pass(tasks);
        assert!(!continued.npcs[j].sprite_invisible);
        continued.draw_npc(&mut fb, j, 0, 0);
        assert!(fb.data.chunks_exact(4).any(|p| p != [17,23,31,255]));
        let visible_save = continued.to_save();
        let mut visible = game_on("Route1", 12, 6); visible.load_save(&visible_save);
        assert!(!visible.npcs.iter().find(|n| n.script.contains("PokemonJournalLtSurge")).unwrap().sprite_invisible);
        // The existing M821 test exercises the actual A-button journal text.
    }

    #[test]
    fn registered_static_native_npc_override_draws_in_every_direction() {
        let mut g = game_on("PalletTown", 8, 14);
        let i = g.npcs.iter().position(|n| n.sprite_name == "woman_1").unwrap();
        // Bound NPCs have down/up/side frames. Identical art keeps this
        // fixture static while retaining the native three-frame contract.
        let library = serde_json::json!({"tilesets":[{"id":"static-native-override",
            "palette":["#000000","#173B59","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000","#000000"],
            "sprites":[{"id":"woman","width":16,"height":32,
                "frames":vec![vec![1u8;512];3],"npc_graphics":"OBJ_EVENT_GFX_WOMAN_1"}]}]});
        let assets = std::sync::Arc::new(firered_data::studio_graphics::PreviewSprites::from_json(&library.to_string()).unwrap());
        let sheet = assets.npc("woman_1").unwrap();
        *g.sprites.iter_mut().find(|(name, _)| name == "woman_1").unwrap() = ("woman_1".into(), sheet);
        g.studio_npc_assets = Some(assets);
        let native_id = g.npcs[i].graphics_id;
        assert!(native_id.is_some(), "the native animation identity remains intact");
        g.npcs[i].px = 64.0; g.npcs[i].py = 80.0;
        g.npcs[i].active = true; g.npcs[i].hidden = false;
        for facing in [Direction::Down, Direction::Up, Direction::Left, Direction::Right] {
            g.npcs[i].set_facing(facing);
            let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160), Rgba::BLACK);
            g.draw_npc(&mut fb, i, 0, 0);
            assert_eq!(fb.get_pixel(65,65).unwrap(), Rgba::rgb(0x17,0x3b,0x59));
            assert_eq!(g.npcs[i].graphics_id, native_id);
        }
    }

    #[test]
    fn native_picture_bank_draws_full_snorlax_at_native_anchor() {
        let mut g = game_on("Route12", 10, 10);
        let i = g.npcs.iter().position(|n| n.sprite_name == "snorlax").unwrap();
        // Pixel fixture uses the synthetic Snorlax mirror, without a native localId.
        g.npcs[i].active = true;
        g.npcs[i].hidden = false; g.npcs[i].px = 64.0; g.npcs[i].py = 80.0;
        let id = g.npcs[i].graphics_id.unwrap();
        let picture = firered_data::object_pictures::ObjectPictures::shared().get(id, &g.vars, 0).unwrap();
        assert_eq!(picture.frame_size(), (32,32));
        let bg = Rgba::new(17,23,31,255);
        let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160), bg);
        g.draw_npc(&mut fb, i, 0, 0);
        // Native sprite.x=anchorX+8, centerToCornerVecX=-16;
        // sprite.y and centerToCornerVecY give top=anchorY+16-height.
        for y in 0..32 { for x in 0..32 {
            let pixel = picture.pixel(0,x,y);
            let expected = if pixel.a == 0 { bg } else { pixel };
            assert_eq!(fb.get_pixel((56+x) as u32,(64+y) as u32).unwrap(),expected);
        } }
        assert_eq!(fb.get_pixel(55,80).unwrap(), bg);
        assert_eq!(fb.get_pixel(88,80).unwrap(), bg);
        assert!((16..32).any(|x| (0..32).any(|y| picture.pixel(0,x,y).a != 0)),
            "the right half must exist rather than being clipped to a 16px NPC frame");
    }

    #[test]
    fn native_picture_bank_nurse_bow_and_default_inanimate_step_selection() {
        use firered_data::movement::Instruction as I;
        let mut g = game_on("ViridianCity_PokemonCenter_1F",6,5);
        g.script_lock_all = true;
        let i = g.npcs.iter().position(|n|n.is_nurse).unwrap();
        assert!(g.queue_script_movement(MovementTask::new(Some(i),vec![I::NurseBow,I::StepEnd])));
        idle_frames(&mut g,9);
        assert_eq!((g.npcs[i].animation.image,g.npcs[i].animation.h_flip),(9,false));
        g.npcs[i].px=64.0;g.npcs[i].py=80.0;
        let sheet=firered_data::object_pictures::ObjectPictures::shared().get(g.npcs[i].graphics_id.unwrap(),&g.vars,9).unwrap();
        let bg=Rgba::new(17,23,31,255);
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),bg);
        g.draw_npc(&mut fb,i,0,0);
        for y in 0..32 {for x in 0..16 {
            let c=sheet.pixel(0,x,y);
            assert_eq!(fb.get_pixel((64+x) as u32,(64+y) as u32).unwrap(),if c.a==0 {bg}else{c});
        }}
        g.npcs[i].graphics_id=firered_data::object_graphics::ObjectGraphics::shared().num("OBJ_EVENT_GFX_PUSHABLE_BOULDER");
        g.npcs[i].inanimate=true;g.npcs[i].reset_animation();
        g.npcs[i].set_facing(Direction::Right);
        g.npcs[i].walk_animation(firered_data::movement::Speed::Fastest,&g.vars);
        g.npcs[i].advance_animation(&g.vars);
        assert_eq!((g.npcs[i].animation.image,g.npcs[i].animation.h_flip),(0,false));
        assert_eq!(g.npcs[i].animation_error,None);
    }

    #[test]
    fn native_inanimate_sapphire_original_fall_sets_bit_then_restores_graphics_default() {
        use firered_data::movement::Instruction as I;
        let mut g = game_on("SixIsland_DottedHole_SapphireRoom", 7, 8);
        g.add_object("LOCALID_DOTTED_HOLE_THIEF");
        let thief = g.live_scene_object("LOCALID_DOTTED_HOLE_THIEF").unwrap();
        let seq = firered_data::movement::MovementSet::load().sequence(
            "SixIsland_DottedHole_SapphireRoom", "SixIsland_DottedHole_SapphireRoom_Movement_ThiefFallIn").unwrap().to_vec();
        assert_eq!(seq.len(), 13);
        assert_eq!(seq[1], I::Inanimate(true));
        assert_eq!(seq[11], I::Inanimate(false));
        assert!(!g.npcs[thief].inanimate);
        let start = g.npcs[thief].tile();
        assert!(g.queue_script_movement(MovementTask::new(Some(thief), seq)));
        let mut active = 0;
        let mut restored = false;
        for _ in 0..80 {
            let tasks = std::mem::take(&mut g.movements);
            g.tick_native_field_tasks();g.movements = g.tick_movement_sprite_pass(tasks);
            if g.npcs[thief].inanimate {
                active += 1;
                let object = g.snapshot_field_objects().into_iter().find(|o|
                    o.local_id == g.npcs[thief].local_id_num && o.map == g.map.name()).unwrap();
                assert_eq!(object.inanimate, Some(true));
            } else if active > 0 { restored = true; }
            if (!native_movement_pending(&g)) { break; }
        }
        assert!(active >= 18 && restored);
        assert_eq!(g.npcs[thief].tile(), (start.0, start.1 + 9));
        assert!(!g.npcs[thief].inanimate);
    }

    #[test]
    fn native_inanimate_restore_reads_current_graphics_and_continue_reinitializes() {
        use firered_data::movement::{Dir, Instruction as I};
        let mut g = game_on("PalletTown", 8, 10);
        let npc = g.scene_object("LOCALID_PALLET_SIGN_LADY").unwrap();
        let graphics = firered_data::object_graphics::ObjectGraphics::shared();
        let tree = graphics.num("OBJ_EVENT_GFX_CUT_TREE").unwrap();
        for owner in [ObjectSlotOwner::Player, ObjectSlotOwner::Npc(npc)] {
            g.set_object_inanimate(owner, true);
        }
        g.spawn_camera_object();
        let camera = g.camera_event.unwrap();
        g.set_object_inanimate(ObjectSlotOwner::Camera(camera), true);
        let save = SaveState::from_json(&g.to_save().to_json()).unwrap();
        assert_eq!(save.auxiliary_objects.as_ref().unwrap().player_inanimate, Some(true));
        assert_eq!(save.auxiliary_objects.as_ref().unwrap().camera.as_ref().unwrap().inanimate, Some(true));
        let mut continued = game_on("Route1", 12, 6); continued.load_save(&save);
        assert!(!continued.player_inanimate);
        let i = continued.scene_object("LOCALID_PALLET_SIGN_LADY").unwrap();
        assert!(!continued.npcs[i].inanimate, "sprite recreation reads graphics default, not saved override");
        assert!(!continued.camera_events[continued.camera_event.unwrap()].inanimate);
        g.npcs[npc].graphics_id = Some(tree);
        assert!(g.queue_script_movement(MovementTask::new(Some(npc),
            vec![I::Inanimate(false), I::Face(Dir::Up), I::StepEnd])));
        for _ in 0..8 { let tasks = std::mem::take(&mut g.movements); g.tick_native_field_tasks();g.movements = g.tick_movement_sprite_pass(tasks); }
        assert!(g.npcs[npc].inanimate, "RestoreAnimation retains an inanimate graphics default");
        assert_eq!(g.npcs[npc].facing, Direction::Up, "this bit is not facingDirectionLocked");
    }

    #[test]
    fn native_facing_lock_indigo_original_player_push_moves_left_facing_right() {
        let mut g = game_on("IndigoPlateau_Exterior", 11, 7);
        let seq = firered_data::movement::MovementSet::load().sequence("IndigoPlateau_Exterior",
            "IndigoPlateau_Exterior_Movement_PushPlayerOutOfWay").unwrap().to_vec();
        assert_eq!(seq.len(), 5, "do not silently drop lock/unlock from original credits movement");
        assert!(g.queue_script_movement(MovementTask::new(None, seq)));
        let mut locked_walk = 0;
        for _ in 0..40 {
            let tasks = std::mem::take(&mut g.movements); g.tick_native_field_tasks();g.movements = g.tick_movement_sprite_pass(tasks);
            if g.player_facing_locked && g.actor.px() < (11 * MT) as f32 {
                locked_walk += 1;
                assert_eq!(g.actor.facing(), Direction::Right);
                assert_eq!(g.actor.movement_direction(), Direction::Left);
                assert_eq!(g.actor.facing_row(), 3, "the rendered sheet row remains right");
            }
            if (!native_movement_pending(&g)) { break; }
        }
        assert!(locked_walk >= 16); assert_eq!(g.actor.tile(), (10, 7));
        assert_eq!(g.actor.facing(), Direction::Right);
        assert!(!g.player_facing_locked);
    }

    #[test]
    fn native_facing_lock_credits_scene_keeps_player_right_during_left_push() {
        let mut g = champion_beaten();
        let mut locked_frames = 0;
        let mut landed = false;
        for _ in 0..700 {
            idle_frames(&mut g, 1);
            if g.player_facing_locked {
                locked_frames += 1;
                assert_eq!(g.actor.facing(), Direction::Right);
                assert_eq!(g.actor.facing_row(), 3);
            } else if locked_frames > 0 {
                assert_eq!(g.actor.tile(), (10, 7));
                assert_eq!(g.actor.facing(), Direction::Right);
                landed = true;
                break;
            }
        }
        assert!(locked_frames >= 16 && landed,
            "the champion ending must execute the original lock/walk/unlock sequence");
    }

    #[test]
    fn native_facing_lock_board_input_checks_visual_facing() {
        let mut g = game_on("ViridianCity", 34, 20);
        g.set_player_facing(Direction::Up);
        g.set_object_facing_locked(ObjectSlotOwner::Player, true);
        g.set_player_facing(Direction::Down);
        assert_eq!(g.actor.facing(), Direction::Up);
        assert_eq!(g.actor.movement_direction(), Direction::Down);
        press(&mut g, GbButton::Down);
        assert!(g.dialogue.is_none(),
            "held south must not read the board visually north of a locked player");
    }

    #[test]
    fn native_facing_lock_three_owners_save_continue_and_unlock() {
        use firered_data::movement::{Dir, Instruction as I, Speed};
        for kind in 0..3 {
            let mut g = game_on("PalletTown", 8, 10);
            let npc = g.scene_object("LOCALID_PALLET_SIGN_LADY").unwrap();
            g.npcs[npc].px = (8 * MT) as f32; g.npcs[npc].py = (10 * MT) as f32;
            g.spawn_camera_object(); let camera = g.camera_event.unwrap();
            let owner = match kind { 0 => ObjectSlotOwner::Player, 1 => ObjectSlotOwner::Npc(npc), _ => ObjectSlotOwner::Camera(camera) };
            let task = |owner, seq| match owner { ObjectSlotOwner::Player => MovementTask::new(None, seq),
                ObjectSlotOwner::Npc(i) => MovementTask::new(Some(i), seq), _ => MovementTask::camera(seq) };
            assert!(g.queue_script_movement(task(owner, vec![I::Face(Dir::Right), I::FacingLocked(true),
                I::Walk { dir: Dir::Left, speed: Speed::Normal }, I::Delay(8), I::StepEnd])));
            for _ in 0..5 { let tasks = std::mem::take(&mut g.movements); g.tick_native_field_tasks();g.movements = g.tick_movement_sprite_pass(tasks); }
            let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
            let mut continued = game_on("Route1", 12, 6); continued.load_save(&saved);
            let restored = match owner { ObjectSlotOwner::Player => ObjectSlotOwner::Player,
                ObjectSlotOwner::Npc(i) => ObjectSlotOwner::Npc(continued.npcs.iter().position(|n|n.active && n.object_map=="PalletTown" && n.local_id_num==g.npcs[i].local_id_num).unwrap()),
                ObjectSlotOwner::Camera(_) => ObjectSlotOwner::Camera(continued.camera_on_map("PalletTown").unwrap()) };
            match restored {
                ObjectSlotOwner::Player => { assert!(continued.player_facing_locked); assert_eq!(continued.actor.facing(), Direction::Right); assert_eq!(continued.actor.movement_direction(), Direction::Left); },
                ObjectSlotOwner::Npc(i) => { assert!(continued.npcs[i].facing_locked); assert_eq!(continued.npcs[i].facing, Direction::Right); },
                ObjectSlotOwner::Camera(i) => { assert!(continued.camera_events[i].facing_locked); assert_eq!(continued.camera_events[i].facing, Direction::Right); },
            }
            assert!(continued.queue_script_movement(task(restored, vec![I::Face(Dir::Up), I::FacingLocked(false), I::Face(Dir::Down), I::StepEnd])));
            let tasks = std::mem::take(&mut continued.movements); continued.tick_native_field_tasks();continued.movements = continued.tick_movement_sprite_pass(tasks);
            match restored { ObjectSlotOwner::Player => assert_eq!(continued.actor.facing(), Direction::Right),
                ObjectSlotOwner::Npc(i) => assert_eq!(continued.npcs[i].facing, Direction::Right),
                ObjectSlotOwner::Camera(i) => assert_eq!(continued.camera_events[i].facing, Direction::Right) }
            for _ in 0..6 { let tasks = std::mem::take(&mut continued.movements); continued.tick_native_field_tasks();continued.movements = continued.tick_movement_sprite_pass(tasks); }
            match restored { ObjectSlotOwner::Player => { assert!(!continued.player_facing_locked); assert_eq!(continued.actor.facing(), Direction::Down); },
                ObjectSlotOwner::Npc(i) => { assert!(!continued.npcs[i].facing_locked); assert_eq!(continued.npcs[i].facing, Direction::Down); },
                ObjectSlotOwner::Camera(i) => { assert!(!continued.camera_events[i].facing_locked); assert_eq!(continued.camera_events[i].facing, Direction::Down); } }
        }
    }

    #[test]
    fn native_facing_lock_player_pad_uses_movement_direction_and_continue_keeps_it() {
        use firered_data::movement::{Dir, Instruction as I};
        let mut g = game_on("PalletTown", 8, 10);
        assert!(g.queue_script_movement(MovementTask::new(None, vec![I::Face(Dir::Right), I::FacingLocked(true), I::StepEnd])));
        for _ in 0..5 { let tasks = std::mem::take(&mut g.movements); g.tick_native_field_tasks();g.movements = g.tick_movement_sprite_pass(tasks); }
        step(&mut g, GbButton::Left, 40);
        assert!(g.actor.tile().0 < 8, "locked facing must not cause an endless turn beat");
        assert_eq!(g.actor.facing(), Direction::Right); assert_eq!(g.actor.movement_direction(), Direction::Left);
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut continued = game_on("Route1", 12, 6); continued.load_save(&saved);
        assert!(continued.player_facing_locked); assert_eq!(continued.actor.facing(), Direction::Right);
        assert_eq!(continued.actor.movement_direction(), Direction::Left);
    }

    #[test]
    fn continue_field_objects_preserve_live_state_but_rebuild_held_movement() {
        let mut g = game_on("Route1", 17, 16);
        let i = g.npcs.iter().position(|n| n.tile() == (19, 16)).unwrap();
        let local_id = g.npcs[i].local_id_num;
        let n = &mut g.npcs[i];
        n.home = (19, 16);
        n.range = (5, 2);
        n.hidden = true;
        n.facing = Direction::Left;
        n.home_facing = Direction::Up;
        n.movement_type = "MOVEMENT_TYPE_WALK_SEQUENCE_UP_RIGHT_LEFT_DOWN".into();
        n.movement = NpcMovement::parse(&n.movement_type).0;
        n.route = NpcMovement::route_from(&n.movement_type);
        n.route_idx = 2;
        n.walking_to = Some((18, 16));
        n.px = (19 * MT - 3) as f32;
        n.cooldown = 777;
        n.walk_parity = true;
        n.script_step = true;
        n.jump_z = -8;
        n.trainer_type = "TRAINER_TYPE_NORMAL".into();
        n.sight = 7;
        let owner=ObjectSlotOwner::Npc(i);
        let slot=g.object_slot_for(owner).unwrap();
        g.object_coordinates[slot]=g.coordinates_from_owner(owner);
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let snapshot = saved.field_objects.as_ref().unwrap().iter().find(|o| o.local_id == local_id).unwrap();
        assert_eq!(snapshot.current, (18, 16), "native object currentCoords points at step destination");
        let mut restored = game_on("PalletTown", 12, 0);
        restored.load_save(&saved);
        let n = &restored.npcs[restored.npc_by_local_id_number(local_id).unwrap()];
        assert!(n.active && n.hidden);
        assert_eq!(n.tile(), (18, 16));
        assert_eq!(n.home, (19, 16));
        assert_eq!(n.range, (5, 2));
        assert_eq!(n.facing, Direction::Left);
        assert_eq!(n.home_facing, Direction::Up);
        assert_eq!(n.movement_type, snapshot.movement_type);
        assert_eq!(n.route_idx, 2);
        assert_eq!(n.trainer_type, "TRAINER_TYPE_NORMAL");
        assert_eq!(n.sight, 7);
        assert!(n.walking_to.is_none() && !n.script_step && !n.walk_parity);
        assert_eq!(n.jump_z, 0);
        assert_ne!(n.cooldown, 777, "sprite/task delay is rebuilt, not part of saved ObjectEvent");
        assert!(restored.movements.is_empty());
        assert_continue_preserves_field_objects(&restored, &saved);
    }

    #[test]
    fn continue_auxiliary_objects_save_step_destinations_and_rebuild_without_camera_tracking() {
        use firered_data::movement::{Dir, Instruction as I, Speed};
        let mut g = game_on("TrainerTower_Lobby", 9, 8);
        idle_frames(&mut g, 1);
        g.script_lock_all = true;
        let npc = g.scene_object("LOCALID_TOWER_RECEPTIONIST").unwrap();
        let camera_slot = g.object_slot_for(ObjectSlotOwner::Npc(npc)).unwrap();
        g.deactivate_object(npc);
        g.spawn_camera_object();
        assert_eq!(g.object_slot_for(ObjectSlotOwner::Camera(0)), Some(camera_slot));
        g.set_object_invisible(ObjectSlotOwner::Player,true);
        assert!(g.queue_script_movement(MovementTask::camera(vec![
            I::Walk { dir: Dir::Left, speed: Speed::Normal }, I::StepEnd])));
        assert!(g.queue_script_movement(MovementTask::new(None, vec![
            I::Walk { dir: Dir::Down, speed: Speed::Normal }, I::StepEnd])));
        idle_frames(&mut g, 4);
        assert_ne!(g.camera_object, Some((128.0, 128.0)), "pan is still between tiles");
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        assert_eq!((saved.x, saved.y), (9, 9), "player currentCoords is the issued destination");
        let auxiliary = saved.auxiliary_objects.as_ref().unwrap();
        assert!(auxiliary.player_invisible);
        let camera = auxiliary.camera.as_ref().unwrap();
        assert_eq!(camera.object_slot, camera_slot as u8);
        assert_eq!(camera.map, "TrainerTower_Lobby");
        assert_eq!(camera.initial, (9, 8));
        assert_eq!(camera.current, (8, 8));
        assert_eq!(camera.facing, FireRedGame::saved_direction(Direction::Left));
        let mut restored = game_on("PalletTown", 5, 6);
        restored.load_save(&saved);
        assert_eq!(restored.actor.tile(), (9, 9));
        assert!(restored.player_script_hidden);
        assert_eq!(restored.camera_object, Some((128.0, 128.0)));
        assert_eq!(restored.object_slot_for(ObjectSlotOwner::Camera(0)), Some(camera_slot));
        assert!(!restored.camera_locked, "native ReturnToFieldLocal follows player after reload");
        assert!(restored.movements.is_empty());
        assert_eq!(restored.held_state(ObjectSlotOwner::Player), None);
        assert_eq!(restored.held_state(ObjectSlotOwner::Camera(0)), None);
        assert_eq!(restored.to_save().auxiliary_objects, saved.auxiliary_objects);
        // An old JSON snapshot carries no auxiliary array and keeps the old
        // fallback, regardless of the game instance's pre-load camera.
        let mut legacy: serde_json::Value = serde_json::from_str(&saved.to_json()).unwrap();
        legacy.as_object_mut().unwrap().remove("auxiliary_objects");
        legacy.as_object_mut().unwrap().remove("object_invisible");
        let legacy = SaveState::from_json(&legacy.to_string()).unwrap();
        assert!(legacy.auxiliary_objects.is_none());
        restored.load_save(&legacy);
        assert!(restored.camera_object.is_none());
        assert!(!restored.player_script_hidden);
    }

    #[test]
    fn continue_auxiliary_camera_keeps_connection_identity_but_warp_resets_the_event() {
        use firered_data::movement::{Dir, Instruction as I};
        let mut g = game_on("PalletTown", 12, 0);
        g.spawn_camera_object();
        let slot = g.object_slot_for(ObjectSlotOwner::Camera(0)).unwrap();
        let generation = g.object_slot_generation[slot];
        assert!(g.queue_script_movement(MovementTask::camera(vec![I::Face(Dir::Up), I::StepEnd])));
        idle_frames(&mut g, 1);
        assert_eq!(g.camera_object_facing, Direction::Up);
        g.actor.place(12, -1, Direction::Up);
        g.on_arrive(12, -1);
        assert_eq!(g.map.name(), "Route1");
        assert_eq!(g.object_slot_generation[slot], generation);
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let camera = saved.auxiliary_objects.as_ref().unwrap().camera.as_ref().unwrap();
        assert_eq!(camera.map, "PalletTown");
        assert_eq!(camera.initial, (12, 40));
        assert_eq!(camera.current, (12, 40));
        let mut restored = game_on("ViridianCity", 10, 10);
        restored.load_save(&saved);
        assert_eq!(restored.camera_object_map.as_deref(), Some("PalletTown"));
        assert_eq!(restored.object_slot_for(ObjectSlotOwner::Camera(0)), Some(slot));
        assert_eq!(restored.camera_object_facing, Direction::Up);
        // Ordinary map entry uses ResetObjectEvents, unlike a connection or
        // ReturnToField. The old camera must not consume a new map's slot.
        restored.enter_map("TrainerTower_Lobby", 9, 8);
        assert!(restored.camera_object.is_none());
        assert!(restored.camera_object_map.is_none());
        assert!(!restored.camera_locked);
        assert!(restored.object_slot_for(ObjectSlotOwner::Camera(0)).is_none());
    }

    #[test]
    fn camera_instances_on_connected_maps_move_independently_and_continue_keeps_both_slots() {
        use firered_data::movement::{Dir, Instruction as I, Speed};
        let mut g = game_on("PalletTown", 12, 0);
        g.spawn_camera_object();
        let pallet = g.camera_on_map("PalletTown").unwrap();
        let pallet_slot = g.object_slot_for(ObjectSlotOwner::Camera(pallet)).unwrap();
        assert!(g.queue_script_movement(MovementTask::camera(vec![
            I::Walk { dir: Dir::Right, speed: Speed::Normal }, I::StepEnd])));
        idle_frames(&mut g, 3);
        g.actor.place(12, -1, Direction::Up);
        g.on_arrive(12, -1);
        assert_eq!(g.map.name(), "Route1");
        assert_eq!(g.camera_event_tile(pallet), (13, 40));
        g.spawn_camera_object();
        let route = g.camera_on_map("Route1").unwrap();
        let route_slot = g.object_slot_for(ObjectSlotOwner::Camera(route)).unwrap();
        assert_ne!(pallet, route);
        assert_ne!(pallet_slot, route_slot);
        assert!(g.queue_script_movement(MovementTask::camera(vec![
            I::Walk { dir: Dir::Left, speed: Speed::Normal }, I::StepEnd])));
        assert_eq!(native_observer_registration_count(&g), 2);
        assert_ne!(g.native_movement_channel(pallet_slot), g.native_movement_channel(route_slot));
        assert!(g.object_movement_pending("PalletTown", 127));
        assert!(g.object_movement_pending("Route1", 127));
        idle_frames(&mut g, 4);
        assert_eq!(g.camera_events[pallet].position, (199.0, 640.0));
        assert_eq!(g.camera_events[route].position, (204.0, 640.0));
        assert_eq!(g.camera_events[pallet].facing, Direction::Right);
        assert_eq!(g.camera_events[route].facing, Direction::Left);
        assert_eq!(g.camera_object, Some(g.camera_events[route].position), "old camera cannot overwrite followed instance");
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let auxiliary = saved.auxiliary_objects.as_ref().unwrap();
        let primary = auxiliary.camera.as_ref().unwrap();
        assert_eq!(primary.map, "Route1");
        assert_eq!(primary.object_slot, route_slot as u8);
        assert_eq!(primary.current, (12, 40));
        assert_eq!(auxiliary.additional_cameras.len(), 1);
        assert_eq!(auxiliary.additional_cameras[0].map, "PalletTown");
        assert_eq!(auxiliary.additional_cameras[0].object_slot, pallet_slot as u8);
        assert_eq!(auxiliary.additional_cameras[0].current, (13, 40));
        assert_eq!(auxiliary.additional_cameras[0].initial, (12, 40));
        // Advancing the followed camera refreshes the view without any
        // player arrival, and can unload the old connected-map camera.
        idle_frames(&mut g, 15);
        let mut pan = vec![I::Walk { dir: Dir::Right, speed: Speed::Normal }; 12];
        pan.push(I::StepEnd);
        assert!(g.queue_script_movement(MovementTask::camera(pan)));
        idle_frames(&mut g, 193);
        assert_eq!(g.actor.tile(), (12, 39));
        assert_eq!(g.camera_event_tile(route), (24, 40));
        assert!(g.camera_events[route].active);
        assert!(!g.camera_events[pallet].active, "camera pan itself unloads other events outside the new view");
        let mut restored = game_on("ViridianCity", 10, 10);
        restored.load_save(&saved);
        for (map, slot) in [("PalletTown", pallet_slot), ("Route1", route_slot)] {
            let i = restored.camera_on_map(map).unwrap();
            assert_eq!(restored.object_slot_for(ObjectSlotOwner::Camera(i)), Some(slot));
            assert_eq!(restored.held_state(ObjectSlotOwner::Camera(i)), None);
        }
        assert!(!restored.camera_locked);
        assert_eq!(native_observer_registration_count(&restored), 0, "Continue ResetTasks retires Task50; saved object slots remain");
        assert_eq!(restored.to_save().auxiliary_objects, saved.auxiliary_objects);
        restored.run_stmt_stub("setobjectxy", vec!["LOCALID_CAMERA", "8", "38"]);
        let old = restored.camera_on_map("PalletTown").unwrap();
        assert_eq!(restored.camera_event_tile(old), (13, 40));
        assert_eq!(restored.camera_event_tile(restored.camera_on_map("Route1").unwrap()), (8, 38));
        restored.remove_camera_object();
        assert!(restored.camera_on_map("Route1").is_none());
        assert!(restored.camera_on_map("PalletTown").is_some());
        assert!(restored.object_slot_active(restored.object_slots[pallet_slot]));
        assert!(!restored.object_slot_active(restored.object_slots[route_slot]));
        assert!(!restored.camera_locked);
        // Legacy single-camera saves need not carry the new extra-event field.
        let mut legacy: serde_json::Value = serde_json::from_str(&saved.to_json()).unwrap();
        legacy["auxiliary_objects"].as_object_mut().unwrap().remove("additional_cameras");
        let legacy = SaveState::from_json(&legacy.to_string()).unwrap();
        assert!(legacy.auxiliary_objects.as_ref().unwrap().additional_cameras.is_empty());
        restored.load_save(&legacy);
        assert!(restored.camera_on_map("Route1").is_some());
        assert!(restored.camera_on_map("PalletTown").is_none());
        restored.enter_map("TrainerTower_Lobby", 9, 8);
        assert!(restored.camera_events.is_empty());
        assert!(restored.camera_object.is_none());
    }

    #[test]
    fn field_sprite_lifecycle_keeps_hidden_objects_and_reuses_destroyed_targets() {
        let mut g = game_on("TrainerTower_Lobby", 9, 8);
        idle_frames(&mut g, 1);
        let npc = g.scene_object("LOCALID_TOWER_RECEPTIONIST").unwrap();
        let slot = g.object_slot_for(ObjectSlotOwner::Npc(npc)).unwrap();
        let sprite = g.object_sprite_id(ObjectSlotOwner::Npc(npc)).unwrap();
        let helper = g.camera_helper_sprite.unwrap();
        assert_eq!(g.object_sprite_id(ObjectSlotOwner::Player), Some(0));
        assert_eq!(g.warp_arrow_sprite, Some(63));
        g.hide_object_at("LOCALID_TOWER_RECEPTIONIST", "TrainerTower_Lobby");
        assert!(g.npcs[npc].hidden);
        assert_eq!(g.object_sprite_id(ObjectSlotOwner::Npc(npc)), Some(sprite));
        g.camera_followed_sprite = Some(sprite);
        g.deactivate_object(npc);
        assert_eq!(g.field_sprite_slots[usize::from(sprite)], None);
        assert_eq!(g.camera_followed_sprite, Some(sprite), "native helper retains destroyed sprite ID");
        g.spawn_camera_object();
        let camera = g.camera_on_map("TrainerTower_Lobby").unwrap();
        assert_eq!(g.object_slot_for(ObjectSlotOwner::Camera(camera)), Some(slot));
        assert_eq!(g.object_sprite_id(ObjectSlotOwner::Camera(camera)), Some(sprite));
        assert_eq!(g.camera_helper_sprite, Some(helper));
        g.remove_camera_object();
        assert_eq!(g.field_sprite_slots[usize::from(sprite)], None);
        assert_eq!(g.camera_followed_sprite, Some(0));
        // With no object hole, the helper occupies the next front slot,
        // so a subsequently created object has a different sprite ID.
        g.enter_map("TrainerTower_Lobby", 9, 8);
        g.spawn_camera_object();
        let camera = g.camera_on_map("TrainerTower_Lobby").unwrap();
        let slot = g.object_slot_for(ObjectSlotOwner::Camera(camera)).unwrap();
        assert_ne!(g.object_sprite_id(ObjectSlotOwner::Camera(camera)), Some(slot as u8));
    }

    #[test]
    fn field_sprite_continue_rebuilds_in_physical_order_before_helper() {
        let mut g = game_on("TrainerTower_Lobby", 9, 8);
        idle_frames(&mut g, 1);
        let npc = g.scene_object("LOCALID_TOWER_RECEPTIONIST").unwrap();
        let hole = g.object_slot_for(ObjectSlotOwner::Npc(npc)).unwrap();
        g.deactivate_object(npc);
        g.spawn_camera_object();
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut restored = game_on("PalletTown", 5, 6);
        restored.load_save(&saved);
        let camera = restored.camera_on_map("TrainerTower_Lobby").unwrap();
        assert_eq!(restored.object_slot_for(ObjectSlotOwner::Camera(camera)), Some(hole));
        let mut expected = 0u8;
        for slot in 0..16 {
            if restored.object_slot_active(restored.object_slots[slot]) {
                assert_eq!(restored.object_sprite_ids[slot], Some(expected), "physical slot {slot}");
                expected += 1;
            } else {
                assert_eq!(restored.object_sprite_ids[slot], None);
            }
        }
        assert_eq!(restored.camera_helper_sprite, Some(expected));
        assert_eq!(restored.camera_followed_sprite, restored.object_sprite_id(ObjectSlotOwner::Player));
        assert_eq!(restored.warp_arrow_sprite, Some(63));
        assert!(!restored.camera_locked);
    }

    #[test]
    fn field_shadow_callback_sampling_matches_both_native_sprite_orders() {
        use firered_data::movement::{Dir, Instruction as I, JumpDistance};
        for (early, reuse, csv) in [
            (false, false, include_str!("../../../../../docs/regression-field-shadow-rom/late-order.csv")),
            (true, false, include_str!("../../../../../docs/regression-field-shadow-rom/early-order.csv")),
            (true, true, include_str!("../../../../../docs/regression-field-shadow-rom/reuse-order.csv")),
        ] {
            let mut g = game_on("PalletTown", 6, 8);
            let npc = g.scene_object("LOCALID_PALLET_SIGN_LADY").unwrap();
            let slot = g.object_slot_for(ObjectSlotOwner::Npc(npc)).unwrap();
            let initial = g.shadow_owner_position(ObjectSlotOwner::Npc(npc));
            let rows: Vec<Vec<i32>> = csv.lines().skip(1).map(|line|
                line.split(',').map(|v| v.parse().unwrap()).collect()).collect();
            let jump = I::Jump { dir: Dir::Right, distance: JumpDistance::Normal, turn: None };
            let mut task = MovementTask::new(Some(npc), if reuse { vec![jump, jump, I::StepEnd] } else { vec![jump, I::StepEnd] });
            if reuse {
                task.scripted = true;
                task.object_slot = Some((slot, g.object_slot_generation[slot], g.object_pool_epoch));
            }
            let mut running = vec![task];
            for frame in 1..=20 {
                if early && frame == 4 {
                    // Controlled relocation, matching the native oracle's
                    // order change. Move the arrow reservation out of the way.
                    let arrow = g.warp_arrow_sprite.unwrap();
                    g.field_sprite_slots[usize::from(arrow)] = None;
                    g.field_sprite_slots[61] = Some(FieldSpriteOwner::WarpArrow);
                    g.warp_arrow_sprite = Some(61);
                    g.release_object_sprite(slot);
                    g.field_sprite_slots[63] = Some(FieldSpriteOwner::Object(slot));
                    g.object_sprite_ids[slot] = Some(63);
                }
                g.capture_field_shadow_samples();
                running = g.tick_movement_sprite_pass(running);
                g.tick_field_shadows();
                let r = &rows[frame];
                let position = g.shadow_owner_position(ObjectSlotOwner::Npc(npc));
                assert_eq!(position.0 - initial.0, r[2] - rows[0][2], "owner pixels {early}, {frame}");
                assert_eq!(g.npcs[npc].jump_z, r[4], "owner arc {early}, {frame}");
                assert_eq!(g.object_has_shadow[slot], r[5] != 0, "owner flag {early}, {frame}");
                assert_eq!(!g.field_shadows.is_empty(), r[7] != 0, "effect lifetime {early}, {frame}");
                if let Some(shadow) = g.field_shadows.first() {
                    if reuse && frame == 17 {
                        assert_eq!(shadow.position, (r[8], r[9]), "new native sprite retains literal creation origin");
                    } else {
                        assert_eq!(shadow.position.0 - initial.0, r[8] - rows[0][2], "sample x {early}, {frame}");
                        assert_eq!(shadow.position.1 - initial.1, r[9] - rows[0][3], "sample y {early}, {frame}");
                    }
                }
            }
        }
    }

    #[test]
    fn movement_sprite_pass_reuses_shadow_freed_before_later_callback_without_running_replacement_twice() {
        use firered_data::movement::{Dir, Instruction as I, JumpDistance};
        let mut g = game_on("TrainerTower_Lobby", 9, 8);
        idle_frames(&mut g, 1);
        let npc = g.scene_object("LOCALID_TOWER_RECEPTIONIST").unwrap();
        g.spawn_camera_object();
        let camera = g.camera_on_map("TrainerTower_Lobby").unwrap();
        for (owner,id) in [(ObjectSlotOwner::Npc(npc),61), (ObjectSlotOwner::Camera(camera),62)] {
            let slot = g.object_slot_for(owner).unwrap();
            g.release_object_sprite(slot);
            g.field_sprite_slots[id] = Some(FieldSpriteOwner::Object(slot));
            g.object_sprite_ids[slot] = Some(id as u8);
        }
        g.start_shadow(ObjectSlotOwner::Npc(npc), g.npcs[npc].tile(), Direction::Down, 0);
        assert_eq!(g.field_shadows[0].sprite_id, 60);
        g.end_shadow(ObjectSlotOwner::Npc(npc));
        let mut jump = MovementTask::camera(vec![
            I::Jump { dir: Dir::Right, distance: JumpDistance::Normal, turn: None }, I::StepEnd]);
        jump.camera_event = Some(camera);
        // Put the later callback first in the input Vec; sprite ID determines
        // execution order, not movement registration/Vec order.
        let tasks = vec![jump, MovementTask::new(Some(npc), vec![I::StepEnd])];
        g.capture_field_shadow_samples();
        let tasks = g.tick_movement_sprite_pass(tasks);
        assert_eq!(g.field_shadows.len(), 1);
        assert_eq!(g.field_shadows[0].local_id, 127);
        assert_eq!(g.field_shadows[0].sprite_id, 60, "earlier callback frees slot before later allocation");
        assert_eq!(g.field_shadows[0].position, (0, 0), "replacement below cursor waits for next pass");
        g.tick_field_shadows();
        assert_eq!(g.field_shadows[0].position, (0, 0), "fallback effect pass cannot execute replacement twice");
        let before = g.shadow_owner_position(ObjectSlotOwner::Camera(camera));
        g.capture_field_shadow_samples();
        let _ = g.tick_movement_sprite_pass(tasks);
        assert_eq!(g.field_shadows[0].position, (before.0, before.1 + g.field_shadows[0].info.y_offset), "next early callback samples before owner moves again");
    }

    #[test]
    fn field_shadow_scripted_jump_draws_native_mask_at_ground_level_and_releases_on_landing() {
        use firered_data::movement::{Dir, Instruction as I, JumpDistance};
        let mut g = game_on("PalletTown", 5, 6);
        assert!(g.queue_script_movement(MovementTask::new(None, vec![
            I::Jump { dir: Dir::Down, distance: JumpDistance::InPlace, turn: None }, I::StepEnd])));
        idle_frames(&mut g, 6);
        assert!(g.player_jump_z < 0);
        assert_eq!(g.field_shadows.len(), 1);
        let shadow = &g.field_shadows[0];
        let sprite_id = shadow.sprite_id;
        assert_eq!(sprite_id, 62);
        assert_eq!(shadow.position, (88, 108), "shadow stays on ground while owner y2 rises");
        assert_eq!(shadow.info, firered_data::field_shadows::ShadowInfo { height: 32, size: 1, y_offset: 12 });
        let config = dotzuki_engine::render_config::RenderConfig::new(240, 160);
        let mut fb = FrameBuffer::new(config, Rgba::WHITE);
        g.draw_field_shadow(&mut fb, shadow, 0, 0);
        assert_eq!(fb.data.chunks_exact(4).filter(|p| p[..3] == [0, 0, 0]).count(), 64,
            "native medium mask has 64 opaque black pixels");
        assert_eq!(fb.get_pixel(88, 107), Some(Rgba::BLACK));
        assert_eq!(fb.get_pixel(88, 96), Some(Rgba::WHITE), "shadow is below the sprite ground centre");
        idle_frames(&mut g, 20);
        assert!(g.field_shadows.is_empty());
        assert_eq!(g.field_sprite_slots[usize::from(sprite_id)], None);
        assert!(!g.object_has_shadow[0]);
    }

    #[test]
    fn field_shadow_camera_jump_moves_camera_without_touching_player() {
        use firered_data::movement::{Dir, Instruction as I, JumpDistance};
        let mut g = game_on("PalletTown", 5, 6);
        g.spawn_camera_object();
        let camera = g.camera_on_map("PalletTown").unwrap();
        let player = (g.actor.px(), g.actor.py());
        assert!(g.queue_script_movement(MovementTask::camera(vec![
            I::Jump { dir: Dir::Right, distance: JumpDistance::Normal, turn: None }, I::StepEnd])));
        idle_frames(&mut g, 6);
        assert!(g.camera_events[camera].position.0 > player.0);
        assert_eq!(g.camera_event_tile(camera), (6, 6), "jump issues currentCoords before interpolated pixels arrive");
        assert_eq!((g.actor.px(), g.actor.py()), player);
        assert_eq!(g.player_jump_z, 0);
        assert!(g.field_shadows.iter().any(|s| s.local_id == 127));
        idle_frames(&mut g, 20);
        assert_eq!(g.camera_events[camera].position, (player.0 + 16.0, player.1));
        assert!(g.field_shadows.is_empty());
    }

    #[test]
    fn field_shadow_npc_landing_does_not_clear_a_concurrent_player_arc() {
        use firered_data::movement::{Dir, Instruction as I, JumpDistance};
        let mut g = game_on("TrainerTower_Lobby", 9, 8);
        idle_frames(&mut g, 1);
        let npc = g.scene_object("LOCALID_TOWER_RECEPTIONIST").unwrap();
        assert!(g.queue_script_movement(MovementTask::new(None, vec![
            I::Jump { dir: Dir::Right, distance: JumpDistance::Far, turn: None }, I::StepEnd])));
        assert!(g.queue_script_movement(MovementTask::new(Some(npc), vec![
            I::Jump { dir: Dir::Down, distance: JumpDistance::InPlace, turn: None }, I::StepEnd])));
        idle_frames(&mut g, 18);
        assert_eq!(g.npcs[npc].jump_z, 0);
        assert!(g.player_jump_z < 0, "short NPC jump cannot clear longer player's y2");
        assert_eq!(g.field_shadows.iter().filter(|s| s.local_id == 255).count(), 1);
        assert_eq!(g.field_shadows.len(), 1);
        idle_frames(&mut g, 20);
        assert!(g.field_shadows.is_empty());
    }

    #[test]
    fn field_shadow_small_object_uses_native_main_sprite_height_and_owner_removal_stops_it() {
        let mut g = game_on("TrainerTower_Lobby", 9, 8);
        idle_frames(&mut g, 1);
        let npc = g.scene_object("LOCALID_TOWER_RECEPTIONIST").unwrap();
        // Native poke-ball graphics are 16 high; main sprite y shifts +8,
        // and the shadow's data[3] offset is +4, still at ground y +12.
        g.npcs[npc].sprite_name = "item_ball".into();
        g.npcs[npc].graphics_id = firered_data::object_graphics::ObjectGraphics::shared()
            .num("OBJ_EVENT_GFX_ITEM_BALL");
        let from = g.npcs[npc].tile();
        g.start_shadow(ObjectSlotOwner::Npc(npc), from, Direction::Down, 0);
        g.tick_field_shadows();
        let shadow = &g.field_shadows[0];
        let sprite_id = shadow.sprite_id;
        assert_eq!(shadow.info.height, 16);
        assert_eq!(shadow.info.size, 0);
        assert_eq!(g.shadow_owner_position(ObjectSlotOwner::Npc(npc)).1, from.1 * MT + 8);
        assert_eq!(shadow.position.1, from.1 * MT + 12);
        g.hide_object_at("LOCALID_TOWER_RECEPTIONIST", "TrainerTower_Lobby");
        g.tick_field_shadows();
        assert_eq!(g.field_shadows.len(), 1, "native shadow callback does not test owner invisible");
        g.deactivate_object(npc);
        g.tick_field_shadows();
        assert!(g.field_shadows.is_empty());
        assert_eq!(g.field_sprite_slots[usize::from(sprite_id)], None);
    }

    #[test]
    fn field_shadow_setobjectxy_clears_native_shadow_flag_and_stops_cancelled_jump_effect() {
        use firered_data::movement::{Dir, Instruction as I, JumpDistance};
        let mut g = game_on("TrainerTower_Lobby", 9, 8);
        idle_frames(&mut g, 1);
        let npc = g.scene_object("LOCALID_TOWER_RECEPTIONIST").unwrap();
        let slot = g.object_slot_for(ObjectSlotOwner::Npc(npc)).unwrap();
        assert!(g.queue_script_movement(MovementTask::new(Some(npc), vec![
            I::Jump { dir: Dir::Down, distance: JumpDistance::InPlace, turn: None }, I::Delay(1), I::StepEnd])));
        idle_frames(&mut g, 6);
        assert!(g.object_has_shadow[slot]);
        let sprite = g.field_shadows[0].sprite_id;
        g.run_stmt_stub("setobjectxy", vec!["LOCALID_TOWER_RECEPTIONIST", "8", "7"]);
        assert!(!g.object_has_shadow[slot], "MoveObjectEventToMapCoords resets field-effect flags");
        g.tick_field_shadows();
        assert!(g.field_shadows.is_empty());
        assert_eq!(g.field_sprite_slots[usize::from(sprite)], None);
        idle_frames(&mut g, 20);
        assert!(g.field_shadows.is_empty(), "cancelled held jump cannot leave an immortal shadow");
    }

    #[test]
    fn field_shadow_allocation_failure_and_grass_stop_keep_has_shadow_until_action_ends() {
        let mut g = game_on("PalletTown", 5, 6);
        loop {
            let before = g.dust.len(); g.spawn_dust(5, 6);
            if g.dust.len() == before { break; }
        }
        g.start_shadow(ObjectSlotOwner::Player, (5, 6), Direction::Down, 0);
        assert!(g.object_has_shadow[0]);
        assert!(g.field_shadows.is_empty());
        for _ in 0..DUST_FRAMES { g.tick_dust(); }
        g.start_shadow(ObjectSlotOwner::Player, (5, 6), Direction::Down, 0);
        assert!(g.field_shadows.is_empty(), "DoShadowFieldEffect does not retry while hasShadow is set");
        g.end_shadow(ObjectSlotOwner::Player);
        g.start_shadow(ObjectSlotOwner::Player, (5, 6), Direction::Down, 0);
        assert_eq!(g.field_shadows.len(), 1);
        g.enter_map("Route1", 12, 7);
        assert!(g.field_shadows.is_empty());
        g.start_shadow(ObjectSlotOwner::Player, (12, 7), Direction::Down, 0);
        let sprite_id = g.field_shadows[0].sprite_id;
        g.tick_field_shadows();
        assert!(g.field_shadows.is_empty(), "current grass stops the sprite");
        assert!(g.object_has_shadow[0], "effect stop does not clear the object's flag");
        assert_eq!(g.field_sprite_slots[usize::from(sprite_id)], None);
    }

    #[test]
    fn grass_departure_callback_matches_native_early_and_late_sprite_orders() {
        use firered_data::movement::{Dir, Instruction as I, JumpDistance, Speed};
        for (instruction, relocate, early, csv) in [
            (I::Jump { dir: Dir::Left, distance: JumpDistance::Normal, turn: None }, 4, false,
             include_str!("../../../../../docs/regression-field-effect-animation-rom/late-grass-order.csv")),
            (I::Jump { dir: Dir::Left, distance: JumpDistance::Normal, turn: None }, 4, true,
             include_str!("../../../../../docs/regression-field-effect-animation-rom/early-grass-order.csv")),
            (I::Walk { dir: Dir::Left, speed: Speed::Normal }, 4, false,
             include_str!("../../../../../docs/regression-field-effect-animation-rom/late-walk-grass-order.csv")),
            (I::Walk { dir: Dir::Left, speed: Speed::Normal }, 4, true,
             include_str!("../../../../../docs/regression-field-effect-animation-rom/early-walk-grass-order.csv")),
            (I::Slide(Dir::Left), 1, false,
             include_str!("../../../../../docs/regression-field-effect-animation-rom/late-slide-grass-order.csv")),
            (I::Slide(Dir::Left), 1, true,
             include_str!("../../../../../docs/regression-field-effect-animation-rom/early-slide-grass-order.csv")),
            (I::Jump { dir: Dir::Left, distance: JumpDistance::Far, turn: None }, 4, false,
             include_str!("../../../../../docs/regression-field-effect-animation-rom/late-far-grass-order.csv")),
            (I::Jump { dir: Dir::Left, distance: JumpDistance::Far, turn: None }, 4, true,
             include_str!("../../../../../docs/regression-field-effect-animation-rom/early-far-grass-order.csv")),
        ] {
            let mut g = game_on("Route1", 17, 16);
            let npc = g.npcs.iter().position(|n| n.active && n.tile() == (19, 16)).unwrap();
            let slot = g.object_slot_for(ObjectSlotOwner::Npc(npc)).unwrap();
            g.clear_grass_rustles();
            g.spawn_grass_rustle(19, 16, (19, 16), RustleOwner::Npc(npc), true);
            let old = g.grass_rustles[0].sprite_id;
            assert_eq!(g.field_sprite_slots[57], None);
            g.field_sprite_slots[usize::from(old)] = None;
            g.field_sprite_slots[57] = Some(FieldSpriteOwner::TallGrass);
            g.grass_rustles[0].sprite_id = 57;
            for _ in 0..11 { g.grass_rustles[0].animation.advance(); }
            assert!(g.grass_rustles[0].animation.ended());
            let mut tasks = vec![MovementTask::new(Some(npc), vec![
                instruction, I::StepEnd])];
            for line in csv.lines().skip(2) {
                let row: Vec<i32> = line.split(',').map(|v| v.parse().unwrap()).collect();
                if early && row[0] == relocate {
                    let owner = g.object_sprite_ids[slot].unwrap();
                    assert_eq!(g.field_sprite_slots[61], None);
                    g.field_sprite_slots[usize::from(owner)] = None;
                    g.field_sprite_slots[61] = Some(FieldSpriteOwner::Object(slot));
                    g.object_sprite_ids[slot] = Some(61);
                }
                g.capture_field_shadow_samples();
                tasks = g.tick_movement_sprite_pass(tasks);
                g.tick_pending_grass();
                let (current, previous) = g.object_movement_coords[slot]
                    .unwrap_or_else(|| (g.npcs[npc].tile(), g.npcs[npc].tile()));
                assert_eq!(current, (row[2] - 7, row[3] - 7), "owner current {instruction:?}, frame {}", row[0]);
                assert_eq!(previous, (row[4] - 7, row[5] - 7), "owner previous {instruction:?}, frame {}", row[0]);
                let grass = g.grass_rustles.iter().find(|r| r.sprite_id == 57);
                assert_eq!(grass.is_some(), row[6] != 0, "alive early={early}, frame {}", row[0]);
                if let Some(r) = grass {
                    assert_eq!(r.flag, row[7] != 0, "flag early={early}, frame {}", row[0]);
                    assert_eq!(r.animation.ended(), row[8] != 0);
                    // The fixture samples owner coords after the whole native frame;
                    // a lower-ID grass callback observes the preceding owner state.
                    let sampled = if early && row[0] >= relocate {
                        csv.lines().nth(row[0] as usize).unwrap().split(',')
                            .map(|v| v.parse::<i32>().unwrap()).collect::<Vec<_>>()
                    } else { row.clone() };
                    assert_eq!(r.owner_cur, (sampled[2] - 7, sampled[3] - 7), "current early={early}, frame {}", row[0]);
                    assert_eq!(r.owner_prev, (sampled[4] - 7, sampled[5] - 7), "previous early={early}, frame {}", row[0]);
                }
                assert_eq!(g.field_sprite_slots[57], (row[6] != 0).then_some(FieldSpriteOwner::TallGrass));
            }
        }
    }

    #[test]
    fn held_steps_match_native_pixel_profiles_and_finish_for_player_npc_camera() {
        use firered_data::movement::{Dir, Instruction as I, Speed};
        for (speed, csv) in [
            (Speed::Slowest, include_str!("../../../../../docs/regression-field-step-speed-rom/slowest.csv")),
            (Speed::Slower, include_str!("../../../../../docs/regression-field-step-speed-rom/slower.csv")),
            (Speed::Slow, include_str!("../../../../../docs/regression-field-step-speed-rom/slow.csv")),
            (Speed::Normal, include_str!("../../../../../docs/regression-field-step-speed-rom/normal.csv")),
            (Speed::Fast, include_str!("../../../../../docs/regression-field-step-speed-rom/fast.csv")),
            (Speed::Fast2, include_str!("../../../../../docs/regression-field-step-speed-rom/fast2.csv")),
            (Speed::Faster, include_str!("../../../../../docs/regression-field-step-speed-rom/faster.csv")),
            (Speed::Fastest, include_str!("../../../../../docs/regression-field-step-speed-rom/fastest.csv")),
        ] {
            for target in 0..3 {
                let mut g = game_on("Route1", 19, 16);
                let npc = g.npcs.iter().position(|n| n.active && n.tile() == (19, 16)).unwrap();
                let mut camera = None;
                let seq = vec![I::Walk { dir: Dir::Left, speed }, I::StepEnd];
                let task = match target {
                    0 => MovementTask::new(None, seq),
                    1 => MovementTask::new(Some(npc), seq),
                    _ => {
                        g.spawn_camera_object();
                        camera = g.camera_on_map("Route1");
                        let mut task = MovementTask::camera(seq);
                        task.camera_event = camera;
                        task
                    }
                };
                let origin = (19.0 * MT as f32, 16.0 * MT as f32);
                let mut tasks = vec![task];
                for line in csv.lines().skip(2) {
                    let row: Vec<i32> = line.split(',').map(|v| v.parse().unwrap()).collect();
                    g.capture_field_shadow_samples();
                    tasks = g.tick_movement_sprite_pass(tasks);
                    g.tick_pending_grass();
                    g.tick_pending_dust();
                    let position = match target {
                        0 => (g.actor.px(), g.actor.py()),
                        1 => (g.npcs[npc].px, g.npcs[npc].py),
                        _ => g.camera_events[camera.unwrap()].position,
                    };
                    assert_eq!(position, (origin.0 + row[1] as f32, origin.1 + row[2] as f32),
                        "{speed:?}, target={target}, frame {}",row[0]);
                    assert_eq!(tasks.is_empty(), row[5] != 0, "completion {speed:?}, target={target}, frame {}",row[0]);
                }
            }
        }
    }

    #[test]
    fn hidden_camera_movements_match_native_coords_and_suppress_ground_effects() {
        use firered_data::movement::{Dir, Instruction as I, JumpDistance, Speed};
        for (instruction, early, csv) in [
            (I::Walk { dir: Dir::Left, speed: Speed::Normal }, false, include_str!("../../../../../docs/regression-field-effect-animation-rom/camera-late-walk-coords.csv")),
            (I::Walk { dir: Dir::Left, speed: Speed::Normal }, true, include_str!("../../../../../docs/regression-field-effect-animation-rom/camera-early-walk-coords.csv")),
            (I::Slide(Dir::Left), false, include_str!("../../../../../docs/regression-field-effect-animation-rom/camera-late-slide-coords.csv")),
            (I::Slide(Dir::Left), true, include_str!("../../../../../docs/regression-field-effect-animation-rom/camera-early-slide-coords.csv")),
            (I::PlayerRun(Dir::Left), false, include_str!("../../../../../docs/regression-field-effect-animation-rom/camera-late-run-coords.csv")),
            (I::PlayerRun(Dir::Left), true, include_str!("../../../../../docs/regression-field-effect-animation-rom/camera-early-run-coords.csv")),
            (I::Jump { dir: Dir::Left, distance: JumpDistance::Normal, turn: None }, false, include_str!("../../../../../docs/regression-field-effect-animation-rom/camera-late-jump-coords.csv")),
            (I::Jump { dir: Dir::Left, distance: JumpDistance::Normal, turn: None }, true, include_str!("../../../../../docs/regression-field-effect-animation-rom/camera-early-jump-coords.csv")),
            (I::Jump { dir: Dir::Left, distance: JumpDistance::Far, turn: None }, false, include_str!("../../../../../docs/regression-field-effect-animation-rom/camera-late-far-coords.csv")),
            (I::Jump { dir: Dir::Left, distance: JumpDistance::Far, turn: None }, true, include_str!("../../../../../docs/regression-field-effect-animation-rom/camera-early-far-coords.csv")),
        ] {
            let mut g = game_on("Route1", 19, 16);
            g.spawn_camera_object();
            let camera = g.camera_on_map("Route1").unwrap();
            let slot = g.object_slot_for(ObjectSlotOwner::Camera(camera)).unwrap();
            g.clear_grass_rustles();
            if early {
                let old = g.object_sprite_ids[slot].unwrap();
                g.field_sprite_slots[usize::from(old)] = None;
                assert_eq!(g.field_sprite_slots[61], None);
                g.field_sprite_slots[61] = Some(FieldSpriteOwner::Object(slot));
                g.object_sprite_ids[slot] = Some(61);
            }
            let origin = g.camera_events[camera].position;
            let mut movement = MovementTask::camera(vec![instruction, I::StepEnd]);
            movement.camera_event = Some(camera);
            let mut tasks = vec![movement];
            for line in csv.lines().skip(2) {
                let row: Vec<i32> = line.split(',').map(|v| v.parse().unwrap()).collect();
                g.capture_field_shadow_samples();
                tasks = g.tick_movement_sprite_pass(tasks);
                g.tick_pending_grass();
                g.tick_pending_dust();
                assert_eq!(g.camera_events[camera].current, (row[1]-7, row[2]-7), "{instruction:?}, early={early}, frame {}", row[0]);
                if matches!(instruction, I::Walk { .. } | I::Slide(_) | I::PlayerRun(_)) {
                    assert_eq!(g.camera_events[camera].position, (origin.0 + row[5] as f32, origin.1 + row[6] as f32));
                }
                assert!(g.grass_rustles.is_empty(), "hidden local-127 skips DoFlaggedGroundEffects");
                assert!(g.dust.is_empty(), "camera landing cannot create grass impact");
            }
            assert_eq!(g.actor.tile(), (19, 16), "camera action cannot move the player");
            assert!(!g.player_script_run);
        }
    }

    #[test]
    fn landing_impact_keeps_existing_owner_grass_animation_and_identity() {
        let mut g = game_on("Route1", 18, 16);
        g.clear_grass_rustles();
        g.spawn_grass_rustle(18, 16, (19, 16), RustleOwner::Player, false);
        for _ in 0..12 { g.tick_grass_rustles(); }
        let original = g.grass_rustles[0].clone();
        g.spawn_jump_grass((18, 16), RustleOwner::Player);
        assert_eq!(g.grass_rustles.len(), 1, "FindTallGrassFieldEffectSpriteId suppresses only the grass birth");
        let retained = &g.grass_rustles[0];
        assert_eq!(retained.sprite_id, original.sprite_id);
        assert_eq!(retained.identity, original.identity);
        assert_eq!(retained.animation.command(), original.animation.command());
        assert_eq!(retained.animation.delay(), original.animation.delay());
        assert!(!retained.spawn, "existing normal grass must not seek command 4");
        assert_eq!(g.dust.len(), 1, "independent landing impact still starts");
        assert_eq!(g.dust[0].impact,firered_data::jump_landing::JumpImpact::TallGrass);
        assert_ne!(g.dust[0].sprite_id, retained.sprite_id);
        let mut bare = game_on("PalletTown", 5, 6);
        assert!(!FireRedGame::is_tall_grass_behavior(bare.map.behavior_at(5, 6)));
        bare.spawn_jump_grass((5, 6), RustleOwner::Player);
        assert!(bare.dust.is_empty(), "non-grass landing does not create grass impact");
    }

    #[test]
    fn jump_landing_grass_and_impact_match_native_sprite_order_lifecycles() {
        use firered_data::movement::{Dir, Instruction as I, JumpDistance};
        for (distance, early, grass_csv, impact_csv) in [
            (JumpDistance::Normal, false,
             include_str!("../../../../../docs/regression-field-effect-animation-rom/late-jump-grass-birth.csv"),
             include_str!("../../../../../docs/regression-field-effect-animation-rom/late-jump-impact.csv")),
            (JumpDistance::Normal, true,
             include_str!("../../../../../docs/regression-field-effect-animation-rom/early-jump-grass-birth.csv"),
             include_str!("../../../../../docs/regression-field-effect-animation-rom/early-jump-impact.csv")),
            (JumpDistance::Far, false,
             include_str!("../../../../../docs/regression-field-effect-animation-rom/late-far-grass-birth.csv"),
             include_str!("../../../../../docs/regression-field-effect-animation-rom/late-far-impact.csv")),
            (JumpDistance::Far, true,
             include_str!("../../../../../docs/regression-field-effect-animation-rom/early-far-grass-birth.csv"),
             include_str!("../../../../../docs/regression-field-effect-animation-rom/early-far-impact.csv")),
        ] {
            let mut g = game_on("Route1", 17, 16);
            let npc = g.npcs.iter().position(|n| n.active && n.tile() == (19, 16)).unwrap();
            let slot = g.object_slot_for(ObjectSlotOwner::Npc(npc)).unwrap();
            g.clear_grass_rustles();
            for id in 61..64 { g.field_sprite_slots[id] = Some(FieldSpriteOwner::CameraHelper); }
            if early {
                let old = g.object_sprite_ids[slot].unwrap();
                g.field_sprite_slots[usize::from(old)] = None;
                g.field_sprite_slots[61] = Some(FieldSpriteOwner::Object(slot));
                g.object_sprite_ids[slot] = Some(61);
            }
            let mut tasks = vec![MovementTask::new(Some(npc), vec![
                I::Jump { dir: Dir::Left, distance, turn: None }, I::StepEnd])];
            for (grass_line, impact_line) in grass_csv.lines().skip(2).zip(impact_csv.lines().skip(2)) {
                let grass: Vec<u8> = grass_line.split(',').map(|v| v.parse().unwrap()).collect();
                let impact: Vec<u8> = impact_line.split(',').map(|v| v.parse().unwrap()).collect();
                g.capture_field_shadow_samples();
                tasks = g.tick_movement_sprite_pass(tasks);
                g.tick_pending_grass();
                g.tick_pending_dust();
                let actual_grass = if let Some(r) = g.grass_rustles.first() {
                    assert!(r.spawn);
                    [r.sprite_id, r.animation.command(), r.animation.delay(), u8::from(r.animation.beginning()),
                        u8::from(r.animation.ended()), u8::from(r.flag)]
                } else { [64, 0, 0, 0, 0, 0] };
                assert_eq!(&actual_grass[..], &grass[1..], "grass {distance:?}, early={early}, frame {}", grass[0]);
                let actual_impact = if let Some(d) = g.dust.first() {
                    assert_eq!(d.impact,firered_data::jump_landing::JumpImpact::TallGrass);
                    [d.sprite_id, d.animation.command(), d.animation.delay(), u8::from(d.animation.beginning()), u8::from(d.animation.ended())]
                } else { [64, 0, 0, 0, 0] };
                assert_eq!(&actual_impact[..], &impact[1..], "impact {distance:?}, early={early}, frame {}", impact[0]);
                if u32::from(impact[0]) >= distance.frames() {
                    assert_eq!(g.field_sprite_slots[60], (impact[1] != 64).then_some(FieldSpriteOwner::Dust));
                }
            }
            assert!(g.dust.is_empty());
            assert_eq!(g.grass_rustles.len(), 1, "ended grass stays until owner leaves");
        }
    }

    #[test]
    fn held_walk_and_slide_create_grass_at_native_birth_callback_boundary() {
        use firered_data::movement::{Dir, Instruction as I, Speed};
        for (instruction, early, csv) in [
            (I::Walk { dir: Dir::Left, speed: Speed::Normal }, false,
             include_str!("../../../../../docs/regression-field-effect-animation-rom/late-walk-grass-birth.csv")),
            (I::Walk { dir: Dir::Left, speed: Speed::Normal }, true,
             include_str!("../../../../../docs/regression-field-effect-animation-rom/early-walk-grass-birth.csv")),
            (I::Slide(Dir::Left), false,
             include_str!("../../../../../docs/regression-field-effect-animation-rom/late-slide-grass-birth.csv")),
            (I::Slide(Dir::Left), true,
             include_str!("../../../../../docs/regression-field-effect-animation-rom/early-slide-grass-birth.csv")),
        ] {
            let mut g = game_on("Route1", 17, 16);
            let npc = g.npcs.iter().position(|n| n.active && n.tile() == (19, 16)).unwrap();
            let slot = g.object_slot_for(ObjectSlotOwner::Npc(npc)).unwrap();
            g.clear_grass_rustles();
            // Reproduce the oracle's occupied tail so native-style allocation
            // creates slot 59. These reservations have no effect callback.
            for id in 60..64 { g.field_sprite_slots[id] = Some(FieldSpriteOwner::CameraHelper); }
            if early {
                let old = g.object_sprite_ids[slot].unwrap();
                g.field_sprite_slots[usize::from(old)] = None;
                g.field_sprite_slots[61] = Some(FieldSpriteOwner::Object(slot));
                g.object_sprite_ids[slot] = Some(61);
            }
            let mut tasks = vec![MovementTask::new(Some(npc), vec![instruction, I::StepEnd])];
            for line in csv.lines().skip(2) {
                let row: Vec<u8> = line.split(',').map(|v| v.parse().unwrap()).collect();
                g.capture_field_shadow_samples();
                tasks = g.tick_movement_sprite_pass(tasks);
                g.tick_pending_grass();
                let r = g.grass_rustles.iter().find(|r| r.identity.0 == 2 && (r.tx, r.ty) == (18, 16)).unwrap();
                assert_eq!(r.sprite_id, row[1]);
                assert!(!r.spawn);
                assert_eq!(r.animation.command(), row[2], "{instruction:?}, early={early}, frame {}", row[0]);
                assert_eq!(r.animation.delay(), row[3]);
                assert_eq!(r.animation.beginning(), row[4] != 0);
                assert_eq!(r.animation.ended(), row[5] != 0);
                assert_eq!(r.flag, row[6] != 0);
                assert_eq!(g.grass_rustles.len(), 1, "one birth per held action");
                assert_eq!(g.field_callback_cursor, None);
            }
        }
    }

    #[test]
    fn scripted_player_step_grass_uses_logical_coords_without_actor_walk() {
        use firered_data::movement::{Dir, Instruction as I, Speed};
        for instruction in [I::Walk { dir: Dir::Left, speed: Speed::Normal }, I::Slide(Dir::Left)] {
            let mut g = game_on("Route1", 19, 16);
            g.clear_grass_rustles();
            g.spawn_grass_rustle(19, 16, (19, 16), RustleOwner::Player, true);
            let sprite = g.grass_rustles[0].sprite_id;
            for _ in 0..11 { g.grass_rustles[0].animation.advance(); }
            let mut tasks = vec![MovementTask::new(None, vec![instruction, I::StepEnd])];
            for frame in 1..=instruction.frames() + 1 {
                g.capture_field_shadow_samples();
                tasks = g.tick_movement_sprite_pass(tasks);
                g.tick_pending_grass();
                let grass = g.grass_rustles.iter().find(|r| r.sprite_id == sprite);
                if frame <= instruction.frames() {
                    let r = grass.unwrap();
                    assert_eq!(r.owner_cur, (18, 16));
                    assert_eq!(r.owner_prev, if frame < instruction.frames() { (19, 16) } else { (18, 16) });
                    assert_eq!(r.flag, frame == instruction.frames());
                } else { assert!(grass.is_none()); }
            }
            assert_eq!(g.object_movement_coords[0], None);
        }
    }

    #[test]
    fn grass_callbacks_match_both_native_cpu_animation_lifecycles() {
        for (spawn, csv) in [
            (false, include_str!("../../../../../docs/regression-field-effect-animation-rom/grass.csv")),
            (true, include_str!("../../../../../docs/regression-field-effect-animation-rom/grass_seek.csv")),
        ] {
            let mut g = game_on("Route1", 12, 8);
            g.clear_grass_rustles();
            g.spawn_grass_rustle(12, 7, (12, 7), RustleOwner::Player, spawn);
            let sprite = g.grass_rustles[0].sprite_id;
            g.grass_rustles[0].flag = true; // same controlled already-left state as ROM probe
            for line in csv.lines().skip(1) {
                let row: Vec<u8> = line.split(',').map(|v| v.parse().unwrap()).collect();
                if row[0] != 0 {
                    idle_frames(&mut g, 1);
                    g.tick_pending_grass(); // normal frame already executed this callback
                }
                let actual = if let Some(r) = g.grass_rustles.iter().find(|r| r.sprite_id == sprite) {
                    [1, r.animation.command(), r.animation.delay(), u8::from(r.animation.beginning()), u8::from(r.animation.ended())]
                } else { [0; 5] };
                assert_eq!(&actual[..], &row[1..], "spawn={spawn}, native frame {}", row[0]);
                assert_eq!(g.field_sprite_slots[usize::from(sprite)], (row[1] != 0).then_some(FieldSpriteOwner::TallGrass));
            }
        }
    }

    #[test]
    fn dust_sprite_callbacks_match_native_cpu_lifecycle_without_fallback_double_tick() {
        let mut g = game_on("PalletTown", 5, 6);
        g.spawn_dust(5, 6);
        let sprite = g.dust[0].sprite_id;
        for line in include_str!("../../../../../docs/regression-field-effect-animation-rom/dust.csv").lines().skip(1) {
            let row: Vec<u8> = line.split(',').map(|v| v.parse().unwrap()).collect();
            if row[0] != 0 {
                idle_frames(&mut g, 1);
                // The normal frame already ran this callback; another fallback
                // must not advance it or release its replacement twice.
                g.tick_pending_dust();
            }
            let actual = if let Some(d) = g.dust.iter().find(|d| d.sprite_id == sprite) {
                [1, d.animation.command(), d.animation.delay(), u8::from(d.animation.beginning()), u8::from(d.animation.ended())]
            } else { [0; 5] };
            assert_eq!(&actual[..], &row[1..], "native frame {}", row[0]);
            assert_eq!(g.field_sprite_slots[usize::from(sprite)], (row[1] != 0).then_some(FieldSpriteOwner::Dust));
        }
    }

    #[test]
    fn field_effect_pool_allocates_from_tail_and_dust_instances_expire_independently() {
        let mut g = game_on("Route1", 12, 7);
        g.clear_grass_rustles();
        g.spawn_grass_rustle(12, 7, (12, 7), RustleOwner::Player, true);
        assert_eq!(g.grass_rustles.len(), 1);
        let grass = g.grass_rustles[0].sprite_id;
        assert_eq!(grass, 62, "player arrow already occupies 63");
        let occupied = g.field_sprite_slots.iter().flatten().count();
        g.spawn_grass_rustle(12, 7, (12, 7), RustleOwner::Player, true);
        assert_eq!(g.field_sprite_slots.iter().flatten().count(), occupied, "dedup allocates no second sprite");
        g.spawn_dust(10, 11);
        assert_eq!(g.dust[0].sprite_id, 61);
        for _ in 0..8 { g.tick_dust(); }
        g.spawn_dust(11, 11);
        assert_eq!(g.dust.iter().map(|d| (d.sprite_id, d.frame)).collect::<Vec<_>>(), vec![(61, 8), (60, 0)]);
        assert_eq!(g.field_sprite_order(0).iter().filter(|s| matches!(s, FieldSprite::Dust(_))).count(), 2);
        for _ in 0..18 { g.tick_dust(); }
        assert_eq!(g.dust.len(), 1);
        assert_eq!(g.dust[0].sprite_id, 60);
        assert_eq!(g.field_sprite_slots[61], None);
        assert_eq!(g.field_sprite_slots[60], Some(FieldSpriteOwner::Dust));
        for _ in 0..8 { g.tick_dust(); }
        assert!(g.dust.is_empty());
        assert_eq!(g.field_sprite_slots[60], None);
        g.grass_rustles[0].flag = true;
        for _ in 0..12 { g.tick_grass_rustles(); }
        assert!(g.grass_rustles.is_empty());
        assert_eq!(g.field_sprite_slots[usize::from(grass)], None);
        g.spawn_dust(12, 7);
        assert_eq!(g.dust[0].sprite_id, 62, "released tail slots are reusable");
    }

    #[test]
    fn field_effect_pool_full_suppresses_effects_and_object_spawn_until_a_slot_is_freed() {
        let mut g = game_on("Route1", 12, 7);
        g.clear_grass_rustles();
        loop {
            let before = g.dust.len();
            g.spawn_dust(12, 7);
            if g.dust.len() == before { break; }
        }
        assert_eq!(g.field_sprite_slots.iter().flatten().count(), 64);
        let count = g.dust.len();
        g.spawn_grass_rustle(12, 7, (12, 7), RustleOwner::Player, true);
        assert!(g.grass_rustles.is_empty(), "native CreateSpriteAtEnd returns MAX_SPRITES");
        g.spawn_camera_object();
        assert!(g.camera_on_map("Route1").is_none());
        assert_eq!(g.dust.len(), count);
        for _ in 0..DUST_FRAMES { g.tick_dust(); }
        assert!(g.dust.is_empty());
        g.spawn_grass_rustle(12, 7, (12, 7), RustleOwner::Player, true);
        assert_eq!(g.grass_rustles.len(), 1);
        assert_eq!(g.grass_rustles[0].sprite_id, 62);
        g.spawn_camera_object();
        assert!(g.camera_on_map("Route1").is_some());
    }

    #[test]
    fn field_effect_pool_connection_preserves_slots_and_warp_and_continue_reset_effects() {
        let mut g = game_on("Route1", 12, 0);
        g.clear_grass_rustles();
        g.spawn_grass_rustle(12, 7, (12, 7), RustleOwner::Player, true);
        let grass = g.grass_rustles[0].sprite_id;
        g.spawn_dust(12, 0);
        let dust = g.dust[0].sprite_id;
        let helper = g.camera_helper_sprite;
        g.actor.place(12, -1, Direction::Up);
        g.on_arrive(12, -1);
        assert_eq!(g.map.name(), "ViridianCity");
        let delta = (g.actor.tile().0 - 12, g.actor.tile().1 + 1);
        let r = g.grass_rustles.iter().find(|r| r.sprite_id == grass).unwrap();
        assert_eq!((r.tx, r.ty), (12 + delta.0, 7 + delta.1));
        assert_eq!((g.dust[0].tx, g.dust[0].ty), (12 + delta.0, delta.1));
        assert_eq!(g.dust[0].sprite_id, dust);
        assert_eq!(g.camera_helper_sprite, helper);
        assert_eq!(g.field_sprite_slots[usize::from(grass)], Some(FieldSpriteOwner::TallGrass));
        let saved = g.to_save();
        g.load_save(&saved);
        assert!(g.dust.is_empty(), "Continue recreates ground effects instead of resuming dust");
        g.enter_map("TrainerTower_Lobby", 9, 8);
        assert!(g.grass_rustles.is_empty());
        assert!(g.dust.is_empty());
        assert!(!g.field_sprite_slots.iter().any(|s| matches!(s, Some(FieldSpriteOwner::TallGrass | FieldSpriteOwner::Dust))));
    }

    #[test]
    fn field_sprite_exhaustion_rejects_spawn_without_leaking_an_active_object() {
        let mut g = game_on("TrainerTower_Lobby", 9, 8);
        // Reserve the remaining sprite slots to exercise full-pool failure;
        // these synthetic reservations do not model field effect callbacks.
        while g.allocate_field_sprite(FieldSpriteOwner::WarpArrow, true).is_some() {}
        let slot = g.first_free_object_slot().unwrap();
        g.spawn_camera_object();
        assert!(g.camera_on_map("TrainerTower_Lobby").is_none());
        assert_eq!(g.first_free_object_slot(), Some(slot));
        assert!(!g.object_slot_active(g.object_slots[slot]));
        assert_eq!(g.object_sprite_ids[slot], None);
        g.field_sprite_slots[62] = None;
        g.spawn_camera_object();
        let camera = g.camera_on_map("TrainerTower_Lobby").unwrap();
        assert_eq!(g.object_slot_for(ObjectSlotOwner::Camera(camera)), Some(slot));
        assert_eq!(g.object_sprite_id(ObjectSlotOwner::Camera(camera)), Some(62));
    }

    #[test]
    fn camera_spawn_uses_player_current_coords_instead_of_interpolated_sprite() {
        use firered_data::movement::{Dir, Instruction as I, Speed};
        let mut g = game_on("PalletTown", 12, 0);
        assert!(g.queue_script_movement(MovementTask::new(None, vec![
            I::Walk { dir: Dir::Right, speed: Speed::Normal }, I::StepEnd])));
        idle_frames(&mut g, 3);
        assert_eq!(g.actor.px(), 195.0);
        g.spawn_camera_object();
        let i = g.camera_on_map("PalletTown").unwrap();
        assert_eq!(g.camera_events[i].current, (13, 0));
        assert_eq!(g.camera_events[i].home, (13, 0));
        assert_eq!(g.camera_events[i].position, (208.0, 0.0));
    }

    #[test]
    fn camera_slot_reuse_retargets_remaining_script_without_replaying_issued_action() {
        use firered_data::movement::{Dir, Instruction as I, Speed};
        let mut g = game_on("PalletTown", 12, 0);
        // Keep earlier NPC slots active through the pan so this case really
        // reuses the camera's physical slot, rather than an earlier view hole.
        for n in &mut g.npcs { if n.active { n.home = (12, 0); } }
        g.spawn_camera_object();
        let old = g.camera_on_map("PalletTown").unwrap();
        let slot = g.object_slot_for(ObjectSlotOwner::Camera(old)).unwrap();
        let generation = g.object_slot_generation[slot];
        assert!(g.queue_script_movement(MovementTask::camera(vec![
            I::Walk { dir: Dir::Right, speed: Speed::Normal },
            I::Walk { dir: Dir::Left, speed: Speed::Normal }, I::StepEnd])));
        idle_frames(&mut g, 2);
        let channel = g.native_movement_channel(slot).unwrap();
        let issued = g.native_movement_programs.pointers[channel];
        g.remove_camera_object();
        let old_position = g.camera_events[old].position;
        g.spawn_camera_object();
        let new = g.camera_on_map("PalletTown").unwrap();
        assert_ne!(old, new, "logical identity cannot alias an inactive physical-slot registration");
        assert_eq!(g.object_slot_for(ObjectSlotOwner::Camera(new)), Some(slot));
        assert!(g.object_slot_generation[slot] > generation);
        assert!(!g.queue_script_movement(MovementTask::camera(vec![I::Face(Dir::Up), I::StepEnd])),
            "unfinished native registration still owns the reused slot");
        idle_frames(&mut g, 1);
        assert_eq!(g.native_movement_channel(slot), Some(channel));
        assert_eq!(native_observer_held(&g, ObjectSlotOwner::Camera(new)).unwrap().camera_event, Some(new));
        assert_ne!(g.native_movement_programs.pointers[channel], issued, "native pointer continues with LEFT rather than replaying RIGHT");
        assert_eq!(g.camera_event_tile(new), (11, 0));
        assert_eq!(g.camera_events[old].position, old_position);
        idle_frames(&mut g, 16);
        assert_eq!(g.camera_events[new].position, (176.0, 0.0));
        assert_eq!(g.camera_events[old].position, old_position);
        assert!(!g.object_movement_pending("PalletTown", 127));
    }

    #[test]
    fn camera_recreation_in_earlier_free_slot_does_not_reactivate_old_slot() {
        use firered_data::movement::{Dir, Instruction as I, Speed};
        let mut g = game_on("TrainerTower_Lobby", 9, 8);
        idle_frames(&mut g, 1);
        g.spawn_camera_object();
        let old = g.camera_on_map(g.map.name()).unwrap();
        let old_slot = g.object_slot_for(ObjectSlotOwner::Camera(old)).unwrap();
        assert!(old_slot > 1);
        assert!(g.queue_script_movement(MovementTask::camera(vec![
            I::Walk { dir: Dir::Right, speed: Speed::Normal }, I::StepEnd])));
        idle_frames(&mut g, 2);
        let old_channel = g.native_movement_channel(old_slot).unwrap();
        let issued = g.native_movement_programs.pointers[old_channel];
        let old_position = g.camera_events[old].position;
        let Some(ObjectSlotOwner::Npc(npc)) = g.object_slots[1] else { panic!("earlier native NPC slot required"); };
        g.deactivate_object(npc);
        g.remove_camera_object();
        g.spawn_camera_object();
        let new = g.camera_on_map(g.map.name()).unwrap();
        assert_ne!(new, old);
        assert_eq!(g.object_slot_for(ObjectSlotOwner::Camera(new)), Some(1));
        assert!(!g.object_slot_active(g.object_slots[old_slot]));
        assert!(g.queue_script_movement(MovementTask::camera(vec![I::Face(Dir::Up), I::StepEnd])));
        idle_frames(&mut g, 4);
        assert_eq!(g.camera_events[new].facing, Direction::Up);
        assert!(!g.object_movement_pending(g.map.name(), 127), "wait finds new slot's finished script");
        assert_eq!(native_observer_registration_count(&g), 2, "finished new channel and dormant old registration both persist");
        assert_eq!(g.native_movement_channel(old_slot), Some(old_channel));
        assert!(!g.native_movement_channel_finished(old_channel));
        assert_eq!(g.native_movement_programs.pointers[old_channel], issued, "inactive old slot never fetches its next byte");
        assert_eq!(g.camera_events[old].position, old_position);
        assert!(!g.has_active_movements());
    }

    #[test]
    fn camera_view_culling_keeps_either_coordinate_and_uses_issued_destination() {
        use firered_data::movement::{Dir, Instruction as I, Speed};
        let mut g = game_on("Route1", 12, 39);
        g.spawn_camera_object();
        let i = g.camera_on_map("Route1").unwrap();
        let slot = g.object_slot_for(ObjectSlotOwner::Camera(i)).unwrap();
        // Controlled connected-map event: RemoveCameraObject on Route1
        // follows the player without deleting the other map's camera.
        g.camera_events[i].map = "PalletTown".into();
        g.remove_camera_object();
        assert!(g.camera_events[i].active && !g.camera_locked);
        // Native initialCoords alone keep an event whose currentCoords left.
        g.camera_events[i].current = (50, 50);
        g.set_camera_event_position(i, (800.0, 800.0));
        g.respawn_objects();
        assert!(g.camera_events[i].active);
        g.camera_events[i].home = (50, 50);
        g.camera_events[i].current = (22, 39);
        g.set_camera_event_position(i, (352.0, 624.0));
        g.respawn_objects();
        assert!(g.camera_events[i].active, "inclusive right view boundary preserves currentCoords");
        let mut task = MovementTask::camera(vec![
            I::Walk { dir: Dir::Right, speed: Speed::Normal }, I::StepEnd]);
        task.camera_event = Some(i);
        assert!(g.queue_script_movement(task));
        idle_frames(&mut g, 1);
        assert_eq!(g.camera_event_tile(i), (23, 39));
        assert_eq!(g.camera_events[i].position, (353.0, 624.0), "sprite is still inside old tile");
        g.respawn_objects();
        assert!(!g.camera_events[i].active, "currentCoords is the issued target, not the sprite pixel tile");
        assert!(!g.object_slot_active(g.object_slots[slot]));
        assert!(!g.object_movement_pending("Route1", 127));
        assert!(g.camera_object.is_none());
        assert!(!g.has_active_movements());
        // The driver remains registered but a removed sprite cannot progress.
        let channel = g.native_movement_channel(slot).unwrap();
        let pointer = g.native_movement_programs.pointers[channel];
        let position = g.camera_events[i].position;
        assert_eq!(g.object_held[slot], Some(HeldMovement::Running));
        idle_frames(&mut g, 20);
        assert_eq!(g.native_movement_programs.pointers[channel], pointer);
        assert_eq!(g.camera_events[i].position, position);
        assert_eq!(g.object_held[slot], Some(HeldMovement::Running));
        assert!(!g.native_movement_channel_finished(channel));
    }

    #[test]
    fn connected_camera_commands_use_birth_map_and_removal_always_follows_player() {
        use firered_data::movement::Instruction as I;
        let mut g = game_on("PalletTown", 12, 0);
        assert!(matches!(g.script_object_arg("LOCALID_CAMERA", None), ScriptObject::None));
        g.spawn_camera_object();
        let slot = g.object_slot_for(ObjectSlotOwner::Camera(0)).unwrap();
        let generation = g.object_slot_generation[slot];
        assert!(g.queue_script_movement(MovementTask::camera(vec![I::Delay(60), I::StepEnd])));
        g.actor.place(12, -1, Direction::Up);
        g.on_arrive(12, -1);
        assert_eq!(g.map.name(), "Route1");
        let position = g.camera_object;
        g.vars.set("VAR_0x8004", 383); // VarGet is narrowed to localId 127.
        for handle in ["LOCALID_CAMERA", "127", "383", "VAR_0x8004"] {
            assert!(matches!(g.script_object_arg(handle, None), ScriptObject::None), "{handle}");
        }
        assert!(!g.object_movement_pending("Route1", 127));
        assert!(g.object_movement_pending("PalletTown", 127));
        assert!(g.object_movement_pending("PalletTown", 383));
        assert!(native_observer_channel_by_id(&g, "PalletTown", 127).is_some());
        assert!(native_observer_channel_by_id(&g, "Route1", 127).is_none());
        g.run_stmt_stub("setobjectxy", vec!["LOCALID_CAMERA", "5", "6"]);
        g.run_stmt_stub("applymovement", vec!["LOCALID_CAMERA", "Common_Movement_WalkInPlaceFasterDown"]);
        assert_eq!(g.camera_object, position);
        assert_eq!(native_observer_registration_count(&g), 1);
        g.remove_camera_object();
        assert!(!g.camera_locked, "RemoveCameraObject always selects the player");
        assert_eq!(g.camera_object, position, "camera belonging to Pallet survives removal on Route1");
        assert_eq!(g.object_slot_generation[slot], generation);
        assert!(g.object_slot_active(g.object_slots[slot]));
        assert!(g.object_movement_pending("PalletTown", 127));
        // Return does not allocate a replacement physical slot.
        g.actor.place(12, 40, Direction::Down);
        g.on_arrive(12, 40);
        assert_eq!(g.map.name(), "PalletTown");
        for handle in ["LOCALID_CAMERA", "127", "383", "VAR_0x8004"] {
            assert!(matches!(g.script_object_arg(handle, None), ScriptObject::Camera(0)), "{handle}");
        }
        assert_eq!(g.object_slot_for(ObjectSlotOwner::Camera(0)), Some(slot));
        g.remove_camera_object();
        assert!(g.camera_object.is_none());
        assert!(!g.object_movement_pending("PalletTown", 127));
    }

    #[test]
    fn movement_wait_resolves_connected_npc_map_and_player_ignores_map() {
        use firered_data::movement::Instruction as I;
        let mut g = game_on("PalletTown", 12, 0);
        let i = g.npc_by_local_id_number(1).unwrap();
        // Keep the object in the connected camera view; an object outside
        // that view is correctly unloaded before any wait lookup occurs.
        g.npcs[i].home = (13, 1);
        g.npcs[i].px = (13 * MT) as f32;
        g.npcs[i].py = MT as f32;
        assert!(g.queue_script_movement(MovementTask::new(Some(i), vec![I::Delay(60), I::StepEnd])));
        assert!(g.queue_script_movement(MovementTask::new(None, vec![I::Delay(60), I::StepEnd])));
        g.actor.place(12, -1, Direction::Up);
        g.on_arrive(12, -1);
        assert_eq!(g.map.name(), "Route1");
        assert!(g.npcs[i].active, "fixture keeps the original map's event in view");
        assert_eq!(g.npcs[i].object_map, "PalletTown");
        assert!(g.object_movement_pending("PalletTown", 1));
        assert!(!g.object_movement_pending("Route1", 1), "same localId on new map is a different object");
        assert!(native_observer_channel_by_id(&g, "PalletTown", 257).is_some());
        assert!(native_observer_channel_by_id(&g, "Route1", 1).is_none());
        for map in ["PalletTown", "Route1", "ViridianCity"] {
            assert!(g.object_movement_pending(map, 511), "player ignores map for {map}");
            assert!(native_observer_channel_by_id(&g, map, 255).is_some());
        }
    }

    #[test]
    fn continue_field_objects_keep_back_and_forth_return_leg() {
        let mut g = game_on("Route1", 17, 16);
        let i = g.npcs.iter().position(|n| n.tile() == (19, 16)).unwrap();
        let local_id = g.npcs[i].local_id_num;
        let n = &mut g.npcs[i];
        n.movement_type = "MOVEMENT_TYPE_WALK_LEFT_AND_RIGHT".into();
        n.movement = NpcMovement::BackAndForth(Direction::Left);
        n.back_forth_leg = Some(Direction::Right);
        n.home = (19, 16);
        n.px = (18 * MT) as f32;
        n.range = (2, 0);
        let owner=ObjectSlotOwner::Npc(i);
        let slot=g.object_slot_for(owner).unwrap();
        g.object_coordinates[slot]=g.coordinates_from_owner(owner);
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        assert_eq!(saved.field_objects.as_ref().unwrap().iter().find(|n| n.local_id == local_id)
            .unwrap().direction_sequence_index, 1);
        let mut restored = game_on("PalletTown", 12, 0);
        restored.load_save(&saved);
        let i = restored.npc_by_local_id_number(local_id).unwrap();
        assert_eq!(restored.npcs[i].back_forth_leg, Some(Direction::Right));
        restored.tick_npcs();
        assert_eq!(restored.npcs[i].walking_to, Some((19, 16)),
            "native nonzero directionSequenceIndex continues toward initialCoords");
    }

    #[test]
    fn continue_field_objects_restore_connected_map_identity_and_return_without_respawn() {
        let mut g = game_on("PalletTown", 12, 0);
        let i = g.scene_object("1").unwrap();
        g.npcs[i].home = (13, 1);
        g.npcs[i].px = (13 * MT) as f32;
        g.npcs[i].py = MT as f32;
        g.npcs[i].hidden = true;
        g.npcs[i].movement = NpcMovement::Fixed;
        g.npcs[i].movement_type = "MOVEMENT_TYPE_FACE_LEFT".into();
        g.npcs[i].facing = Direction::Left;
        let owner=ObjectSlotOwner::Npc(i);
        let slot=g.object_slot_for(owner).unwrap();
        g.object_coordinates[slot]=firered_data::object_coordinates::ObjectCoordinates::from_port((13,1),(13,1),(13,1));
        g.npcs[i].elevation.as_mut().unwrap().previous_coords=(13,1);
        g.actor.place(12, -1, Direction::Up);
        g.on_arrive(12, -1);
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut restored = game_on("Route3", 0, 10);
        restored.load_save(&saved);
        assert_continue_preserves_field_objects(&restored, &saved);
        let old = restored.npcs.iter().find(|n| n.active && n.object_map == "PalletTown" && n.local_id_num == 1).unwrap();
        assert!(old.hidden);
        assert_eq!(old.tile(), (13, 41));
        assert_eq!(old.home, (13, 41));
        assert_eq!(old.facing, Direction::Left);
        assert_eq!(restored.npcs[restored.scene_object("1").unwrap()].object_map, "Route1");
        restored.actor.set_facing(Direction::Down);
        step(&mut restored, GbButton::Down, STEP);
        assert_eq!(restored.map.name(), "PalletTown");
        let old = &restored.npcs[restored.scene_object("1").unwrap()];
        assert!(old.active && old.hidden);
        assert_eq!(old.tile(), (13, 1));
        assert_eq!(old.home, (13, 1));
        assert_eq!(old.facing, Direction::Left);
    }

    #[test]
    fn continue_field_objects_distinguish_absent_instances_from_legacy_templates() {
        let mut g = game_on("Route1", 17, 16);
        g.npcs.clear();
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        assert_eq!(saved.field_objects, Some(Vec::new()));
        let mut restored = game_on("PalletTown", 12, 0);
        restored.load_save(&saved);
        assert!(!restored.npcs.iter().any(|n| n.active), "Continue does not respawn missing header objects");
        restored.respawn_objects();
        assert!(restored.npcs.iter().any(|n| n.active), "later native camera update can spawn them");
        let mut legacy = saved;
        legacy.field_objects = None;
        restored.load_save(&legacy);
        assert!(restored.npcs.iter().any(|n| n.active), "legacy saves retain constructor fallback");
    }

    #[test]
    fn continue_preserves_temp_and_templates_without_replaying_pallet_transition() {
        let mut g = game_on("PalletTown", 10, 10);
        g.vars.set("VAR_MAP_SCENE_PALLET_TOWN_SIGN_LADY", 1);
        g.clear_flag("FLAG_WORLD_MAP_PALLET_TOWN");
        for i in 0..16 {
            g.vars.set(&format!("VAR_0x{:04X}", 0x4000 + i), 100 + i);
        }
        for flag in ["FLAG_TEMP_13", "FLAG_SYS_USE_STRENGTH", "FLAG_SYS_FLASH_ACTIVE",
            "FLAG_SYS_SPECIAL_WILD_BATTLE"] { g.set_flag(flag); }
        g.flash_active = true;
        g.record_template_write("LOCALID_PALLET_SIGN_LADY",
            ObjectTemplateWrite::Position(8, 8));
        g.record_template_write("LOCALID_PALLET_SIGN_LADY",
            ObjectTemplateWrite::Movement("MOVEMENT_TYPE_FACE_RIGHT".into()));
        let live_lady = &g.npcs[g.scene_object("LOCALID_PALLET_SIGN_LADY").unwrap()];
        let live_position = live_lady.tile();
        let live_facing = live_lady.facing;
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut restored = game_on("Route1", 12, 6);
        restored.load_save(&saved);
        for i in 0..16 {
            assert_eq!(restored.vars.get(&format!("VAR_0x{:04X}", 0x4000 + i)), 100 + i);
        }
        assert_eq!(restored.vars.get("VAR_MAP_SCENE_PALLET_TOWN_SIGN_LADY"), 1,
            "OnTransition would change this scene from 1 to 2");
        assert!(!restored.has_flag("FLAG_WORLD_MAP_PALLET_TOWN"));
        for flag in ["FLAG_TEMP_13", "FLAG_SYS_USE_STRENGTH", "FLAG_SYS_FLASH_ACTIVE",
            "FLAG_SYS_SPECIAL_WILD_BATTLE"] { assert!(restored.has_flag(flag), "{flag}"); }
        assert!(restored.flash_active, "Continue does not clear FLASH on outdoor maps");
        let lady = restored.npcs.iter().find(|n|
            n.local_id.as_deref() == Some("LOCALID_PALLET_SIGN_LADY")).unwrap();
        assert_eq!(lady.tile(), live_position, "saved live instance is independent of its template");
        assert_eq!(lady.facing, live_facing);
        assert_eq!(restored.object_template_writes, saved.object_template_writes);
        let mut legacy = saved.clone();
        legacy.field_objects = None;
        legacy.object_coordinates = None;
        restored.load_save(&legacy);
        let lady = &restored.npcs[restored.scene_object("LOCALID_PALLET_SIGN_LADY").unwrap()];
        assert_eq!(lady.tile(), (8, 8), "legacy JSON retains its template fallback");
        assert_eq!(lady.facing, Direction::Right);
        restored.enter_map("PalletTown", 10, 10);
        assert_eq!(restored.vars.get("VAR_TEMP_1"), 0, "ordinary entry still clears TEMP");
        assert!(!restored.has_flag("FLAG_TEMP_13"));
        assert!(restored.has_flag("FLAG_WORLD_MAP_PALLET_TOWN"));
        let lady = restored.npcs.iter().find(|n|
            n.local_id.as_deref() == Some("LOCALID_PALLET_SIGN_LADY")).unwrap();
        assert_ne!(lady.tile(), (8, 8), "ordinary entry reloads header templates");
    }

    #[test]
    fn continue_restores_only_the_native_viewport_before_onload() {
        let mut g = game_on("TrainerTower_Lobby", 10, 8);
        g.vars.set("VAR_TEMP_D", 17);
        g.vars.set("VAR_TEMP_0", 1);
        // View is x=3..17, y=1..14. These mutations retain collision/elevation.
        g.map.set_block(3, 1, 0x9287);
        g.map.set_block(17, 14, 0xa2b4);
        g.map.set_block(18, 14, 0xb287); // just beyond the saved viewport
        let outside = g.registry.get("TrainerTower_Lobby").block_at(18, 14);
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut restored = game_on("Route1", 12, 6);
        restored.load_save(&saved);
        assert_eq!(restored.map.block_at(3, 1), 0x9287);
        assert_eq!(restored.map.block_at(17, 14), 0xa2b4);
        assert_eq!(restored.map.block_at(18, 14), outside, "whole-map mutations are not saved");
        // OnLoad still executes after view restoration and opens this barrier.
        assert_eq!(GameMap::block_metatile_id(restored.map.block_at(17, 10)), 0x287);
        restored.enter_map("TrainerTower_Lobby", 10, 8);
        assert_eq!(restored.map.block_at(3, 1), restored.registry.get("TrainerTower_Lobby").block_at(3, 1));
        // Old snapshots lacking mapView load the baseline instead.
        let mut legacy = saved;
        legacy.map_view = None;
        restored.load_save(&legacy);
        assert_eq!(restored.map.block_at(3, 1), restored.registry.get("TrainerTower_Lobby").block_at(3, 1));
    }

    #[test]
    fn connection_objects_keep_map_identity_invisibility_and_runtime_state() {
        let mut g = game_on("PalletTown", 12, 0);
        let i = g.scene_object("1").unwrap();
        let n = &mut g.npcs[i];
        n.active = true;
        n.hidden = true; // invisible is an active event, not an absent template
        n.home = (12, 1);
        n.px = (13 * MT) as f32;
        n.py = MT as f32;
        n.walking_to = Some((14, 1));
        n.cooldown = 177;
        n.walk_parity = true;
        n.facing = Direction::Left;
        let mut task = MovementTask::new(Some(i), Vec::new());
        task.lerp = Some(((13 * MT) as f32, MT as f32, (14 * MT) as f32, MT as f32, 16, 5));
        g.movements.push(task);
        g.walk_parity = true;
        g.bike_riding = true;
        g.actor.place(12, -1, Direction::Up);
        g.on_arrive(12, -1);
        assert_eq!(g.map.name(), "Route1");
        let n = &g.npcs[i];
        assert!(n.active && n.hidden);
        assert_eq!(n.object_map, "PalletTown");
        assert_eq!(n.tile(), (13, 41));
        assert_eq!(n.home, (12, 41));
        assert_eq!(n.walking_to, Some((14, 41)));
        assert_eq!(n.cooldown, 177);
        assert_eq!(g.movements[0].lerp,
            Some(((13 * MT) as f32, (41 * MT) as f32, (14 * MT) as f32, (41 * MT) as f32, 16, 5)));
        assert!(n.walk_parity && g.walk_parity && g.bike_riding);
        assert_eq!(n.facing, Direction::Left);
        let new_id = g.scene_object("1").unwrap();
        assert_ne!(new_id, i, "localId 1 in Route1 does not target Pallet's live event");
        assert_eq!(g.npcs[new_id].object_map, "Route1");
        let expected_handle = g.npcs[new_id].local_id.clone();
        assert_eq!(g.local_id_name("1"), expected_handle);
        // The shifted invisible event continues to occupy its native tile.
        let collide = Collide { registry: &g.registry, map: &g.map,
            events: &g.events, npcs: &g.npcs, from: g.actor.tile(), elevation: None, objects: None, };
        assert!(collide.is_blocked(13, 41));
        // Camera loading keeps Flash state; normal outdoor warp clears it.
        g.flash_active = true;
        g.actor.place(12, 40, Direction::Down);
        g.on_arrive(12, 40);
        assert!(g.flash_active);
        assert_eq!(g.npcs[i].home, (12, 1));
        assert_eq!(g.npcs[i].cooldown, 177, "round trip does not re-seed the NPC dock");
        g.add_object("1");
        assert!(g.npcs[i].hidden, "addobject does not recreate an already active invisible instance");
        g.enter_map("PalletTown", 12, 10); // ordinary entry inside the original NPC's view
        assert!(!g.flash_active);
        assert!(!g.npcs[g.scene_object("1").unwrap()].hidden);
    }

    #[test]
    fn connection_objects_keep_either_current_or_initial_in_view_and_cull_both_outside() {
        let mut g = game_on("PalletTown", 12, 0);
        assert!(g.npcs.len() >= 3);
        for (i, (cur, home)) in [((13, 1), (13, 18)), ((14, 18), (14, 1)), ((15, 18), (15, 18))]
            .into_iter().enumerate() {
            let n = &mut g.npcs[i];
            n.active = true;
            n.hidden = false;
            n.px = (cur.0 * MT) as f32;
            n.py = (cur.1 * MT) as f32;
            n.home = home;
            n.cooldown = 100 + i as u32;
        }
        g.actor.place(12, -1, Direction::Up);
        g.on_arrive(12, -1);
        assert!(g.npcs[0].active, "current position still in window");
        assert!(g.npcs[1].active, "initial position still in window");
        assert!(!g.npcs[2].active && g.npcs[2].hidden, "both positions outside window");
        let old_cooldown = g.npcs[2].cooldown;
        g.tick_npcs();
        assert_eq!(g.npcs[2].cooldown, old_cooldown, "culled template has no sprite callback");
        for (cur, expected) in [((3, 39), true), ((22, 39), true), ((2, 39), false),
            ((23, 39), false), ((12, 32), true), ((12, 48), true), ((12, 31), false), ((12, 49), false)] {
            assert_eq!(FireRedGame::object_in_camera_view((12, 39), cur, cur), expected);
        }
    }

    #[test]
    fn connection_view_keeps_edits_across_north_south_and_continue_then_warp_resets() {
        let mut g = game_on("PalletTown", 12, 0);
        let baseline = g.map.block_at(13, 2);
        g.map.set_block(13, 2, 0xb687);
        g.actor.set_facing(Direction::Up);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route1");
        assert_eq!(g.actor.tile(), (12, 39));
        assert_eq!(g.map.saved_padding_at(13, 42), Some(0xb687), "old Pallet grid moved into Route1 padding");
        assert_eq!(g.map.block_at(13, 32), g.registry.get("Route1").block_at(13, 32), "fresh north strip");
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut restored = game_on("Route3", 0, 10);
        restored.load_save(&saved);
        assert_eq!(restored.map.saved_padding_at(13, 42), Some(0xb687));
        restored.actor.set_facing(Direction::Down);
        step(&mut restored, GbButton::Down, STEP);
        assert_eq!(restored.map.name(), "PalletTown");
        assert_eq!(restored.actor.tile(), (12, 0));
        assert_eq!(restored.map.block_at(13, 2), 0xb687, "round trip preserves the visible modification");
        restored.enter_map("PalletTown", 12, 0);
        assert_eq!(restored.map.block_at(13, 2), baseline, "ordinary warp gets a new virtual grid");
    }

    #[test]
    fn connection_view_west_east_respects_native_offset_and_fresh_columns() {
        let mut g = game_on("Route3", 0, 10);
        g.map.set_block(3, 11, 0xa687);
        g.actor.set_facing(Direction::Left);
        step(&mut g, GbButton::Left, STEP);
        assert_eq!(g.map.name(), "PewterCity");
        assert_eq!(g.actor.tile(), (47, 20), "native west connection offset=-10");
        assert_eq!(g.map.saved_padding_at(51, 21), Some(0xa687));
        assert_eq!(g.map.block_at(39, 21), g.registry.get("PewterCity").block_at(39, 21), "fresh west column");
        g.actor.set_facing(Direction::Right);
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.map.name(), "Route3");
        assert_eq!(g.actor.tile(), (0, 10));
        assert_eq!(g.map.block_at(3, 11), 0xa687);
        assert_eq!(g.map.block_at(7, 11), g.registry.get("Route3").block_at(7, 11), "fresh east column");
    }

    #[test]
    fn continue_saved_connection_cells_feed_rendering_and_transition_collision() {
        use firered_data::map_view::SavedMapView;
        let mut g = game_on("PalletTown", 12, 0);
        let open = Collide { map: &g.map, events: &g.events, registry: &g.registry,
            npcs: &g.npcs, from: (12, 0), elevation: None, objects: None, };
        assert_eq!(open.transition(12, -1), Some(("Route1".into(), 12, 39)));
        let mut saved = g.to_save();
        let view = saved.map_view.as_ref().unwrap();
        // Native backup map offset: row 6 is local y=-1, column 7 local x=12;
        // Pallet's north connection copies Route1's last row (y=39).
        assert_eq!(view.words()[6 * 15 + 7], g.registry.get("Route1").block_at(12, 39));
        let border = game_on("PalletTown", 0, 0).to_save();
        assert_eq!(border.map_view.as_ref().unwrap().words()[0], firered_data::map_view::UNDEFINED,
            "outside the connection band retains raw undefined, not border art");
        let mut bytes = view.bytes();
        let index = (6 * 15 + 7) * 2;
        let block = g.map.block_at(5, 15) | 0x0400;
        bytes[index..index + 2].copy_from_slice(&block.to_le_bytes());
        saved.map_view = Some(SavedMapView::from_bytes(&bytes).unwrap());
        g.load_save(&saved);
        assert_eq!(g.map.saved_padding_at(12, -1), Some(block));
        let (source, x, y) = g.tile_source(12, -1);
        assert_eq!(source.name(), "PalletTown");
        assert_eq!(source.block_at(x, y), block);
        let collision = Collide { map: &g.map, events: &g.events, registry: &g.registry,
            npcs: &g.npcs, from: (12, 0), elevation: None, objects: None, };
        assert!(collision.transition(12, -1).is_none(), "saved connection collision blocks crossing");
        assert_eq!(g.to_save().map_view, saved.map_view, "capture preserves raw padding on another save");
    }
