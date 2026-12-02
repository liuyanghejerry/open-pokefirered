
    #[test]
    fn quest_log_field_start_records_masked_trigger_once_and_native_locked_delay() {
        use crate::quest_log::PlaybackActionKind;
        let mut g=game_on("PalletTown",8,12);
        for n in &mut g.npcs {n.frozen_frame=Some((0,false));}
        g.record_quest_log_event(42,&88u16.to_le_bytes());
        press(&mut g,GbButton::A); // no object, no successful interaction
        assert_eq!(g.quest_log_recording.as_mut().unwrap().actions_mut().unwrap().actions().len(),2);
        press(&mut g,GbButton::Start);assert!(g.menu.is_some());
        let a=g.quest_log_recording.as_mut().unwrap().actions_mut().unwrap();
        assert_eq!(a.actions().len(),3);
        assert_eq!(a.actions()[2].kind,PlaybackActionKind::Input);
        assert_eq!(a.actions()[2].data,[0;4],"START is masked, but the trigger is retained");
        assert_eq!(a.delay(),1,"ShowStartMenu locks controls before QL_RecordFieldInput");
        press(&mut g,GbButton::Down);press(&mut g,GbButton::B);
        let a=g.quest_log_recording.as_mut().unwrap().actions_mut().unwrap();
        assert_eq!(a.actions().len(),3,"menu input does not create field triggers");
    }

    #[test]
    fn quest_log_field_npc_a_uses_only_success_cause_and_direction() {
        use crate::quest_log::PlaybackActionKind;
        let mut g=game_on("PalletTown",3,11);
        g.actor.set_facing(Direction::Up);
        for n in &mut g.npcs {n.frozen_frame=Some((0,false));}
        assert!(g.npcs.iter().any(|n|n.tile()==(3,10)&&!n.hidden));
        g.record_quest_log_event(42,&88u16.to_le_bytes());
        let mut input=InputState::new();input.begin_frame();input.press(GbButton::A);input.press(GbButton::Up);
        g.update(&input);
        let a=g.quest_log_recording.as_mut().unwrap().actions_mut().unwrap();
        let triggers:Vec<_>=a.actions().iter().filter(|a|a.kind==PlaybackActionKind::Input&&a.data[0]!=0).collect();
        assert_eq!(triggers.len(),1);
        assert_eq!(triggers[0].data,[1,0,2,0],"only pressedA and native dpad UP=2, not all pad flags");
        assert!(g.dialogue.is_some()||g.script_run.is_some());
    }

    #[test]
    fn quest_log_field_door_records_held_direction2_before_warp_lock() {
        use crate::quest_log::PlaybackActionKind;
        let mut g=game_on("PalletTown",6,8);g.actor.set_facing(Direction::Up);
        g.record_quest_log_event(42,&88u16.to_le_bytes());
        g.try_interactive_warp(Some(Direction::Up));
        assert!(g.warp_anim.is_some(),"actual door starts");
        let a=g.quest_log_recording.as_mut().unwrap().actions_mut().unwrap();
        assert_eq!(a.actions().last().unwrap().kind,PlaybackActionKind::Input);
        assert_eq!(a.actions().last().unwrap().data,[0x20,0,2,0]);
        assert_eq!(a.delay(),1,"DoDoorWarp locks controls before field-input recording");
    }

    #[test]
    fn quest_log_player_ledge_records_one_jump_without_airborne_pad_actions() {
        use firered_data::quest_log::{decode_script,Command};
        let mut g=game_on("Route1",2,4);
        for n in &mut g.npcs {n.frozen_frame=Some((0,false));}
        g.record_quest_log_event(42,&88u16.to_le_bytes());
        press(&mut g,GbButton::Down);assert!(g.ledge_hop.is_some());
        let mut input=InputState::new();input.press(GbButton::Right);
        for _ in 0..8 {input.begin_frame();g.update(&input);}
        assert!(g.ledge_hop.is_some());
        g.cut_quest_log_recording();
        let actions:Vec<_>=decode_script(g.quest_log.scenes()[0].script()).commands.into_iter()
            .filter_map(|c|match c {Command::Action {header:2,data,..} if data[0]==0&&data[3]>3=>Some(data[3]),_=>None}).collect();
        assert_eq!(actions,vec![0x14],"one jump-down, no spurious walk/turn while airborne");
    }

    #[test]
    fn quest_log_player_turn_and_idle_use_native_actions_without_fake_walks() {
        use firered_data::quest_log::{decode_script,Command};
        let mut g=game_on("PalletTown",8,12);
        for n in &mut g.npcs {n.frozen_frame=Some((0,false));}
        g.record_quest_log_event(42,&88u16.to_le_bytes());
        press(&mut g,GbButton::Right);idle_frames(&mut g,TURN_BEAT_FRAMES+20);
        assert_eq!(g.actor.tile(),(8,12),"a short turn press walks no tile");
        g.cut_quest_log_recording();
        let actions:Vec<_>=decode_script(g.quest_log.scenes()[0].script()).commands.into_iter()
            .filter_map(|c|match c {Command::Action {header:2,data,..} if data[0]==0=>Some(data[3]),_=>None}).collect();
        assert_eq!(actions,vec![0,0x2c,3],"initial face, fast turn-right, one deduplicated idle face-right");
    }

    #[test]
    fn quest_log_player_bumps_record_once_per_held_action_for_foot_and_bike() {
        use firered_data::quest_log::{decode_script,Command};
        for (bike,frames,action) in [(false,40,0x24),(true,24,0x28)] {
            let mut g=game_on("PalletTown",8,12);
            for n in &mut g.npcs {n.frozen_frame=Some((0,false));}
            let base=g.map.block_at(8,12)&0x3ff;
            g.map.set_block(9,12,base|0x400|(3<<12));
            assert!(g.map.is_blocked(9,12));
            g.actor.set_facing(Direction::Right);g.bike_riding=bike;g.got_bike=bike;
            g.record_quest_log_event(42,&88u16.to_le_bytes());
            let mut input=InputState::new();input.press(GbButton::Right);
            for _ in 0..frames {input.begin_frame();g.update(&input);}
            assert_eq!(g.actor.tile(),(8,12));
            g.cut_quest_log_recording();
            let actions:Vec<_>=decode_script(g.quest_log.scenes()[0].script()).commands.into_iter()
                .filter_map(|c|match c {Command::Action {header:2,data,..} if data[0]==0&&data[3]>3=>Some(data[3]),_=>None}).collect();
            assert_eq!(actions,vec![action,action],"one action each 32-frame foot / 16-frame bike bump");
        }
    }

    #[test]
    fn quest_log_player_bike_and_surf_steps_use_original_movement_codes() {
        use firered_data::quest_log::{decode_script,Command};
        for (map,x,y,bike,surf,action) in [
            ("PalletTown",8,12,true,false,0x31),
            ("Route17",2,40,true,false,0x35),
            ("Route19",15,14,false,true,0x1d),
        ] {
            let mut g=game_on(map,x,y);
            for n in &mut g.npcs {n.frozen_frame=Some((0,false));}
            g.actor.set_facing(Direction::Down);g.got_bike=bike;g.bike_riding=bike;
            g.surfing=surf;g.player_riding=surf;
            g.record_quest_log_event(42,&88u16.to_le_bytes());
            let mut input=InputState::new();input.press(GbButton::Down);input.begin_frame();g.update(&input);
            assert!(g.actor.is_moving(),"actual {map} step must start");
            g.cut_quest_log_recording();
            let actions:Vec<_>=decode_script(g.quest_log.scenes()[0].script()).commands.into_iter()
                .filter_map(|c|match c {Command::Action {header:2,data,..} if data[0]==0&&data[3]>3=>Some(data[3]),_=>None}).collect();
            assert_eq!(actions,vec![action],"flat bike/current, downhill/faster, surf/fast use distinct native actions");
        }
    }

    #[test]
    fn quest_log_npc_single_actions_keep_identity_collision_and_lock_gate() {
        use firered_data::quest_log::{decode_script,Command};
        let mut g = game_on("PalletTown",8,12);
        let base = g.map.block_at(8,10) & 0x3ff;
        for x in 8..=10 {g.map.set_block(x,10,base | (3 << 12));}
        let a = g.scene_object("1").unwrap();
        let b = g.scene_object("2").unwrap();
        let (a,b) = if a<b {(a,b)} else {(b,a)};
        for n in &mut g.npcs {n.frozen_frame=Some((0,false));}
        for (i,x,dir) in [(a,8,Direction::Right),(b,10,Direction::Left)] {
            let n=&mut g.npcs[i];
            n.px=(x*MT) as f32;n.py=(10*MT) as f32;n.home=(x,10);
            n.movement=NpcMovement::BackAndForth(dir);n.back_forth_leg=None;
            n.cooldown=0;n.frozen_frame=None;n.range=(2,1);
            n.elevation=Some(firered_data::field_objects::FieldElevationSnapshot::from_template(3,(x,10)));
        }
        let ids=[g.npcs[a].local_id_num as u8,g.npcs[b].local_id_num as u8];
        // Prepare a scene explicitly; this tests the real AI producers, not
        // natural arrival eligibility (Pallet has no eligible arrival flag).
        g.record_quest_log_event(42,&88u16.to_le_bytes());
        assert_eq!(g.quest_log_recording.as_ref().unwrap().state(),1);
        g.tick_npcs();
        assert_eq!(g.npcs[a].walking_to,Some((9,10)));
        assert!(g.npcs[b].walk_in_place,"second object collides with reserved destination");
        for _ in 0..4 {g.tick_npcs();}
        // Locked field may still have object callbacks, but records no action.
        g.vs_seeker_reset_pending=true;g.npcs[b].cooldown=0;g.tick_npcs();
        g.cut_quest_log_recording();
        let actions:Vec<_>=decode_script(g.quest_log.scenes()[0].script()).commands.into_iter()
            .filter_map(|c|match c {Command::Action {header:2,data,..} if data[0]!=0=>Some(data),_=>None}).collect();
        assert_eq!(actions,vec![[ids[0],0,3,0x13],[ids[1],0,3,0x27]],
            "one issue per action, native map identity and collision action; interpolation and locked issue add none");
    }

    #[test]
    fn quest_log_npc_faces_repeat_and_slower_walk_uses_native_action() {
        use firered_data::quest_log::{decode_script,Command};
        let mut g=game_on("PalletTown",8,12);
        let i=g.scene_object("1").unwrap();
        for n in &mut g.npcs {n.frozen_frame=Some((0,false));}
        let n=&mut g.npcs[i];n.frozen_frame=None;n.cooldown=0;
        n.movement=NpcMovement::Rotate {clockwise:true};n.set_facing(Direction::Down);
        let id=n.local_id_num as u8;
        g.record_quest_log_event(42,&88u16.to_le_bytes());
        g.tick_npcs();
        assert_eq!(g.npcs[i].facing,Direction::Down,"first callback issues the initial face before any rotation");
        g.npcs[i].cooldown=0;g.tick_npcs();
        let face=FireRedGame::saved_direction(g.npcs[i].facing);
        // NPC face actions are not deduplicated like player face actions.
        g.npcs[i].set_facing(Direction::Down);g.npcs[i].cooldown=0;g.tick_npcs();
        let base=g.map.block_at(8,10)&0x3ff;
        for y in 9..=11 {g.map.set_block(8,y,base | (3 << 12));}
        let n=&mut g.npcs[i];n.px=(8*MT) as f32;n.py=(10*MT) as f32;n.home=(8,10);
        n.range=(1,2);n.cooldown=0;n.walking_to=None;
        n.movement=NpcMovement::WanderVertical;n.movement_type="MOVEMENT_TYPE_WANDER_AROUND_SLOWER".into();
        n.elevation=Some(firered_data::field_objects::FieldElevationSnapshot::from_template(3,(8,10)));
        g.tick_npcs();assert!(g.npcs[i].walking_to.is_some());
        let dir=if g.npcs[i].walking_to.unwrap().1<10 {1} else {0};
        g.cut_quest_log_recording();
        let actions:Vec<_>=decode_script(g.quest_log.scenes()[0].script()).commands.into_iter()
            .filter_map(|c|match c {Command::Action {header:2,data,..} if data[0]==id=>Some(data[3]),_=>None}).collect();
        assert_eq!(actions,vec![0,face,face,0x08+dir],"initial face, two repeated turns, native Slower action");
    }

    #[test]
    fn quest_log_arrival_records_native_event_walks_and_save_cut_once() {
        use firered_data::quest_log::{decode_script,Command};
        // Use the city's northern road, rather than the blocked tree tile
        // at (7,9): the producer belongs to a real tile step, not a bump.
        let mut g = game_on("ViridianCity",21,1);
        g.clear_flag("FLAG_WORLD_MAP_VIRIDIAN_CITY");
        g.run_stmt_stub("setworldmapflag",vec!["FLAG_WORLD_MAP_VIRIDIAN_CITY"]);
        idle_frames(&mut g,1);
        assert_eq!(g.quest_log_recording.as_ref().unwrap().state(),1);
        let scene = &g.quest_log.scenes()[0];
        assert_eq!(scene.map(),(3,1));
        let commands = decode_script(scene.script()).commands;
        assert!(commands.iter().any(|c|matches!(c,Command::Event {header:42,action_index:2,payloads} if payloads==&vec![vec![89,0]])));
        step(&mut g,GbButton::Down,STEP);
        idle_frames(&mut g,1);
        assert_ne!(g.actor.tile(),(21,1),"the input must actually start a walk");
        let commands = decode_script(g.quest_log.scenes()[0].script()).commands;
        assert!(commands.iter().any(|c|matches!(c,Command::Action {header:2,data,..} if data[3]==0x10)),"actual normal walk recorded: {:?} at {:?}, locked {}",commands,g.actor.tile(),g.script_lock);
        let arrivals_before = decode_script(g.quest_log.scenes()[0].script()).commands.into_iter()
            .filter(|c|matches!(c,Command::Event {header:42,..})).collect::<Vec<_>>();
        g.run_stmt_stub("setworldmapflag",vec!["FLAG_WORLD_MAP_VIRIDIAN_CITY"]);
        let arrivals_after = decode_script(g.quest_log.scenes()[0].script()).commands.into_iter()
            .filter(|c|matches!(c,Command::Event {header:42,..})).collect::<Vec<_>>();
        assert_eq!(arrivals_after,arrivals_before,"revisit does not add an arrival event; normal field actions may flush meanwhile");
        g.save_write();
        assert!(g.quest_log_recording.is_none());
        let commands = decode_script(g.quest_log.scenes()[0].script()).commands;
        assert!(commands.iter().any(|c|matches!(c,Command::Action {header:41,duration:1,..})));
        assert!(commands.iter().any(|c|matches!(c,Command::Action {header:39,..})));
        let before = g.quest_log.bytes();g.cut_quest_log_recording();assert_eq!(g.quest_log.bytes(),before);
        g.enter_map("PalletTown",8,9);idle_frames(&mut g,2);
        assert!(g.quest_log_recording.is_none(),"Pallet is not a recorded arrival flag");
    }

    #[test]
    fn quest_log_live_snapshot_retains_retired_slots_coordinates_and_continue() {
        use firered_data::quest_log_objects::ObjectFlag as F;
        let mut g = game_on("PalletTown", 8, 9);
        let snapshot = g.snapshot_quest_log_objects().expect("fresh physical pool is known");
        assert!(snapshot[0].flag(F::IsPlayer));
        assert!(snapshot[0].flag(F::TrackedByCamera));
        assert_eq!(snapshot[0].local_id, 255);
        let (slot, i) = g.object_slots.iter().enumerate().find_map(|(slot, owner)| {
            if let Some(ObjectSlotOwner::Npc(i)) = *owner { g.npcs[i].active.then_some((slot, i)) } else { None }
        }).unwrap();
        let label = g.npcs[i].script.clone();
        // Native currentCoords can lead the interpolated sprite's pixels.
        g.object_coordinates[slot].current = (21,31);
        g.object_copyable_movements[slot] = 0x8c;
        g.object_ground[slot].previous_behavior = 0x21;
        g.object_ground[slot].on_stop = true;
        g.object_animation_pause_backups[slot].affine = true;
        let before = g.quest_log_object_component(slot).unwrap();
        assert_eq!((before.x,before.y),(21,31));
        assert_ne!((before.x,before.y),((g.npcs[i].px as i32 / MT + 7) as i16,(g.npcs[i].py as i32 / MT + 7) as i16));
        g.deactivate_object(i);
        let mut expected = before;expected.set_flag(F::Active,false);
        assert_eq!(g.quest_log_object_component(slot),Some(expected),"retirement only clears Active, not identity or visibility");
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut restored = game_on("Route1",12,10);restored.load_save(&saved);
        assert_eq!(restored.quest_log_object_component(slot),Some(expected));
        assert!(restored.capture_live_quest_log_scene_state(2).is_some());
        restored.add_object(&label);
        let new_slot = restored.object_slots.iter().enumerate().find_map(|(slot, owner)| {
            if let Some(ObjectSlotOwner::Npc(i)) = *owner { (restored.npcs[i].active && restored.npcs[i].script==label).then_some(slot) } else { None }
        }).unwrap();
        assert_eq!(new_slot,slot);
        let reused = restored.quest_log_object_component(slot).unwrap();
        assert!(reused.flag(F::Active));assert_eq!(reused.anim_id,0);
        assert!(!reused.flag(F::SpriteAffineAnimPausedBackup));
        assert_ne!((reused.x,reused.y),(expected.x,expected.y));

        let mut legacy = saved.clone();legacy.quest_log_object_components = None;
        restored.load_save(&legacy);
        assert!(restored.snapshot_quest_log_objects().is_none(),"legacy retired identity is unknown");
        let vars = restored.vars.native_snapshot();
        assert!(restored.capture_live_quest_log_scene_state(2).is_none());
        assert_eq!(restored.vars.native_snapshot(),vars,"failed capture must not prepare scene vars");
        restored.enter_map("Route1",12,10);
        assert!(restored.snapshot_quest_log_objects().is_some(),"ResetObjectEvents starts a known pool");
        restored.spawn_camera_object();
        let camera = restored.camera_event.unwrap();
        let camera_slot = restored.object_slot_for(ObjectSlotOwner::Camera(camera)).unwrap();
        let state = restored.quest_log_object_component(camera_slot).unwrap();
        assert_eq!((state.graphics_id,state.movement_type,state.local_id),(18,8,127));
        assert!(state.flag(F::Invisible));
        assert!(!state.flag(F::TrackedByCamera),"camera follows its sprite without setting the ObjectEvent bit");
        restored.deactivate_camera_event(camera);
        let mut expected = state;expected.set_flag(F::Active,false);
        assert_eq!(restored.quest_log_object_component(camera_slot),Some(expected));
    }

    #[test]
    fn quest_log_game_scene_capture_backs_up_live_state_without_fabricating_objects() {
        use firered_data::quest_log::{NativeScene,scene_pokemon_counts};
        let original=NativeScene::from_bytes(include_bytes!("../../../../../docs/regression-quest-log-rom/pallet_scene.bin")).unwrap();
        let objects=original.objects().map(|r|r.state()).collect::<Vec<_>>().try_into().unwrap();
        let mut g=game_on("CeladonCity",20,20);g.enter_map("PalletTown",10,10);
        let mon=g.party[0].clone();g.party=vec![mon.clone(),mon.clone()];
        g.party[0].hp=0;g.party[1].is_egg=true;
        pc_box_fixture(&mut g, 0, vec![(0, mon.clone())]);
        pc_box_fixture(&mut g, 13, vec![(0, mon.clone()), (1, mon)]);
        g.pc_boxes[13].get_slot_mut(0).unwrap().is_egg = true;
        g.dex_caught.clear();g.dex_seen.clear();
        g.flags.set("FLAG_SYS_POKEDEX_GET");g.flags.set("PORT_ONLY_QLOG_FLAG");
        g.vars.set("VAR_RESULT",1234);g.vars.set("VAR_TEMP_1",4321);
        let mut rematches=[0;100];rematches[0]=1;rematches[15]=30;
        rematches[16]=3;rematches[63]=30;rematches[64]=30;rematches[99]=1;
        g.trainer_rematches=firered_data::rematches::TrainerRematches::from_bytes(rematches);
        g.record_template_write("LOCALID_PALLET_SIGN_LADY",ObjectTemplateWrite::Position(-5,9));
        let scene=g.capture_quest_log_scene_state(2,&objects).unwrap();
        assert_eq!(scene.start_type(),2);assert_eq!(scene.map(),(3,0));assert_eq!(scene.warp_id(),-1);
        assert_eq!(scene.position(),(g.saved_player_position().0 as i16,g.saved_player_position().1 as i16));
        assert_eq!(scene.object_events(),original.object_events(),"caller-supplied exact objects are retained");
        assert_eq!(scene.flags(),g.flags.native_snapshot());
        assert_eq!(scene.snapshot().vars,g.vars.native_snapshot());
        assert_eq!(scene_pokemon_counts(&g.vars),(2,3),"eggs/fainted mons count, dex does not");
        assert_eq!(g.vars.get("VAR_0x40AA"),0x8001);assert_eq!(g.vars.get("VAR_0x40AB"),1);
        assert_eq!(g.vars.get("VAR_0x40AC"),0);assert_eq!(g.vars.get("VAR_0x40AD"),0x8000);
        assert_eq!(g.vars.get("VAR_QLBAK_MAP_LAYOUT"),g.map.layout_id());
        assert_eq!(g.vars.get("VAR_RESULT"),1234);assert_eq!(g.vars.get("VAR_TEMP_1"),4321);
        assert_eq!(scene.snapshot().templates,g.object_templates.quest_log_templates());
        assert_eq!(scene.snapshot().templates[0].position(),(-5,9));
        assert!(g.quest_log.scenes().iter().all(|s|s.start_type()==0),"capture neither admits nor starts a scene");
        let before=g.vars.native_snapshot();
        assert!(g.capture_quest_log_scene_state(0,&objects).is_none());
        assert_eq!(g.vars.native_snapshot(),before,"invalid capture changes no save vars");
        g.location_warp_id=5;
        let normal=g.capture_quest_log_scene_state(1,&objects).unwrap();
        assert_eq!(normal.start_type(),1);assert_eq!(normal.warp_id(),5);
    }

    #[test]
    fn native_quest_log_scene_bank_survives_game_save_and_restore() {
        use firered_data::quest_log::{NativeScene,ScriptWriter,UsedItem,SCENE_BYTES,Command,decode_script};
        let mut g=game_on("PalletTown",8,9);
        let empty=g.to_save().to_json();
        assert!(!empty.contains("\"quest_log\""),"old saves retain the absent optional field");
        let fixture=include_bytes!("../../../../../docs/regression-quest-log-rom/pallet_scene.bin");
        for tag in 0..7 {
            let mut raw=*fixture;raw[2]=tag;
            let mut writer=ScriptWriter::default();
            assert!(writer.record_event(4,2,&UsedItem {item:43,species:0xffff,param:0xffff}.payload()));
            assert!(writer.append(&Command::Action {header:39,duration:0,data:[0;4]}));
            g.quest_log.begin(NativeScene::from_bytes(&raw).unwrap());
            g.quest_log.update_script(writer.bytes());g.quest_log.end_scene();
        }
        let saved=g.to_save();let json=saved.to_json();
        assert_eq!(g.quest_log.next_scene(),3, "serialization does not mutate RAM history");
        g.save_write();
        assert_eq!(g.quest_log.next_scene(),0, "menu preparation sorts the real scene bank");
        assert_eq!(g.quest_log.scenes().each_ref().map(|s|s.map().1),[3,4,5,6]);
        let parsed=SaveState::from_json(&json).unwrap();
        let mut restored=game_on("Route1",10,6);restored.load_save(&parsed);
        assert_eq!(restored.quest_log.scenes().each_ref().map(|s|s.map().1),[3,4,5,6]);
        assert_eq!(restored.quest_log.next_scene(),0);
        assert_eq!(restored.map.name(),"PalletTown","historical snapshots do not replace the live save on Continue");
        assert_eq!(restored.quest_log.scenes()[0].object_events(),&fixture[8..0x148]);
        let commands=decode_script(restored.quest_log.scenes()[0].script()).commands;
        assert_eq!(commands[0],Command::Event {header:4,action_index:2,payloads:vec![vec![43,0,255,255,255,255]]});
        assert_eq!(restored.to_save().quest_log,parsed.quest_log);
        assert_eq!(restored.to_save().quest_log.unwrap().bytes().len(),SCENE_BYTES*4);
        let mut malformed:serde_json::Value=serde_json::from_str(&json).unwrap();
        malformed["quest_log"]=serde_json::json!([0,0]);
        assert!(SaveState::from_json(&malformed.to_string()).is_err());
        let old=SaveState::from_json(&empty).unwrap();restored.load_save(&old);
        assert!(restored.to_save().quest_log.is_none(),"loading an older save clears prior scene history");
    }

    #[test]
    fn native_step_roamer_precedes_slot_and_uses_its_level_for_repel() {
        for (map, kind, seed, state) in [
            ("Route1", 1, 2, 0xeaf8_2b9a),
            ("Route21_North", 2, 2, 0xeaf8_2b9a),
        ] {
            for lead_level in [40, 60] {
                let mut g = game_on(map, 10, 3);
                g.party[0].level = lead_level;
                g.party[0].moves.push(("SURF".into(),15));
                g.repel_steps = 200;
                let tile = (0..g.map.map_height() as i32).flat_map(|y|
                    (0..g.map.map_width() as i32).map(move |x| (x,y)))
                    .find(|&(x,y)| g.map.encounter_type_at(x,y) == kind).unwrap();
                g.actor.place(tile.0,tile.1,Direction::Down);
                g.last_behavior = g.map.behavior_at(tile.0,tile.1);
                g.roamer = Some(firered_data::roamer::RoamerState {
                    species: "RAIKOU".into(), level: 50, ivs: [0;6], hp: 100,
                    personality: Some(123), status: None, active: true,
                    location: map.into(), history: Default::default(),
                });
                g.wild_encounter.steps = 255;
                g.rng = firered_data::encounters::EncounterRng::new(seed);
                g.on_arrive(tile.0,tile.1);
                assert_eq!((g.rng.calls(),g.rng.state()),(1,state),
                    "rate uses its own stream; global draws only the roamer on {map}");
                assert_eq!((g.wild_encounter.rate_draws,g.wild_encounter.rng_state),(1,12345));
                if lead_level == 40 {
                    assert!(g.pending_roamer);
                    assert_eq!(g.pending_encounter,Some(("RAIKOU".into(),50)));
                } else {
                    assert!(!g.pending_roamer);
                    assert_eq!(g.pending_encounter,None,"repelled roamer does not fall back to a wild mon");
                }
                assert_eq!(g.pending_encounter_slot,None);
            }
        }
    }

    #[test]
    fn native_step_repel_skips_fainted_and_egg_party_slots() {
        let mut g = game_on("Route1",10,3);
        g.party[0].level = 80;
        g.party[0].hp = 0;
        let mut egg = firered_data::Mon::new(&g.pokedex,"RATTATA",80,&["TACKLE"]);
        egg.is_egg = true;
        g.party.push(egg);
        g.party.push(firered_data::Mon::new(&g.pokedex,"RATTATA",2,&["TACKLE"]));
        g.repel_steps = 200;
        let tile = (0..g.map.map_height() as i32).flat_map(|y|
            (0..g.map.map_width() as i32).map(move |x| (x,y)))
            .find(|&(x,y)| g.map.encounter_type_at(x,y) == 1).unwrap();
        g.actor.place(tile.0,tile.1,Direction::Down);
        g.last_behavior = g.map.behavior_at(tile.0,tile.1);
        g.wild_encounter.steps = 255;
        g.rng = firered_data::encounters::EncounterRng::new(0);
        g.on_arrive(tile.0,tile.1);
        assert_eq!(g.pending_encounter,Some(("RATTATA".into(),3)));
        assert_eq!((g.rng.calls(),g.rng.state()), (85,0xa06cd914), "slot, level and native mon creation all happen before the transition");
        let mon=g.prepared_enemy_mon.as_ref().unwrap();
        assert_eq!(mon.personality,0x68499fe3);
        assert_eq!(mon.ivs,[0, 31, 13, 12, 3, 8]);
        assert_eq!(g.wild_encounter.rate_draws,1);
    }

    #[test]
    fn native_step_water_behavior_change_runs_global_gate_first() {
        let mut g = game_on("Route21_North",10,3);
        g.party[0].moves.push(("SURF".into(),15));
        let tile = (0..g.map.map_height() as i32).flat_map(|y|
            (0..g.map.map_width() as i32).map(move |x| (x,y)))
            .find(|&(x,y)| g.map.encounter_type_at(x,y) == 2).unwrap();
        g.actor.place(tile.0,tile.1,Direction::Down);
        g.last_behavior = g.map.behavior_at(tile.0,tile.1).wrapping_add(1);
        g.wild_encounter.steps = 255;
        g.rng = firered_data::encounters::EncounterRng::new(1);
        g.on_arrive(tile.0,tile.1);
        assert_eq!(g.pending_encounter,None);
        assert_eq!((g.rng.calls(),g.rng.state()),(1,0x965f_6d3d),
            "native global roll 95 fails before the independent rate test");
        assert_eq!(g.wild_encounter.rate_draws,0);
    }

    #[test]
    fn native_step_cooldown_and_failed_rate_use_separate_streams() {
        let mut g = game_on("Route1",10,3);
        let tile = (0..g.map.map_height() as i32).flat_map(|y|
            (0..g.map.map_width() as i32).map(move |x| (x,y)))
            .find(|&(x,y)| g.map.encounter_type_at(x,y) == 1).unwrap();
        g.actor.place(tile.0,tile.1,Direction::Down);
        g.last_behavior = g.map.behavior_at(tile.0,tile.1);
        g.wild_encounter = firered_data::encounters::rate::WildEncounterState::seeded(1);
        g.rng = firered_data::encounters::EncounterRng::new(1);
        g.on_arrive(tile.0,tile.1);
        assert_eq!((g.wild_encounter.steps,g.wild_encounter.rate_draws,g.wild_encounter.rng_state),(1,0,1));
        assert_eq!((g.rng.calls(),g.rng.state()),(1,0x965f_6d3d));
        // After the native six-step cooldown, rate roll 838 fails against 336.
        g.wild_encounter.steps = 6;
        g.rng = firered_data::encounters::EncounterRng::new(1);
        g.on_arrive(tile.0,tile.1);
        assert_eq!(g.rng.calls(),0,"the rate test never consumes global Random");
        assert_eq!((g.wild_encounter.buff,g.wild_encounter.rng_state,g.wild_encounter.rate_draws),(21,0x41c6_7ea6,1));
        g.enter_map("Route1",tile.0,tile.1);
        assert_eq!((g.wild_encounter.buff,g.wild_encounter.steps),(0,0));
        assert_eq!(g.wild_encounter.rng_state,0x41c6_7ea6,"map loads reset immunity without reseeding");
    }

    #[test]
    fn altering_cave_walking_and_sweet_scent_read_the_current_save_variable() {
        let map = "SixIsland_AlteringCave";
        let mut g = game_on(map, 6, 2);
        assert_eq!(g.map.encounter_type_at(6, 2), 1);
        for (set, species) in [(0, "ZUBAT"), (1, "MAREEP"), (8, "SMEARGLE"), (9, "ZUBAT")] {
            g.vars.set("VAR_ALTERING_CAVE_WILD_SET", set);
            assert!(g.sweet_scent_encounter());
            assert_eq!(g.pending_encounter.take().unwrap().0, species);
            g.wild_encounter = firered_data::encounters::rate::WildEncounterState::seeded(0);
            g.wild_encounter.steps = u8::MAX;
            g.roll_step_encounter(map, false, false);
            assert_eq!(g.pending_encounter.take().unwrap().0, species);
        }
    }

    #[test]
    fn native_sweet_scent_preserves_tanoby_rare_slot() {
        let mut g = game_on("SevenIsland_TanobyRuins_MoneanChamber",10,3);
        g.set_flag("FLAG_SYS_UNLOCKED_TANOBY_RUINS");
        let tile = (0..g.map.map_height() as i32).flat_map(|y|
            (0..g.map.map_width() as i32).map(move |x| (x,y)))
            .find(|&(x,y)| g.map.encounter_type_at(x,y) == 1).unwrap();
        g.actor.place(tile.0,tile.1,Direction::Down);
        g.rng = firered_data::encounters::EncounterRng::new(50);
        assert!(g.sweet_scent_encounter());
        assert_eq!(g.pending_encounter_slot,Some(11));
        assert_eq!(g.pending_encounter,Some(("UNOWN".into(),25)));
        assert_eq!((g.rng.calls(),g.rng.state()),(336,0x5720d8a3));
        assert_eq!(g.prepared_enemy_mon.as_ref().unwrap().personality,0x9c4dbeef);
        g.start_wild_battle("UNOWN",25);
        assert_eq!(firered_data::unown::unown_letter(g.battle.as_ref().unwrap().enemy.personality),27);
    }

    #[test]
    fn native_sweet_scent_party_effect_waits_and_preserves_player_palette() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g=game_on("Route1",10,6);
        g.party[0].moves.push(("SWEET_SCENT".into(),20));
        open_mon_menu(&mut g);
        pick_mon_row(&mut g,"SWEET_SCENT");
        assert!(g.show_mon.is_some());
        assert!(g.sweet_scent.is_none());
        assert!(g.pending_encounter.is_none());
        wait_for_show_mon(&mut g);
        assert!(g.sweet_scent.is_some());
        assert!(g.sfx.recent().iter().any(|e|e.name=="SE_M_SWEET_SCENT"));
        let tile=g.actor.tile();let clock=rng_clock_checkpoint(&g);let steps=g.total_steps;
        let rate_draws=g.wild_encounter.rate_draws;
        for _ in 0..200 {
            if !g.sweet_scent.as_ref().unwrap().fade.active() {break;}
            let mut input=InputState::new();input.begin_frame();input.press(GbButton::Right);
            g.update(&input);
            assert!(g.pending_encounter.is_none());
            assert_eq!(g.actor.tile(),tile);
        }
        let e=g.sweet_scent.as_ref().unwrap();
        assert!(!e.fade.active());assert_eq!((e.fade.bg_coeff(),e.fade.obj_coeff(),e.hold),(8,8,0));
        let mut tinted=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
        g.draw(&mut tinted);
        let effect=g.sweet_scent.take();
        let mut normal=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
        g.draw(&mut normal);
        g.sweet_scent=effect;
        assert_eq!(tinted.get_pixel(0,0),normal.get_pixel(0,0).map(|c|crate::fade::blend_rgb_target(c,[31,0,0],8)));
        let cam_x=g.camera.position.x.round() as i32;let cam_y=g.camera.position.y.round() as i32;
        let mut player=FrameBuffer::new(RenderConfig::new(240,160),Rgba::new(0,0,0,0));
        g.draw_player(&mut player,cam_x,cam_y);
        let mut preserved=0;
        for y in 0..160 {for x in 0..240 {
            let c=player.get_pixel(x,y).unwrap();
            if c.a!=0 && normal.get_pixel(x,y)==Some(c) {
                assert_eq!(tinted.get_pixel(x,y),Some(c),"player's OBJ palette is excluded");preserved+=1;
            }
        }}
        assert!(preserved>50);
        if let Ok(dir)=std::env::var("FRLG_SC_CAPTURE_DIR") {
            normal.save_png(std::path::Path::new(&dir).join("normal.png").as_path()).unwrap();
            tinted.save_png(std::path::Path::new(&dir).join("sweet-scent.png").as_path()).unwrap();
        }
        idle_frames(&mut g,64);
        assert_eq!(g.sweet_scent.as_ref().unwrap().hold,64);
        assert!(g.pending_encounter.is_none());
        assert_eq!((rng_action_draws(&g,clock),g.total_steps,g.wild_encounter.rate_draws),(0,steps,rate_draws));
        idle_frames(&mut g,1);
        assert!(g.pending_encounter.is_some(),"encounter only on the next task call after counter64");
        assert!(g.script_overlay.is_none());
        pump_encounter(&mut g);
        assert!(g.battle.is_some());assert!(g.sweet_scent.is_none());
    }

    #[test]
    fn native_sweet_scent_failure_restores_palette_before_original_script() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g=game_on("PalletTown_PlayersHouse_1F",4,6);
        g.party[0].moves.push(("SWEET_SCENT".into(),20));
        open_mon_menu(&mut g);pick_mon_row(&mut g,"SWEET_SCENT");
        wait_for_show_mon(&mut g);
        for _ in 0..300 {
            if g.sweet_scent.as_ref().is_some_and(|s|s.returning) {break;}
            assert!(field082_registered_text(&g).is_none());idle_frames(&mut g,1);
        }
        assert!(g.sweet_scent.as_ref().unwrap().returning);
        assert!(field082_registered_text(&g).is_none());assert!(g.pending_encounter.is_none());
        for _ in 0..200 {
            if field082_registered_text(&g).is_some() {break;}
            idle_frames(&mut g,1);
        }
        assert!(g.sweet_scent.is_none());assert!(g.notice.is_none());
        assert_eq!(g.native_field_message.debug()["printer"]["raw"],
            serde_json::json!(firered_data::field_text_native::source("Text_LooksLikeNothingHere").unwrap()));
        assert_eq!(g.script_run.as_ref().map(|r|r.label.as_str()),Some("EventScript_FailSweetScent"));
        if let Ok(dir)=std::env::var("FRLG_SC_CAPTURE_DIR") {
            idle_frames(&mut g,300);
            let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);g.draw(&mut fb);
            fb.save_png(std::path::Path::new(&dir).join("failure.png").as_path()).unwrap();
        }
    }

    #[test]
    fn native_sweet_scent_field_effect_uses_the_selected_mon_callback() {
        let mut g=game_on("PalletTown_PlayersHouse_1F",4,6);
        g.party.push(firered_data::Mon::new(&g.pokedex,"ODDISH",20,&["SWEET_SCENT"]));
        g.field_effect_args.insert(0,1);
        assert!(g.run_field_effect("FLDEFF_SWEET_SCENT"));
        assert_eq!(g.show_mon.as_ref().unwrap().mon,1);
        wait_for_show_mon(&mut g);
        assert!(g.sweet_scent.is_some(),"FldEff callback starts the same task as party use");
        for _ in 0..400 {
            if field082_registered_text(&g).is_some() {break;}
            idle_frames(&mut g,1);
        }
        assert_eq!(g.script_run.as_ref().map(|r|r.label.as_str()),Some("EventScript_FailSweetScent"));
        assert_eq!(g.native_field_message.debug()["printer"]["raw"],
            serde_json::json!(firered_data::field_text_native::source("Text_LooksLikeNothingHere").unwrap()));
    }

    #[test]
    fn native_sweet_scent_checks_roamer_before_drawing_wild_slot() {
        let mut g = game_on("Route1",10,3);
        let tile = (0..g.map.map_height() as i32).flat_map(|y|
            (0..g.map.map_width() as i32).map(move |x| (x,y)))
            .find(|&(x,y)| g.map.encounter_type_at(x,y) == 1).unwrap();
        g.actor.place(tile.0,tile.1,Direction::Down);
        g.roamer = Some(firered_data::roamer::RoamerState {
            species: "RAIKOU".into(), level: 50, ivs: [0;6], hp: 100,
            personality: Some(123), status: None, active: true,
            location: "Route1".into(), history: Default::default(),
        });
        g.rng = firered_data::encounters::EncounterRng::new(2);
        assert!(g.sweet_scent_encounter());
        assert!(g.pending_roamer);
        assert_eq!(g.pending_encounter, Some(("RAIKOU".into(),50)));
        assert_eq!(g.pending_encounter_slot,None);
        assert_eq!((g.rng.calls(),g.rng.state()), (1,0xeaf82b9a),
            "a successful roamer roll bypasses the ordinary table");
    }

    #[test]
    fn native_sweet_scent_guarantees_land_and_water_without_rate_or_repel() {
        for (map, encounter_type, species, level) in [
            ("Route1", 1, "RATTATA", 3),
            ("CeruleanCave_1F", 2, "PSYDUCK", 40),
        ] {
            let mut g = game_on(map, 10, 3);
            let tile = (0..g.map.map_height() as i32).flat_map(|y|
                (0..g.map.map_width() as i32).map(move |x| (x,y)))
                .find(|&(x,y)| g.map.encounter_type_at(x,y) == encounter_type).unwrap();
            g.actor.place(tile.0,tile.1,Direction::Down);
            g.party[0].level = 80;
            g.repel_steps = 200;
            g.rng = firered_data::encounters::EncounterRng::new(0);
            assert!(g.sweet_scent_encounter(), "no rate test on {map}");
            assert_eq!(g.pending_encounter, Some((species.into(),level)));
            assert!(!g.pending_roamer);
            assert_eq!((g.rng.calls(),g.rng.state()), (85,0xa06cd914), "slot, level and native mon creation all happen before the transition");
        let mon=g.prepared_enemy_mon.as_ref().unwrap();
        assert_eq!(mon.personality,0x68499fe3);
        assert_eq!(mon.ivs,[0, 31, 13, 12, 3, 8]);
        }
        let mut g = game_on("PalletTown",8,9);
        let before = (g.rng.calls(),g.rng.state());
        assert!(!g.sweet_scent_encounter());
        assert_eq!((g.rng.calls(),g.rng.state()),before,"no table means no draw");
    }

    #[test]
    fn native_unown_rare_slot_survives_field_step_and_battle_intro() {
        let mut g = game_on("SevenIsland_TanobyRuins_MoneanChamber", 10, 3);
        g.set_flag("FLAG_SYS_UNLOCKED_TANOBY_RUINS");
        let tile = (0..g.map.map_height() as i32).flat_map(|y|
            (0..g.map.map_width() as i32).map(move |x| (x,y)))
            .find(|&(x,y)| g.map.encounter_type_at(x,y) == 1 && !g.map.is_blocked(x,y)).unwrap();
        g.actor.place(tile.0, tile.1, Direction::Down);
        g.last_behavior = g.map.behavior_at(tile.0, tile.1);
        g.wild_encounter.steps = 255;
        g.rng = firered_data::encounters::EncounterRng::new(50);
        g.on_arrive(tile.0, tile.1);
        assert_eq!(g.pending_encounter, Some(("UNOWN".into(),25)));
        assert_eq!((g.rng.calls(),g.rng.state()), (336,0x5720d8a3),
            "field generation finishes before the transition starts");
        let prepared = g.prepared_enemy_mon.as_ref().unwrap().clone();
        let clock = rng_clock_checkpoint(&g);
        pump_encounter(&mut g);
        let mon = &g.battle.as_ref().expect("real field encounter reached battle").enemy;
        // Independent native replay: independent rate=0, global slot=99 -> 11,
        // fixed-level draw, high-word-first Unown rejection loop, packed IVs.
        assert_eq!(firered_data::unown::unown_letter(mon.personality), 27);
        assert_eq!(mon.personality, 0x9c4dbeef);
        assert_eq!(mon.ivs, [19,6,10,0,25,21]);
        assert_eq!((mon.personality,mon.ivs), (prepared.personality,prepared.ivs));
        assert_eq!(rng_action_draws(&g,clock), 0, "transition consumes only VBlank, never regenerates the enemy");
    }

    #[test]
    fn unown_wild_letter_matches_chamber_pool() {
        let mut g = game_on("SevenIsland_TanobyRuins_MoneanChamber", 10, 3);
        g.set_flag("FLAG_SYS_UNLOCKED_TANOBY_RUINS");
        g.pending_encounter = Some(("UNOWN".to_string(), 25));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        let b = g.battle.as_ref().expect("unown battle");
        assert_eq!(b.enemy.species, "UNOWN");
        let letter = firered_data::unown::unown_letter(b.enemy.personality);
        assert!(
            matches!(letter, 0 | 27),
            "letter {} outside the Monean pool",
            letter
        );
        assert!(b.enemy.personality > 0xFFFF, "full-width word");
        assert_eq!(b.enemy.nature as u32, b.enemy.personality % 25);
    }

    /// M336: the PC storage page renders the box wallpaper strip — two
    /// boxes with different wallpapers produce different header bands.
    #[test]
    fn pc_box_wallpaper_renders() {
        use dotzuki_engine::render_config::RenderConfig;
        let fb = || {
            FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::rgb(0, 0, 0),
            )
        };
        let mut g = game_on("Route4_PokemonCenter_1F", 11, 2);
        enter_pc_boxes(&mut g);
        assert!(g.pc_menu.as_ref().unwrap().storage.is_some(), "the storage page owns this frame");
        let mut fbs = fb();
        g.draw(&mut fbs);
        assert!(
            !g.pc_boxes.is_empty(),
            "boxes present"
        );
        // The header band (y 0..40) carries wallpaper pixels: non-black.
        let colored = (0..40usize)
            .flat_map(|y| (0..SCREEN_W).map(move |x| (y, x)))
            .filter(|(y, x)| {
                let i = (y * (SCREEN_W as usize) + *x as usize) * 4;
                fbs.data[i] > 0 || fbs.data[i + 1] > 0 || fbs.data[i + 2] > 0
            })
            .count();
        assert!(colored > 100, "wallpaper strip renders ({colored} px)");
        let _ = &mut fbs;
    }

    /// Original GetCursorCoordsByPos's party lead, five-member column,
    /// CANCEL button and six-column physical box grid.
    #[test]
    fn pc_slot_positions() {
        use crate::storage_cursor::{Area, Cursor};
        assert_eq!(Cursor::position_coords(Area::Party, 0, false), (104, 52));
        assert_eq!(Cursor::position_coords(Area::Party, 1, false), (152, 4));
        assert_eq!(Cursor::position_coords(Area::Party, 5, false), (152, 100));
        assert_eq!(Cursor::position_coords(Area::Party, 6, false), (152, 132), "CANCEL is the seventh cursor cell");
        assert_eq!(Cursor::position_coords(Area::Box, 7, false), (124, 56));
    }

    /// M346 + M887: the storage page is a graphical box — wallpaper fills the
    /// panel, a box's mon draws as the ROM's own 32x32 cell icon, and the
    /// selection mark is the hand cursor.
    #[test]
    fn pc_box_grid_renders() {
        use dotzuki_engine::render_config::RenderConfig;
        let fb = || {
            FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::rgb(0, 0, 0),
            )
        };
        let mut g = game_on("Route4_PokemonCenter_1F", 11, 2);
        enter_pc_boxes(&mut g);
        // Draw fixture: the unique saved owner occupies physical box slot 0.
        let m = g.party[0].clone();
        pc_box_fixture(&mut g, 0, vec![(0, m)]);
        // Frame A: with the box mon. Frame B: slot empty.
        let mut fa = fb();
        g.draw(&mut fa);
        pc_box_fixture(&mut g, 0, vec![]);
        let mut fb2 = fb();
        g.draw(&mut fb2);
        // The ROM's own cell (`InitBoxMonSprites`: the 32x32 icon's top-left
        // is `(84 + 24c, 28 + 24r)`) — cell 0 is (84, 28)..(116, 60), and the
        // two frames differ inside it (the hand sits on the same spot in both,
        // so what differs is the icon around it).
        let mut diff = 0u32;
        for y in 28..60usize {
            for x in 84..116usize {
                let i = (y * SCREEN_W as usize + x) * 4;
                if fa.data[i..i + 4] != fb2.data[i..i + 4] {
                    diff += 1;
                }
            }
        }
        assert!(diff > 16, "box slot 0 draws an icon ({diff} px differ)");
        // Wallpaper fills the panel: a mid-panel pixel is not the band
        // colour and not black.
        let i = (60 * SCREEN_W as usize + 100) * 4;
        let px = [fa.data[i], fa.data[i + 1], fa.data[i + 2]];
        assert!(
            px != [0x28, 0x28, 0x30] && px != [0, 0, 0],
            "wallpaper fills the panel ({px:?})"
        );
        // WITHDRAW's original cursor starts in Box 0 even with a party.
        let cursor_state = g.pc_menu.as_ref().unwrap().storage.as_ref().unwrap();
        assert_eq!(cursor_state.cursor().area(), crate::storage_cursor::Area::Box);
        assert_eq!(cursor_state.cursor().slot(), 0);
        let pose = cursor_state.hand_frame();
        let cursor = firered_data::mon_markings::hand(pose, false);
        let py = if pose == 0 { 4 } else { 5 };
        let ci = (py * 32 + 20) * 4;
        let si = ((16 + py) * SCREEN_W as usize + 84 + 20) * 4;
        assert_eq!(&fa.data[si..si + 4], &cursor[ci..ci + 4], "the original hand frame on its mapped box cell");
        assert_eq!(&fa.data[si..si + 3], &[148, 148, 172], "RGB5 expanded with the source floor rule");
    }

    fn pc_shift_layer_tick(
        runtime: &mut crate::storage_core::StorageRuntime,
        game: &mut FireRedGame,
        joy: u8,
    ) {
        let input=crate::mon_markings::test_support::input(u16::from(joy));
        assert!(!runtime.tick(&input,u16::from(joy),game), "a carry callback cannot close the PC");
    }

    fn pc_shift_layer_wait_main(runtime: &mut crate::storage_core::StorageRuntime, game: &mut FireRedGame) {
        for _ in 0..300 {
            if runtime.debug()["task"].as_str()==Some("Main") {return;}
            pc_shift_layer_tick(runtime,game,0);
        }
        panic!("original storage task did not return to Main");
    }

    fn pc_shift_layer_action(runtime: &mut crate::storage_core::StorageRuntime, game: &mut FireRedGame, action: u64) {
        assert_eq!(runtime.debug()["task"].as_str(),Some("Main"));
        pc_shift_layer_tick(runtime,game,1);
        pc_shift_layer_tick(runtime,game,0);
        pc_shift_layer_tick(runtime,game,0);
        assert_eq!(runtime.debug()["popup"]["rows"][0].as_u64(),Some(action),
                   "MOVE/SHIFT is the real leading original action row");
        pc_shift_layer_tick(runtime,game,1);
    }

    /// Real MOVE/SHIFT input and all twenty source task callbacks, rendered
    /// through PcMenu::draw's sole OBJ/BG1 helper. Independent original C
    /// supplies physical Sprite identities/centers/OAM order; original PNGs
    /// supply every expected pixel, including the transparent negative space.
    #[test]
    fn pc_shift_original_c_whole_layer_and_busy_input_each_callback() {
        use crate::storage_cursor::Area;
        use crate::storage_core::StorageRuntime;
        use dotzuki_engine::render_config::RenderConfig;
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../assets/recreation-storage-motion/render-oracle");
        let metadata:serde_json::Value=serde_json::from_slice(
            &std::fs::read(root.join("shift-layer-all.json")).unwrap()).unwrap();
        let rle=std::fs::read(root.join("shift-layer-all.rgba.rle")).unwrap();
        let bytes=u64::from_le_bytes(rle[..8].try_into().unwrap()) as usize;
        let mut expected=Vec::with_capacity(bytes);
        assert_eq!((rle.len()-8)%8,0);
        for run in rle[8..].chunks_exact(8) {
            for _ in 0..u32::from_le_bytes(run[..4].try_into().unwrap()) {
                expected.extend_from_slice(&run[4..8]);
            }
        }
        assert_eq!(expected.len(),bytes);
        let entries=metadata["frames"].as_array().unwrap();
        assert_eq!(entries.len(),120, "six source configurations, twenty callbacks each");
        for case in metadata["cases"].as_array().unwrap() {
            let area=if case["area"].as_u64()==Some(0) {Area::Box} else {Area::Party};
            let slot=case["slot"].as_u64().unwrap() as u8;
            let held_priority=case["initial_held_priority"].as_u64().unwrap() as u8;
            let grab_priority=case["grab_held_priority"].as_u64().unwrap() as u8;
            for busy in [0u8,255] {
                let mut game=game_on("Route4_PokemonCenter_1F",11,2);
                let mut old_held=firered_data::Mon::new(&game.pokedex,"CHARIZARD",35,&["EMBER","GROWL"]);
                old_held.nickname="SHIFT HELD".into();old_held.personality=1000;
                old_held.ot_id=0x12345678;old_held.ot_name="HELD".into();old_held.markings=0xa5;
                let mut old_target=firered_data::Mon::new(&game.pokedex,"RATICATE",30,&["TACKLE","TAIL_WHIP"]);
                old_target.nickname="SHIFT TARGET".into();old_target.personality=2000;
                old_target.ot_id=0x76543210;old_target.ot_name="TARGET".into();old_target.markings=0xde;
                game.party.clear();
                let mut box_mons=Vec::new();
                if grab_priority==1 {
                    // The second living member makes MOVE a legal original
                    // action; a box target's remote member will be hidden.
                    game.party.push(old_held.clone());
                    let mut remote=old_target.clone();
                    remote.nickname="REMOTE".into();remote.ot_id=0xabcdef01;remote.markings=0;
                    game.party.push(remote);
                    // The source compaction task closes the physical gap
                    // after GRAB; the third member then occupies party slot1.
                    if area==Area::Party {game.party.push(old_target.clone());}
                } else {
                    box_mons.push((0,old_held.clone()));
                    if area==Area::Party {game.party.push(old_target.clone());}
                }
                if area==Area::Box {box_mons.push((usize::from(slot),old_target.clone()));}
                pc_box_fixture(&mut game,0,box_mons);
                let mut runtime=StorageRuntime::new(2,game.party.len());
                if grab_priority==1 {
                    runtime.fixture_cursor(Area::Buttons,0);
                    pc_shift_layer_tick(&mut runtime,&mut game,1);
                    pc_shift_layer_wait_main(&mut runtime,&mut game);
                    runtime.fixture_cursor(Area::Party,0);
                } else {runtime.fixture_cursor(Area::Box,0);}
                pc_shift_layer_action(&mut runtime,&mut game,3);
                pc_shift_layer_wait_main(&mut runtime,&mut game);
                assert_eq!(runtime.held_priority(),grab_priority);
                if area==Area::Box && runtime.party_steps()!=0 {
                    runtime.fixture_cursor(Area::Party,6);
                    pc_shift_layer_tick(&mut runtime,&mut game,1);
                    pc_shift_layer_wait_main(&mut runtime,&mut game);
                } else if area==Area::Party && runtime.party_steps()==0 {
                    runtime.fixture_cursor(Area::Buttons,0);
                    pc_shift_layer_tick(&mut runtime,&mut game,1);
                    pc_shift_layer_wait_main(&mut runtime,&mut game);
                }
                runtime.fixture_cursor(area,slot);
                assert_eq!(runtime.held_priority(),held_priority,
                           "the original party transition commits the current-area priority");
                let held_before=serde_json::to_value(runtime.held().unwrap()).unwrap();
                let owners_before=serde_json::to_value((&game.party,&game.pc_boxes)).unwrap();
                let target=|runtime:&StorageRuntime,game:&FireRedGame| {
                    serde_json::to_value(if area==Area::Box {
                        game.pc_boxes[0].get_slot(usize::from(slot)).unwrap()
                    } else {runtime.party_mon(&game.party,usize::from(slot)).unwrap()}).unwrap()
                };
                let target_before=target(&runtime,&game);
                pc_shift_layer_action(&mut runtime,&mut game,4);
                assert_eq!(runtime.debug()["task"].as_str(),Some("Carry(Shift, 0)"));
                for frame in 0..20usize {
                    // Each row is the image after consuming Carry(_, frame),
                    // not a screenshot of the state before that callback.
                    pc_shift_layer_tick(&mut runtime,&mut game,busy);
                    let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::new(0,0,0,0));
                    draw_pc_storage_objects(&mut fb,&runtime,&game.party,&game.pc_boxes,0,
                                            firered_data::IconDb::shared());
                    let entry=entries.iter().find(|entry|
                        entry["config"]==case["config"] && entry["frame"].as_u64()==Some(frame as u64)).unwrap();
                    let at=entry["index"].as_u64().unwrap() as usize*240*160*4;
                    let golden=&expected[at..at+240*160*4];
                    for (pixel,(actual,wanted)) in fb.data.chunks_exact(4).zip(golden.chunks_exact(4)).enumerate() {
                        assert_eq!(actual,wanted,"config{} sourcecase{} frame{frame} busy{busy}: x{} y{}",
                                   case["config"],case["source_case"],pixel%240,pixel/240);
                    }
                    if frame<18 {
                        assert_eq!(serde_json::to_value(runtime.held().unwrap()).unwrap(),held_before,
                                   "render sprite exchange cannot change held data before commit");
                        assert_eq!(serde_json::to_value((&game.party,&game.pc_boxes)).unwrap(),owners_before,
                                   "both complete saved owners stay unchanged through timer16");
                        assert_eq!(target(&runtime,&game),target_before);
                    } else {
                        assert_eq!(serde_json::to_value(runtime.held().unwrap()).unwrap(),target_before);
                        assert_eq!(target(&runtime,&game),held_before);
                    }
                    assert!(!runtime.quick_mode(), "busy Select is swallowed during the task");
                    assert!(runtime.debug()["popup"].is_null(), "busy A cannot open another popup");
                }
                assert_eq!(runtime.debug()["task"].as_str(),Some("Main"));
            }
        }
    }

    /// M888：光标停在**有怪的槽**上那一屏 —— 64x64 立绘、PKMN DATA 面板的另一半
    /// （bank 0 的白字）、名字/种类/性别+等级三行、波形的「on」动画、标记组合；
    /// 光标移开就整组消失（回到 M886 那一态）。落位与颜色都是照真机那一帧核出来的
    /// （docs/regression-m888），锚点像素值也照抄那一帧。
    #[test]
    fn the_storage_display_mon_screen_carries_the_roms_pieces() {
        use dotzuki_engine::render_config::RenderConfig;
        fn px(fb: &FrameBuffer, x: usize, y: usize) -> [u8; 3] {
            let i = (y * SCREEN_W as usize + x) * 4;
            [fb.data[i], fb.data[i + 1], fb.data[i + 2]]
        }
        fn q5(c: [u8; 3]) -> [u8; 3] {
            [c[0] >> 3, c[1] >> 3, c[2] >> 3]
        }
        let mut g = game_on("Route4_PokemonCenter_1F", 11, 2);
        g.party.clear();
        enter_pc_boxes(&mut g);
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 1, "the storage page");
        // Box slot 0 carries the mon and the cursor sits *on* it — the state
        // the scene captures (no RIGHT workaround any more).
        let mon = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 5, &["SCRATCH"]);
        pc_box_fixture(&mut g, 0, vec![(0, mon)]);
        pc_render_cursor(&mut g, crate::storage_cursor::Area::Box, 0);
        // The waveform's own clock: pin it to the step the ROM's frame shows
        // (the anims' first frames — sheet frames 1 and 5).
        g.pc_menu.as_mut().unwrap().storage_frame = 0;
        let render = |g: &mut FireRedGame| {
            let mut fb = FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::rgb(0, 0, 0),
            );
            g.draw(&mut fb);
            fb
        };
        let fb = render(&mut g);
        // The panel's *other* half: the 「PKMN DATA」 bar prints in bank 0's
        // white where the backdrop's no-display half has bank 2's grey.
        assert_eq!(px(&fb, 15, 5), [255, 255, 255], "the panel's display half");
        // The three window lines (FONT_NORMAL at (6, 88)/(6, 102) and the level
        // line at x 10, 14 pixels apart): the first inked pixels of each.
        assert_eq!(px(&fb, 7, 91), [255, 255, 255], "the nickname's first ink");
        assert_eq!(px(&fb, 10, 103), [255, 255, 255], "…the species line's");
        // The gender symbol prints in `TEXT_COLOR_RED` — bank 3's entry 4, the
        // blue FRLG's male symbols use — with entry 5 as its shadow.
        assert_eq!(px(&fb, 12, 117), [123, 189, 255], "the male symbol");
        // FONT_NORMAL (RenderText ignores Japanese letterSpacing in English):
        // the source Lv glyph starts at x22/y120, while level 5's first ink is x32/y118.
        assert_eq!(px(&fb, 22, 120), [255, 255, 255], "the source Lv glyph");
        assert_eq!(px(&fb, 32, 118), [255, 255, 255], "the level's first ink");
        // The 64x64 front picture at (8, 16): a pixel of the mon's own art
        // (5-bit compare — the asset keeps the PNG's 8-bit value).
        assert_eq!(q5(px(&fb, 30, 30)), q5([255, 148, 66]), "the front picture");
        // The waveform pair's 「on」 anims start on sheet frames 1 and 5
        // (`ANIMCMD_FRAME(2)`/`(10)`, two tiles a frame) at (0, 5)/(63, 5).
        assert_eq!(px(&fb, 8, 5), [82, 131, 164], "the left waveform, frame 1");
        assert_eq!(px(&fb, 73, 6), [90, 164, 205], "…the right one, frame 5");
        // The marking combo's all-off image at (24, 146).
        assert_eq!(px(&fb, 26, 147), [156, 156, 156], "the marking combo");
        // The cursor steps off the mon: everything above goes back to the
        // backdrop's 「no display mon」 state.
        pc_render_cursor(&mut g, crate::storage_cursor::Area::Box, 1);
        let fb2 = render(&mut g);
        let screen = firered_data::battle_bg::pokemon_storage_screen();
        let at = |x: usize, y: usize| {
            let i = (y * SCREEN_W as usize + x) * 4;
            pc_source_rgb([screen[i], screen[i + 1], screen[i + 2]])
        };
        assert_eq!(px(&fb2, 15, 5), pc_source_rgb([181, 181, 181]), "the no-display half is back");
        assert_eq!(px(&fb2, 15, 5), at(15, 5), "…straight from the backdrop");
        assert_eq!(px(&fb2, 12, 117), firered_data::mon_markings::display_color(1), "no gender symbol: original window fill");
        assert_eq!(px(&fb2, 30, 30), at(30, 30), "no front picture");
        assert_eq!(px(&fb2, 8, 5), at(8, 5), "the waveform's 「off」 pair");
        assert_eq!(px(&fb2, 26, 147), at(26, 147), "no marking combo");
    }

    /// M887：箱子里的怪图标照 ROM 画 —— **32x32**（不是 M346 那套 16x16 半采样），
    /// 落位 `(84 + 24c, 28 + 24r)`（`InitBoxMonSprites` /
    /// `CreateBoxMonIconAtPos`，pokemon_storage_system_graphics.c:327-359：
    /// 精灵坐标是中心，`8 * (3 * column) + 100` / `8 * (3 * row) + 44`），
    /// 蛋画的是**蛋**图标（`MON_DATA_SPECIES_OR_EGG` → `gMonIconTable[SPECIES_EGG]`）
    /// 而不是它孵出来的那只，空格什么都不画（壁纸自己的记号留在底图上）。
    /// 颜色跟着物种走：每条 `icon.png` 自带的就是
    /// `gMonIconPalettes[gMonIconPaletteIndices[species]]` 那一张共享色板
    /// （M887 用真机帧核过，docs/regression-m887）。
    #[test]
    fn the_storage_box_icons_take_the_roms_cells() {
        use dotzuki_engine::render_config::RenderConfig;
        fn px(fb: &FrameBuffer, x: usize, y: usize) -> [u8; 3] {
            let i = (y * SCREEN_W as usize + x) * 4;
            [fb.data[i], fb.data[i + 1], fb.data[i + 2]]
        }
        /// How many of `art`'s opaque pixels the cell's own top-left shows.
        fn drawn(fb: &FrameBuffer, art: &[u8], gx: usize, gy: usize) -> (usize, usize) {
            let (mut same, mut opaque) = (0, 0);
            for y in 0..32usize {
                for x in 0..32usize {
                    let a = &art[(y * 32 + x) * 4..(y * 32 + x) * 4 + 4];
                    if a[3] == 0 {
                        continue;
                    }
                    opaque += 1;
                    if px(fb, gx + x, gy + y) == [a[0], a[1], a[2]] {
                        same += 1;
                    }
                }
            }
            (same, opaque)
        }
        let icons = firered_data::icons::IconDb::load(&firered_data::Pokedex::load());
        let mut g = game_on("Route4_PokemonCenter_1F", 11, 2);
        g.party.clear();
        enter_pc_boxes(&mut g);
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 1, "the storage page");
        // The cursor off cell 0 (the hand is 32x32 around the *slot's* own
        // centre, so it would sit on the cell under test).
        pc_render_cursor(&mut g, crate::storage_cursor::Area::Box, 5);
        let render = |g: &mut FireRedGame| {
            let mut fb = FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::rgb(0, 0, 0),
            );
            g.draw(&mut fb);
            fb
        };
        // Cell 0 = `(84, 28)`, and it is the species' whole icon: every opaque
        // pixel of the 32x32 sheet lands there (a half-sampled 16x16 blit
        // would not), with the orange the ROM's own frame carries at (94, 40).
        let charmander = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 5, &["SCRATCH"]);
        pc_box_fixture(&mut g, 0, vec![(0, charmander.clone())]);
        let fb = render(&mut g);
        let art = icons
            .icon_for("CHARMANDER", charmander.personality)
            .expect("charmander icon");
        let (same, opaque) = drawn(&fb, art, 84, 28);
        assert_eq!(same, opaque, "the whole 32x32 icon is drawn ({same}/{opaque})");
        assert_eq!(px(&fb, 94, 40), [246, 148, 41], "…its own orange at (94, 40)");
        // The colours come from the *shared* bank the species picks
        // (`gMonIconPalettes[gMonIconPaletteIndices[species]]`): RATTATA is
        // bank 2, whose (198, 165, 206) appears in neither bank 0 nor bank 1 —
        // so this pixel can only be right if the species' own palette came
        // along with its art (the `icon.png` the asset was cut from).
        let rattata = firered_data::Mon::new(&g.pokedex, "RATTATA", 5, &["TACKLE"]);
        pc_box_fixture(&mut g, 0, vec![(0, rattata)]);
        let fb5 = render(&mut g);
        // 5-bit compare: the asset keeps the PNG's 8-bit value (197) where the
        // GBA renders the palette's own 198 — the same sub-quantization ±1 the
        // oracle's comparison quantizes away (docs/regression-m887).
        let got = px(&fb5, 84 + 21, 28 + 11);
        assert_eq!(
            [got[0] >> 3, got[1] >> 3, got[2] >> 3],
            [198 >> 3, 165 >> 3, 206 >> 3],
            "RATTATA prints bank 2's own colour"
        );
        // The cells are a 24-pixel pitch with 32-pixel art, so a mon in the
        // *next* column overlaps it — the ROM's own subpriority puts the
        // higher column in front (`19 - column`), and so does the port: the
        // icon at index 1 covers cell 0's last 8 columns.
        let mut second =
            firered_data::Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]);
        second.personality = 0x1234_5678;
        pc_box_fixture(&mut g, 0, vec![(0, charmander.clone()), (1, second.clone())]);
        let fb2 = render(&mut g);
        let pidgey = icons
            .icon_for("PIDGEY", second.personality)
            .expect("pidgey icon");
        let (same2, opaque2) = drawn(&fb2, pidgey, 108, 28);
        assert_eq!(same2, opaque2, "the second cell's icon is drawn");
        assert_eq!(
            px(&fb2, 110, 40),
            px(&fb2, 84 + 26, 28 + 12),
            "…and it covers the first cell's overlap"
        );
        // An egg prints the EGG icon, not the PIDGEY it will hatch into.
        let mut egg = firered_data::Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]);
        egg.is_egg = true;
        pc_box_fixture(&mut g, 0, vec![(0, egg)]);
        let fb3 = render(&mut g);
        let egg_art = firered_data::icons::IconDb::egg_icon().expect("egg icon");
        let pidgey_art = icons.icon("PIDGEY").expect("pidgey icon");
        assert_ne!(egg_art, pidgey_art, "the egg has its own art");
        let (egg_same, egg_opaque) = drawn(&fb3, egg_art, 84, 28);
        assert_eq!(egg_same, egg_opaque, "the egg icon is drawn ({egg_same}/{egg_opaque})");
        // An empty box is just the backdrop: the wallpaper's own grid marks
        // (M885) show through, and nothing else is drawn there.
        pc_box_fixture(&mut g, 0, vec![]);
        let fb4 = render(&mut g);
        let screen = firered_data::battle_bg::pokemon_storage_screen();
        // (100, 50) is inside cell 0 and covered by the wallpaper (the box
        // window's own frame rows are the alpha-0 drifting plane, M886).
        let i = (50 * SCREEN_W as usize + 100) * 4;
        assert!(screen[i + 3] != 0, "the backdrop is opaque there");
        assert_eq!(
            px(&fb4, 100, 50),
            pc_source_rgb([screen[i], screen[i + 1], screen[i + 2]]),
            "an empty slot is the backdrop"
        );
    }

    /// M326 + M579: a Trainer Tower DOUBLE floor routes into the doubles
    /// engine, and the two mons are `BuildEnemyParty`'s own pick — one from
    /// each of the floor set's first two trainers (`sDoubleBattleChallengeMonIdxs`).
    #[test]
    fn tower_double_floor_uses_doubles_engine() {
        let mut g = game_on("TrainerTower_1F", 14, 13);
        let mut lead = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 50, &["SCRATCH"]);
        lead.speed = 250;
        lead.max_hp = 300;
        lead.hp = 300;
        g.party[0] = lead;
        g.party
            .push(firered_data::Mon::new(&g.pokedex, "RATTATA", 40, &["TACKLE"]));
        // Open a DOUBLE run (floor 1 set is a DOUBLE challenge).
        g.tower = Some(firered_data::trainer_tower::TowerChallenge::start(
            firered_data::trainer_tower::CHALLENGE_DOUBLE,
        ));
        g.apply_tower_floor_npcs();
        assert!(
            on_field(&g).any(|n| n.script == "TrainerTower_EventScript_DoublesTrainer1"
                    && n.tower_opponent.is_some()),
            "doubles slot marked"
        );
        g.start_tower_battle(0);
        assert!(g.battle.is_none(), "no singles battle");
        let db = g.double_battle.as_ref().expect("doubles battle opens");
        assert!(db.trainer_id.as_deref().unwrap().starts_with("TOWER_"));
        let set = firered_data::trainer_tower::floor_set(
            firered_data::trainer_tower::CHALLENGE_DOUBLE,
            1,
        )
        .unwrap();
        // `sDoubleBattleChallengeMonIdxs[0]` = {0, 1}: trainer 0's mon 0 is
        // one active, trainer 1's mon 1 the other (src/trainer_tower.c:1000-1040).
        assert_eq!(
            db.enemy[0].mon.species, set.trainers[0].mons[0].species,
            "the first trainer's own pick leads"
        );
        assert_eq!(
            db.enemy[1].mon.species, set.trainers[1].mons[1].species,
            "the second trainer's own pick is the partner"
        );
        // Page the send-out through (A skips a line), then win headlessly.
        for _ in 0..4 {
            press(&mut g, GbButton::A);
        }
        settle_double_entry(&mut g);
        {
            let db = g.double_battle.as_mut().unwrap();
            // Actives at 1 HP (die to the strikes); the bench emptied so
            // no replacements can keep the floor alive.
            // This test verifies Tower dispatch and settlement, not random
            // misses, enemy defenses or held-item survival at one HP.
            for player in &mut db.player {player.stages.accuracy = 6;}
            for e in db.enemy.iter_mut() {
                e.mon.hp = 1; e.mon.held_item = None; e.mon.ability = None;
                e.mon.moves = vec![("SPLASH".into(),40)]; e.stages.evasion = 0;
            }
            db.admit_test_enemy_bench(Vec::new());
        }
        {
            let d = &g.pokedex;
            let c = firered_data::TypeChart::load();
            let db = g.double_battle.as_mut().unwrap();
            db.choose_action(d, &c, 0, "SCRATCH", 0);
            db.choose_action(d, &c, 1, "TACKLE", 1);
        }
        for _ in 0..4000 {
            if g.double_battle.as_ref().unwrap().phase==crate::double_battle::DPhase::Done {break;}
            tick_double_resolution(&mut g,true);
        }
        let db = g.double_battle.take().unwrap();
        assert_eq!(db.outcome,Some(crate::battle::BattleOutcome::Won));
        g.finish_double(db);
        // The floor count belongs to the scripts (`ttower_clearedfloor`), not
        // to the battle's settlement: the win only hands the outcome to
        // VAR_RESULT for the script's `switch` to read.
        assert_eq!(
            g.vars.get("VAR_RESULT"),
            1,
            "B_OUTCOME_WON for the script (`ReturnFromBattleToOverworld`)"
        );
        let tw = g.tower.as_ref().unwrap();
        assert_eq!(tw.floors_cleared, 0, "the script counts the floor");
    }

    /// M324 + M579: the Trainer Tower loop end-to-end, driven by the scripts —
    /// the lobby's entry trigger opens a SINGLE run, the floor's approach row
    /// starts the battle, `ttower_clearedfloor` advances the run, and the roof
    /// owner hands over the set's prize.
    #[test]
    fn trainer_tower_eight_floor_loop() {
        use firered_data::trainer_tower as tt;
        let mut g = game_on("TrainerTower_Lobby", 11, 8);
        tower_test_lead(&mut g);
        tower_enter_challenge(&mut g, tt::CHALLENGE_SINGLE);
        let growth = tower_growth_snapshot(&g);
        let mut floors = Vec::new();
        for floor in 1..=8u8 {
            // A checkpoint just past each staircase; the approach row, battle
            // and script-owned floor count still run through ordinary input.
            g.enter_map(&format!("TrainerTower_{floor}F"), 11, 13);
            settle_tower_entry(&mut g);
            assert!(g.npcs.iter().any(|n| n.tower_opponent.is_some()
                && n.script == "TrainerTower_EventScript_SinglesTrainer"));
            step(&mut g, GbButton::Left, STEP);
            let battles = tower_play_floor(&mut g, floor);
            assert_eq!(battles.len(), 1);
            assert!(battles[0].starts_with(&format!("TOWER_0_{floor}_")));
            let tw = g.tower.as_ref().unwrap();
            assert_eq!(tw.floor, floor + 1, "the original script advances the run");
            floors.push(tw.floors_cleared);
        }
        assert_eq!(floors, (1..=8).collect::<Vec<u8>>());
        assert!(g.tower.as_ref().unwrap().finished());
        assert_eq!(tower_growth_snapshot(&g), growth);
        g.enter_map("TrainerTower_Roof", 9, 8);
        settle_tower_entry(&mut g);
        let owner = g.npcs.iter().find(|n| n.script == "TrainerTower_EventScript_Owner").unwrap();
        let (x, y) = owner.tile();
        g.teleport(x, y + 1);
        g.actor.set_facing(Direction::Up);
        let prize = tt::prize_item(tt::CHALLENGE_SINGLE, 1).unwrap();
        let before = g.bag.count(prize);
        field082_tap(&mut g, GbButton::A);
        let text = field082_finish(&mut g, "roof owner prize and final time");
        assert!(!text.is_empty());
        assert_eq!(g.bag.count(prize), before + 1);
        let tw = g.tower.as_ref().unwrap();
        assert!(tw.spoke_to_owner && tw.received_prize && tw.checked_final_time);
        field082_tap(&mut g, GbButton::A);
        field082_finish(&mut g, "roof owner's repeat conversation");
        assert_eq!(g.bag.count(prize), before + 1, "a second conversation never awards another prize");
    }

    /// Tanoby's original Strength puzzle; a new visit uses the script's
    /// solved-ring templates, while Continue retains the live object slots.
    #[test]
    fn tanoby_key_seven_switches() {
        let mut g = tanoby_original_fixture();
        tanoby_original_solve(&mut g);
        assert!(g.has_flag(TANOBY_ORIGINAL_FLAG));
        // The solved ring is the map's own OnTransition work, not a kept
        // push: `…_OnTransition` → `call_if_set FLAG_SYS_UNLOCKED_TANOBY_RUINS,
        // …_MoveBouldersToSolvedPos` (data/maps/SevenIsland_SevaultCanyon_
        // TanobyKey/scripts.inc:6-9) re-places all seven with
        // `setobjectxyperm` on every actual entry. Continue keeps the current
        // live positions and does not replay this transition script.
        let current_visit = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut g2 = FireRedGame::new("SevenIsland_SevaultCanyon_TanobyKey").unwrap();
        g2.load_save(&current_visit);
        assert_continue_preserves_field_objects(&g2, &current_visit);
        g.enter_map("SevenIsland_SevaultCanyon_TanobyKey", 7, 7);
        let save = SaveState::from_json(&g.to_save().to_json()).unwrap();
        g2.load_save(&save);
        assert!(
            on_field(&g2).any(|n| n.sprite_name == "pushable_boulder"
                && n.tile() == (7, 2)),
            "stone 1 rests at the solved ring"
        );
        assert!(
            !on_field(&g2).any(|n| n.sprite_name == "pushable_boulder"
                && n.tile() == (7, 6)),
            "original press spot empty"
        );
    }

    #[test]
    fn entering_selphys_house_does_not_skip_her_rescue() {
        let mut g = game_on("FiveIsland_ResortGorgeous_House", 4, 5);
        assert!(g.has_flag("FLAG_HIDE_RESORT_GORGEOUS_INSIDE_SELPHY"));
        assert!(g.has_flag("FLAG_HIDE_RESORT_GORGEOUS_SELPHY"));
        assert!(g.has_flag("FLAG_HIDE_SELPHYS_BUTLER"));
        assert!(!g.has_flag("FLAG_HIDE_LOST_CAVE_SELPHY"));
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert!(!g.story_flags.iter().any(|f| f.starts_with("selphy_wants_")));
        assert_eq!(g.vars.get("VAR_MAP_SCENE_FIVE_ISLAND_LOST_CAVE_ROOM10"), 0);
    }

    #[test]
    fn selphy_rescue_runs_the_lost_cave_battle_and_return_home() {
        let mut g = game_on("FiveIsland_LostCave_Room10", 5, 8);
        g.party = vec![Mon::new(&g.pokedex, "MEWTWO", 80, &["PSYCHIC"])];
        let intro = field029_drive_until(&mut g, "Selphy's original approach and challenge", |g| {
            assert!(g.has_flag("FLAG_HIDE_RESORT_GORGEOUS_INSIDE_SELPHY"));
            assert!(g.has_flag("FLAG_HIDE_RESORT_GORGEOUS_SELPHY"));
            assert!(!g.has_flag("FLAG_HIDE_LOST_CAVE_SELPHY"));
            g.battle.is_some()
        });
        assert!(
            intro
                .iter()
                .any(|text| text == "W-what do you intend to do with\nme?"),
            "{intro:?}"
        );
        assert_eq!(
            g.battle.as_ref().and_then(|b| b.trainer_id.as_deref()),
            Some("LADY_SELPHY")
        );
        // The fixture's level-80 Mewtwo wins through ordinary battle input;
        // do not overwrite enemy HP or the battle's result to skip this part.
        run_battle_to_completion(&mut g);
        assert_eq!(g.battle_outcome, 1);
        let aftermath = field029_drive_until(&mut g, "Selphy's warp and return-home scene", |g| {
            g.map.name() == "FiveIsland_ResortGorgeous"
                && g.vars.get("VAR_MAP_SCENE_FIVE_ISLAND_RESORT_GORGEOUS") == 2
                && g.script_run.is_none()
                && !g.script_lock
                && !g.script_lock_all
        });
        assert!(
            aftermath.iter().any(|text| text.contains("take me home")),
            "{aftermath:?}"
        );
        assert_eq!(g.map.name(), "FiveIsland_ResortGorgeous");
        assert_eq!(g.actor.tile(), (39, 10));
        assert!(g.defeated_trainers.iter().any(|t| t == "LADY_SELPHY"));
        assert!(g.has_flag("FLAG_HIDE_LOST_CAVE_SELPHY"));
        assert!(
            g.has_flag("FLAG_HIDE_RESORT_GORGEOUS_SELPHY"),
            "the outside actor entered her house"
        );
        assert!(!g.has_flag("FLAG_HIDE_RESORT_GORGEOUS_INSIDE_SELPHY"));
        assert!(
            g.has_flag("FLAG_HIDE_SELPHYS_BUTLER"),
            "he enters only when giving a reward"
        );
        assert_eq!(g.vars.get("VAR_MAP_SCENE_FIVE_ISLAND_LOST_CAVE_ROOM10"), 1);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_FIVE_ISLAND_RESORT_GORGEOUS"), 2);
        assert!(g.script_run.is_none() && !g.script_lock_all);
        g.enter_map("FiveIsland_ResortGorgeous_House", 4, 5);
        assert!(on_field(&g).any(|n| n.script == "FiveIsland_ResortGorgeous_House_EventScript_Selphy"));
        g.enter_map("FiveIsland_LostCave_Room10", 5, 8);
        idle_frames(&mut g, 20);
        assert!(
            g.script_run.is_none(),
            "returning to the cave does not restart the rescue"
        );
    }

    /// Resort Gorgeous Selphy (§4.7 reward line): she requests a seen
    /// species; showing it in the party earns a reward and re-rolls.
    #[test]
    fn selphy_request_chain() {
        let mut g = game_on("FiveIsland_ResortGorgeous_House", 4, 5);
        // This test starts after her completed return-home scene.
        g.clear_flag("FLAG_HIDE_RESORT_GORGEOUS_INSIDE_SELPHY");
        g.set_flag("FLAG_HIDE_LOST_CAVE_SELPHY");
        g.vars.set("VAR_MAP_SCENE_FIVE_ISLAND_LOST_CAVE_ROOM10", 1);
        g.vars.set("VAR_MAP_SCENE_FIVE_ISLAND_RESORT_GORGEOUS", 2);
        g.enter_map("FiveIsland_ResortGorgeous_House", 4, 5);
        g.dex_seen.push("PIKACHU".into());
        g.actor.set_facing(Direction::Up);
        let said = field082_talk(&mut g, 2000).join(" ");
        let pikachu = g.token_value("SPECIES_PIKACHU");
        assert_eq!(g.vars.get("VAR_RESORT_GORGEOUS_REQUESTED_MON"), pikachu);
        assert!(said.contains("PIKACHU"), "{said}");
        let reward = g.item_token("VAR_RESORT_GORGEOUS_REWARD");
        assert!(["LUXURY_BALL", "BIG_PEARL", "PEARL", "STARDUST", "STAR_PIECE", "NUGGET", "RARE_CANDY"].contains(&reward.as_str()));
        let count = g.bag.count(&reward);
        let mut requested_egg = Mon::new(&g.pokedex, "PIKACHU", 20, &["THUNDERSHOCK"]);
        requested_egg.is_egg = true;
        g.party.push(requested_egg);
        field082_talk(&mut g, 2000);
        assert_eq!(g.bag.count(&reward), count, "an egg cannot satisfy the species request");
        assert_eq!(g.vars.get("VAR_RESORT_GORGEOUS_REQUESTED_MON"), pikachu);
        g.party.last_mut().unwrap().is_egg = false;
        field082_talk(&mut g, 3000);
        assert_eq!(g.vars.get("VAR_RESORT_GORGEOUS_REQUESTED_MON"), 0);
        assert_eq!(g.bag.count(&reward), count + 1, "the preselected reward was given once");
        assert!(g.has_flag("FLAG_TEMP_2"));
        assert!(on_field(&g).any(|n| n.local_id.as_deref() == Some("LOCALID_RESORT_GORGEOUS_HOUSE_BUTLER")));
        field082_talk(&mut g, 1000);
        assert_eq!(g.vars.get("VAR_RESORT_GORGEOUS_REQUESTED_MON"), 0, "no second request in this visit");
        assert_eq!(g.bag.count(&reward), count + 1);
        g.enter_map("FiveIsland_ResortGorgeous", 39, 10);
        g.enter_map("FiveIsland_ResortGorgeous_House", 4, 5);
        g.actor.set_facing(Direction::Up);
        field082_talk(&mut g, 2000);
        assert_eq!(g.vars.get("VAR_RESORT_GORGEOUS_REQUESTED_MON"), pikachu, "next visit starts a new request");

    }

    #[test]
    fn selphy_request_expires_on_the_250th_step() {
        let mut g = game_on("FiveIsland_ResortGorgeous_House", 4, 5);
        g.dex_seen.push("CHIMECHO".into());
        g.sample_selphy_request();
        let expected = g.token_value("SPECIES_CHIMECHO");
        assert_eq!(g.vars.get("VAR_RESORT_GORGEOUS_REQUESTED_MON"), expected);
        let reward = g.vars.get("VAR_RESORT_GORGEOUS_REWARD");
        g.sample_selphy_request();
        assert_eq!(g.vars.get("VAR_RESORT_GORGEOUS_REWARD"), reward, "checking the mon does not reroll rewards");
        for _ in 0..249 { g.tick_selphy_request_steps(); }
        assert_eq!(g.vars.get("VAR_RESORT_GORGEOUS_REQUESTED_MON"), expected);
        g.tick_selphy_request_steps();
        assert_eq!(g.vars.get("VAR_RESORT_GORGEOUS_REQUESTED_MON"), 0xffff);
        assert_eq!(g.vars.get("VAR_RESORT_GOREGEOUS_STEP_COUNTER"), 0);
        g.sample_selphy_request();
        assert_eq!(g.vars.get("VAR_RESORT_GORGEOUS_REQUESTED_MON"), expected);
        assert_eq!(g.script_strings[0], "CHIMECHO");
    }

    #[test]
    fn selphy_sampler_can_award_both_pearls_and_all_original_rewards() {
        let mut g = game_on("FiveIsland_ResortGorgeous_House", 4, 5);
        g.dex_seen.push("PIKACHU".into());
        let mut rewards = std::collections::BTreeSet::new();
        for _ in 0..600 {
            g.vars.set("VAR_RESORT_GORGEOUS_REQUESTED_MON", 0);
            g.sample_selphy_request();
            rewards.insert(g.item_token("VAR_RESORT_GORGEOUS_REWARD"));
        }
        let expected: std::collections::BTreeSet<String> = ["LUXURY_BALL", "BIG_PEARL",
            "PEARL", "STARDUST", "STAR_PIECE", "NUGGET", "RARE_CANDY"]
            .into_iter().map(str::to_string).collect();
        assert_eq!(rewards, expected);
    }

    /// Two Island shop tiers (§4.2): stock grows with the story —
    /// initial GREAT_BALL/FRESH_WATER, Lostelle → ULTRA_BALL, champion →
    /// MOOMOO_MILK, network complete → REPEAT_BALL/LAVA_COOKIE.
    #[test]
    fn two_island_shop_tiers() {
        let mut g=sevii_shop_fixture(0);sevii_shop_open(&mut g,1,false);
        for (flag,tier) in [("FLAG_RESCUED_LOSTELLE",2),("FLAG_SYS_GAME_CLEAR",3),("FLAG_SYS_CAN_LINK_WITH_RS",4)] {
            g.set_flag(flag);g.enter_map("TwoIsland",28,5);g.actor.set_facing(Direction::Up);
            assert_eq!(g.vars.get("VAR_MAP_SCENE_TWO_ISLAND"),tier);
            sevii_shop_open(&mut g,tier,false);
        }
        for flag in ["FLAG_TWO_ISLAND_SHOP_INTRODUCED","FLAG_TWO_ISLAND_SHOP_EXPANDED_1","FLAG_TWO_ISLAND_SHOP_EXPANDED_2","FLAG_TWO_ISLAND_SHOP_EXPANDED_3"] {assert!(g.has_flag(flag));}
    }

    /// The original revival needs a deposit, entrance visit and collection;
    /// keep the lab/Power Plant door coverage alongside that actual flow.
    #[test]
    fn cinnabar_lab_fossil_revive_and_doors() {
        let mut g = fossil_original_fixture(&[0]);
        fossil_original_deposit(&mut g,0,0);
        fossil_original_return(&mut g);
        fossil_original_collect(&mut g,0,false);
        // Lab doors (previously walled): Entrance north door -> ExperimentRoom.
        let mut g2 = game_on("CinnabarIsland_PokemonLab_Entrance", 25, 6);
        step(&mut g2, GbButton::Up, STEP);
        assert_eq!(g2.map.name(), "CinnabarIsland_PokemonLab_ExperimentRoom");
        // Power Plant door from Route 10 (also resolved after the full re-run).
        let mut g3 = game_on("Route10", 7, 41);
        step(&mut g3, GbButton::Up, STEP);
        assert_eq!(g3.map.name(), "PowerPlant");
    }

    /// Victory Road: Route22 -> Route23 -> 1F/2F/3F maze -> back out; the
    /// Indigo Plateau square awaits (league rooms need the missing lobby map).
    #[test]
    fn victory_road_maze_and_plateau() {
        // Route22 -> the north gate house -> Route23 (warps, not edges).
        let mut g = game_on("Route22", 8, 6);
        for b in ["LEADER_BROCK","LEADER_MISTY","LEADER_SURGE","LEADER_KOGA","LEADER_ERIKA","LEADER_SABRINA","LEADER_BLAINE"] {
            g.defeated_trainers.push(b.into());
        }
        press(&mut g, GbButton::Up);
        assert_eq!(g.map.name(), "Route22_NorthEntrance");
        g.teleport(7, 2);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "Route23");
        // VR door (5,28): walk in from (5,29).
        g.teleport(5, 29);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "VictoryRoad_1F");
        // 1F (3,2) -> 2F.
        g.teleport(3, 3);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "VictoryRoad_2F");
        // 2F (3,3) -> 3F; 3F (5,2) back down to 2F.
        g.teleport(3, 4);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "VictoryRoad_3F");
        g.teleport(5, 3);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "VictoryRoad_2F");
        // 2F (48,12) exits east onto Route23 (walkable band is row 12).
        // The 2F east door (48,12) is an `MB_SOUTH_ARROW_WARP`: step onto it
        // and hold down.
        g.teleport(47, 12);
        step(&mut g, GbButton::Right, STEP);
        press(&mut g, GbButton::Down);
        pump_warp(&mut g);
        assert_eq!(g.map.name(), "Route23");
        // Route23 top edge -> Indigo Plateau square.
        g.teleport(10, 0);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "IndigoPlateau_Exterior");
        // Plateau PC door (11,6).
        g.teleport(11, 7);
        press(&mut g, GbButton::Up);
        assert_eq!(g.map.name(), "IndigoPlateau_PokemonCenter_1F");
    }

    /// League: plateau bridge -> Lorelei -> Bruno -> Agatha -> Lance ->
    /// Champion (Blue story fight) -> Hall of Fame.
    #[test]
    fn league_ladder_to_champion() {
        fn fight_frame(g: &mut FireRedGame) {
            // A declared walkthrough strategy for the original first-clear
            // rosters, expressed only as ordinary move-list choices.
            let attack = match g.battle.as_ref().map(|b| b.enemy.species.as_str()) {
                Some("DEWGONG" | "CLOYSTER" | "SLOWBRO" | "LAPRAS" | "GYARADOS" | "BLASTOISE") => "THUNDERBOLT",
                Some("ONIX" | "HITMONCHAN" | "HITMONLEE" | "MACHAMP" | "GENGAR" | "GOLBAT" | "HAUNTER" | "ARBOK") => "PSYCHIC",
                _ => "ICE_BEAM",
            };
            story_battle_step_with_move(g, Some(attack));
        }
        let mut g = game_on("IndigoPlateau_Exterior", 11, 2);
        // Declared endgame party fixture. Opponents retain their original
        // teams, HP and stats; no battle result or room flag is injected.
        let mut lead = Mon::new(&g.pokedex, "MEWTWO", 100,
            &["ICE_BEAM", "PSYCHIC", "FLAMETHROWER", "THUNDERBOLT"]);
        lead.ot_id = g.trainer_id;
        lead.ot_name = g.player_name.clone();
        lead.ot_female = Some(g.player_female);
        lead.held_item = Some("LEFTOVERS".into());
        g.party = vec![lead];
        press(&mut g, GbButton::Up);

        for (room, trainer, flag, scene, talk_y, exit_y) in [
            ("LoreleisRoom", "ELITE_FOUR_LORELEI", "FLAG_DEFEATED_LORELEI", 1, 6, 2),
            ("BrunosRoom", "ELITE_FOUR_BRUNO", "FLAG_DEFEATED_BRUNO", 2, 6, 2),
            ("AgathasRoom", "ELITE_FOUR_AGATHA", "FLAG_DEFEATED_AGATHA", 3, 6, 2),
            ("LancesRoom", "ELITE_FOUR_LANCE", "FLAG_DEFEATED_LANCE", 4, 9, 5),
        ] {
            assert_eq!(g.map.name(), format!("PokemonLeague_{room}"));
            field029_wait_until(&mut g, "original League room entrance releases", |g|
                g.vars.get("VAR_MAP_SCENE_POKEMON_LEAGUE") == scene
                    && g.script_run.is_none() && !g.script_lock && !g.has_active_movements());
            assert!(!g.has_flag(flag));
            assert!(g.map.is_blocked(6, exit_y), "{room}: the unopened exit blocks passage");
            // Position at the leader, then use the normal interaction and
            // battle callbacks. Map transfers below still walk the real door.
            g.teleport(6, talk_y);
            field029_tap(&mut g, GbButton::Up);
            field029_tap(&mut g, GbButton::A);
            field029_drive_until(&mut g, "original League leader introduction", |g| g.battle.is_some());
            assert_eq!(g.battle.as_ref().unwrap().trainer_id.as_deref(), Some(trainer));
            for _ in 0..48000 {
                if g.battle.is_none() { break; }
                fight_frame(&mut g);
            }
            assert!(g.battle.is_none(), "{trainer}: battle must finish: {}", g.debug_state());
            field082_finish(&mut g, "League leader's original victory and door script");
            assert!(g.defeated_trainers.iter().any(|id| id == trainer));
            assert!(g.has_flag(flag), "{trainer}: the victory script sets its own flag");
            assert!(!g.map.is_blocked(6, exit_y), "{room}: the actual script opens its exit");
            assert!(g.party[0].hp > 0);
            g.teleport(6, exit_y + 1);
            step(&mut g, GbButton::Up, STEP);
        }

        assert_eq!(g.map.name(), "PokemonLeague_ChampionsRoom");
        champion_room_to_battle(&mut g);
        assert_eq!(g.battle.as_ref().unwrap().trainer_id.as_deref(), Some("CHAMPION_FIRST_CHARMANDER"));
        for _ in 0..48000 {
            if g.battle.is_none() { break; }
            fight_frame(&mut g);
        }
        assert!(g.battle.is_none(), "champion's original full team must finish: {}", g.debug_state());
        assert!(g.defeated_trainers.iter().any(|id| id == "CHAMPION_FIRST_CHARMANDER"),
            "the full original champion team was defeated: {}", g.debug_state());
        for _ in 0..60000 {
            if g.credits.is_some() { break; }
            if g.hall_of_fame_screen.is_some() { mash_frame(&mut g, GbButton::A); }
            else { field029_text_step(&mut g); }
        }
        assert!(g.credits.is_some(), "the champion's fall rolls the staff roll: {}", field029_state(&g));
        assert!(g.has_flag("FLAG_SYS_GAME_CLEAR"));
        assert_eq!(g.hall_of_fame.len(), 1);
        assert_eq!(g.hof_test_saves.len(), 1, "Hall of Fame commits one forced SAVE");
        for flag in ["FLAG_DEFEATED_LORELEI", "FLAG_DEFEATED_BRUNO", "FLAG_DEFEATED_AGATHA",
            "FLAG_DEFEATED_LANCE", "FLAG_DEFEATED_CHAMP"] {
            assert!(!g.has_flag(flag), "induction resets {flag} for the next League visit");
        }
    }

    /// Game Corner: the coin counter's three-row `multichoice` (50 coins,
    /// 500 coins, EXIT) and its `checkcoins` / `checkmoney` gates, then the
    /// prize room's three counters — each one its own list, one YES/NO per pick
    /// and the coins check before anything is handed over.
    #[test]
    fn game_corner_coins_and_prizes() {
        fn ready(g:&mut FireRedGame) {field082_tap(g,GbButton::A);field029_multichoice(g,"original Game Corner menu");}
        fn coin_case(g:&mut FireRedGame) {assert!(g.bag.add("COIN_CASE",1));g.set_flag("FLAG_GOT_COIN_CASE");}
        let mut g=game_on("CeladonCity_GameCorner",6,4);g.text_speed=2;g.actor.set_facing(Direction::Up);coin_case(&mut g);
        ready(&mut g);assert_eq!(g.multichoice.as_ref().unwrap().row_count(),3);
        field082_tap(&mut g,GbButton::A);field082_finish(&mut g,"original 50-coin purchase receipt");assert_eq!(g.coins,50);assert_eq!(g.money,2000);
        let mut poor=game_on("CeladonCity_GameCorner",6,4);poor.text_speed=2;poor.actor.set_facing(Direction::Up);coin_case(&mut poor);
        ready(&mut poor);field082_tap(&mut poor,GbButton::Down);assert_eq!(poor.multichoice.as_ref().unwrap().row_cursor(),1);field082_tap(&mut poor,GbButton::A);
        let text=field082_finish(&mut poor,"original unaffordable 500 coins").join(" ");assert!(text.contains("afford"),"{text}");assert_eq!(poor.coins,0);assert_eq!(poor.money,3000);
        poor.coins=9950;poor.money=5000;ready(&mut poor);field082_tap(&mut poor,GbButton::A);let text=field082_finish(&mut poor,"original full coin case").join(" ");assert!(text.contains("full"),"{text}");assert_eq!(poor.coins,9950);assert_eq!(poor.money,5000);
        for cancel in [false,true] {
            ready(&mut poor);
            if cancel {field082_tap(&mut poor,GbButton::B);} else {field082_tap(&mut poor,GbButton::Down);field082_tap(&mut poor,GbButton::Down);assert_eq!(poor.multichoice.as_ref().unwrap().row_cursor(),2);field082_tap(&mut poor,GbButton::A);}
            field082_finish(&mut poor,"original counter cancel and goodbye");assert!(poor.multichoice.is_none());assert!(!poor.script_lock);
        }
        let mut bare=game_on("CeladonCity_GameCorner_PrizeRoom",2,4);bare.actor.set_facing(Direction::Up);field082_tap(&mut bare,GbButton::A);
        let text=field082_finish(&mut bare,"original prize counter requires receipt flag").join(" ");assert!(text.contains("COIN CASE"),"{text}");assert!(bare.multichoice.is_none());
        let mut items=game_on("CeladonCity_GameCorner_PrizeRoom",2,4);items.text_speed=2;items.actor.set_facing(Direction::Up);coin_case(&mut items);items.coins=250;
        ready(&mut items);assert_eq!(items.multichoice.as_ref().unwrap().row_count(),6);
        for _ in 0..6 {field082_tap(&mut items,GbButton::Down);}assert_eq!(items.multichoice.as_ref().unwrap().row_cursor(),0,"original lists longer than three wrap");
        for _ in 0..5 {field082_tap(&mut items,GbButton::Down);}field082_tap(&mut items,GbButton::Up);assert_eq!(items.multichoice.as_ref().unwrap().row_cursor(),4);
        field082_tap(&mut items,GbButton::A);field082_wait_choice(&mut items,"original Yellow Flute confirmation");assert!(field082_text_now(&items).unwrap().contains("YELLOW FLUTE"));field082_tap(&mut items,GbButton::A);
        let text=field082_finish(&mut items,"original insufficient-prize-coins refusal").join(" ");assert!(text.contains("COINS"));assert_eq!(items.coins,250);assert_eq!(items.bag.count("YELLOW_FLUTE"),0);
        items.coins=5000;ready(&mut items);field082_tap(&mut items,GbButton::A);field082_wait_choice(&mut items,"original Smoke Ball confirmation");field082_tap(&mut items,GbButton::A);field082_finish(&mut items,"original Smoke Ball prize");assert_eq!(items.coins,4200);assert_eq!(items.bag.count("SMOKE_BALL"),1);
        let mut mons=game_on("CeladonCity_GameCorner_PrizeRoom",4,4);mons.text_speed=2;mons.actor.set_facing(Direction::Up);coin_case(&mut mons);mons.coins=300;let party=mons.party.len();
        ready(&mut mons);assert_eq!(mons.multichoice.as_ref().unwrap().row_count(),6);field082_tap(&mut mons,GbButton::A);field082_wait_choice(&mut mons,"original Abra confirmation");assert!(field082_text_now(&mons).unwrap().contains("ABRA"));field082_tap(&mut mons,GbButton::A);
        field082_wait_choice(&mut mons,"original prize nickname question");assert_eq!(mons.coins,120);assert_eq!(mons.party.len(),party+1);
        let abra=mons.party.last().unwrap();assert_eq!((abra.species.as_str(),abra.level),("ABRA",9));assert_eq!(abra.moves.iter().map(|(n,p)|(n.as_str(),*p)).collect::<Vec<_>>(),[("TELEPORT",20)]);
        field082_tap(&mut mons,GbButton::Down);field082_tap(&mut mons,GbButton::A);field082_finish(&mut mons,"decline prize nickname and release");
        let mut tms=game_on("CeladonCity_GameCorner_PrizeRoom",6,4);tms.text_speed=2;tms.actor.set_facing(Direction::Up);coin_case(&mut tms);tms.coins=4000;
        ready(&mut tms);field082_tap(&mut tms,GbButton::A);field082_wait_choice(&mut tms,"original TM13 Ice Beam confirmation");assert!(field082_text_now(&tms).unwrap().contains("ICE BEAM"));field082_tap(&mut tms,GbButton::A);field082_finish(&mut tms,"original TM13 prize");assert_eq!(tms.coins,0);assert_eq!(tms.bag.count("TM13"),1);
    }

    /// The Game Corner's slot machines (M525, script-driven since M580): the
    /// machine's own sign script runs — `goto_if_unset FLAG_GOT_COIN_CASE`
    /// first, then "A slot machine! Want to play?" (`MSGBOX_YESNO`), then
    /// `specialvar VAR_RESULT, GetRandomSlotMachineId` +
    /// `playslotmachine VAR_RESULT` (data/maps/CeladonCity_GameCorner/
    /// scripts.inc:243-261) — and the whole visit runs on the field's own coin
    /// ledger.
    #[test]
    fn game_corner_slot_machine() {
        // The machine at (5,6): stand at (4,6) and face east to read it.
        let mut g = game_on("CeladonCity_GameCorner", 4, 6);
        press(&mut g, GbButton::Right);
        press(&mut g, GbButton::A);
        // Without the COIN CASE the script stops at `…_SlotMachineNoCoinCase`
        // (`goto_if_unset FLAG_GOT_COIN_CASE`, scripts.inc:244).
        assert!(g.slots.is_none(), "no machine without the CASE");
        assert!(
            field082_registered_text(&g).unwrap().contains("COIN CASE"),
            "{}",
            field082_registered_text(&g).unwrap()
        );
        close_box(&mut g);

        // With the case the machine asks, and NO leaves it alone. The script
        // gates on `FLAG_GOT_COIN_CASE` (the Celadon Restaurant's own
        // `setflag`), so holding the case is not enough — the flag is what the
        // ROM reads.
        g.bag.add("COIN_CASE", 1);
        g.set_flag("FLAG_GOT_COIN_CASE");
        g.coins = 20;
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        assert!(
            field082_registered_text(&g).unwrap()
                .contains("A slot machine!"),
            "{}",
            field082_registered_text(&g).unwrap()
        );
        assert!(field082_registered_text(&g).unwrap().contains("Want to play?"));
        press(&mut g, GbButton::Down); // cursor to NO
        press(&mut g, GbButton::A);
        assert!(g.slots.is_none(), "NO does not sit down");
        assert_eq!(g.coins, 20, "and nothing was spent");
        field082_finish(&mut g,"original slot-machine refusal releases before another A");

        // YES opens the machine: the script's own `specialvar VAR_RESULT,
        // GetRandomSlotMachineId` + `playslotmachine VAR_RESULT` hand the
        // screen over (`CB2_RunSlotMachine`, src/slot_machine.c:938-944), and
        // the field freezes while the machine is up.
        press(&mut g, GbButton::A); // read the sign again → the YES/NO box
        until_choice(&mut g);
        press(&mut g, GbButton::A); // YES
        // The script's own last statements hand the screen over; nothing is
        // pressed while the handover runs (a B edge would stand right back up).
        let idle = InputState::new();
        for _ in 0..40 {
            if g.slots.is_some() {
                break;
            }
            g.update(&idle);
        }
        assert!(g.slots.is_some(), "YES hands the screen over");
        assert_eq!(g.debug_server_state()["mode"], "slots");
        for _ in 0..2000 {
            if g.slots.as_ref().is_some_and(|machine| machine.betting_input_ready()) { break; }
            idle_frames(&mut g, 1);
        }
        assert!(g.slots.as_ref().unwrap().betting_input_ready(), "native GraphicsInit/fade owns entry before betting");
        // The field does not move while the machine is up.
        let start = g.actor.tile();
        step(&mut g, GbButton::Left, 16);
        assert_eq!(g.actor.tile(), start, "the player is sitting down");

        // Wager one coin and spin (`MainTask_SlotsGameLoop` case 0, :985-988).
        let before = g.coins;
        press(&mut g, GbButton::Down);
        assert_eq!(g.coins, before - 1, "the wager left the case");
        assert_eq!(g.slots.as_ref().unwrap().bet, 1);
        for _ in 0..200 {
            if g.slots.as_ref().unwrap().betting_input_ready() { break; }
            idle_frames(&mut g, 1);
        }
        press(&mut g, GbButton::A);
        assert_eq!(
            g.slots.as_ref().unwrap().stage(),
            crate::slot_machine::SlotsStage::Spinning
        );
        // Stop the three reels, one every 20 frames.
        for _ in 0..3 {
            idle_frames(&mut g, 20);
            press(&mut g, GbButton::A);
            idle_frames(&mut g, 20);
        }
        // What the player sees is what the table pays (`CalcPayout`), and the
        // ledger gets exactly that.
        let icons = g.slots.as_ref().unwrap().visible();
        let want = crate::slot_machine::calc_payout(1, &icons);
        assert_eq!(g.slots.as_ref().unwrap().last_eval, want);
        for _ in 0..600 {
            if g.slots.as_ref().unwrap().betting_input_ready() {
                break;
            }
            idle_frames(&mut g, 1);
        }
        assert_eq!(
            g.slots.as_ref().unwrap().stage(),
            crate::slot_machine::SlotsStage::Betting,
            "the spin settled"
        );
        assert_eq!(
            g.coins,
            before - 1 + want.payout as u32,
            "the wager came off and {want:?} paid back"
        );
        // A 2-coin win drips one coin at a time (`AddCoins(1)`, :1211-1215):
        // the payout started at the table value and is now spent.
        assert_eq!(g.slots.as_ref().unwrap().payout, 0);

        // B asks to quit; YES hands the wager back and gives the field its
        // screen again (`MainTask_ConfirmExitGame` case 2, :1117-1134).
        press(&mut g, GbButton::Down);
        let wagered = g.coins;
        assert_eq!(g.slots.as_ref().unwrap().bet, 1);
        for _ in 0..200 {
            if g.slots.as_ref().unwrap().betting_input_ready() { break; }
            idle_frames(&mut g, 1);
        }
        press(&mut g, GbButton::B);
        assert_eq!(
            g.slots.as_ref().unwrap().stage(),
            crate::slot_machine::SlotsStage::AskQuit
        );
        for _ in 0..200 {
            if g.slots.as_ref().unwrap().input_ready() { break; }
            idle_frames(&mut g, 1);
        }
        press(&mut g, GbButton::A); // YES
        assert!(g.slot_machine_script_suspended(), "native quit/fade/Local return does not finish in the selection callback");
        for _ in 0..2000 {
            if !g.slot_machine_script_suspended() && g.script_run.is_none() { break; }
            idle_frames(&mut g, 1);
        }
        assert!(g.slots.is_none(), "the machine lets the field go");
        assert_eq!(g.coins, wagered + 1, "the wager came back");
        assert_eq!(g.debug_server_state()["mode"], "overworld");
        // …and the field walks again (the machine at (5,6) still blocks east).
        // The script's own tail (`releaseall; end`) spends a frame or two
        // first, so the walk gets room to finish its step.
        step(&mut g, GbButton::Left, STEP * 3);
        assert_ne!(g.actor.tile(), start, "the player stands up");
    }

    /// `setvar VAR_0x8009, LOCALID_CASCADE_BADGE_GUARD` + `applymovement
    /// VAR_0x8009, …` (data/scripts/route23.inc:120-133): the object handle
    /// that is a **var holding a LOCALID number** — the second form
    /// `local_ids.rs` documents. The ROM matches the number against the
    /// current map's own object events (`GetObjectEventIdByLocalIdAndMap`,
    /// src/event_object_movement.c); the Route 22/23 guard triggers are what
    /// needs it (M756).
    #[test]
    fn a_var_held_local_id_names_an_object() {
        let mut g = game_on("Route23", 15, 150);
        let guard = firered_data::local_ids::number_of("LOCALID_CASCADE_BADGE_GUARD")
            .expect("the header names the guard");
        g.vars.set("VAR_0x8009", guard);
        match g.script_object_arg("VAR_0x8009", None) {
            ScriptObject::Npc(i) => assert_eq!(
                g.npcs[i].local_id.as_deref(),
                Some("LOCALID_CASCADE_BADGE_GUARD"),
                "the number names the map's own object"
            ),
            _ => panic!("the var handle did not resolve"),
        }
        // A number this map does not carry — and 0 (`LOCALID_PLAYER`) — names
        // nothing, the way the ROM's scan finds no row to match.
        g.vars.set("VAR_0x8009", 250);
        assert!(matches!(
            g.script_object_arg("VAR_0x8009", None),
            ScriptObject::None
        ));
        g.vars.set("VAR_0x8009", 0);
        assert!(matches!(
            g.script_object_arg("VAR_0x8009", None),
            ScriptObject::None
        ));
    }

    /// Badge gates: the Viridian Gym refuses without seven other badges, and
    /// the Route 22 gatehouse runs the league checkpoint chain — the guard
    /// there wants the BOULDER BADGE only, and recognizing it arms Route 23's
    /// CASCADE checkpoint (data/scripts/route23.inc).
    #[test]
    fn badge_gates_lock_and_open() {
        // Locked: fresh game.
        let mut g = game_on("ViridianCity", 36, 11);
        press(&mut g, GbButton::Up);
        assert_eq!(g.map.name(), "ViridianCity", "gym locked");
        assert!(g.notice.as_deref().unwrap_or("").contains("locked"));
        // The gatehouse guard's checkpoint sits on (7,2): walking onto it
        // without the BOULDER BADGE is refused and pushed back down. The
        // trigger is its own script now (M756): its box waits for a press,
        // then the guard's own `applymovement …WalkDown` walks the player off
        // the row.
        let mut g2 = game_on("Route22_NorthEntrance", 7, 3);
        step(&mut g2, GbButton::Up, STEP);
        until_dialogue(&mut g2, 90);
        let text = field082_registered_text(&g2).unwrap_or_default();
        assert!(text.contains("BOULDERBADGE"), "{text}");
        drive_scene(&mut g2, 400);
        // The native wait selects the guard (the last applymovement), whose
        // turn ends before the player's full step. Let that step land too.
        let player_slot = g2.object_slot_for(ObjectSlotOwner::Player).unwrap();
        assert_eq!(g2.held_state(ObjectSlotOwner::Player), Some(HeldMovement::Running));
        assert!(native_observer_held(&g2, ObjectSlotOwner::Player).is_some());
        idle_frames(&mut g2,STEP);
        assert_eq!((g2.actor.px(),g2.actor.py()),((7*MT) as f32,(3*MT) as f32),
            "release preserves the full issued sprite step back to the approach tile");
        assert_eq!(g2.object_held[player_slot],None,"unlocked CB1 retires the finished player action");
        assert_eq!(g2.actor.tile(), (7, 3), "guard pushes the player back");
        assert!(
            g2.vars.get("VAR_MAP_SCENE_ROUTE23") == 0,
            "no recognition without the badge"
        );
        // Fill the badge roster (other seven + Giovanni) — gates open.
        let others = ["LEADER_BROCK","LEADER_MISTY","LEADER_SURGE","LEADER_KOGA",
                      "LEADER_ERIKA","LEADER_SABRINA","LEADER_BLAINE","LEADER_GIOVANNI"];
        g.defeated_trainers = others.iter().map(|s| s.to_string()).collect();
        for (_,flag) in badge_flags_game::BADGES {g.set_flag(flag);}
        press(&mut g, GbButton::Up);
        assert_eq!(g.map.name(), "ViridianCity_Gym", "gym opens with all badges");
        // With BROCK down the same tile recognizes the badge, arms the next
        // checkpoint and lets the walk to the door through.
        g2.defeated_trainers = vec!["LEADER_BROCK".into()];
        g2.set_flag("FLAG_BADGE01_GET");
        step(&mut g2, GbButton::Up, STEP);
        until_dialogue(&mut g2, 90);
        let said = drive_scene_pressing(&mut g2, 400);
        assert_eq!(g2.vars.get("VAR_MAP_SCENE_ROUTE23"), 1, "BOULDER recognized");
        assert!(
            said.join(" ").contains("Oh! That is the BOULDERBADGE!"),
            "{said:?}"
        );
        step(&mut g2, GbButton::Up, STEP);
        assert_eq!(g2.map.name(), "Route23", "victory road guard lets through");
        // Talking to the guard runs the same check on demand
        // (`Route22_NorthEntrance_EventScript_BoulderBadgeGuard` — his own
        // script since M756: he sets the tier, buffers the badge name and
        // jumps into the shared check).
        let mut g3 = game_on("Route22_NorthEntrance", 7, 2);
        press(&mut g3, GbButton::Right); // face the guard at (8,2)
        press(&mut g3, GbButton::A);
        until_dialogue(&mut g3, 90);
        let text = field082_registered_text(&g3).unwrap_or_default();
        assert!(text.contains("BOULDERBADGE"), "{text}");
        drive_scene(&mut g3, 400);
        g3.defeated_trainers.push("LEADER_BROCK".into());
        g3.set_flag("FLAG_BADGE01_GET");
        press(&mut g3, GbButton::A);
        until_dialogue(&mut g3, 90);
        let said = drive_scene_pressing(&mut g3, 400);
        assert!(
            said.join(" ").contains("Oh! That is the BOULDERBADGE!"),
            "{said:?}"
        );
        assert_eq!(g3.vars.get("VAR_MAP_SCENE_ROUTE23"), 1);
    }



    /// League checkpoint chain, Route 23 half (`data/scripts/route23.inc:
    /// 115-143`): the CASCADE trigger only fires once tier 1 was recognized at
    /// the gatehouse; a missing badge is refused and pushed back, a held one is
    /// recognized and arms THUNDER.
    #[test]
    fn route23_badge_checkpoints_chain() {
        // Tier 1 already recognized: the CASCADE trigger (13,149) is armed.
        // The refusal is the script's own now (M756): its box waits for a
        // press, then the guard walks the player back down off the row.
        let mut g = game_on("Route23", 13, 150);
        g.vars.set("VAR_MAP_SCENE_ROUTE23", 1);
        step(&mut g, GbButton::Up, STEP);
        until_dialogue(&mut g, 90);
        let text = field082_registered_text(&g).unwrap_or_default();
        assert!(text.contains("CASCADEBADGE"), "{text}");
        drive_scene_pressing(&mut g, 400);
        // The push-back is the script's `applymovement LOCALID_PLAYER` — the
        // player's own walk, which lands after the run lets the field go.
        idle_frames(&mut g, 24);
        assert_eq!(g.actor.tile(), (13, 150), "no CASCADE badge: pushed back");
        assert_eq!(g.vars.get("VAR_MAP_SCENE_ROUTE23"), 1, "still tier 1");
        // With MISTY down the same tile recognizes CASCADE and arms THUNDER.
        g.defeated_trainers.push("LEADER_MISTY".into());
        g.set_flag("FLAG_BADGE02_GET");
        step(&mut g, GbButton::Up, STEP);
        until_dialogue(&mut g, 90);
        let said = drive_scene_pressing(&mut g, 400);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_ROUTE23"), 2, "CASCADE recognized");
        assert!(
            said.join(" ").contains("Oh! That is the CASCADEBADGE!"),
            "{said:?}"
        );
        // Unarmed tiers stay silent: without tier 2 recognized the THUNDER
        // trigger (7,140) does not fire at all.
        let mut g2 = game_on("Route23", 7, 141);
        g2.vars.set("VAR_MAP_SCENE_ROUTE23", 1);
        step(&mut g2, GbButton::Up, STEP);
        assert!(field082_registered_text(&g2).is_none(), "THUNDER checkpoint not armed yet");
        // …and the guard himself still answers on demand.
        let mut g3 = game_on("Route23", 15, 150);
        press(&mut g3, GbButton::Up); // face the guard at (15,149)
        press(&mut g3, GbButton::A);
        until_dialogue(&mut g3, 90);
        let text = field082_registered_text(&g3).unwrap_or_default();
        assert!(text.contains("CASCADEBADGE"), "{text}");
        drive_scene_pressing(&mut g3, 400);
        assert!(g3.script_run.is_none(), "finish the guard's button wait before talking again");
        g3.defeated_trainers.push("LEADER_MISTY".into());
        g3.set_flag("FLAG_BADGE02_GET");
        press(&mut g3, GbButton::A);
        until_dialogue(&mut g3, 90);
        let said = drive_scene_pressing(&mut g3, 400);
        assert!(
            said.join(" ").contains("Oh! That is the CASCADEBADGE!"),
            "{said:?}"
        );
    }

    /// The trainer's original defeat and prize lines remain inside battle.
    #[test]
    fn a_trainer_win_prints_the_roms_last_words() {
        let mut g = brock_original_starting_party();
        let money = g.money;
        let (seen, _) = brock_original_battle_and_reward(&mut g);
        let all = seen.join(" | ");
        assert!(all.contains("Player defeated"), "the win's first line: {all}");
        assert!(all.contains("BROCK!"), "the trainer's name rides it: {all}");
        assert!(all.contains("took you for granted"), "Brock's own line: {all}");
        assert!(all.contains("for winning!"), "the money line: {all}");
        // Original: 4 * final level 14 * leader class value 25, multiplier 1.
        assert_eq!(g.money, money + 1400, "the original prize");
    }

    /// Restore the missing test attribute: it had been duplicated above the
    /// preceding test, leaving this reward check undiscovered.
    #[test]
    fn brock_awards_tm39() {
        let mut g = brock_original_starting_party();
        let (_, fields) = brock_original_battle_and_reward(&mut g);
        assert_eq!(g.bag.count("TM39"), 1, "Brock hands over TM39");
        assert_eq!(g.bag.count("TM01"), 0, "and not TM01");
        assert!(g.has_flag("FLAG_GOT_TM39_FROM_BROCK"), "the original gift flag");
        let seen = fields.join(" ");
        assert!(seen.contains("RED received TM39 from BROCK."), "{seen}");
        assert!(seen.contains("ROCK TOMB"), "the original TM explanation: {seen}");
    }

    /// Mt. Moon's fossils are a one-of-two choice, not two ground pickups
    /// (`MtMoon_B2F_EventScript_DomeFossil`/`…HelixFossil`, scripts.inc:
    /// 53-110): the ask is YES/NO, taking one clears BOTH from the floor and
    /// MIGUEL claims the other.
    #[test]
    fn mt_moon_fossil_is_one_of_two() {
        let mut g = game_on("MtMoon_B2F", 13, 8);
        press(&mut g, GbButton::Up); // face the DOME FOSSIL at (13,7)
        press(&mut g, GbButton::A);
        assert_eq!(g.bag.count("DOME_FOSSIL"), 0, "the ask comes first");
        until_choice(&mut g);
        press(&mut g, GbButton::A); // YES
        // The scene is the ROM's own (`MtMoon_B2F_EventScript_DomeFossil`,
        // M750): MIGUEL's walk, the key-item fanfare and its waits.
        let said = drive_scene(&mut g, 1200);
        assert_eq!(g.bag.count("DOME_FOSSIL"), 1, "the dome fossil is ours");
        assert_eq!(g.bag.count("HELIX_FOSSIL"), 0, "and not both");
        assert!(
            !on_field(&g).any(|n| n.script.contains("EventScript_HelixFossil")),
            "MIGUEL takes the helix fossil"
        );
        assert!(!on_field(&g).any(|n| n.script.contains("EventScript_DomeFossil")));
        assert!(g.story_flags.iter().any(|f| f == "FLAG_GOT_DOME_FOSSIL"));
        assert!(g.story_flags.iter().any(|f| f == "FLAG_GOT_FOSSIL_FROM_MT_MOON"));
        assert!(
            said.iter().any(|t| t.contains("Then this fossil is mine!")),
            "the scene's own line: {said:?}"
        );
        // Both stay gone on re-entry (picked_items, the decomp's
        // FLAG_GOT_FOSSIL_FROM_MT_MOON).
        let save = g.to_save();
        let mut g2 = FireRedGame::new("MtMoon_B2F").unwrap();
        g2.load_save(&save);
        assert!(!on_field(&g2).any(|n| n.script.contains("Fossil")));
        // A NO leaves the pair alone (EventScript_DontTakeFossil).
        let mut g3 = game_on("MtMoon_B2F", 14, 8);
        press(&mut g3, GbButton::Up); // face the HELIX FOSSIL at (14,7)
        press(&mut g3, GbButton::A);
        until_choice(&mut g3);
        press(&mut g3, GbButton::Down);
        press(&mut g3, GbButton::A); // NO
        assert_eq!(g3.bag.count("HELIX_FOSSIL"), 0);
        assert!(on_field(&g3).any(|n| n.script.contains("EventScript_HelixFossil")));
    }

    /// Each original statue script branches on its badge, independently of
    /// the battle record, and owns lockall, both text pages and releaseall.
    #[test]
    fn gym_statue_lists_winners_after_the_badge() {
        for (map, xs, y, badge, leader) in [
            ("PewterCity_Gym", [4, 8], 12, "FLAG_BADGE01_GET", "LEADER_BROCK"),
            ("CeruleanCity_Gym", [6, 10], 17, "FLAG_BADGE02_GET", "LEADER_MISTY"),
            ("VermilionCity_Gym", [3, 7], 17, "FLAG_BADGE03_GET", "LEADER_LT_SURGE"),
            ("CeladonCity_Gym", [4, 8], 16, "FLAG_BADGE04_GET", "LEADER_ERIKA"),
            ("FuchsiaCity_Gym", [4, 10], 19, "FLAG_BADGE05_GET", "LEADER_KOGA"),
            ("SaffronCity_Gym", [12, 16], 20, "FLAG_BADGE06_GET", "LEADER_SABRINA"),
            ("CinnabarIsland_Gym", [23, 27], 20, "FLAG_BADGE07_GET", "LEADER_BLAINE"),
            ("ViridianCity_Gym", [15, 19], 20, "FLAG_BADGE08_GET", "LEADER_GIOVANNI"),
        ] {
            for x in xs {
                let mut g = game_on(map, x, y + 1);
                let label = format!("{map}_EventScript_GymStatue");
                assert!(g.native_field_interaction_plan(&label).native(), "{label}");
                for (won, defeated) in [(false, false), (false, true), (true, false), (true, true)] {
                    if won { g.set_flag(badge); }
                    g.defeated_trainers.retain(|id| id != leader);
                    if defeated { g.defeated_trainers.push(leader.into()); }
                    press(&mut g, GbButton::Up);
                    press(&mut g, GbButton::A);
                    let text = field082_read_text(&mut g, &label);
                    let source = format!("{map}_Text_GymStatue{}", if won { "PlayerWon" } else { "" });
                    assert_eq!(g.native_field_message.debug()["source"], source,
                        "{map} ({x},{y}), badge={won}, defeated={defeated}");
                    assert_eq!(g.script_run.as_ref().unwrap().engine, ScriptEngine::Native);
                    assert!(g.dialogue.is_none() && g.script_lock);
                    assert!(text.contains("WINNING TRAINERS:\nBLUE"), "{text}");
                    assert_eq!(text.contains("BLUE, RED"), won, "{text}");
                    if map == "ViridianCity_Gym" {
                        assert!(text.contains(if won { "LEADER: GIOVANNI" } else { "LEADER: ?" }), "{text}");
                    }
                    field082_finish(&mut g, &label);
                    assert!(!g.script_lock && g.script_run.is_none());
                    assert_eq!(g.actor.tile(), (x, y + 1));
                }
            }
        }
    }

    /// Oak's five AIDES hand their reward over only once the POKéDEX holds
    /// enough caught species — 10 HM05 / 20 EVERSTONE / 30 ITEMFINDER /
    /// 40 AMULET COIN / 50 EXP. SHARE (`Route10_PokemonCenter_1F/scripts.inc:1,
    /// 34-51` and the four siblings); the ask is the script's own YES/NO box.
    #[test]
    fn oaks_aides_hand_over_dex_rewards() {
        let aides: [(&str, i32, i32, usize, &str, &str); 5] = [
            ("Route2_EastBuilding", 4, 7, 10, "HM05", "FLAG_GOT_HM05"),
            ("Route10_PokemonCenter_1F", 12, 6, 20, "EVERSTONE",
             "FLAG_GOT_EVERSTONE_FROM_OAKS_AIDE"),
            ("Route11_EastEntrance_2F", 2, 7, 30, "ITEMFINDER", "FLAG_GOT_ITEMFINDER"),
            ("Route16_NorthEntrance_2F", 10, 7, 40, "AMULET_COIN",
             "FLAG_GOT_AMULET_COIN_FROM_OAKS_AIDE"),
            ("Route15_WestEntrance_2F", 5, 6, 50, "EXP_SHARE",
             "FLAG_GOT_EXP_SHARE_FROM_OAKS_AIDE"),
        ];
        for (map, x, y, need, item, flag) in aides {
            // Short of the count: the "Uh-oh, you caught only N" branch.
            let mut g = game_on(map, x, y);
            press(&mut g, GbButton::Up);
            press(&mut g, GbButton::A);
            until_choice(&mut g);
            press(&mut g, GbButton::A); // YES
            assert_eq!(g.bag.count(item), 0, "{map}: no reward yet");
            for _ in 0..600 {
                if field082_registered_text(&g).is_some_and(|text|text.contains("Uh-oh")) { break; }
                idle_frames(&mut g, 1);
            }
            let text = field082_registered_text(&g).unwrap_or_default();
            assert!(text.contains("Uh-oh"), "the shortfall line: {text}");
            assert!(text.contains(&format!("You need {need} kinds")), "{text}");
            // Enough species: the item lands and the flag sticks. The count
            // comes from `specialvar … GetPokedexCount`, which reads real
            // species (`dex_caught` entries it can resolve a number for).
            let mut g2 = game_on(map, x, y);
            for name in firered_data::Pokedex::load()
                .species_names()
                .iter()
                .skip(1)
                .take(need)
            {
                g2.dex_catch(name);
            }
            press(&mut g2, GbButton::Up);
            press(&mut g2, GbButton::A);
            until_choice(&mut g2);
            press(&mut g2, GbButton::A); // YES
            let said = drive_scene(&mut g2, 900);
            assert!(
                said.iter().any(|t| t.contains("Congratulations")),
                "{map}: the script's own hand-over box: {said:?}"
            );
            assert_eq!(g2.bag.count(item), 1, "{map}: {item} handed over");
            assert!(g2.story_flags.iter().any(|f| f == flag), "{map}: {flag}");
            // HM05 is the one that matters mechanically: it is the machine
            // that teaches FLASH (items.json `teach`), and before this
            // milestone nothing in the game ever handed it over.
            if item == "HM05" {
                let dex = firered_data::Pokedex::load();
                let growth = dex.growth();
                // The starter CHARMANDER cannot take FLASH (the decomp's
                // tmhm_learnsets.h has HM01/HM04/HM06 for it and no HM05);
                // ABRA can.
                let mut mon = firered_data::Mon::new(&dex, "ABRA", 20, &[]);
                let outcome =
                    crate::bag_use::apply_item_to_pokemon("HM05", &mut mon, &growth, &dex);
                assert!(
                    matches!(outcome, crate::bag_use::ItemApplyOutcome::Used { .. }),
                    "HM05 is a working machine: {outcome:?}"
                );
                assert!(mon.moves.iter().any(|(n, _)| n == "FLASH"));
            }
            // A repeat visit re-reads the EXPLAIN text instead (the script's
            // `goto_if_set FLAG_GOT_*` arm).
            press(&mut g2, GbButton::A);
            until_dialogue(&mut g2, 120);
            assert_eq!(g2.bag.count(item), 1, "{map}: no second copy");
            assert!(
                field082_registered_text(&g2).is_some()
                    && !g2.native_field_tasks.pool.slots.iter().any(|task|
                        task.active && task.function == crate::field_tasks::Function::FieldYesNo)
                    && !g2.dialogue.as_ref().is_some_and(|d| d.awaiting_choice()),
                "{map}: explain text, not another ask"
            );
        }
        // …and the move that machine carries is what lights Rock Tunnel —
        // before this the HM was a dead item, so every cave stayed dark.
        let mut g = game_on("RockTunnel_1F", 12, 33);
        assert!(g.darkness_active(), "rock tunnel is dark without FLASH");
        g.party[0].moves.push(("FLASH".to_string(), 20));
        g.set_flag("FLAG_BADGE01_GET"); // FLASH is index 0: the party page's gate
        assert_eq!(g.field_move_from_party("FLASH", 0), None, "the row takes over");
        // Selection only admits the field move. ShowMon, the original
        // script and scanline tasks must finish before illumination is ready.
        for _ in 0..600 {
            if g.flash_active && g.flash_screen.level == 0 && !g.field_controls_locked() {
                break;
            }
            idle_frames(&mut g, 1);
        }
        assert_eq!(g.flash_screen.level, 0, "FLASH completed its illumination");
        assert!(!g.field_controls_locked(), "FLASH returned control to the field");
        assert!(!g.darkness_active(), "HM05's move lit the cave");
    }

    /// The Pewter Museum charges ¥50 at the door
    /// (`PewterCity_Museum_1F_EventScript_EntranceTrigger`, scripts.inc:58-113):
    /// YES pays, then the player walks up to the counter; a NO or an empty
    /// wallet closes the box and walks the player back out the way they came
    /// (`…_Movement_ForcePlayerExit`).
    #[test]
    fn pewter_museum_ticket_gate() {
        let mut g = game_on("PewterCity_Museum_1F", 13, 6);
        step(&mut g, GbButton::Up, STEP);
        until_choice(&mut g);
        let money = g.money;
        press(&mut g, GbButton::A); // YES
        // The row's own order: `checkmoney 50`, the doorway's counter walk
        // (`VAR_TEMP_1` says which; the middle one walks right one tile),
        // `playse SE_SHOP`, `removemoney 50` + `updatemoneybox`, then the line.
        for _ in 0..600 {
            if g.money < money {
                break;
            }
            press(&mut g, GbButton::A);
        }
        assert_eq!(g.money, money - 50, "the ticket costs ¥50");
        assert_eq!(g.actor.tile(), (14, 5), "walked up to the counter");
        assert!(g.movements.is_empty(), "and stopped there");
        let said = drive_scene(&mut g, 600);
        assert!(
            said.iter().any(|t| t.contains("Right, ¥50!")),
            "the clerk's line: {said:?}"
        );
        // The row's `setvar` comes after the thank-you line.
        assert_eq!(g.vars.get("VAR_MAP_SCENE_PEWTER_CITY_MUSEUM_1F"), 1);
        // Paid once: walking the tile again is free and silent.
        let mut g2 = game_on("PewterCity_Museum_1F", 13, 6);
        g2.money = 10;
        step(&mut g2, GbButton::Up, STEP);
        until_choice(&mut g2);
        press(&mut g2, GbButton::A); // YES, but the wallet is short
        assert_eq!(g2.money, 10, "no money taken");
        // The row's own order here: the refusal line, then `ForcePlayerExit`
        // walks the player back down off the counter tile.
        let said = drive_scene(&mut g2, 600);
        assert!(
            said.iter().any(|t| t.contains("You don't have enough money")),
            "{said:?}"
        );
        assert_eq!(g2.actor.tile(), (13, 6), "walked back down and out");
        // A refusal is `…_Text_ComeAgain`.
        let mut g3 = game_on("PewterCity_Museum_1F", 14, 6);
        step(&mut g3, GbButton::Up, STEP);
        until_choice(&mut g3);
        press(&mut g3, GbButton::Down);
        press(&mut g3, GbButton::A); // NO
        // The row's refusal (`Come again!`) and its own exit walk.
        let said = field082_finish(&mut g3, "museum ticket refusal and exit walk");
        assert!(
            said.iter().any(|t| t.contains("Come again!")),
            "{said:?}"
        );
        assert_eq!(g3.actor.tile(), (14, 6), "walked back down and out");
    }

    /// Vermilion's Oak AIDE only shows up after LT. SURGE falls
    /// (`VermilionCity_Gym/scripts.inc:225` clears its hide flag) and points
    /// the player at the ROUTE 2 package once
    /// (`VermilionCity/scripts.inc:222-227`).
    #[test]
    fn vermilion_oaks_aide_points_at_route2() {
        let mut g = game_on("VermilionCity", 25, 8);
        assert!(
            !on_field(&g).any(|n| n.script == "VermilionCity_EventScript_OaksAide"),
            "no AIDE before the badge"
        );
        g.defeated_trainers.push("LEADER_LT_SURGE".into());
        // The gym script's own `clearflag` (the win path does this).
        g.clear_flag("FLAG_HIDE_VERMILION_CITY_OAKS_AIDE");
        let map = g.map.name().to_string();
        g.enter_map(&map, 25, 8);
        assert!(
            on_field(&g).any(|n| n.script == "VermilionCity_EventScript_OaksAide"),
            "the AIDE turns up once SURGE is beaten"
        );
        press(&mut g, GbButton::Up); // face him at (25,7)
        press(&mut g, GbButton::A);
        let text=field082_read_text(&mut g,"Vermilion aide actual setflag then message");
        assert!(g
            .story_flags
            .iter()
            .any(|f| f == "FLAG_TALKED_TO_OAKS_AIDE_IN_VERMILION"));
        assert!(text.contains("ROUTE 2"), "{text}");
        // …and he leaves for good: the map's own OnTransition hides him once
        // that flag is up (`…_HideOaksAide`,
        // VermilionCity/scripts.inc:25-30). The box has to be closed first —
        // the ROM cannot reload a map mid-message either.
        // Drive his run out first: its `msgbox` is still the script's stop
        // when the box closes, and a map load cannot start while a run is on.
        field082_finish(&mut g,"Vermilion aide original release/end");
        g.enter_map(&map, 25, 8);
        assert!(!on_field(&g).any(|n| n.script == "VermilionCity_EventScript_OaksAide"));
    }

    /// The variable layer's two lifetimes, in the engine: the temp block is
    /// wiped by every map load (`ClearTempFieldEventData`, event_data.c:49-56)
    /// while the save-block vars keep their value across maps and saves.
    #[test]
    fn vars_clear_by_lifetime_and_round_trip() {
        let mut g = game_on("PalletTown", 8, 9);
        g.vars.set("VAR_MAP_SCENE_ROUTE16", 1);
        g.vars.set("VAR_TEMP_1", 7);
        // Same map again: the load runs the temp wipe.
        g.enter_map("PalletTown", 8, 9);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_ROUTE16"), 1, "map scene var survives");
        assert_eq!(g.vars.get("VAR_TEMP_1"), 0, "temp var wiped on map load");
        // Cross-map: the save block travels with the player.
        g.enter_map("Route1", 10, 6);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_ROUTE16"), 1);
        // Battery snapshots include the TEMP block; its ordinary-map wipe
        // is separate from persistence. Continue's loader is audited elsewhere.
        g.vars.set("VAR_TEMP_2", 9);
        let save = g.to_save();
        assert!(save.vars.iter().any(|(k, v)| k == "VAR_TEMP_2" && *v == 9));
        let restored_vars = firered_data::vars::VarStore::from_saved_pairs(&save.vars);
        assert_eq!(restored_vars.get("VAR_TEMP_2"),9);
        let mut g2 = FireRedGame::new("Route1").unwrap();
        g2.load_save(&save);
        assert_eq!(g2.vars.get("VAR_MAP_SCENE_ROUTE16"), 1);
    }

    /// M566：`trainerbattle_rematch` 的三态——被 VS SEEKER 标记过
    /// （`rematch_ready`）就换到**下一档**再战；没标记就不开战（原作走
    /// `EventScript_NoRematchBattle` = `gotopostbattlescript`，端口到此为止）；
    /// 双打版还要两个能打的（`HasEnoughMonsForDoubleBattle`）。
    fn mark_native_rematch_for_test(g: &mut FireRedGame, trainer: &str) -> usize {
        let local_id = g.npcs.iter().find(|n| n.trainer_id.as_deref() == Some(trainer)
            && n.object_map == g.map.name()).expect("trainer on current map").local_id_num as usize;
        g.trainer_rematches.set(local_id, 5);
        g.vars.set("VAR_LAST_TALKED", local_id as u16);
        local_id
    }
