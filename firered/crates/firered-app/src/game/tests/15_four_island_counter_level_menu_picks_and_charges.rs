
    /// Incompatible parents never produce: same-gender RATTATA (score 0)
    /// stays egg-free however far the counters roll.
    #[test]
    fn daycare_rejects_incompatible_pair() {
        let mut g = game_on("FourIsland_PokemonDayCare", 6, 6);
        let mut f1 = firered_data::Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]);
        f1.female = Some(true);
        let mut f2 = firered_data::Mon::new(&g.pokedex, "RATTATA", 20, &["TACKLE"]);
        f2.female = Some(true);
        g.party.push(f1);
        g.party.push(f2);
        g.daycare_interact();
        g.daycare_interact();
        assert_eq!(
            firered_data::daycare::compatibility(
                &g.daycare_four_island.as_ref().unwrap().mon,
                &g.daycare2.as_ref().unwrap().mon,
                &g.pokedex
            ),
            firered_data::daycare::PARENTS_INCOMPATIBLE
        );
        for _ in 0..3000 {
            g.daycare_step_tick();
        }
        assert!(
            !g.party.iter().any(|mon| mon.is_egg),
            "no egg from a 0-score pair"
        );
    }

    /// Original field-use task: flags switch immediately, then an eight-frame
    /// delay, flute sound and two acknowledged bag-message paragraphs.
    #[test]
    fn native_black_white_flute_bag_use_switches_encounter_flags() {
        use dotzuki_engine::render_config::RenderConfig;
        for (name, active, opposite) in [
            ("WHITE_FLUTE","FLAG_SYS_WHITE_FLUTE_ACTIVE","FLAG_SYS_BLACK_FLUTE_ACTIVE"),
            ("BLACK_FLUTE","FLAG_SYS_BLACK_FLUTE_ACTIVE","FLAG_SYS_WHITE_FLUTE_ACTIVE"),
        ] {
            let mut g = game_on("PalletTown",8,9);
            g.bag = firered_data::Bag::default();
            g.bag.add(name,1);
            g.set_flag(opposite);
            if name == "BLACK_FLUTE" { g.party.clear(); }
            open_bag(&mut g);
            press(&mut g,GbButton::A);
            init_keys();
            let mut input = InputState::new();
            input.begin_frame(); input.press(GbButton::A);
            g.update(&input);
            assert_eq!(g.flags.get(active),Some(true),"actual bag USE must activate {name}");
            assert_eq!(g.flags.get(opposite),Some(false));
            assert_eq!(g.bag.count(name),1,"the flute is never consumed");
            let use_frame = g.sfx.frame();
            assert_eq!(g.encounter_flute_message.as_ref().unwrap().0,0);
            for _ in 0..7 {
                let mut blocked = InputState::new();
                blocked.begin_frame(); blocked.press(GbButton::B);
                g.update(&blocked);
            }
            assert!(g.menu.is_some(),"B cannot exit during the native delay");
            assert!(!g.sfx.recent().iter().any(|e| e.name == "SE_GLASS_FLUTE"));
            g.update(&InputState::new());
            let flute = g.sfx.recent().iter().find(|e|e.name == "SE_GLASS_FLUTE").unwrap();
            assert_eq!(flute.frame,use_frame+8);
            let dialogue = &g.encounter_flute_message.as_ref().unwrap().1;
            assert!(dialogue.revealed > 0 && dialogue.revealed < dialogue.page_len,
                "the bag printer types, rather than showing an instant text page");
            idle_frames(&mut g,400);
            assert_eq!(g.encounter_flute_message.as_ref().unwrap().1.page,0);
            assert_eq!(g.encounter_flute_message.as_ref().unwrap().1.current().lines,
                vec![format!("{} used the",g.player_name),format!("{}.",g.items.display_name(name))],
                "the original explicit line break must remain in the bag message");
            if let Ok(dir) = std::env::var("FRLG_FLUTE_CAPTURE_DIR") {
                let mut fb = FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
                g.draw(&mut fb);
                fb.save_png(std::path::Path::new(&dir).join(format!("{name}-used.png")).as_path()).unwrap();
            }
            press(&mut g,GbButton::A);
            idle_frames(&mut g,400);
            let dialogue = &g.encounter_flute_message.as_ref().unwrap().1;
            assert_eq!(dialogue.page,1,"the original paragraph break needs acknowledgement");
            assert!(dialogue.current().join(" ").contains(if name == "WHITE_FLUTE" {"lured"} else {"repelled"}));
            if let Ok(dir) = std::env::var("FRLG_FLUTE_CAPTURE_DIR") {
                let mut fb = FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
                g.draw(&mut fb);
                fb.save_png(std::path::Path::new(&dir).join(format!("{name}-effect.png")).as_path()).unwrap();
            }
            for _ in 0..4 {
                if g.encounter_flute_message.is_none() { break; }
                press(&mut g,GbButton::A);
                idle_frames(&mut g,20);
            }
            assert!(g.encounter_flute_message.is_none());
            assert_eq!(g.bag.count(name),1);
            let saved = g.to_save();
            let mut restored = game_on("PalletTown",8,9);
            restored.load_save(&saved);
            let mods = restored.encounter_rate_modifiers();
            assert_eq!(mods.flute,if name == "WHITE_FLUTE" {1} else {2});
            assert_eq!(restored.wild_encounter.adjusted_rate(21,mods,false),
                if name == "WHITE_FLUTE" {504} else {168},"actual bag flags reach the rate engine after restoring a save");
        }
    }

    #[test]
    fn native_bg_bounded_sprite_composition_matches_full_scan() {
        let layer=||FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(0,0,0,0));
        for map in ["PalletTown","Route1"] {
            let mut g=game_on(map,12,7);
            g.spawn_grass_rustle(12,7,(12,7),RustleOwner::Player,true);
            g.spawn_dust(12,7);
            if let Some(d)=g.dust.first().cloned() {let mut jump=d;jump.impact=firered_data::jump_landing::JumpImpact::TallGrass;g.dust.push(jump);}
            g.start_shadow(ObjectSlotOwner::Player,(12,7),Direction::Down,0);
            for special in [false,true] {
                for n in &mut g.npcs {
                    n.hidden=false;n.active=true;n.px=170.6;n.py=110.4;n.jump_z=-11;
                    if special {n.script="BirthIsland_Exterior_EventScript_Triangle".into();}
                }
                for tinted in [false,true] {
                    g.sweet_scent=if tinted {let mut e=crate::sweet_scent::Effect::new();for _ in 0..64 {e.tick();}Some(e)}else{None};
                    for (cx,cy) in [(0,0),(185,113),(-70,-40),(500,500)] {
                        let mut bounded=layer();let mut full=layer();
                        let mut bp=vec![4;240*160];let mut fp=bp.clone();
                        g.draw_field_sprite_regions(&mut bounded,cx,cy,Some(&mut bp),true);
                        g.draw_field_sprite_regions(&mut full,cx,cy,Some(&mut fp),false);
                        assert_eq!(bounded.data,full.data,"RGBA map={map} special={special} tint={tinted} camera={cx},{cy}");
                        assert_eq!(bp,fp,"winning OAM priorities must remain attached to identical pixels");
                    }
                }
            }
        }
    }

    #[test]
    fn native_bg_compositor_uses_real_canopy_and_obj_bg_priority_tie() {
        use firered_data::field_objects::FieldElevationSnapshot as E;
        let mut g=game_on("PalletTown",8,10);
        for n in &mut g.npcs {n.hidden=true;}
        let layer=||FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(0,0,0,0));
        let mut top=layer();
        for y in 0..=11 {for x in 0..=16 {g.draw_metatile_bg(&mut top,x,y,0,0,0);}}
        let mut selected=None;
        for y in 1..10 {for x in 0..15 {
            g.actor.place(x,y,Direction::Down);let mut player=layer();g.draw_player(&mut player,0,0);
            let count=(0..160).flat_map(|py|(0..240).map(move|px|(px,py))).filter(|&(px,py)|{
                let p=player.get_pixel(px,py).unwrap();let b=top.get_pixel(px,py).unwrap();
                p.a!=0 && b.a!=0 && p!=b
            }).count();
            if count>=20 {selected=Some((x,y,player));break;}
        }if selected.is_some(){break;}}
        let (x,y,player)=selected.expect("Pallet's real BG1 canopy/roof must overlap a player sprite");
        println!("native-bg-candidate: {x},{y}");
        let mut below=layer();let mut above=layer();
        g.player_elevation=Some(E::from_template(3,(x,y)));
        g.draw_native_field(&mut below,0,0,(0,0,16,11),&[],None);
        g.player_elevation=Some(E::from_template(4,(x,y)));
        g.draw_native_field(&mut above,0,0,(0,0,16,11),&[],None);
        let mut checked=0;
        for py in 0..160 {for px in 0..240 {
            let p=player.get_pixel(px,py).unwrap();let b=top.get_pixel(px,py).unwrap();
            if p.a!=0 && b.a!=0 && p!=b {
                checked+=1;
                assert_eq!(below.get_pixel(px,py).unwrap(),b,"BG1(priority1) covers OBJ2");
                assert_eq!(above.get_pixel(px,py).unwrap(),p,"OBJ1 wins equal-priority BG1");
            }
        }}
        assert!(checked>=20);
    }

    #[test]
    fn native_priority_movement_clear_all_owners_keeps_oam_until_real_ground_step() {
        use firered_data::movement::{Instruction as I,Dir,Speed};
        for kind in 0..3 {
            let mut g=game_on("PalletTown",8,10);
            let n=g.scene_object("1").unwrap();g.npcs[n].px=(10*MT) as f32;g.npcs[n].py=(10*MT) as f32;
            g.spawn_camera_object();let c=g.camera_event.unwrap();
            let owner=match kind {0=>ObjectSlotOwner::Player,1=>ObjectSlotOwner::Npc(n),_=>ObjectSlotOwner::Camera(c)};
            let e=match owner {ObjectSlotOwner::Player=>g.player_elevation.as_mut().unwrap(),
                ObjectSlotOwner::Npc(i)=>g.npcs[i].elevation.as_mut().unwrap(),
                ObjectSlotOwner::Camera(i)=>g.camera_events[i].elevation.as_mut().unwrap()};
            e.current=4;e.previous=4;
            g.set_object_fixed_priority(owner,true,Some(77));
            let slot=g.object_slot_for(owner).unwrap();
            g.fixed_sprite_priorities[slot].as_mut().unwrap().priority=3;
            let seq=vec![I::FixedPriority(false),I::Delay(8),I::Walk {dir:Dir::Right,speed:Speed::Normal},I::StepEnd];
            let task=match owner {ObjectSlotOwner::Player=>MovementTask::new(None,seq),
                ObjectSlotOwner::Npc(i)=>MovementTask::new(Some(i),seq),_=>MovementTask::camera(seq)};
            assert!(g.queue_script_movement(task));
            let mut saw_clear=false;let mut saw_ground=false;
            for _ in 0..100 {
                let tasks=std::mem::take(&mut g.movements);g.tick_native_field_tasks();g.movements=g.tick_movement_sprite_pass(tasks);
                if !g.object_elevation(owner).unwrap().fixed_priority && !saw_clear {
                    saw_clear=true;
                    assert_eq!(g.object_priority(owner),3,"clear action must preserve existing OAM priority for owner {kind}");
                    assert!(!g.object_priority_ground_pending[slot],"movement clear does not request reset's ground trigger");
                    assert_eq!(g.object_elevation(owner).unwrap().previous,4,"no stationary map resample");
                    let (_,py)=g.object_pixel_position(owner);let cy=g.camera.position.y.round() as i32;
                    assert_eq!(g.object_subpriority(owner,py,cy),83+FireRedGame::walker_subpriority(py,cy),"automatic subpriority resumes on this callback");
                }
                if g.object_elevation(owner).unwrap().previous==3 {
                    saw_ground=true;assert_eq!(g.object_priority(owner),2,"real begin/finish ground restores elevation priority");
                }
                if (!native_movement_pending(&g)){break;}
            }
            assert!(saw_clear && saw_ground && (!native_movement_pending(&g)),"owner {kind}");
        }
    }

    #[test]
    fn native_priority_movement_set_freezes_before_walk_and_clear_does_not_reset_ground() {
        use firered_data::movement::{Instruction as I,Dir,Speed};
        let mut g=game_on("PalletTown",8,10);let n=g.scene_object("1").unwrap();let owner=ObjectSlotOwner::Npc(n);
        // This fixture represents an already spawned sprite with cached
        // elevation4. Native Spawn precedes held SetFixedPriority, so consume
        // that callback before substituting the established cache/position.
        g.ensure_object_ground_spawn(owner);
        let slot=g.object_slot_for(owner).unwrap();g.object_coordinates[slot].reposition_port((10,10));
        g.npcs[n].px=(10*MT) as f32;g.npcs[n].py=(10*MT) as f32;
        g.npcs[n].elevation=Some(firered_data::field_objects::FieldElevationSnapshot::from_template(4,(10,10)));
        let initial_sub=g.object_subpriority(owner,10*MT,g.camera.position.y.round() as i32);
        let seq=vec![I::FixedPriority(true),I::Walk {dir:Dir::Down,speed:Speed::Normal},I::FixedPriority(false),I::Delay(8),I::StepEnd];
        assert!(g.queue_script_movement(MovementTask::new(Some(n),seq)));
        let mut saw_set=false;let mut saw_clear=false;
        for _ in 0..100 {
            let tasks=std::mem::take(&mut g.movements);g.tick_native_field_tasks();g.movements=g.tick_movement_sprite_pass(tasks);
            let (_,py)=g.object_pixel_position(owner);
            if g.object_elevation(owner).unwrap().fixed_priority {
                saw_set=true;assert_eq!(g.object_priority(owner),1);
                assert_eq!(g.object_subpriority(owner,py,g.camera.position.y.round() as i32),initial_sub);
                assert_eq!(g.object_elevation(owner).unwrap().previous,4);
            } else if saw_set {
                saw_clear=true;assert_eq!(g.object_priority(owner),1);
                assert_eq!(g.object_elevation(owner).unwrap().previous,4,"clear only changes flag, unlike script reset");
            }
            if (!native_movement_pending(&g)){break;}
        }
        assert!(saw_set && saw_clear && (!native_movement_pending(&g)));assert_eq!(g.npcs[n].tile(),(10,11));
    }

    #[test]
    fn native_fixed_priority_keeps_sprite_state_during_walk_and_continue_recreates_it() {
        use firered_data::field_objects::FieldElevationSnapshot as E;
        use firered_data::movement::{Instruction as I,Dir,Speed};
        let mut g=game_on("PalletTown",8,10);
        let n=g.scene_object("1").unwrap();let owner=ObjectSlotOwner::Npc(n);
        g.npcs[n].px=(9*MT) as f32;g.npcs[n].py=(10*MT) as f32;g.npcs[n].home=(9,10);
        g.npcs[n].elevation=Some(E::from_template(4,(9,10)));
        assert_eq!(g.object_priority(owner),1);
        g.run_stmt_stub("setobjectsubpriority",vec!["1","MAP_PALLET_TOWN","250"]);
        let slot=g.object_slot_for(owner).unwrap();
        assert_eq!(g.fixed_sprite_priorities[slot],Some(FixedObjectSpritePriority {priority:1,subpriority:77}),"native byte 250+83 wraps");
        assert!(g.npcs[n].elevation.as_ref().unwrap().fixed_priority);
        assert!(g.queue_script_movement(MovementTask::new(Some(n),vec![I::Walk {dir:Dir::Down,speed:Speed::Normal},I::StepEnd])));
        for _ in 0..40 {let tasks=std::mem::take(&mut g.movements);g.tick_native_field_tasks();g.movements=g.tick_movement_sprite_pass(tasks);if (!native_movement_pending(&g)){break;}}
        assert!((!native_movement_pending(&g)));assert_eq!(g.npcs[n].tile(),(9,11));
        g.camera.position.y+=24.0;
        assert_eq!(g.object_priority(owner),1);
        assert_eq!(g.object_subpriority(owner,11*MT,g.camera.position.y as i32),77,"fixed subpriority ignores movement and camera offset");
        let save=SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut restored=game_on("Route1",12,7);restored.load_save(&save);
        let n=restored.npcs.iter().position(|n|n.active && n.object_map=="PalletTown" && n.local_id_num==1).unwrap();
        let owner=ObjectSlotOwner::Npc(n);
        assert!(restored.npcs[n].elevation.as_ref().unwrap().fixed_priority);
        assert_eq!(restored.object_priority(owner),2,"Continue recreates base OAM priority instead of saving transient sprite1");
        assert_ne!(restored.object_subpriority(owner,11*MT,0),77,"saved custom subpriority is absent from native ObjectEvent save");
    }

    #[test]
    fn native_reset_subpriority_requests_ground_callback_then_resumes_height_sort() {
        use firered_data::field_objects::FieldElevationSnapshot as E;
        let mut g=game_on("PalletTown",8,10);let n=g.scene_object("1").unwrap();let owner=ObjectSlotOwner::Npc(n);
        g.npcs[n].px=(9*MT) as f32;g.npcs[n].py=(10*MT) as f32;g.npcs[n].home=(9,10);
        g.npcs[n].elevation=Some(E::from_template(4,(9,10)));
        g.run_stmt_stub("setobjectsubpriority",vec!["1","MAP_PALLET_TOWN","10"]);
        assert_eq!(g.object_priority(owner),1);
        assert_eq!(g.object_subpriority(owner,10*MT,0),93);
        let slot=g.object_slot_for(owner).unwrap();
        // The usual helper advances four world frames. Dispatch just this
        // statement so command-time fields can be inspected before callback.
        g.stub_stmt=Some(firered_data::object_scripts::Stmt {cmd:"resetobjectsubpriority",args:vec!["1","MAP_PALLET_TOWN"]});
        let mut run=ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy,label:"BirthIsland_Harbor_EventScript_Sailor".into(),owner:None,
            frames:vec![("EventScript_ReleaseEnd".into(),0)],last_trainer:None, text_pointer: None,wait:ScriptWait::None,delay:0};
        g.step_script(&mut run);
        assert!(!g.npcs[n].elevation.as_ref().unwrap().fixed_priority);
        assert!(g.object_priority_ground_pending[slot]);
        assert_eq!(g.object_subpriority(owner,10*MT,0),93,"reset command does not write sprite subpriority");
        assert_eq!(g.object_priority(owner),1);
        // Ordinary Pallet ground is height3. Reset schedules the native move
        // ground trigger even if the sprite is stationary.
        g.tick_movement_sprite_pass(Vec::new());
        assert!(!g.object_priority_ground_pending[slot]);
        assert_eq!((g.npcs[n].elevation.as_ref().unwrap().current,g.npcs[n].elevation.as_ref().unwrap().previous),(3,3));
        assert_eq!(g.object_priority(owner),2);
        assert_eq!(g.object_subpriority(owner,10*MT,0),115+FireRedGame::walker_subpriority(10*MT,0));
        let before=g.fixed_sprite_priorities;
        g.run_stmt_stub("setobjectsubpriority",vec!["1","MAP_ROUTE1","10"]);
        assert_eq!(g.fixed_sprite_priorities,before,"map identity prevents modifying another map's object");
    }

    #[test]
    fn native_elevation_render_uses_previous_height_for_overlap_pixels() {
        use firered_data::field_objects::FieldElevationSnapshot as E;
        for (current,previous,npc_front) in [(0,4,true),(15,4,true),(4,3,false),(3,13,true)] {
            let mut g = game_on("PalletTown",8,10);
            let n = g.scene_object("1").unwrap();
            g.npcs[n].px = (8*MT) as f32; g.npcs[n].py = (10*MT) as f32;
            g.npcs[n].elevation = Some(E {current,previous,previous_coords:(8,10),fixed_priority:false,behaviors:None});
            g.player_elevation = Some(E::from_template(3,(8,10)));
            assert_eq!(drawn_in_front(&g,FieldSprite::Npc(n),FieldSprite::Player),npc_front);
            let (cx,cy) = (0,100);
            let mut combined = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(0,0,0,0));
            let mut player = combined.clone(); let mut npc = combined.clone();
            g.draw_player(&mut player,cx,cy);g.draw_npc(&mut npc,n,cx,cy);
            g.draw_field_sprites(&mut combined,cx,cy);
            let mut overlapping = 0;
            for y in 0..160 {for x in 0..240 {
                let p=player.get_pixel(x,y).unwrap();let n=npc.get_pixel(x,y).unwrap();
                if p.a != 0 && n.a != 0 && p != n {
                    overlapping += 1;
                    assert_eq!(combined.get_pixel(x,y).unwrap(),if npc_front {n} else {p},
                        "current={current} previous={previous} at {x},{y}");
                }
            }}
            assert!(overlapping>50,"test must compare shared nontransparent differing pixels");
        }
    }

    #[test]
    fn native_elevation_render_dust_captures_owner_and_failed_birth_keeps_existing_effect() {
        let mut g = game_on("PalletTown",8,10);
        g.spawn_dust_with_elevation(8,10,4,1);
        let first = *g.dust.last().unwrap();
        assert_eq!((first.elevation,first.priority),(4,1));
        g.field_sprite_slots.fill(Some(FieldSpriteOwner::CameraHelper));
        g.spawn_dust_with_elevation(8,10,13,0);
        assert_eq!(g.dust.len(),1);
        assert_eq!((g.dust[0].sprite_id,g.dust[0].elevation,g.dust[0].priority),
            (first.sprite_id,4,1),"allocation failure must not alter an earlier effect on the same tile");
    }

    #[test]
    fn native_elevation_render_grass_keeps_birth_height_and_shadow_follows_callback() {
        let mut g = game_on("Route1",12,7);
        let raw=g.map.block_at(12,7);
        g.map.set_block(12,7,(raw & 0xFFF)|(4<<12));
        g.teleport(12,7);g.clear_grass_rustles();
        g.spawn_grass_rustle(12,7,(12,7),RustleOwner::Player,true);
        assert_eq!(g.grass_rustles.len(),1);
        assert_eq!(g.grass_rustles[0].elevation,4);
        g.player_elevation.as_mut().unwrap().previous=3;
        assert_eq!(g.grass_rustles[0].elevation,4,"native grass data0 is copied at birth");
        // Native shadows are suppressed on grass; verify their callback on
        // ordinary ground in an independent real object fixture.
        let mut g = game_on("PalletTown",8,10);
        g.start_shadow(ObjectSlotOwner::Player,(8,10),Direction::Down,0);
        let id=g.field_shadows.last().unwrap().sprite_id;
        g.player_elevation.as_mut().unwrap().previous=4;
        g.tick_field_shadow_callback(id);
        assert_eq!(g.field_shadows.last().unwrap().priority,1);
        g.player_elevation.as_mut().unwrap().previous=13;
        g.tick_field_shadow_callback(id);
        assert_eq!(g.field_shadows.last().unwrap().priority,0,"native shadow copies owner priority on each callback");
    }

    #[test]
    fn native_object_collision_player_uses_live_height_and_invisible_camera() {
        use firered_data::field_objects::FieldElevationSnapshot as E;
        for (height, active, hidden, expected) in
            [(3,true,false,9),(4,true,false,8),(0,true,true,8),(4,false,false,9),(15,true,false,9)] {
            let mut g = game_on("PalletTown",8,10);
            let base = g.map.block_at(8,10) & 0x3FF;
            for x in 8..=9 { g.map.set_block(x,10,base | (4 << 12)); }
            g.teleport(8,10);
            let npc = g.scene_object("1").unwrap();
            g.npcs[npc].px = (9*MT) as f32;
            g.npcs[npc].py = (10*MT) as f32;
            g.npcs[npc].home = (9,10);
            g.npcs[npc].active = active;
            g.npcs[npc].hidden = hidden;
            g.npcs[npc].frozen_frame = Some((0,false));
            g.npcs[npc].elevation = Some(E { current:height,previous:height,
                previous_coords:(9,10),fixed_priority:true,behaviors:None});
            step(&mut g,GbButton::Right,STEP);
            assert_eq!(g.actor.tile(),(expected,10), "height={height} active={active} hidden={hidden}");
        }
        for (height, expected) in [(4,8),(3,9)] {
            let mut g = game_on("PalletTown",8,10);
            let base = g.map.block_at(8,10) & 0x3FF;
            for x in 8..=9 { g.map.set_block(x,10,base | (4 << 12)); }
            g.teleport(8,10);
            g.spawn_camera_object();
            let i = g.camera_event.unwrap();
            g.camera_events[i].current = (9,10);
            g.camera_events[i].position = ((9*MT) as f32,(10*MT) as f32);
            g.camera_events[i].elevation = Some(E {current:height,previous:height,
                previous_coords:(9,10),fixed_priority:true,behaviors:None});
            step(&mut g,GbButton::Right,STEP);
            assert_eq!(g.actor.tile(),(expected,10),"invisible camera elevation {height}");
        }
    }

    #[test]
    fn native_object_collision_npc_ai_reserves_new_destination_in_same_pass() {
        let mut g = game_on("PalletTown",8,12);
        let base = g.map.block_at(8,10) & 0x3FF;
        for x in 8..=10 { g.map.set_block(x,10,base | (3 << 12)); }
        let a = g.scene_object("1").unwrap();
        let b = g.scene_object("2").unwrap();
        let (a,b) = if a < b {(a,b)} else {(b,a)};
        for (i,x,dir) in [(a,8,Direction::Right),(b,10,Direction::Left)] {
            let n = &mut g.npcs[i];
            n.px = (x*MT) as f32; n.py = (10*MT) as f32; n.home = (x,10);
            n.movement = NpcMovement::BackAndForth(dir); n.back_forth_leg = None;
            n.cooldown = 0; n.frozen_frame = None; n.range = (2,1);
            n.elevation = Some(firered_data::field_objects::FieldElevationSnapshot::from_template(3,(x,10)));
        }
        g.tick_npcs();
        assert_eq!(g.npcs[a].walking_to,Some((9,10)));
        assert_eq!(g.npcs[b].walking_to,None,"second object sees first object's new destination this frame");
        let slot = g.object_slot_for(ObjectSlotOwner::Npc(a)).unwrap();
        assert_eq!(g.object_movement_coords[slot],Some(((9,10),(8,10))));
        let samples = g.object_collision_samples();
        let o = samples[slot].unwrap();
        assert!(o.blocks(ObjectSlotOwner::Npc(b),Some(3),(8,10)));
        assert!(o.blocks(ObjectSlotOwner::Npc(b),Some(3),(9,10)));
        assert!(!o.blocks(ObjectSlotOwner::Npc(b),Some(4),(9,10)));
    }

    #[test]
    fn native_object_collision_reserves_both_script_walk_coordinates() {
        use firered_data::movement::{Dir, Instruction as I, Speed};
        let mut g = game_on("PalletTown",8,10);
        let npc = g.scene_object("1").unwrap();
        g.npcs[npc].px = (10*MT) as f32;
        g.npcs[npc].py = (10*MT) as f32;
        g.npcs[npc].home = (10,10);
        g.npcs[npc].elevation = Some(firered_data::field_objects::FieldElevationSnapshot::from_template(3,(10,10)));
        assert!(g.queue_script_movement(MovementTask::new(Some(npc),
            vec![I::Walk {dir:Dir::Left,speed:Speed::Normal},I::StepEnd])));
        let running = std::mem::take(&mut g.movements);
        g.tick_native_field_tasks();g.movements = g.tick_movement_sprite_pass(running);
        let samples = g.object_collision_samples();
        let collide = Collide {registry:&g.registry,map:&g.map,events:&g.events,npcs:&g.npcs,
            elevation:Some(3),from:(8,10),objects:Some(samples)};
        assert!(collide.is_blocked(9,10),"logical destination already occupied before pixels arrive");
        assert!(collide.is_blocked(10,10),"previous coordinate occupied until finish");
        for _ in 0..40 {
            let running = std::mem::take(&mut g.movements);
            g.tick_native_field_tasks();g.movements = g.tick_movement_sprite_pass(running);
            if (!native_movement_pending(&g)) { break; }
        }
        assert!((!native_movement_pending(&g)));
        let sample = g.object_collision_samples().into_iter().flatten()
            .find(|o| o.owner == ObjectSlotOwner::Npc(npc)).unwrap();
        assert_eq!((sample.current,sample.previous),((9,10),(9,10)));
        assert!(!sample.blocks(ObjectSlotOwner::Player,Some(3),(10,10)));
    }

    #[test]
    fn shared_virtual_elevation_prefers_saved_padding_and_distinguishes_undefined() {
        let mut g = game_on("PalletTown", 12, 0);
        assert_eq!(g.field_elevation_at(12, -1), g.registry.get("Route1").elevation_at(12, 39));
        assert_eq!(g.field_elevation_at(12, -1), 3);
        assert_eq!(g.field_elevation_at(-1, 10), 0, "undefined has no elevation bits (native special return 0)");
        let mut view = firered_data::map_view::SavedMapView::default();
        view.capture((12, 0), |x, y| {
            if (x, y) == (12, -1) { 0xF287 }
            else { g.map.backup_block_at(x, y).unwrap_or(firered_data::map_view::UNDEFINED) }
        });
        g.map.restore_saved_view((12, 0), &mut view);
        assert_eq!(g.field_elevation_at(12, -1), 15, "saved virtual-grid cell wins over neighbor header");
        assert_eq!(g.field_elevation_at(11, -1), 0, "saved undefined also wins over neighbor header3");
    }

    #[test]
    fn native_ground_behavior_three_owners_cache_two_cells_until_ground_callback() {
        use firered_data::field_objects::{FieldBehaviorSnapshot as B,FieldElevationSnapshot as E};
        use firered_data::movement::{Dir,Instruction as I,Speed};
        for kind in 0..3 {
            let mut g=game_on("PalletTown",8,10);
            let plain=g.map.block_at(8,10)&0x3ff;
            let grass=(0..1024u16).find(|&id|g.map.metatile(id).is_some_and(|m|m.behavior==2)).expect("real Pallet tileset tall-grass metatile");
            assert_eq!(g.map.metatile(grass).unwrap().behavior,2);
            assert_eq!(g.map.metatile(plain).unwrap().behavior,0);
            g.map.set_block(8,10,plain|(3<<12));g.map.set_block(9,10,grass|(4<<12));
            let npc=g.scene_object("LOCALID_PALLET_SIGN_LADY").unwrap();
            g.npcs[npc].px=(8*MT) as f32;g.npcs[npc].py=(10*MT) as f32;
            g.spawn_camera_object();let c=g.camera_event.unwrap();
            let owner=match kind {0=>ObjectSlotOwner::Player,1=>ObjectSlotOwner::Npc(npc),_=>ObjectSlotOwner::Camera(c)};
            let mut fixed=E::from_template(3,(8,10));fixed.fixed_priority=true;
            match owner {ObjectSlotOwner::Player=>g.player_elevation=Some(fixed),ObjectSlotOwner::Npc(i)=>g.npcs[i].elevation=Some(fixed),ObjectSlotOwner::Camera(i)=>g.camera_events[i].elevation=Some(fixed)}
            let walk=vec![I::Walk {dir:Dir::Right,speed:Speed::Normal},I::StepEnd];
            let task=match owner {ObjectSlotOwner::Player=>MovementTask::new(None,walk),ObjectSlotOwner::Npc(i)=>MovementTask::new(Some(i),walk),_=>MovementTask::camera(walk)};
            assert!(g.queue_script_movement(task));
            let tasks=std::mem::take(&mut g.movements);g.tick_native_field_tasks();g.movements=g.tick_movement_sprite_pass(tasks);
            let e=g.object_elevation(owner).unwrap();
            assert_eq!((e.current,e.previous),(3,3));
            assert_eq!(e.behaviors,Some(B {current:2,previous:0}),"fixed owner {kind} still refreshes both metatile behaviors at BeginStep");
            g.map.set_block(8,10,grass|(3<<12));g.map.set_block(9,10,plain|(4<<12));
            for _ in 0..4 {let tasks=std::mem::take(&mut g.movements);g.tick_native_field_tasks();g.movements=g.tick_movement_sprite_pass(tasks);}
            assert_eq!(g.object_elevation(owner).unwrap().behaviors,Some(B {current:2,previous:0}),"grid mutations do not rewrite cached history between ground callbacks");
            let saved=SaveState::from_json(&g.to_save().to_json()).unwrap();
            let saved_behavior=match owner {
                ObjectSlotOwner::Player=>saved.auxiliary_objects.as_ref().unwrap().player_elevation.as_ref().unwrap().behaviors,
                ObjectSlotOwner::Npc(i)=>saved.field_objects.as_ref().unwrap().iter().find(|n|n.local_id==g.npcs[i].local_id_num).unwrap().elevation.as_ref().unwrap().behaviors,
                ObjectSlotOwner::Camera(_)=>saved.auxiliary_objects.as_ref().unwrap().camera.as_ref().unwrap().elevation.as_ref().unwrap().behaviors,
            };
            assert_eq!(saved_behavior,Some(B {current:2,previous:0}));
            let mut continued=game_on("Route1",12,6);continued.load_save(&saved);
            let restored=match owner {ObjectSlotOwner::Player=>ObjectSlotOwner::Player,
                ObjectSlotOwner::Npc(i)=>ObjectSlotOwner::Npc(continued.npcs.iter().position(|n|n.active&&n.object_map=="PalletTown"&&n.local_id_num==g.npcs[i].local_id_num).unwrap()),
                ObjectSlotOwner::Camera(_)=>ObjectSlotOwner::Camera(continued.camera_on_map("PalletTown").unwrap())};
            assert_eq!(continued.object_elevation(restored).unwrap().behaviors,Some(B {current:2,previous:0}),"Continue preserves native cache before the first sprite callback");
            continued.ensure_object_ground_spawn(restored);
            assert_eq!(continued.object_elevation(restored).unwrap().behaviors,Some(B {current:0,previous:2}),"OnSpawn callback refreshes from saved virtual grid, including cached previous coordinates");
            let slot=continued.object_slot_for(restored).unwrap();
            assert_eq!((continued.object_ground[slot].current_behavior,continued.object_ground[slot].previous_behavior),(0,2));
            for _ in 0..40 {let tasks=std::mem::take(&mut g.movements);g.tick_native_field_tasks();g.movements=g.tick_movement_sprite_pass(tasks);if (!native_movement_pending(&g)){break;}}
            assert!((!native_movement_pending(&g)));
            assert_eq!(g.object_elevation(owner).unwrap().behaviors,Some(B {current:0,previous:0}),"FinishStep runs after ShiftStillObjectEventCoords");
        }
    }

    #[test]
    fn native_ground_behavior_virtual_grid_uses_current_tileset_saved_padding_and_border() {
        let mut g=game_on("PalletTown",12,0);
        let raw=virtual_grid_block(&g.map,&g.events,&g.registry,12,-1);
        assert_eq!(virtual_grid_behavior(&g.map,&g.events,&g.registry,12,-1),g.map.metatile(raw&0x3ff).unwrap().behavior);
        let grass=(0..1024u16).find(|&id|g.map.metatile(id).is_some_and(|m|m.behavior==2)).unwrap();
        let mut view=firered_data::map_view::SavedMapView::default();
        view.capture((12,0),|x,y|if (x,y)==(12,-1) {grass|(3<<12)}else {firered_data::map_view::UNDEFINED});
        g.map.restore_saved_view((12,0),&mut view);
        assert_eq!(virtual_grid_behavior(&g.map,&g.events,&g.registry,12,-1),2,"saved padding wins over connected map");
        assert_eq!(virtual_grid_behavior(&g.map,&g.events,&g.registry,11,-1),g.map.behavior_at(11,-1),"undefined virtual cells fetch current border attributes");
        g.map.set_block(10,0,0xf3ff);
        assert_eq!(virtual_grid_behavior(&g.map,&g.events,&g.registry,10,0),g.map.metatile(1023).map_or(0xff,|m|m.behavior),"F3FF is a valid grid word fetching metatile1023 rather than raw undefined border");
    }

    #[test]
    fn shared_virtual_elevation_drives_npc_and_camera_steps_outside_local_map() {
        use firered_data::movement::{Dir, Instruction as I, Speed};
        use firered_data::field_objects::FieldElevationSnapshot as E;
        let walk = || vec![I::Walk {dir:Dir::Up,speed:Speed::Normal},I::StepEnd];
        let mut g = game_on("PalletTown", 8, 10);
        let npc = g.scene_object("LOCALID_PALLET_SIGN_LADY").unwrap();
        let id = g.npcs[npc].local_id_num;
        g.npcs[npc].px = (12 * MT) as f32;
        g.npcs[npc].py = 0.0;
        g.npcs[npc].home = (12,0);
        g.npcs[npc].elevation = Some(E::from_template(3,(12,0)));
        assert!(g.queue_script_movement(MovementTask::new(Some(npc),walk())));
        let running = std::mem::take(&mut g.movements);
        g.tick_native_field_tasks();g.movements = g.tick_movement_sprite_pass(running);
        let e = g.npcs[npc].elevation.as_ref().unwrap();
        assert_eq!((e.current,e.previous,e.previous_coords),(3,3,(12,0)), "destination is Route1 elevation3, not Pallet border0");
        for _ in 0..40 {
            let running = std::mem::take(&mut g.movements);
            g.tick_native_field_tasks();g.movements = g.tick_movement_sprite_pass(running);
            if (!native_movement_pending(&g)) { break; }
        }
        assert!((!native_movement_pending(&g)));
        let e = g.npcs[npc].elevation.as_ref().unwrap();
        assert_eq!((e.current,e.previous,e.previous_coords),(3,3,(12,-1)));
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut restored = game_on("Route1",12,6);
        restored.load_save(&saved);
        let n = restored.npcs.iter().find(|n| n.active && n.object_map == "PalletTown" && n.local_id_num == id).unwrap();
        assert_eq!(n.elevation,g.npcs[npc].elevation);
        let mut g = game_on("PalletTown",12,0);
        g.spawn_camera_object();
        let camera = g.camera_event.unwrap();
        assert!(g.queue_script_movement(MovementTask::camera(walk())));
        let running = std::mem::take(&mut g.movements);
        g.tick_native_field_tasks();g.movements = g.tick_movement_sprite_pass(running);
        let e = g.camera_events[camera].elevation.as_ref().unwrap();
        assert_eq!((e.current,e.previous,e.previous_coords),(3,3,(12,0)));
        for _ in 0..40 {
            let running = std::mem::take(&mut g.movements);
            g.tick_native_field_tasks();g.movements = g.tick_movement_sprite_pass(running);
            if (!native_movement_pending(&g)) { break; }
        }
        assert!((!native_movement_pending(&g)));
        assert_eq!(g.camera_event_tile(camera),(12,-1));
        let e = g.camera_events[camera].elevation.as_ref().unwrap();
        assert_eq!((e.current,e.previous,e.previous_coords),(3,3,(12,-1)));
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        restored.load_save(&saved);
        let c = &restored.camera_events[restored.camera_on_map("PalletTown").unwrap()];
        assert_eq!(c.elevation,g.camera_events[camera].elevation);
    }

    #[test]
    fn native_elevation_previous_coordinates_shift_for_all_connection_owners() {
        use firered_data::field_objects::FieldElevationSnapshot as E;
        let mut g = game_on("PalletTown", 12, 0);
        let npc = g.scene_object("1").unwrap();
        g.npcs[npc].px = (12 * MT) as f32;
        g.npcs[npc].py = (1 * MT) as f32;
        g.npcs[npc].home = (12, 1);
        g.npcs[npc].elevation = Some(E {current:4,previous:4,previous_coords:(11,1),fixed_priority:true,behaviors:None});
        g.spawn_camera_object();
        let camera = g.camera_event.unwrap();
        g.camera_events[camera].elevation = Some(E {current:4,previous:4,previous_coords:(11,0),fixed_priority:true,behaviors:None});
        g.player_elevation = Some(E {current:4,previous:4,previous_coords:(12,0),fixed_priority:true,behaviors:None});
        let npc_slot = g.object_slot_for(ObjectSlotOwner::Npc(npc)).unwrap();
        g.object_movement_coords[npc_slot] = Some(((12,1),(11,1)));
        g.actor.place(12, -1, Direction::Up);
        g.on_arrive(12, -1);
        assert_eq!(g.object_movement_coords[npc_slot],Some(((12,41),(11,41))));
        assert_eq!(g.map.name(), "Route1");
        assert_eq!(g.actor.tile(), (12, 39));
        assert_eq!(g.player_elevation.as_ref().unwrap().previous_coords, (12,39));
        assert_eq!(g.camera_events[camera].current, (12,40));
        assert_eq!(g.camera_events[camera].elevation.as_ref().unwrap().previous_coords, (11,40));
        assert!(g.npcs[npc].active);
        assert_eq!(g.npcs[npc].tile(), (12,41));
        assert_eq!(g.npcs[npc].elevation.as_ref().unwrap().previous_coords, (11,41));
        for e in [g.player_elevation.as_ref().unwrap(),g.camera_events[camera].elevation.as_ref().unwrap(),g.npcs[npc].elevation.as_ref().unwrap()] {
            assert_eq!((e.current,e.previous,e.fixed_priority),(4,4,true));
        }
    }

    #[test]
    fn native_player_elevation_movement_continue_and_cached_collision() {
        use firered_data::movement::{Dir, Instruction as I, Speed, JumpDistance};
        let mut g = game_on("PalletTown", 8, 10);
        let base = g.map.block_at(8, 10) & 0x3FF;
        for (x, elevation) in [(8, 0u16), (9, 4), (10, 15), (11, 3), (12, 3)] {
            g.map.set_block(x, 10, base | (elevation << 12));
        }
        g.teleport(8, 10);
        let e = g.player_elevation.as_ref().unwrap();
        assert_eq!((e.current, e.previous), (0, 0));
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.actor.tile(), (9, 10));
        let e = g.player_elevation.as_ref().unwrap();
        assert_eq!((e.current, e.previous, e.previous_coords), (4, 4, (9, 10)));
        step(&mut g, GbButton::Right, STEP);
        assert_eq!(g.actor.tile(), (10, 10));
        let e = g.player_elevation.as_ref().unwrap();
        assert_eq!((e.current, e.previous, e.previous_coords), (4, 4, (10, 10)));
        assert!(g.queue_script_movement(MovementTask::new(None, vec![I::Walk {dir:Dir::Right, speed:Speed::Normal}, I::StepEnd])));
        let running = std::mem::take(&mut g.movements);
        g.tick_native_field_tasks();g.movements = g.tick_movement_sprite_pass(running);
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        assert_eq!((saved.x, saved.y), (11, 10));
        let e = saved.auxiliary_objects.as_ref().unwrap().player_elevation.as_ref().unwrap();
        assert_eq!((e.current, e.previous, e.previous_coords), (4, 4, (10, 10)));
        let mut restored = game_on("Route1", 12, 6);
        restored.load_save(&saved);
        assert_eq!(restored.player_elevation, saved.auxiliary_objects.as_ref().unwrap().player_elevation);
        step(&mut restored, GbButton::Right, STEP);
        assert_eq!(restored.actor.tile(), (11, 10), "cached 4 rejects destination3 despite current map tile3");
        let mut faced = game_on("Route1", 12, 6);
        faced.load_save(&saved);
        assert!(faced.queue_script_movement(MovementTask::new(None, vec![I::Face(Dir::Up),I::StepEnd])));
        for _ in 0..8 {
            let running = std::mem::take(&mut faced.movements);
            faced.tick_native_field_tasks();faced.movements = faced.tick_movement_sprite_pass(running);
        }
        let e = faced.player_elevation.as_ref().unwrap();
        assert_eq!((e.current,e.previous,e.previous_coords),(4,4,(11,10)), "FaceDirection shifts coordinates but does not update elevation");
        let face_save = SaveState::from_json(&faced.to_save().to_json()).unwrap();
        faced.load_save(&face_save);
        faced.ensure_object_ground_spawn(ObjectSlotOwner::Player);
        let e = faced.player_elevation.as_ref().unwrap();
        assert_eq!((e.current,e.previous,e.previous_coords),(3,3,(11,10)), "Continue spawn now reads two non-15 coordinates");
        let mut legacy = saved.clone();
        legacy.auxiliary_objects.as_mut().unwrap().player_elevation = None;
        legacy.object_coordinates = None;
        restored.load_save(&legacy);
        let rebuilt = restored.player_elevation.as_ref().expect("legacy Continue initializes the player's ObjectEvent elevation");
        assert_eq!((rebuilt.current, rebuilt.previous, rebuilt.previous_coords), (3, 3, (11, 10)));
        step(&mut restored, GbButton::Right, STEP);
        assert_eq!(restored.actor.tile(), (12, 10), "legacy cache is initialized from the actual grid before movement");
        // Far jump Save uses its first native coordinate, not the final lerp.
        let mut g = game_on("PalletTown", 8, 10);
        for (x, elevation) in [(8, 0u16), (9, 4), (10, 15)] {
            g.map.set_block(x, 10, base | (elevation << 12));
        }
        g.teleport(8, 10);
        assert!(g.queue_script_movement(MovementTask::new(None, vec![I::Jump {dir:Dir::Right, distance:JumpDistance::Far, turn:None}, I::StepEnd])));
        let running = std::mem::take(&mut g.movements);
        g.tick_native_field_tasks();g.movements = g.tick_movement_sprite_pass(running);
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        assert_eq!((saved.x, saved.y), (9, 10));
        let e = saved.auxiliary_objects.as_ref().unwrap().player_elevation.as_ref().unwrap();
        assert_eq!((e.current, e.previous, e.previous_coords), (4, 4, (8, 10)));
        restored.load_save(&saved);
        assert_eq!(restored.actor.tile(), (9, 10));
        assert_eq!(restored.player_elevation, saved.auxiliary_objects.as_ref().unwrap().player_elevation);
    }

    #[test]
    fn native_camera_elevation_birth_walk_jump_and_continue() {
        use firered_data::movement::{Dir, Instruction as I, Speed, JumpDistance};
        let mut g = game_on("PalletTown", 8, 10);
        let base = g.map.block_at(8, 10) & 0x3FF;
        for (x, elevation) in [(8, 0u16), (9, 4), (10, 15), (11, 3)] {
            g.map.set_block(x, 10, base | (elevation << 12));
        }
        g.spawn_camera_object();
        let camera = g.camera_event.unwrap();
        let e = g.camera_events[camera].elevation.as_ref().unwrap();
        assert_eq!((e.current, e.previous), (3, 3), "SpawnCameraObject parameter elevation is 3");
        assert!(g.camera_events[camera].ground_spawn_pending);
        idle_frames(&mut g, 1);
        let e = g.camera_events[camera].elevation.as_ref().unwrap();
        assert_eq!((e.current, e.previous, e.previous_coords), (0, 3, (8, 10)));
        assert!(!g.camera_events[camera].ground_spawn_pending);
        assert!(g.queue_script_movement(MovementTask::camera(vec![I::Walk {dir: Dir::Right, speed: Speed::Normal}, I::StepEnd])));
        for _ in 0..40 {
            let running = std::mem::take(&mut g.movements);
            g.tick_native_field_tasks();g.movements = g.tick_movement_sprite_pass(running);
            if (!native_movement_pending(&g)) { break; }
        }
        assert!((!native_movement_pending(&g)));
        let e = g.camera_events[camera].elevation.as_ref().unwrap();
        assert_eq!((e.current, e.previous, e.previous_coords), (4, 4, (9, 10)));
        assert!(g.queue_script_movement(MovementTask::camera(vec![I::Jump {dir:Dir::Right, distance:JumpDistance::Far, turn:None}, I::StepEnd])));
        let running = std::mem::take(&mut g.movements);
        g.tick_native_field_tasks();g.movements = g.tick_movement_sprite_pass(running);
        assert_eq!(g.camera_event_tile(camera), (10, 10));
        let e = g.camera_events[camera].elevation.as_ref().unwrap();
        assert_eq!((e.current, e.previous, e.previous_coords), (4, 4, (9, 10)));
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let snapshot = saved.auxiliary_objects.as_ref().unwrap().camera.as_ref().unwrap();
        assert_eq!(snapshot.current, (10, 10));
        assert_eq!(snapshot.elevation, g.camera_events[camera].elevation);
        let mut restored = game_on("Route1", 12, 6);
        restored.load_save(&saved);
        let i = restored.camera_on_map("PalletTown").unwrap();
        assert_eq!(restored.camera_event_tile(i), (10, 10));
        assert_eq!(restored.camera_events[i].elevation, snapshot.elevation);
        let mut halfway = false;
        for _ in 0..40 {
            let running = std::mem::take(&mut g.movements);
            g.tick_native_field_tasks();g.movements = g.tick_movement_sprite_pass(running);
            let c = &g.camera_events[camera];
            let e = c.elevation.as_ref().unwrap();
            if e.previous_coords == (10, 10) {
                assert_eq!(c.current, (11, 10), "far-jump midpoint must shift only once");
                assert_eq!((e.current, e.previous), (4, 4));
                halfway = true;
            }
            if (!native_movement_pending(&g)) { break; }
        }
        assert!(halfway);
        assert!((!native_movement_pending(&g)));
        let e = g.camera_events[camera].elevation.as_ref().unwrap();
        assert_eq!((e.current, e.previous, e.previous_coords), (3, 3, (11, 10)));
        let mut legacy = saved.clone();
        legacy.auxiliary_objects.as_mut().unwrap().camera.as_mut().unwrap().elevation = None;
        restored.load_save(&legacy);
        let i = restored.camera_on_map("PalletTown").unwrap();
        assert!(restored.camera_events[i].elevation.is_none());
    }

    #[test]
    fn native_npc_jump_updates_elevation_at_begin_halfway_and_finish() {
        use firered_data::movement::{Dir, Instruction as I, JumpDistance};
        use firered_data::field_objects::FieldElevationSnapshot;
        let mut g = game_on("PalletTown", 8, 10);
        let npc = g.scene_object("LOCALID_PALLET_SIGN_LADY").unwrap();
        g.npcs[npc].px = (3 * MT) as f32;
        g.npcs[npc].py = (10 * MT) as f32;
        g.npcs[npc].elevation = Some(FieldElevationSnapshot::from_template(3, (3, 10)));
        let base = g.map.block_at(8, 10) & 0x3FF;
        for (x, elevation) in [(3, 3u16), (4, 0), (5, 4)] {
            g.map.set_block(x, 10, base | (elevation << 12));
        }
        assert!(g.queue_script_movement(MovementTask::new(Some(npc), vec![
            I::Jump { dir: Dir::Right, distance: JumpDistance::Far, turn: None }, I::StepEnd])));
        let running = std::mem::take(&mut g.movements);
        g.tick_native_field_tasks();g.movements = g.tick_movement_sprite_pass(running);
        let e = g.npcs[npc].elevation.as_ref().unwrap();
        assert_eq!((e.current, e.previous, e.previous_coords), (0, 3, (3, 10)));
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let id = g.npcs[npc].local_id_num;
        let object = saved.field_objects.as_ref().unwrap().iter().find(|n| n.local_id == id).unwrap();
        assert_eq!(object.current, (4, 10), "native far-jump current coordinate is the first tile, not the interpolation endpoint");
        let mut restored = game_on("Route1", 12, 6);
        restored.load_save(&saved);
        let n = restored.npcs.iter().find(|n| n.active && n.object_map == "PalletTown" && n.local_id_num == id).unwrap();
        assert_eq!(n.tile(), (4, 10));
        assert_eq!(n.elevation, object.elevation);
        let mut halfway = false;
        for _ in 0..40 {
            let running = std::mem::take(&mut g.movements);
            g.tick_native_field_tasks();g.movements = g.tick_movement_sprite_pass(running);
            let e = g.npcs[npc].elevation.as_ref().unwrap();
            if e.previous_coords == (4, 10) {
                assert_eq!((e.current, e.previous), (4, 4));
                halfway = true;
            }
            if (!native_movement_pending(&g)) { break; }
        }
        assert!(halfway, "the far jump's second ShiftObjectEventCoords triggers another ground pass");
        assert!((!native_movement_pending(&g)));
        assert_eq!(g.npcs[npc].tile(), (5, 10));
        let e = g.npcs[npc].elevation.as_ref().unwrap();
        assert_eq!((e.current, e.previous, e.previous_coords), (4, 4, (5, 10)));
    }

    #[test]
    fn native_npc_elevation_follows_script_steps_and_save_continue() {
        use firered_data::movement::{Dir, Instruction as I, Speed};
        use firered_data::field_objects::FieldElevationSnapshot;
        let mut g = game_on("PalletTown", 8, 10);
        let npc = g.scene_object("LOCALID_PALLET_SIGN_LADY").unwrap();
        let id = g.npcs[npc].local_id_num;
        g.npcs[npc].px = (3 * MT) as f32;
        g.npcs[npc].py = (10 * MT) as f32;
        g.npcs[npc].elevation = Some(FieldElevationSnapshot::from_template(3, (3, 10)));
        let base = g.map.block_at(8, 10) & 0x3FF;
        for (x, elevation) in [(3, 3u16), (4, 0), (5, 4), (6, 15), (7, 3), (8, 3)] {
            g.map.set_block(x, 10, base | (elevation << 12));
        }
        assert!(g.queue_script_movement(MovementTask::new(Some(npc), vec![I::Walk { dir: Dir::Right, speed: Speed::Normal }, I::StepEnd])));
        let running = std::mem::take(&mut g.movements);
        g.tick_native_field_tasks();g.movements = g.tick_movement_sprite_pass(running);
        assert!(!(!native_movement_pending(&g)));
        let e = g.npcs[npc].elevation.as_ref().unwrap();
        assert_eq!((e.current, e.previous, e.previous_coords), (0, 3, (3, 10)));
        // Save DURING sprite interpolation: the object is at the destination,
        // and Continue retains its cached nonzero elevation / previous coord.
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let object = saved.field_objects.as_ref().unwrap().iter().find(|n| n.local_id == id).unwrap();
        assert_eq!(object.current, (4, 10));
        assert_eq!(object.elevation, g.npcs[npc].elevation);
        let mut restored = game_on("Route1", 12, 6);
        restored.load_save(&saved);
        let npc = restored.npcs.iter().position(|n| n.active && n.object_map == "PalletTown" && n.local_id_num == id).unwrap();
        assert_eq!(restored.npcs[npc].elevation, object.elevation);
        for (destination, expected) in [(5, (4, 4)), (6, (4, 4))] {
            let mut walk = MovementTask::new(Some(npc), vec![I::Walk { dir: Dir::Right, speed: Speed::Normal }, I::StepEnd]);
            let mut finished = false;
            for _ in 0..40 { if !walk.tick(&mut restored) { finished = true; break; } }
            assert!(finished);
            assert_eq!(restored.npcs[npc].tile(), (destination, 10));
            let e = restored.npcs[npc].elevation.as_ref().unwrap();
            assert_eq!((e.current, e.previous), expected);
            assert_eq!(e.previous_coords, (destination, 10), "native ShiftStillObjectEventCoords precedes finish ground effects");
        }
        assert!(restored.queue_script_movement(MovementTask::new(Some(npc), vec![I::Walk { dir: Dir::Right, speed: Speed::Normal }, I::StepEnd])));
        let running = std::mem::take(&mut restored.movements);
        restored.tick_native_field_tasks();restored.movements = restored.tick_movement_sprite_pass(running);
        let saved = SaveState::from_json(&restored.to_save().to_json()).unwrap();
        // At begin step the source is still 15, so the saved cache remains 4.
        // At normal finish ShiftStill would instead make both coordinates 3.
        let mut running = std::mem::take(&mut restored.movements);
        for _ in 0..40 { running = restored.tick_movement_sprite_pass(running); }
        let finished = restored.npcs[npc].elevation.as_ref().unwrap();
        assert_eq!((finished.current, finished.previous, finished.previous_coords), (3, 3, (7, 10)));
        restored.load_save(&saved);
        let npc = restored.npcs.iter().position(|n| n.active && n.local_id_num == id && n.object_map == "PalletTown").unwrap();
        let e = restored.npcs[npc].elevation.as_ref().unwrap();
        assert_eq!((e.current, e.previous, e.previous_coords), (4, 4, (6, 10)),
            "Continue cannot discard the saved previous 15 tile and resample only current");
        // Ordinary AI must test the LIVE elevation (4) rather than current
        // map tile (3), after the 15 crossing inhibited the cached update.
        restored.actor.place(10, 10, Direction::Down);
        restored.npcs[npc].movement = NpcMovement::BackAndForth(Direction::Right);
        restored.npcs[npc].back_forth_leg = Some(Direction::Right);
        restored.npcs[npc].home = (7, 10);
        restored.npcs[npc].range = (2, 0);
        restored.npcs[npc].cooldown = 0;
        restored.tick_npcs();
        assert_eq!(restored.npcs[npc].tile(), (7, 10));
        assert_eq!(restored.npcs[npc].walking_to, None);
        // Legacy unknown cache stays unknown, instead of fabricating history.
        let mut legacy = saved.clone();
        for n in legacy.field_objects.as_mut().unwrap() { n.elevation = None; }
        restored.load_save(&legacy);
        assert!(restored.npcs.iter().filter(|n| n.active).all(|n| n.elevation.is_none()));
    }

    #[test]
    fn native_dynamic_graphics_keep_live_id_across_sprite_creation_and_continue() {
        fn recreate(g: &mut FireRedGame) {
            let (sprites, npcs, _) = {
                let state = g.spawn_state(g.actor.tile(), false);
                FireRedGame::spawn_npcs(g.map.name(), &g.events, &state, None)
            };
            g.sprites = sprites; g.npcs = npcs; g.reset_object_slots(true);
        }
        let mut g = game_on("PalletTown", 8, 9);
        let mut template = g.object_templates.slots()[0].bytes();
        template[1] = 240;
        g.object_templates.slots_mut()[0] = firered_data::object_templates::Template::from_bytes(template);
        g.vars.set("VAR_OBJ_GFX_ID_0", 0x100 + 241);
        g.vars.set("VAR_OBJ_GFX_ID_1", 23);
        recreate(&mut g);
        let npc = &g.npcs[g.scene_object("LOCALID_PALLET_SIGN_LADY").unwrap()];
        assert_eq!(npc.graphics_id, Some(241), "initial VarGet truncates once and persists the live ID");
        assert_eq!(npc.sprite_name, "woman_1", "sprite creation independently resolves live ID241 through VAR1");
        assert_eq!(g.object_templates.slots()[0].graphics_id(), 240);
        let mut saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let field = saved.field_objects.as_ref().unwrap().iter().find(|o| o.local_id == 1).unwrap();
        assert_eq!(field.graphics_id, Some(241));
        assert_eq!(field.sprite_name, "woman_1");
        let mut vars = firered_data::vars::VarStore::from_saved_pairs(&saved.vars);
        vars.set("VAR_OBJ_GFX_ID_0", 55);
        vars.set("VAR_OBJ_GFX_ID_1", 0x100 + 27);
        saved.vars = vars.saved_pairs();
        let mut restored = game_on("Route1", 12, 6);
        restored.load_save(&saved);
        let npc = &restored.npcs[restored.scene_object("LOCALID_PALLET_SIGN_LADY").unwrap()];
        assert_eq!(npc.graphics_id, Some(241));
        assert_eq!(npc.sprite_name, "fat_man", "Continue creates a sprite from saved ID, without reinitializing from VAR0");
        let mut legacy = saved.clone();
        for object in legacy.field_objects.as_mut().unwrap() { object.graphics_id = None; }
        restored.load_save(&legacy);
        let npc = &restored.npcs[restored.scene_object("LOCALID_PALLET_SIGN_LADY").unwrap()];
        assert_eq!(npc.graphics_id, None, "legacy sheet name cannot recover a native live ID");
        assert_eq!(npc.sprite_name, "woman_1");
        restored.load_save(&saved);
        recreate(&mut restored);
        let npc = &restored.npcs[restored.scene_object("LOCALID_PALLET_SIGN_LADY").unwrap()];
        assert_eq!(npc.graphics_id, Some(55));
        assert_eq!(npc.sprite_name, "scientist", "a genuinely new object reads VAR0 again");
        // Neither phase follows variable chains recursively: two independent
        // one-pass native operations must not become an arbitrary loop.
        g.vars.set("VAR_OBJ_GFX_ID_1", 242);
        g.vars.set("VAR_OBJ_GFX_ID_2", 23);
        recreate(&mut g);
        let npc = &g.npcs[g.scene_object("LOCALID_PALLET_SIGN_LADY").unwrap()];
        assert_eq!(npc.graphics_id, Some(241));
        assert_eq!(npc.sprite_name, "little_boy");
        let mut raw = g.object_templates.slots()[0].bytes();
        raw[4..6].copy_from_slice(&0i16.to_le_bytes());
        raw[6..8].copy_from_slice(&1i16.to_le_bytes());
        raw[20..22].copy_from_slice(&18u16.to_le_bytes());
        g.object_templates.slots_mut()[0] = firered_data::object_templates::Template::from_bytes(raw);
        g.vars.set("VAR_OBJ_GFX_ID_0", 95);
        let state = g.spawn_state((0, 1), true);
        let (_, npcs, parked) = FireRedGame::spawn_npcs(g.map.name(), &g.events, &state, None);
        assert!(parked.is_empty(), "raw VAR graphics are not tested as a cut-tree template before initialization");
        let npc = npcs.iter().find(|n| n.local_id_num == 1).unwrap();
        assert_eq!(npc.graphics_id, Some(95));
        assert!(npc.is_cut_tree && npc.active);
    }

    #[test]
    fn native_spawn_uses_full_template_graphics_flag_and_initial_ranges() {
        let mut g = game_on("ViridianCity", 18, 23);
        let live = g.npcs.iter().find(|n| n.object_map == "ViridianCity" && n.local_id_num == 6).unwrap();
        assert_eq!(g.object_templates.slots()[5].bytes()[10], 0x20);
        assert_eq!(live.range, (1, 2), "zero template x range is incremented only in the live object");
        let mut t = g.object_templates.slots()[5].bytes();
        t[1] = 23; // WOMAN_1
        t[10] = 0x64;
        t[20..22].copy_from_slice(&18u16.to_le_bytes()); // FLAG_TEMP_12
        g.object_templates.slots_mut()[5] = firered_data::object_templates::Template::from_bytes(t);
        let state = g.spawn_state(g.actor.tile(), false);
        let (_, npcs, _) = FireRedGame::spawn_npcs(g.map.name(), &g.events, &state, None);
        let live = npcs.iter().find(|n| n.local_id_num == 6).unwrap();
        assert_eq!(live.sprite_name, "woman_1");
        assert_eq!(live.range, (4, 6));
        assert!(live.active);
        assert_eq!(live.object_flag.as_deref(), Some("18"));
        g.flags.set("FLAG_TEMP_12");
        let state = g.spawn_state(g.actor.tile(), false);
        let (_, npcs, _) = FireRedGame::spawn_npcs(g.map.name(), &g.events, &state, None);
        assert!(!npcs.iter().find(|n| n.local_id_num == 6).unwrap().active);
        assert_eq!(g.object_templates.slots()[5].bytes()[10], 0x64, "spawn does not rewrite the template range");
    }

    #[test]
    fn native_clone_guard_runs_target_dialogue_from_actual_field_input() {
        let mut g = game_on("Route4", 108, 3);
        g.actor.set_facing(Direction::Right);
        let guard = g.npcs.iter().find(|n| n.object_map == "CeruleanCity" && n.local_id_num == 12).unwrap();
        assert!(guard.active);
        assert_eq!(guard.tile(), (109, 3));
        assert_eq!(guard.script, "CeruleanCity_EventScript_CeruleanCaveGuard");
        press(&mut g, GbButton::A);
        idle_frames(&mut g, 30);
        let text=field082_read_text(&mut g,"connected Cerulean guard actual text");
        assert!(text.contains("This is CERULEAN CAVE."),"{text}");
        let mut g = game_on("Route4", 108, 3);
        g.set_flag("FLAG_HIDE_CERULEAN_CAVE_GUARD");
        let state = g.spawn_state(g.actor.tile(), false);
        let (_, npcs, _) = FireRedGame::spawn_npcs(g.map.name(), &g.events, &state, None);
        assert!(!npcs.iter().find(|n| n.object_map == "CeruleanCity" && n.local_id_num == 12).unwrap().active,
            "the saved guard-hide flag also removes its Route4 clone");
    }

    #[test]
    fn native_clone_spawn_uses_target_script_identity_ranges_and_flag() {
        let mut g = game_on("Route21_North", 13, 0);
        let fat_man = g.npcs.iter().find(|n| n.object_map == "PalletTown" && n.local_id_num == 2).unwrap();
        assert_eq!(fat_man.script, "PalletTown_EventScript_FatMan");
        assert_eq!(fat_man.local_id.as_deref(), Some("LOCALID_PALLET_FAT_MAN"));
        assert_eq!(fat_man.sprite_name, "fat_man");
        assert_eq!(fat_man.home, (13, -3));
        assert_eq!(fat_man.range, (6, 2));
        assert_eq!(fat_man.movement_type, "MOVEMENT_TYPE_WANDER_AROUND");
        assert!(fat_man.text.as_ref().unwrap().contains("Technology is incredible"));
        // A real connection keeps the target object identity; the new header
        // cannot create a second Pallet localId 2 alongside the clone.
        g.actor.place(13, -1, Direction::Up);
        g.on_arrive(13, -1);
        assert_eq!(g.map.name(), "PalletTown");
        assert_eq!(g.npcs.iter().filter(|n| n.active && n.object_map == "PalletTown" && n.local_id_num == 2).count(), 1);

        let mut g = game_on("CeladonCity", 20, 20);
        g.object_templates.set_movement_type(13, 10);
        let spawn = |g: &FireRedGame, entry| {
            let state = g.spawn_state(entry, false);
            FireRedGame::spawn_npcs(g.map.name(), &g.events, &state, None).1.into_iter()
                .find(|n| n.object_map == "Route16" && n.local_id_num == 7).unwrap()
        };
        let tree = spawn(&g, (20, 20));
        assert_eq!(tree.home, (-7, 21));
        assert_eq!(tree.sprite_name, "cut_tree");
        assert_eq!(tree.range, (1, 1));
        assert_eq!(tree.movement_type, "MOVEMENT_TYPE_FACE_DOWN");
        assert_eq!(tree.object_flag.as_deref(), Some("FLAG_TEMP_12"));
        assert!(tree.active);
        g.flags.set("FLAG_TEMP_12");
        assert!(!spawn(&g, (20, 20)).active, "target flag hides the clone");
        g.flags.clear("FLAG_TEMP_12");
        assert!(!spawn(&g, (-7, 21)).active, "native obstacle clones within player view are suppressed");
    }

    #[test]
    fn native_template_script_writes_leave_live_movement_and_scan_all_slots() {
        let mut g = game_on("CeladonCity", 20, 20);
        g.enter_map("PalletTown", 10, 10);
        let lady = g.scene_object("LOCALID_PALLET_SIGN_LADY").unwrap();
        let original_type = g.npcs[lady].movement_type.clone();
        let original_facing = g.npcs[lady].facing;
        g.run_stmt_stub("setobjectmovementtype", vec!["LOCALID_PALLET_SIGN_LADY", "MOVEMENT_TYPE_FACE_LEFT"]);
        assert_eq!(g.npcs[lady].movement_type, original_type);
        assert_eq!(g.npcs[lady].facing, original_facing);
        assert_eq!(g.object_templates.slots()[0].bytes()[9], 9);
        let tail = g.object_templates.slots().iter().position(|t| t.local_id() == 10).unwrap();
        assert!(tail >= g.events.objects.len());
        g.vars.set("VAR_0x8009", 266);
        g.run_stmt_stub("setobjectxyperm", vec!["VAR_0x8009", "-10", "1"]);
        assert_eq!(g.object_templates.slots()[tail].position(), (-10, 1));
        let zero = g.object_templates.slots().iter().position(|t| t.local_id() == 0).unwrap();
        let next = g.object_templates.slots()[zero+1];
        g.run_stmt_stub("setobjectxyperm", vec!["0", "-3", "12"]);
        g.run_stmt_stub("setobjectmovementtype", vec!["0", "MOVEMENT_TYPE_FACE_RIGHT"]);
        assert_eq!(g.object_templates.slots()[zero].position(), (-3, 12));
        assert_eq!(g.object_templates.slots()[zero].bytes()[9], 10);
        assert_eq!(g.object_templates.slots()[zero+1], next);
    }

    #[test]
    fn native_object_template_bank_tracks_field_writes_save_and_map_entry() {
        let mut g = game_on("CeladonCity", 20, 20);
        let celadon = g.object_templates.clone();
        assert!(celadon.slots().iter().any(|t| t.kind() == 255));
        g.enter_map("PalletTown", 10, 10);
        assert_eq!(&g.object_templates.slots()[3..], &celadon.slots()[3..],
            "native loader retains slots beyond the new header count");
        let lady = g.scene_object("LOCALID_PALLET_SIGN_LADY").unwrap();
        let live_home = g.npcs[lady].home;
        g.record_template_write("LOCALID_PALLET_SIGN_LADY", ObjectTemplateWrite::Position(-5, 9));
        g.record_template_write("LOCALID_PALLET_SIGN_LADY",
            ObjectTemplateWrite::Movement("MOVEMENT_TYPE_FACE_RIGHT".into()));
        assert_eq!(g.npcs[lady].home, live_home, "template writes do not move the live object");
        assert_eq!(g.object_templates.slots()[0].position(), (-5, 9));
        let scene_templates = g.object_templates.quest_log_templates();
        assert_eq!(scene_templates[0].position(), (-5, 9));
        assert_eq!(scene_templates[0].elevation(), 3);
        assert_eq!(scene_templates[0].movement_type(), 10);
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut restored = game_on("Route1", 12, 6);
        restored.load_save(&saved);
        let before = saved.object_templates.as_ref().unwrap().bytes();
        let after = restored.object_templates.bytes();
        for slot in 0..64 {
            let offset = slot * 24;
            assert_eq!(&after[offset..offset+16], &before[offset..offset+16]);
            assert_eq!(&after[offset+20..offset+24], &before[offset+20..offset+24]);
        }
        let mut expected = saved.object_templates.as_ref().unwrap().clone();
        expected.refresh_header_scripts("PalletTown");
        assert_eq!(restored.object_templates, expected);
        assert_eq!(restored.object_templates.quest_log_templates(), scene_templates);
        let mut raw_only = saved.clone();
        raw_only.object_template_writes.clear();
        raw_only.field_objects = None;
        restored.load_save(&raw_only);
        let live = &restored.npcs[restored.scene_object("LOCALID_PALLET_SIGN_LADY").unwrap()];
        assert_eq!(live.home, (-5, 9), "respawn reads the full saved native template");
        assert_eq!(live.movement_type, "MOVEMENT_TYPE_FACE_RIGHT");
        let mut legacy = saved.clone();
        legacy.object_templates = None;
        restored.load_save(&legacy);
        assert_eq!(restored.object_templates.slots()[0].position(), (-5, 9));
        assert_eq!(restored.object_templates.slots()[0].bytes()[9], 10);
        restored.enter_map("PalletTown", 10, 10);
        assert_eq!(restored.object_templates.slots()[0].position(), (5, 15), "real OnTransition rewrites the freshly loaded template");
        assert_eq!(restored.object_templates.slots()[0].bytes()[9], 7);
        let mut malformed: serde_json::Value = serde_json::from_str(&saved.to_json()).unwrap();
        malformed["object_templates"] = serde_json::json!([0]);
        assert!(SaveState::from_json(&malformed.to_string()).is_err());
    }

    #[test]
    fn warp_identity_tracks_door_entry_walking_continue_and_coordinate_connections() {
        let mut g=game_on("PalletTown",6,8);
        assert_eq!(g.location_warp_id,-1);
        step(&mut g,GbButton::Up,STEP);
        assert_eq!(g.map.name(),"PalletTown_PlayersHouse_1F");
        assert_eq!(g.location_warp_id,1,"actual door destination is warp index 1");
        g.teleport(5,8); // Another warp tile: walking/placement changes no location identity.
        assert_eq!(g.location_warp_id,1);
        let saved=SaveState::from_json(&g.to_save().to_json()).unwrap();
        assert_eq!(saved.location_warp_id,Some(1));
        let mut restored=game_on("Route1",12,6);restored.load_save(&saved);
        assert_eq!(restored.location_warp_id,1);assert_eq!(restored.actor.tile(),(5,8),"Continue uses saved position, not entrance warp coordinates");
        let mut old=saved.clone();old.location_warp_id=None;restored.load_save(&old);
        assert_eq!(restored.location_warp_id,-1,"legacy identity is not guessed from a warp tile");
        restored.enter_map("Route1",12,0);restored.location_warp_id=7;
        step(&mut restored,GbButton::Up,STEP);
        assert_eq!(restored.map.name(),"ViridianCity");assert_eq!(restored.location_warp_id,-1,"map connection uses coordinate destination");
    }

    #[test]
    fn warp_identity_script_formats_and_dynamic_destination_survive_save() {
        let mut g=game_on("PalletTown",10,10);
        g.run_stmt_stub("warp",vec!["MAP_PALLET_TOWN_PLAYERS_HOUSE_1F","1"]);
        assert_eq!((g.actor.tile(),g.location_warp_id),((4,8),1));
        g.run_stmt_stub("warp",vec!["MAP_PALLET_TOWN_PLAYERS_HOUSE_1F","0","4","7"]);
        assert_eq!((g.actor.tile(),g.location_warp_id),((5,8),0),"valid index takes precedence over supplied coords");
        g.run_stmt_stub("warp",vec!["MAP_PALLET_TOWN_PLAYERS_HOUSE_1F","4","7"]);
        assert_eq!((g.actor.tile(),g.location_warp_id),((4,7),-1));
        g.run_stmt_stub("warpsilent",vec!["MAP_PALLET_TOWN_PLAYERS_HOUSE_1F"]);
        assert_eq!(g.actor.tile(),(g.map.map_width() as i32/2,g.map.map_height() as i32/2));
        assert_eq!(g.location_warp_id,-1);
        g.enter_map("CeladonCity_DepartmentStore_2F",6,2);
        let source=g.events.warp_at(6,1).unwrap().clone();g.do_warp(&source);
        assert_eq!(g.map.name(),"CeladonCity_DepartmentStore_Elevator");
        assert_eq!(g.location_warp_id,0);assert_eq!(g.dynamic_warp_origin_id,Some(0));
        g.run_stmt_stub("setdynamicwarp",vec!["MAP_CELADON_CITY_DEPARTMENT_STORE_4F","0","9","9"]);
        assert_eq!(g.dynamic_warp_dest,Some(("CeladonCity_DepartmentStore_4F".into(),6,1)));
        assert_eq!(g.dynamic_warp_dest_id,Some(0));
        let saved=SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut restored=game_on("Route1",12,6);restored.load_save(&saved);
        assert_eq!(restored.dynamic_warp_origin_id,Some(0));
        assert_eq!(restored.dynamic_warp_dest_id,Some(0));
        let exit=restored.events.warps[0].clone();restored.do_warp(&exit);
        assert_eq!(restored.map.name(),"CeladonCity_DepartmentStore_4F");
        assert_eq!((restored.actor.tile(),restored.location_warp_id),((6,1),0));
        assert_eq!(restored.dynamic_warp_dest,saved.dynamic_warp_dest,"native dynamic data is copied, not consumed");
        let source=restored.events.warp_at(6,1).unwrap().clone();restored.do_warp(&source);
        assert_eq!(restored.dynamic_warp_dest,Some(("CeladonCity_DepartmentStore_4F".into(),6,1)),
            "SetupWarp replaces the previous choice with the source floor, not an empty dynamicWarp");
        assert_eq!(restored.dynamic_warp_dest_id,Some(0));
        let exit=restored.events.warps[0].clone();restored.do_warp(&exit);
        assert_eq!(restored.map.name(),"CeladonCity_DepartmentStore_4F");
        assert_eq!(restored.location_warp_id,0);
        assert_eq!(restored.actor.tile(),(6,1),"dynamic origin ID has precedence over the old player's approach coordinates");
    }

    fn original_copyable_value(wrapper: u8) -> u8 {
        let row=include_str!("../../../../../docs/regression-player-copyable-rom/trace.csv").lines().skip(1)
            .map(|l|l.split(',').map(|v|v.parse::<u8>().unwrap()).collect::<Vec<_>>())
            .find(|r|r[0]==wrapper && r[1]==1 && r[2]==0).unwrap();
        assert_eq!(row[3],row[8]);row[3]
    }

    #[test]
    fn native_coordinates_face_shifts_still_without_sampling_ground_for_three_owners() {
        use firered_data::movement::{Dir,Instruction as I};
        for kind in 0..3 {
            let mut g=game_on("PalletTown",8,9);
            let npc=g.npcs.iter().position(|n|n.active).unwrap();
            g.spawn_camera_object();let camera=g.camera_event.unwrap();
            let owner=match kind {0=>ObjectSlotOwner::Player,1=>ObjectSlotOwner::Npc(npc),_=>ObjectSlotOwner::Camera(camera)};
            let slot=g.object_slot_for(owner).unwrap();
            g.ensure_object_ground_spawn(owner);
            g.object_coordinates[slot].previous=(-300,321);
            let initial=g.object_coordinates[slot].initial;
            let current=g.object_coordinates[slot].current;
            let ground=g.object_ground[slot];
            let seq=vec![I::Face(Dir::Right),I::StepEnd];
            let task=match owner {ObjectSlotOwner::Player=>MovementTask::new(None,seq),ObjectSlotOwner::Npc(i)=>MovementTask::new(Some(i),seq),_=>MovementTask::camera(seq)};
            assert!(g.queue_script_movement(task));
            let tasks=std::mem::take(&mut g.movements);g.tick_native_field_tasks();g.movements=g.tick_movement_sprite_pass(tasks);
            assert_eq!(g.object_coordinates[slot].previous,current);
            assert_eq!(g.object_coordinates[slot].current,current);
            assert_eq!(g.object_coordinates[slot].initial,initial);
            assert_eq!(g.object_ground[slot],ground,"FaceDirection shifts still without a ground pass");
        }
    }

    #[test]
    fn native_coordinates_three_owners_walk_jump_midpoint_and_still() {
        use firered_data::object_coordinates::ObjectCoordinates as C;
        use firered_data::movement::{Dir,Instruction as I,Speed,JumpDistance};
        for kind in 0..3 {
            let mut g=game_on("PalletTown",8,9);let npc=g.npcs.iter().position(|n|n.active).unwrap();g.spawn_camera_object();let camera=g.camera_event.unwrap();
            let owner=match kind {0=>ObjectSlotOwner::Player,1=>ObjectSlotOwner::Npc(npc),_=>ObjectSlotOwner::Camera(camera)};
            let slot=g.object_slot_for(owner).unwrap();let initial=g.object_coordinates[slot].initial;
            let origin=C::port(g.object_coordinates[slot].current);
            let task=|walk|match owner {ObjectSlotOwner::Player=>MovementTask::new(None,walk),ObjectSlotOwner::Npc(i)=>MovementTask::new(Some(i),walk),_=>MovementTask::camera(walk)};
            assert!(g.queue_script_movement(task(vec![I::Walk {dir:Dir::Right,speed:Speed::Normal},I::StepEnd])));
            let running=std::mem::take(&mut g.movements);g.tick_native_field_tasks();g.movements=g.tick_movement_sprite_pass(running);
            assert_eq!(C::port(g.object_coordinates[slot].current),(origin.0+1,origin.1));assert_eq!(C::port(g.object_coordinates[slot].previous),origin);
            let save=SaveState::from_json(&g.to_save().to_json()).unwrap();assert_eq!(save.object_coordinates,Some(g.object_coordinates));
            let mut continued=game_on("Route1",12,6);continued.load_save(&save);assert_eq!(continued.object_coordinates,g.object_coordinates,"Continue preserves previous before Spawn");
            for _ in 0..40 {let running=std::mem::take(&mut g.movements);g.tick_native_field_tasks();g.movements=g.tick_movement_sprite_pass(running);if (!native_movement_pending(&g)){break;}}
            assert!((!native_movement_pending(&g)));assert_eq!(g.object_coordinates[slot].current,g.object_coordinates[slot].previous);assert_eq!(g.object_coordinates[slot].initial,initial);
            let from=C::port(g.object_coordinates[slot].current);
            assert!(g.queue_script_movement(task(vec![I::Jump {dir:Dir::Right,distance:JumpDistance::Far,turn:None},I::StepEnd])));
            let running=std::mem::take(&mut g.movements);g.tick_native_field_tasks();g.movements=g.tick_movement_sprite_pass(running);
            assert_eq!(C::port(g.object_coordinates[slot].current),(from.0+1,from.1));assert_eq!(C::port(g.object_coordinates[slot].previous),from);
            let mut midpoint=false;
            for _ in 0..45 {let running=std::mem::take(&mut g.movements);g.tick_native_field_tasks();g.movements=g.tick_movement_sprite_pass(running);
                let c=g.object_coordinates[slot];midpoint|=C::port(c.current)==(from.0+2,from.1)&&C::port(c.previous)==(from.0+1,from.1);
                if (!native_movement_pending(&g)){break;}}
            assert!(midpoint);let c=g.object_coordinates[slot];assert_eq!(C::port(c.current),(from.0+2,from.1));assert_eq!(c.current,c.previous);assert_eq!(c.initial,initial);
        }
    }

    #[test]
    fn native_coordinates_deoxys_effect_preserves_home_and_continue_uses_target() {
        use firered_data::object_coordinates::ObjectCoordinates as C;
        let mut g=game_on("BirthIsland_Exterior",15,15);idle_frames(&mut g,1);
        let npc=g.npcs.iter().position(|n|n.active&&n.script=="BirthIsland_Exterior_EventScript_Triangle").unwrap();
        let slot=g.object_slot_for(ObjectSlotOwner::Npc(npc)).unwrap();let before=g.object_coordinates[slot];let home=g.npcs[npc].home;
        g.deoxys_triangle_interaction();let target=firered_data::deoxys::COORDS[1];
        assert_eq!(C::port(g.object_coordinates[slot].current),target);assert_eq!(g.object_coordinates[slot].previous,before.current);assert_eq!(g.object_coordinates[slot].initial,before.initial);assert_eq!(g.npcs[npc].home,home,"only saved template is changed by the effect");
        g.tick_deoxys_rock();assert_ne!(g.npcs[npc].tile(),target,"pixels interpolate while native currentCoords is already target");
        let saved=g.to_save();let mut restored=game_on("PalletTown",8,9);restored.load_save(&saved);
        let owner=restored.object_slots[slot].unwrap();let ObjectSlotOwner::Npc(i)=owner else {panic!("saved rock slot");};
        assert_eq!(restored.npcs[i].tile(),target,"Continue recreates at native target, not fractional compatibility position");assert_eq!(restored.npcs[i].home,home);
        for _ in 0..6 {g.tick_deoxys_rock();}
        assert_eq!(g.object_coordinates[slot].current,g.object_coordinates[slot].previous);assert_eq!(g.object_coordinates[slot].initial,before.initial);assert!(g.object_ground[slot].on_stop);
        idle_frames(&mut g,1);assert!(!g.object_ground[slot].on_stop);
    }

    #[test]
    fn native_coordinates_continue_previous_cell_drives_actual_ground_callback() {
        use firered_data::object_coordinates::ObjectCoordinates as C;
        let mut g=game_on("PalletTown",8,9);let slot=g.object_slot_for(ObjectSlotOwner::Player).unwrap();
        let grass=(0..1024).find(|&id|g.map.metatile(id).is_some_and(|m|m.behavior==2)).unwrap();
        let bare=(0..1024).find(|&id|g.map.metatile(id).is_some_and(|m|m.behavior==0)).unwrap();
        g.map.set_block(8,9,bare|(4<<12));g.map.set_block(8,10,grass|(15<<12));
        g.object_coordinates[slot].set_port_pair((8,9),(8,10));
        g.player_elevation.as_mut().unwrap().previous_coords=(8,9); // deliberately stale compatibility snapshot
        let saved=g.to_save();let mut altered=saved.clone();
        altered.object_coordinates.as_mut().unwrap()[slot].current=C::from_port((9,9),(9,9),(9,9)).current;
        let mut moved=game_on("Route1",12,6);moved.load_save(&altered);
        assert_eq!(moved.actor.tile(),(9,9),"native currentCoords owns recreated Sprite position over compatibility x/y");
        let mut restored=game_on("Route1",12,6);restored.load_save(&saved);
        // SaveMapView may omit the row outside its viewport; use the same actual grid fixture.
        restored.map.set_block(8,9,bare|(4<<12));restored.map.set_block(8,10,grass|(15<<12));
        assert_eq!(C::port(restored.object_coordinates[slot].previous),(8,10));
        assert_eq!((restored.player_elevation.as_ref().unwrap().current,restored.player_elevation.as_ref().unwrap().previous),(3,3),"Sprite recreation must not refresh the saved elevation cache");
        restored.ensure_object_ground_spawn(ObjectSlotOwner::Player);
        assert_eq!((restored.object_ground[slot].current_behavior,restored.object_ground[slot].previous_behavior),(0,2));
        let e=restored.player_elevation.as_ref().unwrap();assert_eq!(e.previous_coords,(8,10));assert_eq!((e.current,e.previous),(3,3),"native previous-grid elevation15 inhibits both cached writes");
        assert_eq!(C::port(restored.object_coordinates[slot].previous),(8,10),"ground sampling does not invent ShiftStill");
    }

    #[test]
    fn native_coordinates_retired_save_reposition_reuse_and_connection() {
        use firered_data::object_coordinates::ObjectCoordinates as C;
        let mut g=game_on("PalletTown",12,0);let npc=g.npcs.iter().position(|n|n.active).unwrap();let slot=g.object_slot_for(ObjectSlotOwner::Npc(npc)).unwrap();g.deactivate_object(npc);
        let retired=C {initial:(-32768,32767),current:(-8,-7),previous:(-123,456)};g.object_coordinates[slot]=retired;
        let saved=SaveState::from_json(&g.to_save().to_json()).unwrap();let mut restored=game_on("Route1",12,6);restored.load_save(&saved);assert_eq!(restored.object_coordinates,g.object_coordinates);
        idle_frames(&mut restored,1);assert_eq!(restored.object_coordinates[slot],retired);let before=restored.object_coordinates;let _=restored.debug_object_coordinates();assert_eq!(restored.object_coordinates,before);
        let home=g.object_coordinates[0].initial;g.reposition_object_coordinates(ObjectSlotOwner::Player,(10,11));assert_eq!(g.object_coordinates[0].initial,home);assert_eq!(C::port(g.object_coordinates[0].current),(10,11));assert_eq!(g.object_coordinates[0].previous,g.object_coordinates[0].current);
        // A real connection step translates all active triples while retaining retired slots.
        g.teleport(12,0);let player_initial=g.object_coordinates[0].initial;g.actor.set_facing(Direction::Up);g.face_player_animation();step(&mut g,GbButton::Up,STEP);
        assert_eq!(g.map.name(),"Route1");let c=g.object_coordinates[0];assert_eq!(C::port(c.current),g.actor.tile());assert_eq!(c.current,c.previous);assert_eq!(c.initial.0,player_initial.0);assert_eq!(c.initial.1,player_initial.1.wrapping_add(g.map.map_height() as i16));assert_eq!(g.object_coordinates[slot],retired);
        let mut legacy=saved.clone();legacy.object_coordinates=None;restored.load_save(&legacy);assert_ne!(restored.object_coordinates[0],C::default());assert_eq!(restored.object_coordinates[slot],C::default());
        let mut replacement=g.npcs[npc].clone();replacement.active=true;replacement.local_id_num=99;let new=g.spawn_runtime_npc(replacement).unwrap();let reused=g.object_slot_for(ObjectSlotOwner::Npc(new)).unwrap();assert_ne!(g.object_coordinates[reused],retired);
    }

    #[test]
    fn native_animation_control_three_owners_run_before_and_after_held_movement() {
        use firered_data::object_animation_control::AnimationControl as C;
        use firered_data::movement::{Dir,Instruction as I,Speed};
        for kind in 0..3 {
            let mut g=game_on("PalletTown",8,9);let npc=g.npcs.iter().position(|n|n.active).unwrap();
            g.spawn_camera_object();let camera=g.camera_event.unwrap();
            let owner=match kind {0=>ObjectSlotOwner::Player,1=>ObjectSlotOwner::Npc(npc),_=>ObjectSlotOwner::Camera(camera)};
            let slot=g.object_slot_for(owner).unwrap();g.object_animation_control[slot]=C {disable:true,enable:true};
            g.set_object_sprite_anim_paused(owner,true);
            let walk=vec![I::Walk {dir:Dir::Right,speed:Speed::Normal},I::StepEnd];
            let task=match owner {ObjectSlotOwner::Player=>MovementTask::new(None,walk),ObjectSlotOwner::Npc(i)=>MovementTask::new(Some(i),walk),_=>MovementTask::camera(walk)};
            assert!(g.queue_script_movement(task));g.object_animation_callback_started=[false;16];
            let tasks=std::mem::take(&mut g.movements);g.tick_native_field_tasks();g.movements=g.tick_movement_sprite_pass(tasks);
            assert_eq!(g.object_animation_control[slot],C::default(),"enable consumed before movement owner {kind}");
            assert!(!g.object_animation_pause(owner).anim);
            g.object_animation_control[slot].disable=true;g.object_animation_callback_started=[false;16];
            let before=g.object_pixel_position(owner);
            let tasks=std::mem::take(&mut g.movements);g.tick_native_field_tasks();g.movements=g.tick_movement_sprite_pass(tasks);
            assert_ne!(g.object_pixel_position(owner),before,"animation pause does not stop movement");
            assert!(g.object_animation_pause(owner).anim,"disable overrides movement unpause before animation owner {kind}");
            g.set_object_inanimate(owner,true);
            assert!(g.object_animation_control[slot].disable,"inanimate is independent");
            g.object_animation_control[slot].disable=false;
            g.finish_object_animation_callback(owner);assert!(g.object_animation_pause(owner).anim,"false disable is not unpause");
        }
    }

    #[test]
    fn native_animation_control_save_continue_retired_reuse_and_map_reset() {
        use firered_data::object_animation_control::AnimationControl as C;
        let mut g=game_on("PalletTown",8,9);let npc=g.npcs.iter().position(|n|n.active).unwrap();
        let retired=g.object_slot_for(ObjectSlotOwner::Npc(npc)).unwrap();g.deactivate_object(npc);
        let bank=std::array::from_fn(|i|C {disable:i&1!=0,enable:i&2!=0});g.object_animation_control=bank;
        let save=SaveState::from_json(&g.to_save().to_json()).unwrap();assert_eq!(save.object_animation_control,Some(bank));
        let mut restored=game_on("Route1",12,6);restored.load_save(&save);
        assert_eq!(restored.object_animation_control,bank,"Sprite recreation preserves flags before callback");
        let before=restored.object_animation_control;assert_eq!(restored.debug_object_animation_control()["objects"].as_array().unwrap().len(),16);assert_eq!(restored.object_animation_control,before);
        idle_frames(&mut restored,1);
        for slot in 0..16 {
            if !restored.object_slot_active(restored.object_slots[slot]) {assert_eq!(restored.object_animation_control[slot],bank[slot]);}
            else if bank[slot].enable {assert_eq!(restored.object_animation_control[slot],C::default());}
        }
        let mut legacy=save.clone();legacy.object_animation_control=None;restored.load_save(&legacy);assert_eq!(restored.object_animation_control,[C::default();16]);
        let mut replacement=g.npcs[npc].clone();replacement.active=true;replacement.local_id_num=99;
        let new=g.spawn_runtime_npc(replacement).unwrap();assert_eq!(g.object_slot_for(ObjectSlotOwner::Npc(new)),Some(retired));assert_eq!(g.object_animation_control[retired],C::default());
        g.debug_warp_to("Route1",12,6).unwrap();assert_eq!(g.object_animation_control,[C::default();16]);
    }

    #[test]
    fn native_animation_control_ice_slide_sets_disable_and_blocked_release_enables() {
        let mut g=game_on("FourIsland_IcefallCave_B1F",15,2);
        let slot=g.object_slot_for(ObjectSlotOwner::Player).unwrap();step(&mut g,GbButton::Right,STEP);
        idle_frames(&mut g,1);assert!(g.object_animation_control[slot].disable);assert!(g.player_forced_movement_active);
        idle_frames(&mut g,3);assert!(g.player_animation.paused);assert_eq!(g.actor.px(),262.0);
        for _ in 0..30 {idle_frames(&mut g,1);if g.current_push.is_none(){break;}}
        assert_eq!(g.actor.tile(),(18,2));assert!(g.current_push.is_none());assert!(!g.player_forced_movement_active);
        idle_frames(&mut g,1);assert!(!g.object_animation_control[slot].disable && !g.object_animation_control[slot].enable);
        step(&mut g,GbButton::Left,STEP);assert_eq!(g.actor.tile(),(17,2));
    }

    #[test]
    fn native_ground_cache_is_stable_while_idle_and_updates_on_real_script_walk() {
        use firered_data::movement::{Dir,Instruction as I,Speed};
        let mut g=game_on("PalletTown",8,9);let slot=g.object_slot_for(ObjectSlotOwner::Player).unwrap();
        let grass=(0..0x400).find(|&id|g.map.metatile(id).is_some_and(|m|m.behavior==2)).unwrap();
        let bare=(0..0x400).find(|&id|g.map.metatile(id).is_some_and(|m|m.behavior==0)).unwrap();
        g.map.set_block(8,9,grass|(3<<12));g.map.set_block(9,9,bare|(3<<12));
        g.object_ground[slot]=firered_data::object_ground::GroundState {current_behavior:0x99,previous_behavior:0x77,..Default::default()};
        g.object_ground_spawn_pending[slot]=false;idle_frames(&mut g,1);
        assert_eq!((g.object_ground[slot].current_behavior,g.object_ground[slot].previous_behavior),(0x99,0x77));
        assert!(g.queue_script_movement(MovementTask::new(None,vec![I::Walk {dir:Dir::Right,speed:Speed::Normal},I::StepEnd])));
        let tasks=std::mem::take(&mut g.movements);g.tick_native_field_tasks();g.movements=g.tick_movement_sprite_pass(tasks);
        assert_eq!((g.object_ground[slot].current_behavior,g.object_ground[slot].previous_behavior),(0,2));
        assert!(!g.object_ground[slot].on_move);
        for _ in 0..24 {let tasks=std::mem::take(&mut g.movements);g.tick_native_field_tasks();g.movements=g.tick_movement_sprite_pass(tasks);}
        assert_eq!(g.actor.tile(),(9,9));
        assert_eq!((g.object_ground[slot].current_behavior,g.object_ground[slot].previous_behavior),(0,0));
        assert!(!g.object_ground[slot].on_stop);
    }

    #[test]
    fn native_ground_far_jump_samples_both_shifts_and_finish_without_changing_grass_birth() {
        use firered_data::movement::{Dir,Instruction as I,JumpDistance};
        let mut g=game_on("PalletTown",8,9);let npc=g.npcs.iter().position(|n|n.active).unwrap();
        g.npcs[npc].px=3.0*MT as f32;g.npcs[npc].py=10.0*MT as f32;
        let slot=g.object_slot_for(ObjectSlotOwner::Npc(npc)).unwrap();
        let grass=(0..0x400).find(|&id|g.map.metatile(id).is_some_and(|m|m.behavior==2)).unwrap();
        let bare=(0..0x400).find(|&id|g.map.metatile(id).is_some_and(|m|m.behavior==0)).unwrap();
        for (x,block) in [(3,grass),(4,bare),(5,grass)] {g.map.set_block(x,10,block|(3<<12));}
        g.clear_grass_rustles();
        assert!(g.queue_script_movement(MovementTask::new(Some(npc),vec![I::Jump {dir:Dir::Right,distance:JumpDistance::Far,turn:None},I::StepEnd])));
        let tasks=std::mem::take(&mut g.movements);g.tick_native_field_tasks();g.movements=g.tick_movement_sprite_pass(tasks);
        assert_eq!((g.object_ground[slot].current_behavior,g.object_ground[slot].previous_behavior),(0,2));
        assert!(!g.object_ground[slot].disable_cover);assert!(g.grass_rustles.is_empty(),"jump covering filter suppresses ordinary begin grass");
        let mut halfway=false;let mut landed=false;
        for _ in 0..40 {
            let tasks=std::mem::take(&mut g.movements);g.tick_native_field_tasks();g.movements=g.tick_movement_sprite_pass(tasks);
            let ground=g.object_ground[slot];
            halfway|=(ground.current_behavior,ground.previous_behavior)==(2,0);
            if !g.dust.is_empty() {
                assert_eq!((ground.current_behavior,ground.previous_behavior),(2,2));
                assert!(!ground.on_stop && !ground.landing_jump);
                assert_eq!(g.dust[0].impact,firered_data::jump_landing::JumpImpact::TallGrass);landed=true;break;
            }
        }
        assert!(halfway && landed);
    }

    #[test]
    fn native_ground_save_continue_retains_slots_and_applies_only_native_sprite_reset() {
        use firered_data::object_ground::GroundState as G;
        let mut g=game_on("PalletTown",8,9);let npc=g.npcs.iter().position(|n|n.active).unwrap();
        let retired=g.object_slot_for(ObjectSlotOwner::Npc(npc)).unwrap();g.deactivate_object(npc);
        let states=std::array::from_fn(|i|G {on_move:i&1!=0,on_stop:i&2!=0,disable_cover:i&4!=0,landing_jump:i&8!=0,
            in_short_grass:true,in_shallow_water:true,in_sand_pile:true,in_hot_springs:true,
            current_behavior:0x80+i as u8,previous_behavior:0x40+i as u8});
        g.object_ground=states;let save=SaveState::from_json(&g.to_save().to_json()).unwrap();
        assert_eq!(save.object_ground,Some(states));
        let mut restored=game_on("Route1",12,6);restored.load_save(&save);
        let mut expected=states;
        for slot in 0..16 {if restored.object_slot_active(restored.object_slots[slot]) {expected[slot].reset_sprite();}}
        assert_eq!(restored.object_ground,expected);
        assert_eq!(restored.object_ground[retired],states[retired]);
        let before=restored.object_ground;assert_eq!(restored.debug_object_ground()["objects"].as_array().unwrap().len(),16);
        assert_eq!(restored.object_ground,before,"RPC does not consume a native gate");
        idle_frames(&mut restored,1);
        for slot in 0..16 {if !restored.object_slot_active(restored.object_slots[slot]) {
            assert_eq!(restored.object_ground[slot],states[slot]);
        }}
        let mut legacy=save.clone();legacy.object_ground=None;restored.load_save(&legacy);
        for slot in 0..16 {
            let mut initial=G::default();if restored.object_slot_active(restored.object_slots[slot]) {initial.reset_sprite();}
            assert_eq!(restored.object_ground[slot],initial);
        }
        let mut replacement=g.npcs[npc].clone();replacement.active=true;replacement.local_id_num=99;
        let new=g.spawn_runtime_npc(replacement).unwrap();assert_eq!(g.object_slot_for(ObjectSlotOwner::Npc(new)),Some(retired));
        let mut fresh=G::default();fresh.reset_sprite();assert_eq!(g.object_ground[retired],fresh);
    }

    #[test]
    fn native_invisible_deoxys_burst_boundary_and_retired_continue() {
        let mut g=game_on("BirthIsland_Exterior",15,13);
        let npc=g.npcs.iter().position(|n|n.active && n.script=="BirthIsland_Exterior_EventScript_Triangle").unwrap();let owner=ObjectSlotOwner::Npc(npc);let slot=g.object_slot_for(owner).unwrap();
        g.run_field_effect("FLDEFF_DESTROY_DEOXYS_ROCK");
        for _ in 0..121 {g.tick_deoxys_rock();assert!(!g.object_invisible[slot]);}
        g.tick_deoxys_rock();assert_eq!(g.deoxys_rock_burst.as_ref().unwrap().frame,122);assert!(g.object_invisible[slot]);assert!(g.npcs[npc].active && !g.npcs[npc].hidden);
        g.update_object_visibility(owner);assert!(g.object_sprite_invisible[slot]);
        let saved=SaveState::from_json(&g.to_save().to_json()).unwrap();let mut restored=game_on("Route1",12,6);restored.load_save(&saved);assert!(restored.object_invisible[slot]);assert!(!restored.object_sprite_invisible[slot]);
        let npc=restored.npcs.iter().position(|n|n.active && n.script=="BirthIsland_Exterior_EventScript_Triangle").unwrap();restored.update_object_visibility(ObjectSlotOwner::Npc(npc));assert!(restored.object_sprite_invisible[slot]);
        for _ in 122..207 {g.tick_deoxys_rock();}
        assert!(!g.npcs[match owner {ObjectSlotOwner::Npc(i)=>i,_=>unreachable!()}].active);assert!(g.object_invisible[slot]);
        let saved=g.to_save();restored.load_save(&saved);assert!(restored.object_invisible[slot]);assert!(!restored.object_slot_active(restored.object_slots[slot]));
    }

    #[test]
    fn native_invisible_three_owners_callback_and_visible_movement() {
        use firered_data::movement::Instruction as I;
        for kind in 0..3 {
            let mut g=game_on("PalletTown",8,8);g.spawn_camera_object();
            let npc=g.npcs.iter().position(|n|n.active).unwrap();let camera=g.camera_event.unwrap();
            g.npcs[npc].px=128.0;g.npcs[npc].py=128.0;g.npcs[npc].hidden=false;
            g.camera.position.x=0.0;g.camera.position.y=0.0;
            let owner=match kind {0=>ObjectSlotOwner::Player,1=>ObjectSlotOwner::Npc(npc),_=>ObjectSlotOwner::Camera(camera)};
            let slot=g.object_slot_for(owner).unwrap();
            g.set_object_invisible(owner,false);g.update_object_visibility(owner);assert!(!g.object_sprite_invisible[slot]);
            g.set_object_invisible(owner,true);assert!(g.object_invisible[slot]);assert!(!g.object_sprite_invisible[slot],"raw flag write does not directly mutate Sprite");
            g.update_object_visibility(owner);assert!(g.object_sprite_invisible[slot]);
            let seq=vec![I::SetVisible(true),I::StepEnd];let task=match owner {ObjectSlotOwner::Player=>MovementTask::new(None,seq),ObjectSlotOwner::Npc(i)=>MovementTask::new(Some(i),seq),_=>MovementTask::camera(seq)};
            assert!(g.queue_script_movement(task));let tasks=std::mem::take(&mut g.movements);g.tick_native_field_tasks();g.movements=g.tick_movement_sprite_pass(tasks);
            assert!(!g.object_invisible[slot]);assert!(!g.object_sprite_invisible[slot]);
            g.set_object_invisible(owner,true);
            if let ObjectSlotOwner::Npc(i)=owner {assert!(g.npcs[i].active && !g.npcs[i].hidden);g.actor.place(8,9,Direction::Up);assert_eq!(g.object_in_front(),Some(i),"invisible active object participates in coordinate lookup");}
        }
    }

    #[test]
    fn native_invisible_bank_continue_retired_reuse_and_reset() {
        let mut g=game_on("PalletTown",8,8);let npc=g.npcs.iter().position(|n|n.active).unwrap();let slot=g.object_slot_for(ObjectSlotOwner::Npc(npc)).unwrap();
        g.object_invisible=std::array::from_fn(|i|i%3==1);g.object_invisible[slot]=true;
        g.deactivate_object(npc);assert!(g.object_invisible[slot]);
        let saved=SaveState::from_json(&g.to_save().to_json()).unwrap();assert_eq!(saved.object_invisible,Some(g.object_invisible));
        let mut restored=game_on("Route1",12,6);restored.load_save(&saved);assert_eq!(restored.object_invisible,g.object_invisible);assert_eq!(restored.object_sprite_invisible,[false;16]);
        idle_frames(&mut restored,1);assert!(restored.object_invisible[slot]);
        g.add_object(&g.npcs[npc].local_id.clone().unwrap());assert!(!g.object_invisible[slot]);
        g.enter_map("Route1",12,6);for slot in 0..16 {if !g.object_slot_active(g.object_slots[slot]) {assert!(!g.object_invisible[slot]);}}
    }

    #[test]
    fn native_invisible_normal_type_init_waits_for_frozen_and_held_branches() {
        let mut g=game_on("VermilionCity_PokemonCenter_1F",2,2);g.clear_flag("FLAG_HIDE_FAME_CHECKER_LT_SURGE_JOURNAL");g.enter_map("VermilionCity_PokemonCenter_1F",2,2);
        let i=g.npcs.iter().position(|n|n.script.contains("PokemonJournalLtSurge")).unwrap();let owner=ObjectSlotOwner::Npc(i);let slot=g.object_slot_for(owner).unwrap();
        g.set_object_invisible(owner,false);g.freeze_npc(i);g.tick_npcs();assert!(!g.object_invisible[slot]);assert!(!g.object_invisible_type_started[slot]);
        g.unfreeze_object_animation(owner);g.object_held[slot]=Some(HeldMovement::Finished);g.tick_npcs();assert!(!g.object_invisible[slot]);assert!(!g.object_invisible_type_started[slot]);
        g.clear_held_owner(owner);g.tick_npcs();assert!(g.object_invisible[slot]);assert!(g.object_invisible_type_started[slot]);
        g.set_object_invisible(owner,false);g.tick_npcs();assert!(!g.object_invisible[slot],"completed normal Step0 must not rehide an existing visible override");
    }

    #[test]
    fn native_invisible_saved_visible_override_beats_invisible_template() {
        let mut g=game_on("VermilionCity_PokemonCenter_1F",2,2);g.clear_flag("FLAG_HIDE_FAME_CHECKER_LT_SURGE_JOURNAL");g.enter_map("VermilionCity_PokemonCenter_1F",2,2);
        let i=g.npcs.iter().position(|n|n.script.contains("PokemonJournalLtSurge")).unwrap();let slot=g.object_slot_for(ObjectSlotOwner::Npc(i)).unwrap();assert!(g.object_invisible[slot]);
        g.set_object_invisible(ObjectSlotOwner::Npc(i),false);let saved=g.to_save();assert!(!saved.object_invisible.unwrap()[slot]);
        let mut continued=game_on("Route1",12,6);continued.load_save(&saved);assert!(!continued.object_invisible[slot]);assert_eq!(continued.object_sprite_invisible,[false;16]);
        idle_frames(&mut continued,1);assert!(continued.object_invisible[slot],"normal Invisible Step0 runs after Sprite rebuild");
        let mut legacy=g.to_save();legacy.object_invisible=None;continued.load_save(&legacy);assert_eq!(continued.object_invisible[slot],g.npcs[i].hidden || g.npcs[i].sprite_invisible);
    }

    #[test]
    fn native_visibility_runtime_samples_real_dimensions_offsets_and_ship_current_map() {
        let mut g=game_on("PalletTown",8,9);g.camera.position.x=0.0;g.camera.position.y=0.0;
        let npc=g.npcs.iter().position(|n|n.active).unwrap();let owner=ObjectSlotOwner::Npc(npc);
        let slot=g.object_slot_for(owner).unwrap();
        g.npcs[npc].graphics_id=Some(151);g.npcs[npc].local_id_num=1;
        g.npcs[npc].px=-100.0;g.npcs[npc].py=64.0;
        let bounds=g.object_visibility_bounds(owner);
        assert_eq!(bounds.dimensions,(128,64));assert_eq!(bounds.origin(),(-156,16));
        g.update_object_visibility(owner);assert!(g.object_offscreen[slot]);
        g.map=g.registry.get("SSAnne_Exterior").clone();
        g.update_object_visibility(owner);assert!(!g.object_offscreen[slot],"local1 current ship map extends left edge to -32");
        g.npcs[npc].local_id_num=2;g.update_object_visibility(owner);assert!(g.object_offscreen[slot]);
        g.npcs[npc].graphics_id=Some(0);g.npcs[npc].px=0.0;g.npcs[npc].py=0.0;
        g.npcs[npc].sprite_x2=31;g.npcs[npc].jump_z=-23;
        assert_eq!(g.object_visibility_bounds(owner).origin(),(31,-39));
        g.update_object_visibility(owner);assert!(!g.object_offscreen[slot],"bottom -7 remains inside native margin");
        g.npcs[npc].jump_z=-33;g.update_object_visibility(owner);assert!(g.object_offscreen[slot],"bottom -17 crosses margin");
        g.camera.position.y=-32.0;g.update_object_visibility(owner);assert!(!g.object_offscreen[slot]);
        let before=g.npcs[npc].sprite_invisible;g.npcs[npc].sprite_invisible=true;
        g.update_object_visibility(owner);assert!(!g.object_offscreen[slot],"ObjectEvent hidden flag is independent of geometry");
        g.npcs[npc].sprite_invisible=before;
    }

    #[test]
    fn native_visibility_frozen_objects_update_and_held_camera_jump_keeps_sprite_offset() {
        use firered_data::movement::{Dir,Instruction as I,JumpDistance};
        let mut g=game_on("PalletTown",8,9);g.camera.position.x=0.0;g.camera.position.y=0.0;
        let npc=g.npcs.iter().position(|n|n.active).unwrap();let slot=g.object_slot_for(ObjectSlotOwner::Npc(npc)).unwrap();
        g.freeze_npc(npc);g.npcs[npc].px=300.0;idle_frames(&mut g,1);
        assert!(g.object_offscreen[slot]);assert!(g.object_frozen(ObjectSlotOwner::Npc(npc)));
        g.npcs[npc].px=100.0;idle_frames(&mut g,1);assert!(!g.object_offscreen[slot]);
        g.spawn_camera_object();let camera=g.camera_event.unwrap();
        assert!(g.queue_script_movement(MovementTask::camera(vec![I::Jump {dir:Dir::Down,distance:JumpDistance::InPlace,turn:None},I::StepEnd])));
        let tasks=std::mem::take(&mut g.movements);g.tick_native_field_tasks();g.movements=g.tick_movement_sprite_pass(tasks);
        assert_eq!(g.camera_events[camera].sprite_y2,JumpDistance::InPlace.arc_y(0) as i16);
        assert_eq!(g.object_visibility_bounds(ObjectSlotOwner::Camera(camera)).offset,(0,JumpDistance::InPlace.arc_y(0) as i16));
        assert_eq!(g.player_jump_z,0,"camera jump offset never affects player");
        for _ in 0..24 {let tasks=std::mem::take(&mut g.movements);g.tick_native_field_tasks();g.movements=g.tick_movement_sprite_pass(tasks);}
        assert_eq!(g.camera_events[camera].sprite_y2,0);
    }

    #[test]
    fn native_visibility_player_clipping_preserves_independent_surf_blob_sprite() {
        let mut g=game_on("PalletTown",2,2);g.player_riding=true;
        g.surf_blob=Some(SurfBlob {tile:(2,2),t:0});
        let slot=g.object_slot_for(ObjectSlotOwner::Player).unwrap();g.object_sprite_offscreen[slot]=true;g.object_sprite_invisible[slot]=true;
        g.npcs.clear();g.grass_rustles.clear();g.dust.clear();g.field_shadows.clear();
        let config=dotzuki_engine::render_config::RenderConfig::new(240,160);
        let mut expected=FrameBuffer::new(config,Rgba::WHITE);
        g.draw_surf_blob(&mut expected,0,0,g.surf_blob.as_ref().unwrap());
        assert!(expected.data.chunks_exact(4).any(|p|p!=[255,255,255,255]));
        for graphics in [None,Some(0)] {
            g.player_vs_seeker_graphics=graphics;
            let mut actual=FrameBuffer::new(config,Rgba::WHITE);g.draw_player(&mut actual,0,0);
            assert_eq!(actual.data,expected.data,"clipping the rider cannot hide its independent field-effect Sprite");
            let mut field=FrameBuffer::new(config,Rgba::WHITE);g.draw_field_sprites(&mut field,0,0);
            assert_eq!(field.data,expected.data,"field compositor retains the independent Surf blob");
        }
    }

    #[test]
    fn native_visibility_save_keeps_retired_bits_but_recreated_sprites_start_separately() {
        let mut g=game_on("PalletTown",8,9);let npc=g.npcs.iter().position(|n|n.active).unwrap();
        let slot=g.object_slot_for(ObjectSlotOwner::Npc(npc)).unwrap();g.object_offscreen[slot]=true;
        g.deactivate_object(npc);assert!(g.object_offscreen[slot]);
        let flags=std::array::from_fn(|i|i%3==0);g.object_offscreen=flags;
        let saved=SaveState::from_json(&g.to_save().to_json()).unwrap();assert_eq!(saved.object_offscreen,Some(flags));
        let mut restored=game_on("Route1",12,6);restored.load_save(&saved);
        assert_eq!(restored.object_offscreen,flags);assert_eq!(restored.object_sprite_offscreen,[false;16]);
        let before=restored.object_offscreen;let _=restored.debug_object_visibility();assert_eq!(restored.object_offscreen,before);
        idle_frames(&mut restored,1);let player=restored.object_slot_for(ObjectSlotOwner::Player).unwrap();
        assert!(!restored.object_offscreen[player],"live callback recalculates the loaded player bit");
        let mut legacy=saved.clone();legacy.object_offscreen=None;restored.load_save(&legacy);
        assert_eq!(restored.object_offscreen,[false;16]);
        let mut replacement=g.npcs[npc].clone();replacement.active=true;replacement.local_id_num=99;
        let new=g.spawn_runtime_npc(replacement).unwrap();assert_eq!(g.object_slot_for(ObjectSlotOwner::Npc(new)),Some(slot));
        assert!(!g.object_offscreen[slot]);
        g.object_offscreen=flags;g.enter_map("Route1",12,6);assert_eq!(g.object_offscreen,[false;16]);
    }

    #[test]
    fn jump_landing_runtime_uses_native_surface_family_elevation_and_priority() {
        use firered_data::jump_landing::JumpImpact as K;
        use firered_data::movement::{Dir, Instruction as I, JumpDistance};
        let registry = MapRegistry::load_all();
        for (behavior, kind) in [(0x00,K::Dust),(0x02,K::TallGrass),(0x16,K::SmallSplash),
                                 (0x17,K::SmallSplash),(0x10,K::BigSplash)] {
            let (name, block) = registry.names().into_iter().find_map(|name| {
                let map=registry.get(name);
                (0..0x400).find(|&id|map.metatile(id).is_some_and(|m|m.behavior==behavior))
                    .map(|id|(name,id))
            }).expect("an original tileset contains this behavior");
            let mut g=game_on(name,1,1);
            g.map.set_block(1,1,block|(4<<12));
            g.clear_grass_rustles();
            assert!(g.queue_script_movement(MovementTask::new(None,vec![
                I::Jump {dir:Dir::Down,distance:JumpDistance::InPlace,turn:None},I::StepEnd])));
            for _ in 0..40 {
                let tasks=std::mem::take(&mut g.movements);
                g.tick_native_field_tasks();g.movements=g.tick_movement_sprite_pass(tasks);
                if !g.dust.is_empty() {break;}
            }
            assert_eq!(g.dust.len(),1,"behavior {behavior:#x}");
            let effect=g.dust[0];
            assert_eq!(effect.impact,kind);
            assert_eq!((effect.tx,effect.ty),(1,1));
            assert_eq!(effect.elevation,g.player_elevation.as_ref().unwrap().previous);
            assert_eq!(effect.priority,if kind==K::TallGrass {2}else{g.object_priority(ObjectSlotOwner::Player)});
            assert!(g.field_sprite_slots[usize::from(effect.sprite_id)].is_some());
            for _ in 0..50 {g.tick_dust();}
            assert!(g.dust.is_empty());
            assert_eq!(g.field_sprite_slots[usize::from(effect.sprite_id)],None);
        }
    }

    #[test]
    fn jump_landing_runtime_switch_is_per_owner_and_camera_remains_invisible() {
        use firered_data::movement::{Dir, Instruction as I, JumpDistance};
        let mut g=game_on("PalletTown",8,9);
        let npc=g.npcs.iter().position(|n|n.active).unwrap();
        let player_slot=g.object_slot_for(ObjectSlotOwner::Player).unwrap();
        let npc_slot=g.object_slot_for(ObjectSlotOwner::Npc(npc)).unwrap();
        assert!(g.queue_script_movement(MovementTask::new(None,vec![I::JumpLandingGroundEffect(false),
            I::Jump {dir:Dir::Down,distance:JumpDistance::InPlace,turn:None},I::StepEnd])));
        for _ in 0..40 {
            let tasks=std::mem::take(&mut g.movements);g.tick_native_field_tasks();g.movements=g.tick_movement_sprite_pass(tasks);
        }
        assert!(g.dust.is_empty());assert!(g.object_jump_landing_disabled[player_slot]);
        assert!(!g.object_jump_landing_disabled[npc_slot]);
        g.spawn_jump_landing(ObjectSlotOwner::Npc(npc),g.npcs[npc].tile());
        assert_eq!(g.dust.len(),1);g.rebuild_field_sprites();
        assert!(g.object_jump_landing_disabled[player_slot],"rebuilding sprites retains ObjectEvent bit 25");
        assert!(g.queue_script_movement(MovementTask::new(None,vec![I::JumpLandingGroundEffect(true),
            I::Jump {dir:Dir::Down,distance:JumpDistance::InPlace,turn:None},I::StepEnd])));
        for _ in 0..40 {
            let tasks=std::mem::take(&mut g.movements);g.tick_native_field_tasks();g.movements=g.tick_movement_sprite_pass(tasks);
            if !g.dust.is_empty() {break;}
        }
        assert!(!g.object_jump_landing_disabled[player_slot]);assert_eq!(g.dust.len(),1);
        g.rebuild_field_sprites();g.spawn_camera_object();let camera=g.camera_event.unwrap();
        g.spawn_jump_landing(ObjectSlotOwner::Camera(camera),g.actor.tile());
        assert!(g.dust.is_empty(),"native invisible camera produces no impact");
    }

    #[test]
    fn jump_landing_disable_bank_survives_continue_retirement_and_clears_on_reuse() {
        let mut g=game_on("PalletTown",8,9);
        let npc=g.npcs.iter().position(|n|n.active).unwrap();
        let slot=g.object_slot_for(ObjectSlotOwner::Npc(npc)).unwrap();
        g.object_jump_landing_disabled[slot]=true;g.deactivate_object(npc);
        assert!(g.object_jump_landing_disabled[slot]);
        let flags=std::array::from_fn(|i|i%3==0);g.object_jump_landing_disabled=flags;
        let save=SaveState::from_json(&g.to_save().to_json()).unwrap();
        assert_eq!(save.object_jump_landing_disabled,Some(flags));
        let mut restored=game_on("Route1",12,6);restored.load_save(&save);
        assert_eq!(restored.object_jump_landing_disabled,flags);
        assert_eq!(restored.debug_jump_landing_state()["objects"].as_array().unwrap().len(),16);
        let mut legacy=save.clone();legacy.object_jump_landing_disabled=None;
        restored.load_save(&legacy);assert_eq!(restored.object_jump_landing_disabled,[false;16]);
        let mut replacement=g.npcs[npc].clone();replacement.active=true;replacement.local_id_num=99;
        let new=g.spawn_runtime_npc(replacement).unwrap();
        assert_eq!(g.object_slot_for(ObjectSlotOwner::Npc(new)),Some(slot));
        assert!(!g.object_jump_landing_disabled[slot]);
        g.object_jump_landing_disabled=flags;g.enter_map("Route1",12,6);
        assert_eq!(g.object_jump_landing_disabled,[false;16]);
    }

    #[test]
    fn jump_landing_all_native_pictures_draw_at_sprite_corner_including_final_long_grass() {
        use firered_data::jump_landing::JumpImpact as K;
        use firered_data::field_effects_gen as G;
        let mut g=game_on("PalletTown",8,9);
        let config=dotzuki_engine::render_config::RenderConfig::new(240,160);
        for (kind,gfx,pal,count) in [(K::Dust,G::DUST_GFX,G::DUST_PALETTE,3),
            (K::TallGrass,G::JUMP_TALL_GRASS_GFX,G::TALL_GRASS_PALETTE,4),
            (K::SmallSplash,G::JUMP_SMALL_SPLASH_GFX,G::DUST_PALETTE,3),
            (K::BigSplash,G::JUMP_BIG_SPLASH_GFX,G::DUST_PALETTE,4),
            (K::LongGrass,G::JUMP_LONG_GRASS_GFX,G::TALL_GRASS_PALETTE,6)] {
            g.spawn_jump_impact(kind,(2,2),3,2);
            let mut d=*g.dust.last().unwrap();let (dx,dy,w,h)=kind.geometry();
            for frame in 0..count {
                while usize::from(d.animation.command())<frame {d.animation.advance();}
                let mut fb=FrameBuffer::new(config,Rgba::WHITE);g.draw_dust(&mut fb,&d,0,0);
                let mut opaque=0;
                for y in 0..SCREEN_H {for x in 0..SCREEN_W {
                    let (gx,gy)=(x-32-dx,y-32-dy);
                    let expected=if gx>=0 && gx<w && gy>=0 && gy<h {
                        let b=gfx[frame*(w*h/2) as usize+((gy*w+gx)/2) as usize];
                        let v=if gx%2==0 {b>>4}else{b&15};
                        if v==0 {Rgba::WHITE}else {opaque+=1;let c=pal[usize::from(v)];Rgba::rgb(c[0],c[1],c[2])}
                    }else {Rgba::WHITE};
                    assert_eq!(fb.get_pixel(x as u32,y as u32),Some(expected),"{kind:?} picture {frame} at {x},{y}");
                }}
                assert!(opaque>0,"every original picture includes visible pixels");
            }
        }
    }

    #[test]
    fn quest_log_pause_backups_field_freeze_retains_both_bits_after_unfreeze() {
        use firered_data::object_events::AnimationPause;
        for pair in 0..4 {
            let mut g=game_on("PalletTown",8,9);g.spawn_camera_object();
            let npc=g.npcs.iter().position(|n|n.active).unwrap();
            let camera=g.camera_event.unwrap();
            for owner in [ObjectSlotOwner::Player,ObjectSlotOwner::Npc(npc),ObjectSlotOwner::Camera(camera)] {
                let slot=g.object_slot_for(owner).unwrap();
                let expected=AnimationPause {anim:pair&1!=0,affine:pair&2!=0};
                match owner {ObjectSlotOwner::Player=>g.player_animation.paused=expected.anim,
                    ObjectSlotOwner::Npc(i)=>g.npcs[i].animation.paused=expected.anim,
                    ObjectSlotOwner::Camera(i)=>g.camera_events[i].animation.paused=expected.anim};
                g.object_affine_paused[slot]=expected.affine;
                g.object_animation_pause_backups[slot]=AnimationPause {anim:!expected.anim,affine:!expected.affine};
                assert!(!g.freeze_object_animation(owner));
                assert!(g.object_frozen(owner));
                assert_eq!(g.object_animation_pause_backups[slot],expected);
                assert_eq!(g.object_animation_pause(owner),AnimationPause {anim:true,affine:true});
                assert!(g.freeze_object_animation(owner),"repeat freeze keeps the original two backups");
                assert_eq!(g.object_animation_pause_backups[slot],expected);
                g.unfreeze_object_animation(owner);
                assert!(!g.object_frozen(owner));assert_eq!(g.object_animation_pause(owner),expected);
                assert_eq!(g.object_animation_pause_backups[slot],expected,"Unfreeze leaves ObjectEvent backups intact");
                for held in [HeldMovement::Running,HeldMovement::Finished] {
                    g.object_held[slot]=Some(held);
                    assert!(g.freeze_object_animation(owner));
                    assert!(!g.object_frozen(owner));assert_eq!(g.object_animation_pause(owner),expected);
                    assert_eq!(g.object_animation_pause_backups[slot],expected);
                }
                g.clear_held_owner(owner);
            }
        }
    }

    #[test]
    fn quest_log_pause_backups_held_start_restores_affine_and_script_end_freezes() {
        use firered_data::object_events::AnimationPause;
        use firered_data::movement::{Instruction as I,Dir};
        let mut g=game_on("PalletTown",8,9);g.script_lock=true;g.spawn_camera_object();
        let npc=g.npcs.iter().position(|n|n.active).unwrap();
        let camera=g.camera_event.unwrap();
        for owner in [ObjectSlotOwner::Player,ObjectSlotOwner::Npc(npc),ObjectSlotOwner::Camera(camera)] {
            let slot=g.object_slot_for(owner).unwrap();
            assert!(!g.freeze_object_animation(owner));
            let before=g.object_animation_pause_backups[slot];
            assert!(g.object_affine_paused[slot]);
            let task=match owner {
                ObjectSlotOwner::Player=>MovementTask::new(None,vec![I::Face(Dir::Right),I::StepEnd]),
                ObjectSlotOwner::Npc(i)=>MovementTask::new(Some(i),vec![I::Face(Dir::Right),I::StepEnd]),
                ObjectSlotOwner::Camera(_)=>MovementTask::camera(vec![I::Face(Dir::Right),I::StepEnd]),
            };
            assert!(g.queue_script_movement(task));idle_frames(&mut g,1);
            assert!(!g.object_frozen(owner));assert_eq!(g.object_affine_paused[slot],before.affine);
            assert_eq!(g.object_animation_pause_backups[slot],before,"held unfreeze doesn't erase backups");
            idle_frames(&mut g,4);
            assert!(g.object_frozen(owner));
            assert_eq!(g.object_animation_pause_backups[slot],AnimationPause {anim:true,affine:before.affine});
            g.unfreeze_npcs();assert!(!g.object_frozen(owner));
            assert_eq!(g.object_affine_paused[slot],before.affine);
        }
    }

    #[test]
    fn quest_log_pause_backups_selected_face_unfreezes_before_first_callback() {
        let mut g=game_on("PalletTown",8,9);g.spawn_camera_object();
        let npc=g.npcs.iter().position(|n|n.active).unwrap();
        let camera=g.camera_event.unwrap();
        for owner in [ObjectSlotOwner::Player,ObjectSlotOwner::Npc(npc),ObjectSlotOwner::Camera(camera)] {
            let slot=g.object_slot_for(owner).unwrap();
            g.selected_object_slot=slot;
            assert!(!g.freeze_object_animation(owner));
            let before=g.object_animation_pause_backups[slot];
            assert!(g.object_affine_paused[slot]);
            g.face_selected_object(Direction::Right);
            assert!(!g.object_frozen(owner),"accepted SetHeldMovement unfreezes at issuance");
            assert_eq!(g.object_animation_pause(owner),before,"both bits restored before sprite callback");
            assert_eq!(g.object_animation_pause_backups[slot],before);
            g.tick_selected_faces();g.clear_held_owner(owner);
        }
    }

    #[test]
    fn quest_log_pause_backups_save_retired_slots_reuse_and_map_reset() {
        use firered_data::object_events::AnimationPause;
        let mut g=game_on("PalletTown",8,9);
        let npc=g.npcs.iter().position(|n|n.active).unwrap();
        let slot=g.object_slot_for(ObjectSlotOwner::Npc(npc)).unwrap();
        g.npcs[npc].animation.paused=true;g.object_affine_paused[slot]=true;
        g.freeze_npc(npc);g.unfreeze_npcs();
        assert_eq!(g.object_animation_pause_backups[slot],AnimationPause {anim:true,affine:true});
        g.deactivate_object(npc);
        assert_eq!(g.object_animation_pause_backups[slot],AnimationPause {anim:true,affine:true});
        let values=std::array::from_fn(|i|AnimationPause {anim:i&1!=0,affine:i&2!=0});
        g.object_animation_pause_backups=values;
        let save=g.to_save();assert_eq!(save.object_animation_pause_backups,Some(values));
        let mut restored=game_on("Route1",12,6);restored.load_save(&save);
        assert_eq!(restored.object_animation_pause_backups,values);
        assert_eq!(restored.object_affine_paused,[false;16],"Continue rebuilds live Sprite pause bits independently");
        assert_eq!(restored.debug_object_animation_pauses()["objects"].as_array().unwrap().len(),16);
        let mut legacy=save.clone();legacy.object_animation_pause_backups=None;
        restored.load_save(&legacy);assert_eq!(restored.object_animation_pause_backups,[AnimationPause::default();16]);
        let mut replacement=g.npcs[npc].clone();replacement.active=true;replacement.local_id_num=99;
        replacement.frozen_frame=None;replacement.animation_pause_before_freeze=None;
        let new=g.spawn_runtime_npc(replacement).unwrap();let newslot=g.object_slot_for(ObjectSlotOwner::Npc(new)).unwrap();
        assert_eq!(newslot,slot);assert_eq!(g.object_animation_pause_backups[newslot],AnimationPause::default());
        g.object_animation_pause_backups=values;g.enter_map("Route1",12,6);
        assert_eq!(g.object_animation_pause_backups,[AnimationPause::default();16]);
    }

    #[test]
    fn quest_log_copyable_movement_tracks_field_actions_without_sprite_frame_aliasing() {
        let mut g=game_on("PalletTown",8,9);
        let slot=g.object_slot_for(ObjectSlotOwner::Player).unwrap();
        assert_eq!(g.object_copyable_movements[slot],0);
        let mut right=InputState::new();right.press(GbButton::Right);g.update(&right);
        assert_eq!(g.object_copyable_movements[slot],original_copyable_value(13));
        for _ in 1..TURN_BEAT_FRAMES {g.update(&InputState::new());}
        right.begin_frame();g.update(&right);
        assert!(g.actor.is_moving());
        assert_eq!(g.object_copyable_movements[slot],original_copyable_value(2));
        assert_ne!(g.player_animation.number,g.object_copyable_movements[slot]);
        let movement=g.object_copyable_movements[slot];
        for _ in 0..5 {g.update(&InputState::new());assert_eq!(g.object_copyable_movements[slot],movement);}
        let mut run=game_on("PalletTown",8,9);run.running_shoes=true;run.actor.set_facing(Direction::Right);
        let mut input=InputState::new();input.press(GbButton::Right);input.press(GbButton::B);run.update(&input);
        assert_eq!(run.object_copyable_movements[0],original_copyable_value(7));
        let mut hop=game_on("PalletTown",8,9);hop.start_ledge_hop(Direction::Right,(10,9));
        assert_eq!(hop.object_copyable_movements[0],original_copyable_value(14));
        let mut spin=game_on("PalletTown",8,9);spin.spin_push=true;
        spin.current_push=Some((Direction::Right,firered_data::movement::Speed::Fast));
        assert!(spin.start_forced_step(Direction::Right));
        assert_eq!(spin.object_copyable_movements[0],original_copyable_value(16));
        let mut current=game_on("PalletTown",8,9);
        current.current_push=Some((Direction::Right,firered_data::movement::Speed::Fast2));
        assert!(current.start_forced_step(Direction::Right));
        assert_eq!(current.object_copyable_movements[0],original_copyable_value(5));
        // Normal collide is stationary but still writes category2.
        let mut bump=game_on("PalletTown_PlayersHouse_1F",4,1);bump.actor.set_facing(Direction::Up);
        let mut up=InputState::new();up.press(GbButton::Up);bump.update(&up);
        assert!(bump.bump_frames>0);assert_eq!(bump.object_copyable_movements[0],original_copyable_value(10));
    }

    #[test]
    fn quest_log_copyable_movement_scripts_clear_and_freeze_preserve_component() {
        use firered_data::movement::{Instruction as I,Dir};
        let mut g=game_on("PalletTown",8,9);g.object_copyable_movements[0]=90;g.script_lock=true;
        assert!(g.queue_script_movement(MovementTask::new(None,vec![I::Face(Dir::Right),I::Delay(8),I::StepEnd])));
        for _ in 0..20 {g.update(&InputState::new());assert_eq!(g.object_copyable_movements[0],90);}
        g.clear_held_owner(ObjectSlotOwner::Player);assert_eq!(g.object_copyable_movements[0],90);
        g.unfreeze_npcs();assert_eq!(g.object_copyable_movements[0],90);
        let i=g.npcs.iter().position(|n|n.active).unwrap();let slot=g.object_slot_for(ObjectSlotOwner::Npc(i)).unwrap();
        g.object_copyable_movements[slot]=77;g.deactivate_object(i);
        assert_eq!(g.object_copyable_movements[slot],77,"retired slot keeps its byte");
        g.npcs[i].active=true;g.set_object_slot(slot,ObjectSlotOwner::Npc(i));
        assert_eq!(g.object_copyable_movements[slot],0,"new allocation clears the previous record");
        g.object_copyable_movements[slot]=77;g.set_rematch_cardinal_movement(i,Direction::Down,true);
        assert_eq!(g.object_copyable_movements[slot],0,"SetTrainerMovementType clears copyable");
    }

    #[test]
    fn quest_log_copyable_movement_all_sixteen_slots_save_continue_and_map_lifecycle() {
        let mut g=game_on("PalletTown",8,9);
        let values=std::array::from_fn(|i|(i*13+7) as u8);g.object_copyable_movements=values;
        let save=SaveState::from_json(&g.to_save().to_json()).unwrap();
        assert_eq!(save.object_copyable_movements,Some(values));
        let mut restored=game_on("Route1",12,6);restored.load_save(&save);
        assert_eq!(restored.object_copyable_movements,values);
        assert_eq!(restored.debug_copyable_movements()["objects"].as_array().unwrap().len(),16);
        let mut legacy=serde_json::to_value(&save).unwrap();legacy.as_object_mut().unwrap().remove("object_copyable_movements");
        restored.load_save(&SaveState::from_json(&legacy.to_string()).unwrap());
        assert_eq!(restored.object_copyable_movements,[0;16]);
        restored.object_copyable_movements=values;restored.enter_map("Route1",12,6);
        assert_eq!(restored.object_copyable_movements,[0;16],"warp resets inactive slots too");
        let mut connection=game_on("Route1",12,39);connection.actor.set_facing(Direction::Down);
        let mut down=InputState::new();down.press(GbButton::Down);
        for _ in 0..64 {connection.update(&down);if connection.map.name()=="PalletTown" {break;}}
        assert_eq!(connection.map.name(),"PalletTown");
        assert_eq!(connection.object_copyable_movements[0],2,"camera connection retains the issued walk category");
    }

    #[test]
    fn quest_log_departure_actual_home_exit_starts_scene_and_survives_save() {
        use firered_data::quest_log::{decode_script,Command};
        let mut g=game_on("PalletTown",8,9);
        g.enter_map("PalletTown_PlayersHouse_1F",4,7);
        assert!(g.has_flag("FLAG_SYS_QL_DEPARTED"));
        assert_eq!(g.vars.get("VAR_QL_ENTRANCE"),0);
        assert!(g.quest_log_recording.is_none());
        g.actor.set_facing(Direction::Down);
        step(&mut g,GbButton::Down,16);
        for _ in 0..240 {
            if g.map.name()=="PalletTown" {break;}
            idle_frames(&mut g,1);
        }
        assert_eq!(g.map.name(),"PalletTown");
        assert!(!g.has_flag("FLAG_SYS_QL_DEPARTED"));
        assert_eq!(g.quest_log.scenes()[0].start_type(),2);
        let events:Vec<_>=decode_script(g.quest_log.scenes()[0].script()).commands.into_iter()
            .filter(|c|matches!(c,Command::Event {header:35,..})).collect();
        assert_eq!(events,vec![Command::Event {header:35,action_index:2,payloads:vec![vec![88,0]]}]);
        idle_frames(&mut g,12);
        g.save_write();
        let bank=g.quest_log.clone();
        let save=SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut loaded=game_on("Route1",12,6);loaded.load_save(&save);
        assert_eq!(loaded.quest_log,bank);assert!(loaded.quest_log_recording.is_none());
    }

    #[test]
    fn quest_log_departure_nested_hideout_preserves_pending_and_corner_gate() {
        use firered_data::quest_log::{decode_script,Command};
        let mut g=game_on("Route1",12,6);
        g.enter_map("RocketHideout_B1F",12,3);
        assert_eq!(g.vars.get("VAR_QL_ENTRANCE"),35);
        g.enter_map("CeladonCity_GameCorner",15,2);
        assert_eq!(g.vars.get("VAR_QL_ENTRANCE"),32);
        assert!(g.has_flag("FLAG_SYS_QL_DEPARTED"));
        let events:Vec<_>=decode_script(g.quest_log.scenes()[0].script()).commands.into_iter()
            .filter(|c|matches!(c,Command::Event {header:35,..})).collect();
        let section=firered_data::quest_log::native_map_section("RocketHideout_B1F").unwrap() as u8;
        assert_eq!(events,vec![Command::Event {header:35,action_index:2,payloads:vec![vec![section,35]]}]);
        g.enter_map("CeladonCity",10,13);
        assert!(!g.has_flag("FLAG_SYS_QL_DEPARTED"));
        assert_eq!(decode_script(g.quest_log.scenes()[0].script()).commands.into_iter()
            .filter(|c|matches!(c,Command::Event {header:35,..})).count(),1,
            "no played-slots admission: no Game Corner departure event");
        // New independent scene-start requests must carry the real location.
        g.cut_quest_log_recording();
        g.quest_log_event_policy.played_slots();
        g.enter_map("CeladonCity_GameCorner",10,12);
        g.enter_map("CeladonCity",10,13);
        assert_eq!(g.quest_log.scenes()[1].start_type(),2);
        assert!(decode_script(g.quest_log.scenes()[1].script()).commands.into_iter()
            .any(|c|matches!(c,Command::Event {header:35,payloads,..} if payloads==vec![vec![
                firered_data::quest_log::native_map_section("CeladonCity_GameCorner").unwrap() as u8,32]])));
    }

    #[test]
    fn quest_log_departure_safari_finishes_and_actual_warp_owner_cuts_disabled_map() {
        use firered_data::quest_log::{decode_script,Command};
        let mut g=game_on("Route1",12,6);
        g.enter_map("SafariZone_Center",14,26);
        g.enter_map("FuchsiaCity_SafariZone_Entrance",4,1);
        assert_eq!(g.quest_log_recording.as_ref().unwrap().state(),0);
        let commands=decode_script(g.quest_log.scenes()[0].script()).commands;
        assert!(commands.iter().any(|c|matches!(c,Command::Event {header:35,payloads,..}
            if payloads[0][1]==36)));
        assert!(commands.iter().any(|c|matches!(c,Command::Action {header:39,..})));
        assert!(!g.has_flag("FLAG_SYS_QL_DEPARTED"));
        g.record_quest_log_event(42,&88u16.to_le_bytes());
        assert_eq!(g.quest_log_recording.as_ref().unwrap().state(),1);
        g.enter_map_at_warp("TrainerTower_Lobby",5,5,-1);
        assert_eq!(g.quest_log_recording.as_ref().unwrap().state(),0,
            "actual warp loader must cut, not only public debug entry");
    }

    #[test]
    fn quest_log_center_native_nurse_records_later_visit_but_drops_same_index_repeat() {
        use firered_data::quest_log::{decode_script,Command};
        let mut g=game_on("ViridianCity",21,1);
        g.clear_flag("FLAG_WORLD_MAP_VIRIDIAN_CITY");
        g.run_stmt_stub("setworldmapflag",vec!["FLAG_WORLD_MAP_VIRIDIAN_CITY"]);
        idle_frames(&mut g,1);
        assert_eq!(g.quest_log_recording.as_ref().unwrap().state(),1);
        g.enter_map("ViridianCity_PokemonCenter_1F",7,4);
        g.actor.set_facing(Direction::Up);
        for visit in 1..=2 {
            g.party[0].hp=1;g.party[0].moves[0].1=0;
            press(&mut g,GbButton::A);
            field029_multichoice(&mut g, "nurse greeting -> native list");
            assert!(g.multichoice.is_some());
            let before=decode_script(g.quest_log.scenes()[0].script()).commands.into_iter()
                .filter(|c|matches!(c,Command::Event {header:11,..})).count();
            assert_eq!(before,visit as usize-1,"the greeting does not record a completed heal");
            press(&mut g,GbButton::A);
            field029_drive_until(&mut g, "nurse healing and goodbye", |g|
                g.script_run.is_none() && !g.script_field_display_present()
                    && g.dialogue.is_none() && g.poke_heal.is_none());
            assert!(g.script_run.is_none());
            assert_eq!(g.party[0].hp,g.party[0].max_hp);
            assert_eq!(g.party[0].moves[0].1,35);
            assert_eq!(g.game_stats.get("GAME_STAT_USED_POKECENTER"),visit);
            assert_eq!(g.quest_log_recording.as_ref().unwrap().state(),1);
            let events:Vec<_>=decode_script(g.quest_log.scenes()[0].script()).commands.into_iter()
                .filter(|c|matches!(c,Command::Event {header:11,..})).collect();
            // The lobby's two random-moving objects now issue their initial
            // face actions after the greeting releases their freeze. Those
            // two native actions advance the second visit's index as well.
            let expected=(0..visit).map(|i|Command::Event {header:11,action_index:3+i as u16*4,
                payloads:vec![vec![]]}).collect::<Vec<_>>();
            assert_eq!(events,expected,
                "native payload is empty; later visits have a new input/action index");
        }
        let before=g.quest_log.bytes();
        g.record_quest_log_event(11,&[]);g.record_quest_log_event(11,&[]);
        assert_eq!(g.quest_log.bytes(),before,"same-index repeats are suppressed without ending recording");
        g.save_write();assert!(g.quest_log_recording.is_none());
        let saved=SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut loaded=game_on("PalletTown",8,12);loaded.load_save(&saved);
        assert_eq!(loaded.quest_log.bytes(),g.quest_log.bytes());
    }

    #[test]
    fn quest_log_center_refusal_and_plain_party_heal_do_not_record_center_use() {
        let mut g=game_on("ViridianCity_PokemonCenter_1F",7,4);g.actor.set_facing(Direction::Up);
        g.party[0].hp=1;
        press(&mut g,GbButton::A);
        field029_multichoice(&mut g, "nurse refusal -> native list");
        assert!(g.multichoice.is_some());
        press(&mut g,GbButton::Down);press(&mut g,GbButton::A);
        field029_drive_until(&mut g, "nurse refusal and goodbye", |g|
            g.script_run.is_none() && !g.script_field_display_present()
                && g.dialogue.is_none());
        assert_eq!(g.party[0].hp,1);
        assert_eq!(g.game_stats.get("GAME_STAT_USED_POKECENTER"),0);
        assert!(g.quest_log_recording.is_none());
        g.run_stmt_stub("special",vec!["HealPlayerParty"]);
        assert_eq!(g.party[0].hp,g.party[0].max_hp);
        assert!(g.quest_log_recording.is_none(),"generic healing is not a center visit producer");
        g.run_stmt_stub("special",vec!["SetUsedPkmnCenterQuestLogEvent"]);
        assert!(g.quest_log_recording.is_none(),"native center event cannot start an idle scene");
        assert!(g.quest_log.scenes().iter().all(|s|s.start_type()==0));
    }
