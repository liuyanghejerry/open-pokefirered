
    #[test]
    fn continue_restores_all_24_tower_layouts_beyond_the_saved_viewport() {
        use firered_data::{map_layouts as ml, trainer_tower_layouts as tl};
        let mut g = game_on("Route1", 12, 6);
        let mut restored = game_on("PalletTown", 10, 10);
        for floor in 1..=8 {
            for challenge in ["SINGLE", "DOUBLE", "KNOCKOUT"] {
                let name = format!("TrainerTower_{floor}F");
                g.enter_map(&name, 9, 2);
                assert!(g.map.apply_trainer_tower_layout(floor, challenge));
                let id = ml::id_of(tl::floor_layout_symbol(floor, challenge).unwrap()).unwrap();
                // A viewport edit is restored over the selected complete layout.
                g.map.set_block(9, 2, 0xa687);
                let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
                assert_eq!(saved.map_layout_id, Some(id));
                restored.load_save(&saved);
                assert_eq!(restored.map.layout_id(), id);
                let expected = tl::floor_layout(floor, challenge).unwrap();
                for y in 0..expected.height {
                    for x in 0..expected.width {
                        let block = if (x, y) == (9, 2) { 0xa687 } else { expected.blocks[y * expected.width + x] };
                        assert_eq!(restored.map.block_at(x as i32, y as i32), block,
                            "floor {floor} {challenge} at {x},{y}");
                    }
                }
                assert_eq!(restored.map.block_at(-1, -1), g.map.block_at(-1, -1));
            }
        }
    }

    #[test]
    fn continue_preserves_saved_layout_without_replaying_transition_choice() {
        use firered_data::map_layouts as ml;
        let mut g = game_on("ThreeIsland_DunsparceTunnel", 2, 2);
        let id = ml::id_of("LAYOUT_THREE_ISLAND_DUNSPARCE_TUNNEL_DUG_OUT").unwrap();
        g.apply_map_layout_index("LAYOUT_THREE_ISLAND_DUNSPARCE_TUNNEL_DUG_OUT");
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        assert_eq!(saved.map_layout_id, Some(id));
        // No National Dex: OnTransition would pick the default tunnel layout.
        let mut restored = game_on("Route1", 12, 6);
        restored.load_save(&saved);
        assert_eq!(restored.map.layout_id(), id);
        let expected: Vec<_> = ml::get(id).unwrap().blocks().collect();
        for y in 0..restored.map.map_height() {
            for x in 0..restored.map.map_width() {
                assert_eq!(restored.map.block_at(x as i32, y as i32), expected[y * restored.map.map_width() + x]);
            }
        }
        restored.enter_map("ThreeIsland_DunsparceTunnel", 2, 2);
        assert_eq!(restored.map.layout_id(), ml::default_id("ThreeIsland_DunsparceTunnel").unwrap());
        restored.vars.set("VAR_0x8004", id);
        restored.apply_map_layout_index("0x8004");
        assert_eq!(restored.map.layout_id(), id, "native VarGet resolves numeric special-var operands");
        let mut legacy = saved;
        legacy.map_layout_id = None;
        legacy.map_view = None;
        restored.load_save(&legacy);
        assert_eq!(restored.map.layout_id(), ml::default_id("ThreeIsland_DunsparceTunnel").unwrap());
    }

    #[test]
    fn continue_tower_onload_reads_saved_temp_before_resume() {
        let mut g = game_on("TrainerTower_Lobby", 9, 8);
        g.vars.set("VAR_TEMP_D", 17);
        g.vars.set("VAR_TEMP_2", 7);
        g.vars.set("VAR_TEMP_0", 1);
        g.clear_flag("FLAG_WORLD_MAP_TRAINER_TOWER_LOBBY");
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut restored = game_on("Route1", 12, 6);
        restored.load_save(&saved);
        assert_eq!(restored.actor.tile(), (9, 8));
        assert_eq!(restored.vars.get("VAR_TEMP_D"), 17, "not replaced by OnTransition getplayerxy");
        assert_eq!(GameMap::block_metatile_id(restored.map.block_at(17, 10)), 0x287,
            "OnLoad opens the barrier from saved TEMP_D");
        assert!(!restored.map.is_blocked(17, 10));
        assert_eq!(restored.vars.get("VAR_TEMP_2"), 0, "native OnResume deliberately resets this slot");
        assert_eq!(restored.vars.get("VAR_TEMP_0"), 1);
        assert!(!restored.has_flag("FLAG_WORLD_MAP_TRAINER_TOWER_LOBBY"));
        assert_eq!(on_field(&restored).count(), 5);
        assert!(restored.script_run.is_none());
    }

    #[test]
    fn continue_resets_safari_without_clearing_unrelated_save_block_state() {
        let mut g = game_on("SafariZone_Center", 24, 28);
        g.safari_active = true;
        g.safari_steps = 12;
        g.set_flag("FLAG_SYS_SAFARI_MODE");
        g.set_flag("FLAG_SYS_USE_STRENGTH");
        g.vars.set("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE", 2);
        g.vars.set("VAR_TEMP_4", 39);
        let saved = SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut restored = game_on("Route1", 12, 6);
        restored.load_save(&saved);
        assert!(!restored.safari_active);
        assert_eq!(restored.safari_steps, 0);
        assert!(!restored.has_flag("FLAG_SYS_SAFARI_MODE"));
        assert_eq!(restored.vars.get("VAR_MAP_SCENE_FUCHSIA_CITY_SAFARI_ZONE_ENTRANCE"), 0);
        assert!(restored.has_flag("FLAG_SYS_USE_STRENGTH"));
        assert_eq!(restored.vars.get("VAR_TEMP_4"), 39);
        assert_eq!(restored.actor.tile(), (saved.x, saved.y));
    }

    #[test]
    fn tower_lobby_transition_uses_destination_and_closes_elevator_barrier() {
        let mut g = game_on("Route1", 12, 6);
        g.enter_map("TrainerTower_Lobby", 17, 9);
        assert!(g.has_flag("FLAG_WORLD_MAP_TRAINER_TOWER_LOBBY"));
        assert_eq!(g.vars.get("VAR_TEMP_D"), 17, "OnTransition reads destination, not old player X");
        assert_eq!(GameMap::block_metatile_id(g.map.block_at(17, 10)), 0x287);
        assert!(!g.map.is_blocked(17, 10));
        for _ in 0..150 {
            idle_frames(&mut g, 1);
            if g.vars.get("VAR_TEMP_D") == 0 && g.script_run.is_none() { break; }
        }
        assert_eq!(g.actor.tile(), (17, 11));
        assert_eq!(g.vars.get("VAR_TEMP_D"), 0);
        assert_eq!(g.vars.get("VAR_TEMP_0"), 1);
        assert_eq!(GameMap::block_metatile_id(g.map.block_at(17, 10)), 0x2B4);
        assert!(g.map.is_blocked(17, 10));
        for n in &mut g.npcs { n.active = false; n.hidden = true; }
        assert!(g.run_map_script_now("TrainerTower_Lobby", "on_return_to_field"));
        assert_eq!(on_field(&g).count(), 5, "native return callback adds all lobby objects");
        g.enter_map("TrainerTower_Lobby", 9, 7);
        assert_eq!(g.vars.get("VAR_TEMP_D"), 9);
        assert_eq!(GameMap::block_metatile_id(g.map.block_at(17, 10)), 0x2B4,
            "normal entrance keeps the barrier shut");
    }

    #[test]
    fn tower_lobby_loss_entry_speaks_once_and_clears_challenge_scene() {
        use firered_data::trainer_tower as tt;
        let mut g = game_on("Route1", 12, 6);
        let mut tw = tt::TowerChallenge::start(tt::CHALLENGE_SINGLE);
        tw.has_lost = true;
        g.tower = Some(tw);
        g.vars.set("VAR_MAP_SCENE_TRAINER_TOWER", 1);
        g.enter_map("TrainerTower_Lobby", 9, 7);
        idle_frames(&mut g, 3);
        assert!(!g.tower.as_ref().unwrap().has_lost, "native challenge status consumes the lost flag");
        assert!(field082_registered_text(&g).is_some());
        assert_eq!(g.script_run.as_ref().unwrap().label, "TrainerTower_Lobby_OnFrame");
        assert_eq!(g.vars.get("VAR_TEMP_0"), 1);
        assert_eq!(g.vars.get("VAR_MAP_SCENE_TRAINER_TOWER"), 1, "scene waits for the receptionist");
        for _ in 0..400 {
            if g.script_run.is_none() { break; }
            press(&mut g, GbButton::A);
            idle_frames(&mut g, 1);
        }
        assert!(g.script_run.is_none());
        assert_eq!(g.actor.tile(), (9, 8));
        assert_eq!(g.vars.get("VAR_MAP_SCENE_TRAINER_TOWER"), 0);
        assert!(g.run_map_script_now("TrainerTower_Lobby", "on_resume"));
        idle_frames(&mut g, 3);
        assert!(g.dialogue.is_none() && g.script_run.is_none(), "resume does not repeat the entry speech");
    }



    #[test]
    fn setobjectxy_moves_live_objects_without_rewriting_templates() {
        let mut g = game_on("TrainerTower_Lobby", 9, 8);
        let idx = g.npcs.iter().position(|n| n.local_id.as_deref() == Some("LOCALID_TOWER_RECEPTIONIST")).unwrap();
        let home = g.npcs[idx].home;
        g.run_stmt_stub("setobjectxy", vec!["LOCALID_TOWER_RECEPTIONIST", "5", "6"]);
        assert_eq!(g.npcs[idx].tile(), (5, 6));
        assert_eq!(g.npcs[idx].home, home);
        assert!(g.object_template_writes.is_empty());
        g.npcs[idx].hidden = true;
        g.run_stmt_stub("setobjectxy", vec!["LOCALID_TOWER_RECEPTIONIST", "6", "7"]);
        assert_eq!(g.npcs[idx].tile(), (6, 7), "invisible active object is moved");
        assert!(g.npcs[idx].hidden, "coordinate write does not reveal the object");
        g.deactivate_object(idx);
        g.run_stmt_stub("setobjectxy", vec!["LOCALID_TOWER_RECEPTIONIST", "4", "3"]);
        assert_eq!(g.npcs[idx].tile(), (6, 7), "inactive object is not moved");
        g.vars.set("VAR_0x8009", 255);
        g.vars.set("VAR_0x800A", 0xffff);
        g.run_stmt_stub("setobjectxy", vec!["VAR_0x8009", "VAR_0x800A", "6"]);
        assert_eq!(g.actor.tile(), (-1, 6), "native s16 coordinates and variable player ID");
        g.run_stmt_stub("setobjectxy", vec!["255", "9", "8"]);
        assert_eq!(g.actor.tile(), (9, 8));
        g.spawn_camera_object();
        g.vars.set("VAR_0x8009", 127);
        g.run_stmt_stub("setobjectxy", vec!["VAR_0x8009", "5", "6"]);
        assert_eq!(g.camera_object, Some((5.0 * MT as f32, 6.0 * MT as f32)));
        g.enter_map("TrainerTower_Lobby", 9, 8);
        let n = g.npcs.iter().find(|n| n.local_id.as_deref() == Some("LOCALID_TOWER_RECEPTIONIST")).unwrap();
        assert_eq!(n.tile(), home, "map reload restores native template coordinates");
    }

    fn set_live_xy_now(g: &mut FireRedGame, target: &'static str) {
        // Single dispatch, without run_stmt_stub's four field frames. This
        // lets the test issue two writes before a movement task gets a turn.
        g.stub_stmt = Some(firered_data::object_scripts::Stmt {
            cmd: "setobjectxy", args: vec![target,"5","6"] });
        let mut run = ScriptRun {ram: Default::default(), engine:ScriptEngine::Legacy, label: "BirthIsland_Harbor_EventScript_Sailor".into(),
            owner: None, frames: vec![("EventScript_ReleaseEnd".into(),0)],
            last_trainer: None, text_pointer: None, wait: ScriptWait::None, delay:0 };
        assert!(matches!(g.step_script(&mut run),ScriptFlow::Continue));
    }

    #[test]
    fn npc_scripted_steps_preserve_spawn_home_and_explicit_template_writes() {
        use firered_data::movement::{Dir,Instruction as I,Speed};
        let mut g = game_on("TrainerTower_Lobby",9,8);
        idle_frames(&mut g,1);
        g.script_lock_all = true;
        let idx = g.npcs.iter().position(|n| n.local_id.as_deref()==Some("LOCALID_TOWER_RECEPTIONIST")).unwrap();
        let home = g.npcs[idx].home;
        let start = g.npcs[idx].tile();
        g.movements.push(MovementTask::new(Some(idx),vec![
            I::Walk{dir:Dir::Left,speed:Speed::Normal},
            I::Walk{dir:Dir::Down,speed:Speed::Normal},I::StepEnd]));
        idle_frames(&mut g,40);
        assert_eq!(g.npcs[idx].tile(),(start.0-1,start.1+1));
        assert_eq!(g.npcs[idx].home,home,"scripted steps never rewrite initialCoords");
        assert!(g.object_template_writes.is_empty());
        let live = g.npcs[idx].tile();
        // Use VarGet's numeric localId to exercise template lookup even when
        // it cannot rely on the old live object's identity/name.
        // SetObjEventTemplateCoords takes u8: VarGet's u16 truncates once.
        g.vars.set("VAR_0x8009",256 + g.npcs[idx].local_id_num);
        g.run_stmt_stub("setobjectxyperm",vec!["VAR_0x8009","5","6"]);
        assert_eq!(g.npcs[idx].tile(),live);
        assert_eq!(g.npcs[idx].home,home);
        g.npcs.remove(idx);
        g.respawn_objects();
        let n = g.npcs.iter().find(|n| n.local_id.as_deref()==Some("LOCALID_TOWER_RECEPTIONIST")).unwrap();
        assert_eq!(n.tile(),(5,6));
        assert_eq!(n.home,(5,6),"template is consumed on spawning a new object");
    }

    #[test]
    fn setobjectxy_clears_only_the_issued_action_and_keeps_queued_movements() {
        use firered_data::movement::{Dir,Instruction as I,Speed};
        for (target, invisible) in [("255", false), ("LOCALID_TOWER_RECEPTIONIST", false),
            ("LOCALID_TOWER_RECEPTIONIST", true), ("127", true)] {
            let mut g = game_on("TrainerTower_Lobby",9,8);
            idle_frames(&mut g,1);
            g.script_lock_all = true;
            let idx = g.npcs.iter().position(|n| n.local_id.as_deref()==Some("LOCALID_TOWER_RECEPTIONIST")).unwrap();
            if invisible && target == "LOCALID_TOWER_RECEPTIONIST" { g.npcs[idx].hidden = true; }
            let seq = vec![I::Walk{dir:Dir::Right,speed:Speed::Normal},
                I::Walk{dir:Dir::Down,speed:Speed::Normal},I::StepEnd];
            let task = match target {
                "255" => MovementTask::new(None,seq),
                "127" => {g.spawn_camera_object(); MovementTask::camera(seq)},
                _ => MovementTask::new(Some(idx),seq),
            };
            let owner = match target {
                "255" => ObjectSlotOwner::Player,
                "127" => ObjectSlotOwner::Camera(g.camera_on_map(g.map.name()).unwrap()),
                _ => ObjectSlotOwner::Npc(idx),
            };
            let slot = g.object_slot_for(owner).unwrap();
            assert!(g.queue_script_movement(task));
            let channel = g.native_movement_channel(slot).unwrap();
            let unissued = g.native_movement_programs.pointers[channel];
            idle_frames(&mut g,4);
            assert!(native_observer_held(&g, owner).unwrap().lerp.is_some());
            let issued = g.native_movement_programs.pointers[channel];
            assert_ne!(issued, unissued, "Task50 advanced the script pointer when it issued RIGHT");
            set_live_xy_now(&mut g,target);
            assert_eq!(g.native_movement_channel(slot), Some(channel), "native retains movement script");
            assert_eq!(g.native_movement_programs.pointers[channel], issued, "coordinate write neither rewinds nor skips native pointer");
            assert!(!g.native_movement_channel_finished(channel));
            let home = g.npcs[idx].home;
            assert_eq!(g.object_held[slot], None);
            assert!(native_observer_held(&g, owner).is_none());
            // A second coordinate write before the task runs must not skip
            // its still-unissued DOWN action.
            set_live_xy_now(&mut g,target);
            assert_eq!(g.npcs[idx].home,home);
            assert_eq!(g.native_movement_programs.pointers[channel], issued, "second write preserves unissued DOWN too");
            idle_frames(&mut g,1);
            let (fx,fy,tx,ty,..) = native_observer_held(&g, owner).unwrap().lerp.unwrap();
            assert_eq!((fx,fy,tx,ty),(80.0,96.0,80.0,112.0),"next action starts at new coordinates");
            idle_frames(&mut g,40);
            assert!(g.native_movement_channel_finished(channel), "waitmovement can finish normally");
            assert_eq!(g.object_held[slot], None);
            match target {
                "255" => assert_eq!(g.actor.tile(),(5,7)),
                "127" => assert_eq!(g.camera_object,Some((80.0,112.0))),
                _ => assert_eq!(g.npcs[idx].tile(),(5,7)),
            }
        }
    }

    #[test]
    fn setobjectxy_preserves_unissued_actions_and_cancels_single_ai_steps() {
        use firered_data::movement::{Dir,Instruction as I,Speed};
        let mut g = game_on("TrainerTower_Lobby",9,8);
        idle_frames(&mut g,1);
        g.script_lock_all = true;
        let idx = g.npcs.iter().position(|n| n.local_id.as_deref()==Some("LOCALID_TOWER_RECEPTIONIST")).unwrap();
        let other = g.npcs.iter().position(|n| n.local_id.as_deref()==Some("LOCALID_TOWER_NURSE")).unwrap();
        g.npcs[idx].walking_to = Some((12,8));
        g.npcs[idx].cooldown = 48;
        g.npcs[idx].walk_in_place = true;
        g.npcs[other].walking_to = Some((12,8));
        let untouched = g.npcs[other].walking_to;
        g.movements.push(MovementTask::new(Some(other),vec![I::Delay(16),I::StepEnd]));
        set_live_xy_now(&mut g,"LOCALID_TOWER_RECEPTIONIST");
        assert!(g.npcs[idx].walking_to.is_none());
        assert!(!g.npcs[idx].walk_in_place);
        assert_eq!(g.npcs[other].walking_to,untouched);
        assert_eq!(g.movements[0].cursor,0);
        g.movements.push(MovementTask::new(Some(idx),vec![I::Walk{dir:Dir::Left,speed:Speed::Normal},I::StepEnd]));
        set_live_xy_now(&mut g,"LOCALID_TOWER_RECEPTIONIST");
        assert_eq!(g.movements[1].cursor,0,"unissued first action is preserved");
        idle_frames(&mut g,40);
        assert_eq!(g.npcs[idx].tile(),(4,6),"first action runs from new coordinates");
    }







    /// M580: the hidden-item flag, the dex mark and the camera shake — the
    /// three "adapter" specials the trigger scripts lean on, each one wired to
    /// the port's own system (the flag table, the dex, the emote/shake task).
    #[test]
    fn hidden_item_flag_seen_mon_and_shake_screen() {
        // `SetHiddenItemFlag` (src/field_specials.c:158-161): `FlagSet` on the
        // id in VAR_0x8004 — Route 10's SUPER POTION spot goes quiet once it
        // is set, exactly as the pickup itself leaves it.
        let mut g = game_on("Route10", 10, 20);
        g.party.clear();
        let flag = firered_data::flags::Flags::shared()
            .num("FLAG_HIDDEN_ITEM_ROUTE10_SUPER_POTION")
            .expect("the spot's own flag");
        assert!(g.has_flag("FLAG_HIDDEN_ITEM_ROUTE10_SUPER_POTION") == false);
        g.vars.set("VAR_0x8004", flag);
        g.run_stmt_stub("special", vec!["SetHiddenItemFlag"]);
        assert!(
            g.has_flag("FLAG_HIDDEN_ITEM_ROUTE10_SUPER_POTION"),
            "the flag the script set is the one the spot reads"
        );
        // The itemfinder's box scan skips a spot whose flag is up (its own
        // `uncollected_hidden_item_at`), so the dig is silent now.
        assert!(
            g.uncollected_hidden_item_at(10, 19, false).is_none(),
            "the spot is taken"
        );

        // `SetSeenMon` (:1537-1540): the national number in VAR_0x8004 is
        // marked seen (`GetSetPokedexFlag(nat, 2)`).
        let mut g = game_on("PalletTown", 5, 6);
        let pidgey = g.pokedex.national_no("PIDGEY").unwrap();
        assert!(!g.dex_seen.iter().any(|s| s == "PIDGEY"));
        g.vars.set("VAR_0x8004", pidgey);
        g.run_stmt_stub("special", vec!["SetSeenMon"]);
        assert!(g.dex_seen.iter().any(|s| s == "PIDGEY"), "seen");

        // `ShakeScreen` (:461-500): VAR_0x8004 vertical, VAR_0x8005
        // horizontal, VAR_0x8006 the number of shakes, VAR_0x8007 how many
        // frames each lasts. Navel Rock's summoning uses (0, 3, 4, 2).
        let mut g = game_on("NavelRock_Base", 5, 5);
        g.vars.set("VAR_0x8004", 0);
        g.vars.set("VAR_0x8005", 3);
        g.vars.set("VAR_0x8006", 4);
        g.vars.set("VAR_0x8007", 2);
        g.run_stmt_stub("special", vec!["ShakeScreen"]);
        let shake = g.camera_shake.clone().expect("the shake task");
        // The stub's own four frames of play already ran the task twice (the
        // flip period is two frames), so what is left is 2 shakes with the pan
        // on its second sign — x = VAR_0x8005, y = VAR_0x8004.
        assert_eq!(shake.duration, 2, "one flip every two frames");
        assert_eq!((shake.x, shake.y), (3, 0), "tXtrans = 0x8005, tYtrans = 0x8004");
        assert_eq!(shake.iterations, 2, "four shakes minus the two already run");
        assert_eq!(shake.pan, (3, 0), "two flips in");
        // Two more flips (4 frames) spend the rest: the last one zeroes the
        // pan and `ScriptContext_Enable`s.
        let idle = InputState::new();
        for _ in 0..4 {
            g.update(&idle);
        }
        assert!(g.camera_shake.is_none(), "four shakes = 8 frames, then done");
        assert!(
            g.sfx.recent().iter().any(|e| e.name == "SE_M_STRENGTH"),
            "the shake's own cue"
        );
    }

    /// M580: the braille box. `braillemessage` prints the slab's own text (the
    /// corpus keeps `.braille "…"` verbatim), `getbraillestringwidth` writes
    /// its width to VAR_0x8004, and `braillemessage_wait`'s cursor helper's
    /// `BrailleCursorToggle` is a no-op (no cursor sprite in the port's box).
    #[test]
    fn braille_message_prints_the_slab() {
        let mut g = game_on("SixIsland_DottedHole_SapphireRoom", 10, 10);
        let slab = firered_data::text_lines::braille("Braille_Text_ABC").expect("ABC slab");
        assert_eq!(slab, "ABC$", "the corpus keeps the terminator");
        g.run_stmt_stub("braillemessage", vec!["Braille_Text_ABC"]);
        assert_eq!(g.braille_window.as_deref(), Some("ABC"), "the slab, byte for byte");
        assert_eq!(g.debug_server_state()["braille"], "ABC", "observe only the live slab");
        assert!(g.dialogue.is_some(), "the box is up");
        let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::rgb(0, 0, 0));
        g.draw_dialogue(&mut fb, g.dialogue.as_ref().unwrap());
        // All three cells must use the original dot art at a 16px pitch,
        // including their shadows and white background, immediately.
        for (i, code) in [1, 5, 3].into_iter().enumerate() {
            for y in 0..16 {
                for x in 0..16 {
                    let color = match firered_data::font::BrailleFont::shade(code, x, y) {
                        1 => 2, 2 => 3, _ => 1,
                    };
                    let rgb = firered_data::text_codes::text_color_rgb(color);
                    let pixel = fb.get_pixel((16 + i * 16 + x) as u32, (121 + y) as u32).unwrap();
                    assert_eq!((pixel.r, pixel.g, pixel.b), (rgb[0], rgb[1], rgb[2]));
                }
            }
        }
        // The width lands in VAR_0x8004 (`ScrCmd_getbraillestringwidth`,
        // src/scrcmd.c:1570-1578) — the three glyphs' own advances.
        g.vars.set("VAR_0x8004", 999);
        g.run_stmt_stub("getbraillestringwidth", vec!["Braille_Text_ABC"]);
        assert_eq!(g.vars.get("VAR_0x8004"), 48, "three 16px braille glyphs");
        // `BrailleCursorToggle` (src/field_specials.c:2478-2492) is the
        // cursor sprite over that box: no-op here, and the script runs on.
        g.run_stmt_stub("special", vec!["BrailleCursorToggle"]);
        assert!(g.dialogue.is_some(), "the box is untouched");
    }

    /// M580: the Vermilion Gym trash cans' `SetVermilionTrashCans` and the
    /// slot machine's two commands, driven through the real dispatch.
    #[test]
    fn trash_cans_and_slot_machine_commands() {
        // `SetVermilionTrashCans` (field_specials.c:552-605): SWITCH1 into
        // VAR_0x8004, its neighbour SWITCH2 into VAR_0x8005 — and the same
        // pair into the port's puzzle state, which is what the beams read.
        let mut g = game_on("VermilionCity_Gym", 4, 19);
        g.run_stmt_stub("special", vec!["SetVermilionTrashCans"]);
        let (a, b) = (g.vars.get("VAR_0x8004"), g.vars.get("VAR_0x8005"));
        assert!((1..=15).contains(&a), "SWITCH1 is a can: {a}");
        assert!((1..=15).contains(&b), "SWITCH2 is a can: {b}");
        assert_eq!(
            g.vermilion_switches,
            (a as u8, b as u8),
            "the port's own switch state follows the script's"
        );
        // SWITCH2 is a grid neighbour: ±1 sideways or ±5 up/down
        // (5x3 grid, can n -> x = 1 + 2*((n-1) % 5)).
        let delta = b as i32 - a as i32;
        assert!(
            matches!(delta, 1 | -1 | 5 | -5),
            "SWITCH2 is one of SWITCH1's neighbours: {a} -> {b}"
        );
        // The puzzle is the ROM's own now: the script path and the hand-written
        // path share `vermilion_switches` and the ROM flag.
        assert!(!g.vermilion_solved());

        // `playslotmachine` + `GetRandomSlotMachineId` (src/scrcmd.c:1980-1987,
        // field_specials.c:387-391): the id comes off the ROM's 22-row table
        // and hands the screen to M525's machine.
        let mut g = game_on("CeladonCity_GameCorner", 4, 6);
        g.bag.add("COIN_CASE", 1);
        g.run_stmt_stub("specialvar", vec!["VAR_RESULT", "GetRandomSlotMachineId"]);
        let id = g.vars.get("VAR_RESULT");
        assert!((id as usize) < 22, "one of sSlotMachineIndices: {id}");
        assert!(g.slots.is_none(), "rolling alone does not sit down");
        g.run_stmt_stub("playslotmachine", vec!["VAR_RESULT"]);
        assert!(g.slots.is_some(), "the machine owns the screen");
        assert_eq!(g.script_overlay_kind(), Some("slots"), "and the script waits");
        assert_eq!(g.debug_server_state()["mode"], "slots");
    }

    /// M580: `trainerbattle_earlyrival` (`asm/macros/event.inc:777-779` →
    /// `TRAINER_BATTLE_EARLY_RIVAL`, `src/battle_setup.c:822-824`): no intro
    /// speech, and `CB2_EndTrainerBattle` (:906-940) answers with a boolean —
    /// TRUE when the *player* was beaten — healing instead of whiting out when
    /// the macro's flags carry `RIVAL_BATTLE_HEAL_AFTER`.
    #[test]
    fn early_rival_battles_skip_the_intro_and_answer_a_boolean() {
        // Oak's lab: `trainerbattle_earlyrival TRAINER_RIVAL_OAKS_LAB_SQUIRTLE,
        // RIVAL_BATTLE_TUTORIAL, …` (PalletTown_ProfessorOaksLab/scripts.inc:
        // 333) — the tutorial flavour, so the loss heals.
        let mut g = game_on("PalletTown_ProfessorOaksLab", 5, 4);
        g.rival_name = "BLUE".into();
        g.run_stmt_stub(
            "trainerbattle_earlyrival",
            vec![
                "TRAINER_RIVAL_OAKS_LAB_SQUIRTLE",
                "RIVAL_BATTLE_TUTORIAL",
                "PalletTown_ProfessorOaksLab_Text_RivalDefeat",
                "Text_RivalVictory",
            ],
        );
        let b = g.battle.as_ref().expect("the rival battle opens");
        assert_eq!(b.trainer_id.as_deref(), Some("RIVAL_OAKS_LAB_SQUIRTLE"));
        assert!(g.dialogue.is_none(), "no intro line before the fight");
        assert_eq!(g.early_rival_battle.as_ref().unwrap().1, 3, "the flags word");
        // Both of the macro's texts reach the battle (M704): the defeat
        // speech (printed when the player wins) and the victory speech
        // (`sTrainerVictorySpeech`, printed when the player loses) — with the
        // `{RIVAL}` placeholder already expanded to the save's rival name.
        assert_eq!(
            b.trainer_defeat_text.as_deref(),
            Some("WHAT?\\nUnbelievable!\\lI picked the wrong POKéMON!"),
            "the rival's defeat line (PalletTown_ProfessorOaksLab_Text_RivalDefeat)"
        );
        assert_eq!(
            b.trainer_win_text.as_deref(),
            Some("BLUE: Yeah!\\nAm I great or what?"),
            "the rival's victory line, {{RIVAL}} expanded"
        );
        assert_eq!(b.trainer_name_only, "BLUE", "the bare {{B_TRAINER1_NAME}}");
        assert_eq!(b.loss_multistring, 1, "RIVAL_BATTLE_TUTORIAL heals after");
        // Win it: the answer is FALSE (the player was not beaten) and the
        // trainer's own flag goes up.
        if let Some(b) = g.battle.as_mut() {
            b.debug_weaken_enemies(1);
        }
        let mut input = InputState::new();
        for _ in 0..4000 {
            mash_frame(&mut g, GbButton::A);
            if g.battle.is_none() {
                break;
            }
        }
        assert!(g.battle.is_none(), "the fight ended");
        assert_eq!(g.vars.get("VAR_RESULT"), 0, "won: not beaten");
        assert!(g.early_rival_battle.is_none(), "settled");
        assert!(g.defeated_trainers.iter().any(|t| t == "RIVAL_OAKS_LAB_SQUIRTLE"));

        // Lose one: VAR_RESULT goes TRUE and the tutorial's HEAL_AFTER puts
        // the party back on its feet instead of the whiteout.
        let mut g = game_on("PalletTown_ProfessorOaksLab", 5, 4);
        g.run_stmt_stub(
            "trainerbattle_earlyrival",
            vec![
                "TRAINER_RIVAL_OAKS_LAB_SQUIRTLE",
                "RIVAL_BATTLE_TUTORIAL",
                "PalletTown_ProfessorOaksLab_Text_RivalDefeat",
                "Text_RivalVictory",
            ],
        );
        if let Some(b) = g.battle.as_mut() {
            b.player.hp = 1;
            b.enemy.attack = 500;
            // Give the rival's mon a deep HP pool: its STRUGGLE recoil is the
            // only thing that can faint it before the player goes down, and a
            // fainted winner skips the recall page.
            b.enemy.max_hp = 200;
            b.enemy.hp = 200;
        }
        let lost = g.battle.as_ref().expect("the rival battle opens again");
        assert_eq!(lost.loss_multistring, 1, "the tutorial's loss heals after");
        assert!(
            lost.trainer_win_text.as_deref().unwrap_or("").contains("Yeah!"),
            "the rival's victory line reaches the battle: {:?}",
            lost.trainer_win_text
        );
        // The loss prints the recall and the boast inside the battle (the
        // pages themselves are covered by battle.rs's own test); a run that
        // never reached them would leave the script with pages pending.
        let mut saw_recall = false;
        let mut seen: Vec<String> = Vec::new();
        let mut input = InputState::new();
        for _ in 0..4000 {
            mash_frame(&mut g, GbButton::A);
            if let Some(b) = g.battle.as_ref() {
                let msg = b.message.join(" | ");
                if !seen.last().map(|l| *l == msg).unwrap_or(false) {
                    seen.push(format!("{msg} [loss={}]", b.printed_loss_pages()));
                }
                if msg.contains(", come back!") {
                    saw_recall = true;
                }
            }
            if g.battle.is_none() {
                break;
            }
        }
        assert!(saw_recall, "the rival recalled its mon before boasting: {seen:?}");
        assert!(g.battle.is_none(), "the fight ended");
        assert_eq!(g.vars.get("VAR_RESULT"), 1, "lost: the player was beaten");
        assert_eq!(
            g.map.name(),
            "PalletTown_ProfessorOaksLab",
            "the tutorial heals in place — no whiteout"
        );
    }

    #[test]
    fn received_item_pages_block_and_resume_the_script_without_duplicate_grants() {
        for command in ["giveitem_msg", "msgreceiveditem"] {
            let mut g = game_on("PalletTown", 10, 10);
            let before = g.bag.count("POTION");
            g.script_lock = true;
            g.stub_stmt = Some(firered_data::object_scripts::Stmt {
                cmd: command,
                args: vec!["Text_TakeSeatStartBattle", "ITEM_POTION", "2", "MUS_LEVEL_UP"],
            });
            // Replace only ExplainStrength's first msgbox; retain its actual
            // release/end tail. Original end alone does not hide Window0.
            let root = "FuchsiaCity_WardensHouse_EventScript_Warden";
            let caller = "FuchsiaCity_WardensHouse_EventScript_ExplainStrength";
            let source = &firered_data::object_scripts::get(root).unwrap().stmts[caller];
            assert_eq!(source.iter().map(|s|s.cmd).collect::<Vec<_>>(),
                ["msgbox", "release", "end"]);
            g.script_run = Some(ScriptRun {ram:Default::default(),
                label: "FuchsiaCity_WardensHouse_EventScript_Warden".to_string(), owner: None,
                frames: vec![(caller.to_owned(), 0)],
                last_trainer: None, wait: ScriptWait::None, delay: 0,
                engine: ScriptEngine::Legacy, text_pointer: None,
            });
            let receipt = field082_read_text(&mut g, command);
            assert_eq!(receipt, "Please take your seat and start\nyour battle.",
                "the caller's original receipt is published before the separate put-away message");
            assert_eq!(g.native_field_message.debug()["source"], "Text_TakeSeatStartBattle");
            let expected = before + if command == "giveitem_msg" { 2 } else { 0 };
            assert_eq!(g.bag.count("POTION"), expected);
            let mut saw_put_away=false;
            for _ in 0..1200 {
                assert_eq!(g.bag.count("POTION"), expected, "waiting cannot grant again");
                if field082_text_now(&g).is_some_and(|text|text.contains("POTION") && text.contains("put")) {
                    saw_put_away=true;break;
                }
                // No confirmation is needed between the receipt's printer /
                // fanfare and Std_PutItemAway; the latter owns the A wait.
                idle_frames(&mut g,1);
            }
            assert!(saw_put_away,"player saw the second message: {}",field082_diagnostic(&g));
            assert_eq!(g.native_field_message.debug()["source"], "Text_PutItemAway");
            assert!(g.script_run.is_some(),"caller waits on the second message");
            assert!(!field082_registered_text(&g).unwrap().contains("STR_VAR"));
            idle_frames(&mut g,180);
            assert!(g.script_run.is_some(),"put-away confirmation retains the caller");
            let _ = drive_scene_pressing(&mut g, 2400);
            assert!(field082_registered_text(&g).is_none());
            assert!(g.script_run.is_none(), "caller completed after both messages");
            assert!(!g.script_lock);
            assert_eq!(g.bag.count("POTION"), before + if command == "giveitem_msg" { 2 } else { 0 });
        }
    }

    #[test]
    fn giveitem_message_forms_accept_variables_and_expand_buffers() {
        for args in [
            vec!["Text_PutItemAway", "ITEM_POTION"],
            vec!["Text_PutItemAway", "VAR_0x8004", "VAR_0x8005"],
            vec!["Text_PutItemAway", "VAR_0x8004", "VAR_0x8005", "MUS_OBTAIN_ITEM"],
        ] {
            let mut g = game_on("PalletTown", 10, 10);
            g.vars.set("VAR_0x8004", item_id_of(&g.items, "POTION"));
            g.vars.set("VAR_0x8005", 3);
            let before = g.bag.count("POTION");
            let amount = if args.len() == 2 { 1 } else { 3 };
            // The caller supplies the receipt's string buffers; the native
            // macro fills them for its separate put-away message later.
            g.run_buffer_command("bufferitemnameplural",&["STR_VAR_2","ITEM_POTION","VAR_0x8005"]);
            g.run_buffer_command("bufferstdstring",&["STR_VAR_3","STDSTRING_ITEMS_POCKET"]);
            g.run_stmt_stub("giveitem_msg", args);
            assert_eq!(g.bag.count("POTION"), before + amount);
            assert_eq!(g.vars.get("VAR_RESULT"), 1);
            assert_eq!(g.vars.get("VAR_0x8000"),item_id_of(&g.items,"POTION"));
            assert_eq!(g.vars.get("VAR_0x8001"),amount);
            let text = field082_read_text(&mut g, "received item expanded buffers");
            assert!(text.contains("POTION"), "buffered item name: {text}");
            assert!(!text.contains("STR_VAR"), "unexpanded buffers: {text}");
        }
        let mut g = game_on("PalletTown", 10, 10);
        let before = g.bag.count("POTION");
        g.run_stmt_stub("msgreceiveditem", vec!["Text_PutItemAway", "ITEM_POTION"]);
        assert_eq!(g.bag.count("POTION"), before, "message alone never grants the item");
        let mut full = game_on("PalletTown", 10, 10);
        full.bag = firered_data::Bag::default();
        assert!(full.bag.add("POTION", 999));
        full.vars.set("VAR_RESULT", 1);
        full.vars.set("VAR_0x8007", 1);
        full.run_stmt_stub("giveitem_msg", vec!["Text_PutItemAway", "ITEM_POTION", "2"]);
        assert_eq!(full.bag.count("POTION"), 999);
        assert_eq!(full.vars.get("VAR_RESULT"), 0);
        assert_eq!(full.vars.get("VAR_0x8007"),1,"native additem leaves unrelated scratch variables intact");
    }

    #[test]
    fn script_warp_argument_forms_preserve_coordinates_and_event_destinations() {
        for op in ["warp", "warpsilent", "setdynamicwarp", "setescapewarp"] {
            for explicit in [false, true] {
                let mut g = game_on("CeladonCity_DepartmentStore_Elevator", 6, 3);
                g.vars.set("VAR_0x8004", 6);
                let args = if explicit {
                    vec!["MAP_CELADON_CITY_DEPARTMENT_STORE_4F", "255", "VAR_0x8004", "1"]
                } else {
                    vec!["MAP_CELADON_CITY_DEPARTMENT_STORE_4F", "VAR_0x8004", "1"]
                };
                g.run_stmt_stub(op, args);
                let expected = Some(("CeladonCity_DepartmentStore_4F".to_string(), 6, 1));
                match op {
                    "setdynamicwarp" => assert_eq!(g.dynamic_warp_dest, expected),
                    "setescapewarp" => assert_eq!(g.escape_warp, expected),
                    _ => { assert_eq!(g.map.name(), "CeladonCity_DepartmentStore_4F"); assert_eq!(g.actor.tile(), (6, 1)); }
                }
            }
        }
        let g = game_on("CeladonCity_DepartmentStore_Elevator", 6, 3);
        let destination = g.registry.get("CeladonCity_DepartmentStore_4F");
        let tile = MapEvents::parse(destination.events_json()).unwrap().warp_tile(0).unwrap();
        assert_eq!(g.script_warp_destination(&["MAP_CELADON_CITY_DEPARTMENT_STORE_4F", "0", "99", "99"]),
            Some(("CeladonCity_DepartmentStore_4F".to_string(), tile.0, tile.1)));
        assert!(g.script_warp_destination(&["MAP_CELADON_CITY_DEPARTMENT_STORE_4F", "254", "1", "1"]).is_none());
        assert!(g.script_warp_destination(&["MAP_CELADON_CITY_DEPARTMENT_STORE_4F"]).is_none());
    }

    /// M580: the elevator chain — `setdynamicwarp` points the `MAP_DYNAMIC`
    /// warp at the chosen floor and the four elevator specials drive the
    /// port's own floor list, window and shake.
    #[test]
    fn elevator_set_dynamic_warp_and_floor_window() {
        let mut g = game_on("CeladonCity_DepartmentStore_Elevator", 6, 3);
        // `setdynamicwarp MAP_CELADON_CITY_DEPARTMENT_STORE_4F, 255, 6, 1`
        // (`ScrCmd_setdynamicwarp`, src/scrcmd.c:819-829; the 255 is the
        // "no warp id" marker the coords replace).
        g.run_stmt_stub(
            "setdynamicwarp",
            vec!["MAP_CELADON_CITY_DEPARTMENT_STORE_4F", "255", "6", "1"],
        );
        assert_eq!(
            g.dynamic_warp_dest,
            Some(("CeladonCity_DepartmentStore_4F".to_string(), 6, 1)),
            "the destination the MAP_DYNAMIC warp will take"
        );
        // `GetElevatorFloor` + `DrawElevatorCurrentFloorWindow`: the floor's
        // own number and the "now on N F" window.
        g.run_stmt_stub("special", vec!["GetElevatorFloor"]);
        // The store's own numbering (src/field_specials.c:889-901): 1F is 4
        // and each floor above adds one, so 4F is 7.
        assert_eq!(g.vars.get("VAR_ELEVATOR_FLOOR"), 7, "4F by the ROM's table");
        g.vars.set("VAR_0x8005", 4);
        g.run_stmt_stub("special", vec!["DrawElevatorCurrentFloorWindow"]);
        assert_eq!(g.elevator_floor_window, Some(4), "the window is up");
        g.run_stmt_stub("special", vec!["CloseElevatorCurrentFloorWindow"]);
        assert_eq!(g.elevator_floor_window, None, "and put away");
        // `InitElevatorFloorSelectMenuPos` answers with the destination's row.
        g.run_stmt_stub("specialvar", vec!["VAR_RESULT", "InitElevatorFloorSelectMenuPos"]);
        // 4F is the store list's *second* row (5F, 4F, 3F, 2F, 1F, EXIT;
        // sElevatorCursorPos 1 for 4F, src/field_specials.c:1003-1006).
        assert_eq!(g.vars.get("VAR_RESULT"), 1, "the store's list opens on 4F");
        // `AnimateElevator`: the car's shake is
        // `sElevatorAnimationDuration[|from - to|]` 3-frame steps.
        g.vars.set("VAR_0x8005", 1);
        g.vars.set("VAR_0x8006", 4);
        g.run_stmt_stub("special", vec!["AnimateElevator"]);
        let shake = g.camera_shake.clone().expect("the car shakes");
        assert_eq!(shake.duration, 3, "one flip every three frames");
        // The budget is `sElevatorAnimationDuration[3]` = 32 flips; the stub's
        // own four frames have already spent one of them.
        assert!(
            (ELEVATOR_SHAKE_DURATION[3] - 2..=ELEVATOR_SHAKE_DURATION[3]).contains(&shake.iterations),
            "three floors' worth of shakes: {}",
            shake.iterations
        );
        assert!(g.sfx.recent().iter().any(|e| e.name == "SE_ELEVATOR"));
        // Riding the pad: the dynamic warp goes where `setdynamicwarp` said.
        // (The elevator's own pad warp is what a step onto (6, 3) fires.)
        let pad = g
            .events
            .warps
            .iter()
            .find(|w| w.dest_map_name.is_none())
            .cloned()
            .expect("the elevator's MAP_DYNAMIC pad warp");
        g.do_warp(&pad);
        assert_eq!(
            g.map.name(),
            "CeladonCity_DepartmentStore_4F",
            "the chosen floor"
        );
        assert_eq!(g.actor.tile(), (6, 1), "its lift pad");
        assert!(g.dynamic_warp_dest.is_some(), "native dynamic warp persists after copying to destination");
    }

    /// Page a running floor-select script out: the "Which floor?" box pages
    /// on A, then `multichoicedefault` comes up (M689/M690).
    fn page_floor_list(g: &mut FireRedGame) {
        for _ in 0..80 {
            if g.multichoice.is_some() {
                return;
            }
            if g.dialogue.is_some() || g.script_run.is_some() {
                press(g, GbButton::A);
            } else {
                idle_frames(g, 1);
            }
        }
        panic!("the floor list never opened");
    }

    /// The pad's own script (M690): face the pad at (0,2), press A, page the
    /// script out. Off the pad the hand-written menu used to answer; it is
    /// gone now.
    fn open_floor_list(g: &mut FireRedGame) {
        g.actor.set_facing(crate::game::Direction::Up);
        press(g, GbButton::A);
        page_floor_list(g);
    }

    /// The car's ride: the choice only aims the `MAP_DYNAMIC` warp
    /// (`setdynamicwarp` + the shake); the door at (2,5) is what carries the
    /// player to the chosen floor's pad.  That tile is an
    /// `MB_SOUTH_ARROW_WARP`, and an arrow warp answers only the pad held in
    /// its own direction (`TryArrowWarp`, src/field_control_avatar.c:826-853):
    /// walk into the car, then hold down.
    fn ride_the_elevator(g: &mut FireRedGame) {
        for _ in 0..240 {
            if g.script_run.is_none() {
                break;
            }
            idle_frames(g, 1);
        }
        g.teleport(1, 5);
        step(g, GbButton::Right, STEP);
        press(g, GbButton::Down);
        pump_warp(g);
    }

    /// Spawn the map's boulders afresh from `boulder_moves` (the template's
    /// chain): the field's own objects are taken away first, because
    /// `respawn_objects` only *adds* what is missing — a fixture that wants
    /// "the boulder a push left here" has to say so the way a fresh spawn
    /// would.
    fn place_boulders_by_chain(g: &mut FireRedGame) {
        let npcs = {
            let state = g.spawn_state(g.actor.tile(), false);
            FireRedGame::spawn_npcs(g.map.name(), &g.events, &state, None).1
        };
        g.npcs = npcs;
    }

    fn boulder_tiles(g: &FireRedGame) -> Vec<(i32, i32)> {
        on_field(g)
            .filter(|n| n.sprite_name == "pushable_boulder")
            .map(|n| n.tile())
            .collect()
    }

    /// M692：Pewter 博物馆的化石画框（`OpenMuseumFossilPic` /
    /// `CloseMuseumFossilPic`，src/script_menu.c:1151-1186）：面朝化石按 A，
    /// 画框立起、台词翻完、框再收回去。两个化石是 bg event，脚本全由执行器跑。
    #[test]
    fn the_museum_fossil_runs_the_roms_picture_box() {
        for (species, y) in [("AERODACTYL", 5), ("KABUTOPS", 8)] {
            let mut g = game_on("PewterCity_Museum_1F", 4, y);
            g.actor.set_facing(crate::game::Direction::Up);
            press(&mut g, GbButton::A);
            assert_eq!(
                g.field_pictures.fossil(),
                Some((species, 10, 3)),
                "the box is up at the script's own (10, 3)"
            );
            until_dialogue(&mut g, 40);
            let text = field082_registered_text(&g).unwrap_or_default();
            assert!(text.contains(species), "the fossil's own line: {text}");
            field029_wait_until(
                &mut g,
                "fossil description reaches its actual confirmation prompt",
                field029_text_ack_due,
            );
            // The box's art is the museum's own picture (not a mon sprite): the
            // 64x64 window at (10, 3) carries the fossil's opaque pixels. The
            // window's field is white, so "not white" is the fossil's ink.
            let mut fb = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::rgb(0, 0, 0),
            );
            g.draw(&mut fb);
            let before_draw = (g.rng.state(), g.rng.calls());
            let displayed = fb.data.clone();
            g.draw(&mut fb);
            assert!(fb.data == displayed, "drawing cannot advance the picture");
            assert_eq!((g.rng.state(), g.rng.calls()), before_draw);
            // CreateWindowFromRect(10,3,8,8) adds one tile to left and top.
            let ink = (32..96)
                .flat_map(|y| (88..152).map(move |x| (x, y)))
                .filter(|&(x, y)| {
                    fb.get_pixel(x, y)
                        .map(|c| (c.r, c.g, c.b) != (247, 247, 239))
                        .unwrap_or(false)
                })
                .count();
            assert!(ink > 500, "the fossil's picture is drawn ({ink} px)");
            field082_capture_color(&mut g, &format!("museum-picture-{species}"));
            field029_drive_until(&mut g, "fossil text closes its picture and releases", |g| {
                g.field_pictures.fossil().is_none()
                    && g.script_run.is_none()
                    && !g.script_lock
                    && !g.script_lock_all
            });
            assert!(g.field_pictures.fossil().is_none(), "the box came down");
            assert!(g.script_run.is_none(), "and the script ended");
            g.draw(&mut fb);
            assert!(
                fb.data != displayed,
                "the closed picture is no longer drawn"
            );
        }
    }

    /// The real BG pad selects a destination; only the exit warp changes maps.
    #[test]
    fn silph_elevator_floor_select() {
        let mut g=game_on("SilphCo_Elevator",0,3);
        field029_tap(&mut g,GbButton::Up);
        field029_tap(&mut g,GbButton::A);
        field029_drive_until(&mut g,"Silph original pad list",|g|
            g.script_overlay_kind()==Some("list_menu"));
        assert!(g.elevator_menu.is_none());
        assert_eq!(script_list_position(&g),(0,0));
        assert_eq!(g.vars.get("VAR_0x8004"),1);
        for _ in 0..7 {field029_tap(&mut g,GbButton::Down);}
        assert_eq!(script_list_position(&g),(7,3));
        field029_tap(&mut g,GbButton::A);
        field029_scene_done(&mut g,"Silph original shake completes");
        assert_eq!(g.map.name(),"SilphCo_Elevator","choice stays inside the car");
        assert_eq!(g.dynamic_warp_dest.as_ref().map(|(m,x,y)|(m.as_str(),*x,*y)),Some(("SilphCo_4F",22,3)));
        assert_eq!(g.vars.get("VAR_ELEVATOR_FLOOR"),7);
        let move_one=|g: &mut FireRedGame,button| {
            let before=g.actor.tile();
            for _ in 0..4 {
                field029_tap(g,button);idle_frames(g,24);
                if g.actor.tile()!=before {return;}
            }
            panic!("Silph approach key failed at {:?}",before);
        };
        move_one(&mut g,GbButton::Down);
        move_one(&mut g,GbButton::Right);
        move_one(&mut g,GbButton::Right);
        assert_eq!(g.actor.tile(),(2,4));
        let mut down=InputState::new();down.press(GbButton::Down);
        for _ in 0..64 {
            g.update(&down);down.begin_frame();
            if g.warp_anim.is_some() {break;}
        }
        assert!(g.warp_anim.is_some(),"dynamic exit must run DoWarp/fade/arrival instead of instant map change; map{} tile{:?}",g.map.name(),g.actor.tile());
        assert_eq!(g.map.name(),"SilphCo_Elevator","departure is still on the source map");
        pump_warp(&mut g);
        assert_eq!(g.map.name(),"SilphCo_4F");
        assert_eq!(g.actor.tile(),(22,4),"Task_ExitDoor walks one tile down from the dynamic warp");
    }

    /// Rocket Hideout elevator: B1F..B4F; picking B2F lands on (28,16).
    #[test]
    fn hideout_elevator_floor_select() {
        let mut g = game_on("RocketHideout_Elevator", 0, 3);
        // The pad's script refuses without the lift key's flag
        // (`goto_if_unset FLAG_CAN_USE_ROCKET_HIDEOUT_LIFT`, scripts.inc:4).
        g.set_flag("FLAG_CAN_USE_ROCKET_HIDEOUT_LIFT");
        field029_open_floor_list(&mut g);
        // The pad's script picks the row for the floor the car is on; a fresh
        // elevator has no dynamic warp yet, so the list opens on B1F.
        let menu = g.multichoice.as_ref().expect("the floor list is up");
        assert_eq!(menu.row_cursor(), 0, "B1F's row");
        field029_tap(&mut g, GbButton::Down); // -> B2F
        field029_tap(&mut g, GbButton::A);
        assert_eq!(
            g.dynamic_warp_dest.as_ref().map(|(m, x, y)| (m.as_str(), *x, *y)),
            Some(("RocketHideout_B2F", 28, 16)),
            "the car is aimed at B2F"
        );
        ride_the_elevator(&mut g);
        assert_eq!(g.map.name(), "RocketHideout_B2F", "warped to B2F");
        assert_eq!(g.actor.tile(), (28, 17), "Task_ExitDoor walks down from the B2F lift pad");
    }

    /// Department Store elevator: the pad opens the floor list (5F first),
    /// picking 4F aims the car at the 4F lift pad (6,1) and the doors carry
    /// the player there; B backs out without moving.
    #[test]
    fn department_store_elevator_floor_select() {
        let mut g = game_on("CeladonCity_DepartmentStore_Elevator", 0, 3);
        field029_open_floor_list(&mut g);
        let menu = g.multichoice.as_ref().expect("the floor list is up");
        assert_eq!(menu.row_cursor(), 0, "the list opens on 5F");
        // The ROM's list runs 5F, 4F, 3F, 2F, 1F, EXIT (MULTICHOICE_DEPT_
        // STORE_ELEVATOR), so 4F is the row *below* the default.
        field029_tap(&mut g, GbButton::Down);
        field029_tap(&mut g, GbButton::A);
        assert_eq!(
            g.dynamic_warp_dest.as_ref().map(|(m, x, y)| (m.as_str(), *x, *y)),
            Some(("CeladonCity_DepartmentStore_4F", 6, 1)),
            "the car is aimed at 4F"
        );
        ride_the_elevator(&mut g);
        assert_eq!(
            g.map.name(),
            "CeladonCity_DepartmentStore_4F",
            "warped to the chosen floor"
        );
        assert_eq!(g.actor.tile(), (6, 2), "Task_ExitDoor walks down from the lift pad");
        // From 4F the same lift pad takes the player back into the elevator.
        g.teleport(6, 2);
        step(&mut g, GbButton::Up, STEP);
        assert_eq!(g.map.name(), "CeladonCity_DepartmentStore_Elevator");
        // B backs out of the list without aiming the car anywhere.
        let mut g2 = game_on("CeladonCity_DepartmentStore_Elevator", 0, 3);
        field029_open_floor_list(&mut g2);
        field029_tap(&mut g2, GbButton::B);
        assert!(g2.multichoice.is_none(), "the list closed");
        ride_the_elevator(&mut g2);
        assert_eq!(
            g2.map.name(),
            "CeladonCity_DepartmentStore_Elevator",
            "B left the car where it was"
        );
    }

    /// The Center's heal animation (M647/M649): `FldEff_PokecenterHeal` places
    /// a ball every 25 frames with `SE_BALL`, holds a 32-frame beat after the
    /// *last* one, then plays `MUS_HEAL` while the balls flash in four phases
    /// (`MultiplyInvertedPaletteRGBComponents`) and the counter's monitor
    /// flickers; the nurse's script `waitfieldeffect` holds until the fanfare
    /// is over.
    #[test]
    fn the_center_heal_places_balls_then_plays_the_fanfare() {
        let mut g = game_on("Route4_PokemonCenter_1F", 7, 4);
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]));
        assert!(g.run_field_effect("FLDEFF_POKECENTER_HEAL"), "the effect runs");
        let h = g.poke_heal.expect("the animation is up");
        assert_eq!(h.total, 2, "one ball per party member (the starter + PIDGEY)");
        assert_eq!(h.frame, 0);
        let mut input = InputState::new();
        let mut advance = |g: &mut FireRedGame, input: &mut InputState, to: u32| {
            while g.poke_heal.is_some_and(|h| h.frame < to) {
                input.begin_frame();
                g.update(input);
            }
        };
        // Frame 0 places the first ball (PlaceBalls' `sTimer == 0` branch).
        advance(&mut g, &mut input, 1);
        assert_eq!(g.poke_heal.unwrap().placed, 1, "the first ball lands at once");
        // `PlaceBalls` lands the first at once and the next 25 frames after
        // *that* — the effect's own frame 25.
        advance(&mut g, &mut input, 25);
        assert_eq!(g.poke_heal.unwrap().placed, 2, "ball two at frame 25");
        // The 32-frame beat runs from the *last* ball (25 + 32 = 57), not from
        // the first (M649: this used to be 25 * 2 + 32 = 82).
        let h = g.poke_heal.unwrap();
        assert_eq!((h.last_ball_frame(), h.fanfare_frame()), (25, 57));
        assert!(g.sfx.fanfare_busy_until().is_none(), "no fanfare at frame 25");
        advance(&mut g, &mut input, 57);
        assert!(g.sfx.fanfare_busy_until().is_some(), "MUS_HEAL starts at frame 57");
        // The monitor comes up the frame after the fanfare — the task reads the
        // glow sprite's state a frame behind (`WaitForBallPlacement`) — and
        // then holds `sAnim_Flicker`'s own frame lengths.
        assert_eq!(g.poke_heal.unwrap().monitor_art(), None, "still hidden at 57");
        advance(&mut g, &mut input, 58);
        assert_eq!(g.poke_heal.unwrap().monitor_art(), Some(1), "picture 1 at t = 33");
        advance(&mut g, &mut input, 63);
        assert_eq!(g.poke_heal.unwrap().monitor_art(), Some(2), "5 frames a step");
        advance(&mut g, &mut input, 68);
        assert_eq!(g.poke_heal.unwrap().monitor_art(), Some(3));
        advance(&mut g, &mut input, 75);
        assert_eq!(g.poke_heal.unwrap().monitor_art(), Some(2), "7 frames on picture 3");
        advance(&mut g, &mut input, 85);
        assert_eq!(g.poke_heal.unwrap().monitor_art(), Some(0), "…and back to 0");
        advance(&mut g, &mut input, 90);
        assert_eq!(g.poke_heal.unwrap().monitor_art(), Some(1), "loop 2 starts over at 1");
        // The flash (`FlashFirstThree`): five palette entries, each read at its
        // own counter offset, rotating every 8 frames; entry 7 is never written.
        // The lock-step state (`FlashLast`) takes over 96 frames in.
        advance(&mut g, &mut input, 154);
        let h = g.poke_heal.unwrap();
        assert_eq!(h.glow_phase(8), Some(0), "t = 129: the lock-step flash");
        assert_eq!(
            [h.glow_phase(6), h.glow_phase(2), h.glow_phase(5), h.glow_phase(3)],
            [Some(0); 4],
            "…all five entries in lock step"
        );
        advance(&mut g, &mut input, 177);
        assert_eq!(g.poke_heal.unwrap().glow_phase(8), Some(3), "t = 152 restores them");
        advance(&mut g, &mut input, 178);
        assert_eq!(g.poke_heal.unwrap().glow_phase(8), None, "the flash is over at t = 153");
        // `ANIMCMD_LOOP(3)` is four passes of 32 frames (the ROM probe's blank
        // passes land at t = 60, 92, 124, 156), so the monitor is up to t = 160.
        advance(&mut g, &mut input, 185);
        assert_eq!(g.poke_heal.unwrap().monitor_art(), Some(0), "last frame of the fourth pass");
        advance(&mut g, &mut input, 186);
        assert_eq!(g.poke_heal.unwrap().monitor_art(), Some(0), "ANIMCMD_END retains the last image");
        advance(&mut g, &mut input, 187);
        assert_eq!(g.poke_heal.unwrap().monitor_art(), None, "the next sprite callback frees it");
        // The 30-frame tail after the last write, then the ball sprites free
        // themselves (`SpriteCB_PokeballGlow`: `sState > 4`).
        advance(&mut g, &mut input, 206);
        assert!(g.poke_heal.unwrap().balls_visible(), "balls up at t = 181");
        advance(&mut g, &mut input, 207);
        assert!(!g.poke_heal.unwrap().balls_visible(), "gone at t = 182");
        // `WaitForSound`'s own check only starts at t = 184, so past it the
        // fanfare is what holds the script; it ends 160 frames in
        // (`sFanfares`: FANFARE_HEAL, src/sound.c:55), i.e. at t = 192.
        advance(&mut g, &mut input, 209);
        assert!(g.poke_heal.is_some(), "the fanfare still holds the wait");
        assert!(g.sfx.fanfare_busy_until().is_some(), "…and it is still playing");
        let mut last = 0;
        while let Some(h) = g.poke_heal {
            last = h.frame;
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(last, 217, "WaitForSound advances at 57 + 160; the next task removes the effect");
    }

    /// The Hall of Fame's record (M790): `FldEff_HallOfFameRecord` is the
    /// Poké Center's machine with its own three constants — the balls land at
    /// (117, 60), `playHealSe` is FALSE (no `MUS_HEAL`), and a *visible* 16x16
    /// screen appears at (120, 25) when the balls are placed, playing
    /// `sAnim_HofMonitor`: three 48-frame passes of six pictures, then
    /// `FRAME(1,8) FRAME(0,8)` and the `ANIMCMD_END` that frees it.
    #[test]
    fn the_hall_of_fame_record_runs_its_own_ball_chain() {
        let mut g = game_on("PokemonLeague_HallOfFame", 6, 5);
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]));
        assert!(g.run_field_effect("FLDEFF_HALL_OF_FAME_RECORD"), "the record runs");
        let h = g.poke_heal.expect("the animation is up");
        assert_eq!(h.kind, HealEffect::HallOfFame);
        assert_eq!(h.ball_origin(), (117, 60), "`tFirstBallX`/`tFirstBallY`");
        assert!(!h.plays_fanfare(), "playHealSe is FALSE");
        assert_eq!(h.total, 2, "one ball per party member");
        let mut input = InputState::new();
        let mut advance = |g: &mut FireRedGame, input: &mut InputState, to: u32| {
            while g.poke_heal.is_some_and(|h| h.frame < to) {
                input.begin_frame();
                g.update(input);
            }
        };
        advance(&mut g, &mut input, 1);
        assert_eq!(g.poke_heal.unwrap().placed, 1, "the first ball lands at once");
        advance(&mut g, &mut input, 25);
        assert_eq!(g.poke_heal.unwrap().placed, 2, "ball two 25 frames later");
        assert_eq!(g.poke_heal.unwrap().fanfare_frame(), 57, "the same beat from the last ball");
        // The beat passes without a fanfare: `TryPlaySe` still advances the
        // glow sprite (`sPlayHealSe` only decides the sound).
        advance(&mut g, &mut input, 57);
        assert!(
            g.sfx.fanfare_busy_until().is_none(),
            "no MUS_HEAL for the record"
        );
        assert_eq!(g.poke_heal.unwrap().monitor_art(), None, "the beat is still running at t = 32");
        // `CreateHofMonitorSprite(120, 25)` lands the frame the Center's
        // monitor would start flickering, and `sAnim_HofMonitor` holds picture
        // 3 for 8 frames first.
        advance(&mut g, &mut input, 58);
        assert_eq!(g.poke_heal.unwrap().monitor_art(), Some(3), "picture 3 at t = 33");
        advance(&mut g, &mut input, 66);
        assert_eq!(g.poke_heal.unwrap().monitor_art(), Some(2), "8 frames a picture");
        advance(&mut g, &mut input, 74);
        assert_eq!(g.poke_heal.unwrap().monitor_art(), Some(1));
        advance(&mut g, &mut input, 82);
        assert_eq!(g.poke_heal.unwrap().monitor_art(), Some(0));
        advance(&mut g, &mut input, 90);
        assert_eq!(g.poke_heal.unwrap().monitor_art(), Some(1), "back up the body");
        advance(&mut g, &mut input, 98);
        assert_eq!(g.poke_heal.unwrap().monitor_art(), Some(2));
        // `ANIMCMD_LOOP(2)` loops back to the *top* of the table (no earlier
        // LOOP to stop at), so pass two starts on picture 3 again 48 frames in.
        advance(&mut g, &mut input, 106);
        assert_eq!(g.poke_heal.unwrap().monitor_art(), Some(3), "pass two at t = 81");
        // Three passes end at t = 176; the two closing frames follow —
        // `FRAME(1,8)` from t = 177, `FRAME(0,8)` from t = 185, which is also
        // the frame the task leaves the active list (the balls are done and
        // there is no fanfare to wait for). The monitor is its own sprite and
        // keeps its last picture up for those 8 frames.
        advance(&mut g, &mut input, 202);
        assert_eq!(g.poke_heal.unwrap().monitor_art(), Some(1), "the closing FRAME(1,8)");
        advance(&mut g, &mut input, 210);
        let h = g.poke_heal.expect("the monitor outlives the task");
        assert_eq!(h.monitor_art(), Some(0), "the closing FRAME(0,8)");
        assert!(!h.effect_active(), "…and the effect is off the active list at t = 185");
        advance(&mut g, &mut input, 217);
        assert_eq!(g.poke_heal.unwrap().monitor_art(), Some(0), "its last frame is t = 192");
        advance(&mut g, &mut input, 218);
        assert_eq!(g.poke_heal.unwrap().monitor_art(), Some(0), "ANIMCMD_END retains the last image");
        advance(&mut g, &mut input, 219);
        assert!(g.poke_heal.is_none(), "the next callback reads animEnded and frees the screen");
    }

    /// A step must never ask a sheet for art it does not hold (M652): the
    /// nurse's sheet is four stills and the ROM's pic table sends her walk
    /// pictures to her west still, so the walk-in-place shows that still —
    /// while `SpriteSheet::pixel` past the sheet's width draws *nothing*, which
    /// would drop her off the screen for the whole heal.
    #[test]
    fn a_step_on_a_four_frame_sheet_keeps_the_sprite_up() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("ViridianCity_PokemonCenter_1F", 7, 4);
        // Her walk-in-place is the heal's own `applymovement`
        // (`EventScript_PkmnCenterNurse_TakeAndHealPkmn`): mark the step the way
        // the script engine does and compare the head row against the still.
        let nurse = g
            .npcs
            .iter()
            .position(|n| n.sprite_name == "nurse")
            .expect("the Center's nurse");
        let shot = |g: &mut FireRedGame| {
            let mut fb = FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::rgb(0, 0, 0),
            );
            g.draw(&mut fb);
            fb
        };
        let still = shot(&mut g);
        g.npcs[nurse].script_step = true;
        g.npcs[nurse].walk_parity = false;
        let stepping = shot(&mut g);
        let box_diff = |a: &FrameBuffer, b: &FrameBuffer, x0: usize, x1: usize, y0: usize, y1: usize| {
            let mut n = 0;
            for y in y0..y1 {
                for x in x0..x1 {
                    let o = (y * SCREEN_W as usize + x) * 4;
                    if a.data[o..o + 3] != b.data[o..o + 3] {
                        n += 1;
                    }
                }
            }
            n
        };
        assert_eq!(
            box_diff(&still, &stepping, 108, 132, 16, 56),
            0,
            "the four-frame sheet keeps her still for the step"
        );
    }

    /// The script and bag paths reach the party page directly
    /// (`ChoosePartyMon`, "use on which"): there is no START menu to dim, so
    /// only `ShowPartyMenu`'s own black blend and fade-in run — the same
    /// 28-frame load as the START menu's row, then the page's fade-in, and no
    /// input lands anywhere in it (M651).
    #[test]
    fn the_script_party_pick_fades_in_over_the_same_load() {
        let mut g = game_on("PalletTown", 8, 9);
        g.open_party_pick(crate::battle::PartyPick::MoveDeleter, "");
        let mut input = InputState::new();
        let entry = |g: &FireRedGame| g.menu.as_ref().and_then(|m| m.menu_entry);
        assert!(entry(&g).is_some(), "the load runs");
        let mut frames = 0;
        let mut pressed = 0;
        while entry(&g).is_some() {
            input.begin_frame();
            input.press(GbButton::A); // swallowed: the ROM's gate is the fade
            g.update(&input);
            input.begin_frame();
            frames += 1;
            pressed += 1;
            assert!(frames < 80, "the entry lands");
        }
        assert!(
            (36..=38).contains(&frames),
            "28 frames of load + the party page's 8-frame fade-in ({frames})"
        );
        assert!(pressed > 0);
        assert!(matches!(
            g.menu.as_ref().map(|m| m.state),
            Some(crate::battle::MenuState::Party)
        ));
        assert!(
            g.menu.as_ref().is_some_and(|m| m.party_pick.is_some()),
            "the pick itself is still waiting for the player"
        );
    }

    /// The party page's own entry (M650): the START menu fades the screen to
    /// black (`FadeScreen(FADE_TO_BLACK, 0)`), the party screen's loaders hold
    /// it black and then the page fades in — the ladder, frame for frame,
    /// against the ROM's own (tools/mgba/party_probe.lua,
    /// docs/regression-m650). No input lands anywhere in it.
    #[test]
    fn the_party_page_fades_in_over_its_own_load() {
        let mut g = game_on("PalletTown", 8, 9);
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "POKéMON");
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::A);
        g.update(&input);
        input.release(GbButton::A);
        let entry = |g: &FireRedGame| g.menu.as_ref().and_then(|m| m.menu_entry);
        assert_eq!(
            entry(&g),
            Some(crate::battle::MenuEntry::FadeOut(
                crate::battle::EntryPage::Party
            )),
            "the START menu's own fade-out starts"
        );
        // The whole ladder, sampled before each frame: the fade-out's ladder
        // (16 steps of `deltaY` 2, one half of the palettes at a time), the
        // load's black hold, then the fade-in's four steps of `deltaY` 4.
        let mut ladder = vec![g.menu.as_ref().unwrap().fade_y()];
        let mut states = Vec::new();
        let mut black = 0;
        for _ in 0..80 {
            let Some(m) = g.menu.as_ref() else { break };
            let (y, state) = (m.fade_y(), m.state);
            if y == 16 {
                black += 1;
            }
            if *ladder.last().unwrap() != y {
                ladder.push(y);
            }
            states.push(state);
            if entry(&g).is_none() {
                break;
            }
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(
            ladder,
            vec![0, 2, 4, 6, 8, 10, 12, 14, 16, 12, 8, 4, 0],
            "the fade-out, the black hold and the fade-in run in that order"
        );
        assert!(
            (28..=31).contains(&black),
            "the loaders hold the screen black for the ROM's 28 frames ({black} here)"
        );
        assert!(
            states.iter().any(|s| matches!(s, crate::battle::MenuState::Party)),
            "the page itself is up under the fade-in"
        );
    }

    /// The bag page's own entry (M651): the START menu fades the screen to
    /// black (`FadeScreen(FADE_TO_BLACK, 0)`), the bag's `LoadBagMenuGraphics`
    /// holds it black and `ShowBagOrBeginWin0OpenTask` fades the page up from
    /// it — the ladder, frame for frame, against the ROM's own
    /// (tools/mgba/bag_probe.lua, docs/regression-m651). The whole sequence
    /// eats input, and the fade-in walks `deltaY` 2 where the party page walks
    /// `deltaY` 4 (src/item_menu.c:924 against src/party_menu.c:597), so its
    /// ladder is twice as long.
    #[test]
    fn the_bag_page_fades_in_over_its_own_load() {
        let mut g = game_on("PalletTown", 8, 9);
        press(&mut g, GbButton::Start);
        menu_cursor_to(&mut g, "BAG");
        let mut input = InputState::new();
        input.begin_frame();
        input.press(GbButton::A);
        g.update(&input);
        input.release(GbButton::A);
        let entry = |g: &FireRedGame| g.menu.as_ref().and_then(|m| m.menu_entry);
        assert_eq!(
            entry(&g),
            Some(crate::battle::MenuEntry::FadeOut(crate::battle::EntryPage::Bag)),
            "the START menu's own fade-out starts"
        );
        // The whole ladder, sampled before each frame: the fade-out's 16 steps
        // of `deltaY` 2, the bag's own black hold, then the fade-in's eight
        // steps of `deltaY` 2. B is held down on every one of those frames —
        // the ROM's gate is `gPaletteFade.active` itself, so none of it lands.
        let mut ladder = vec![g.menu.as_ref().unwrap().fade_y()];
        let mut states = Vec::new();
        let mut black = 0;
        for _ in 0..90 {
            let Some(m) = g.menu.as_ref() else { break };
            let (y, state) = (m.fade_y(), m.state);
            if y == 16 {
                black += 1;
            }
            if *ladder.last().unwrap() != y {
                ladder.push(y);
            }
            states.push(state);
            if entry(&g).is_none() {
                break;
            }
            input.begin_frame();
            input.press(GbButton::B);
            g.update(&input);
        }
        assert_eq!(
            ladder,
            vec![0, 2, 4, 6, 8, 10, 12, 14, 16, 14, 12, 10, 8, 6, 4, 2, 0],
            "the fade-out, the black hold and the fade-in run in that order"
        );
        assert!(
            (14..=17).contains(&black),
            "the loaders hold the screen black for the ROM's 14 frames ({black} here)"
        );
        assert!(
            states.iter().any(|s| matches!(s, crate::battle::MenuState::Bag)),
            "the page itself is up under the fade-in"
        );
        assert_eq!(
            g.menu.as_ref().map(|m| m.state),
            Some(crate::battle::MenuState::Bag),
            "the B presses never reached the page: the menu is open on BAG"
        );
    }

    /// The monitor's anim table and the loop length must agree: `sAnim_Flicker`'s
    /// six pictures run 5 + 5 + 7 + 5 + 5 + 5 = 32 frames a pass, four passes.
    #[test]
    fn the_monitor_anim_is_32_frames_a_pass() {
        let pass: u32 = PokeHeal::MONITOR_STEPS.iter().map(|(_, len)| *len).sum();
        assert_eq!(pass, PokeHeal::MONITOR_LOOP);
        assert_eq!(PokeHeal::MONITOR_LOOP * PokeHeal::MONITOR_LOOPS, 128);
    }

    /// The heal's ball layout for a full party (M652 measured it on the ROM):
    /// one 8x8 ball every 25 frames, each at (89, 32) + `sPokeballCoordOffsets`,
    /// drawn in placement order so the later ones sit on top — the third ball
    /// covers the first's lower rows. Six balls use the table's six offsets.
    #[test]
    fn the_center_heal_lays_out_six_balls() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route4_PokemonCenter_1F", 7, 4);
        for name in ["PIDGEY", "RATTATA", "CATERPIE", "WEEDLE", "SPEAROW"] {
            g.party.push(firered_data::Mon::new(&g.pokedex, name, 5, &["TACKLE"]));
        }
        assert_eq!(g.party.len(), 6, "a full party");
        assert!(g.run_field_effect("FLDEFF_POKECENTER_HEAL"), "the effect runs");
        let mut input = InputState::new();
        // The sixth ball lands at t = 125 (the effect's own frame 125); its
        // flash runs t = 158..277 from there, so sample after it, while the
        // balls are still up (they free at 307).
        while g.poke_heal.is_some_and(|h| h.frame < 285) {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(g.poke_heal.unwrap().placed, 6, "one ball per member");
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let px = |x: u32, y: u32| fb.get_pixel(x, y).map(|c| (c.r, c.g, c.b));
        // Each ball's own art puts its shade-5 pixels on its top-left + (3, 1)
        // and + (4, 1) — the ROM's own reading (docs/regression-m652).
        for (i, (ox, oy)) in PokeHeal::BALL_OFFSETS.iter().enumerate() {
            let (x, y) = (89 + ox, 32 + oy);
            assert_eq!(
                px((x + 3) as u32, (y + 1) as u32),
                Some((156, 24, 24)),
                "ball {} at ({x}, {y})",
                i + 1
            );
        }
    }

    /// Where the heal's two sprites land (M649): `FldEff_PokecenterHeal`
    /// leaves `coordOffsetEnabled` FALSE, so the engine draws them in *screen*
    /// space (src/sprite.c:339-355) — they do not ride the camera — and their
    /// (93, 36) / (128, 24) anchors are the sprites' centres, half a sprite in
    /// from the top-left corners (`centerToCornerVec`, :141-161). Both numbers
    /// were read off the real ROM's frames (docs/regression-m649,
    /// tools/mgba/heal_probe.lua): with the flash over, the ball's pixels from
    /// (92, 33) on are the palette's 5 / 8 / 7 / 6 in that order.
    #[test]
    fn the_center_heal_draws_its_balls_where_the_rom_does() {
        let mut g = game_on("ViridianCity_PokemonCenter_1F", 7, 4);
        g.teleport(7, 4);
        assert!(g.run_field_effect("FLDEFF_POKECENTER_HEAL"), "the effect runs");
        let mut input = InputState::new();
        let shot = |g: &mut FireRedGame| {
            let mut fb = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(
                    SCREEN_W as u32,
                    SCREEN_H as u32,
                ),
                Rgba::rgb(0, 0, 0),
            );
            g.draw(&mut fb);
            fb
        };
        let px = |fb: &FrameBuffer, x: usize, y: usize| {
            let i = (y * SCREEN_W as usize + x) * 4;
            [fb.data[i], fb.data[i + 1], fb.data[i + 2]]
        };
        let advance = |g: &mut FireRedGame, input: &mut InputState, to: u32| {
            while g.poke_heal.is_some_and(|h| h.frame < to) {
                input.begin_frame();
                g.update(input);
            }
        };
        // t = 40: the monitor is up (its first picture, which lands at t = 33).
        advance(&mut g, &mut input, 40);
        let with_monitor = shot(&mut g);
        // t = 170: the flash is over (it ends at 152) and the balls are still
        // on the machine (they free at 182), so they are at their base colours.
        advance(&mut g, &mut input, 170);
        let after = shot(&mut g);
        assert_eq!(px(&after, 92, 33), [156, 24, 24], "the ball's top-left is (89, 32)");
        assert_eq!(px(&after, 93, 33), [156, 24, 24]);
        assert_eq!(px(&after, 91, 34), [255, 255, 255], "…the 8 of the art's row 2");
        assert_eq!(px(&after, 92, 34), [255, 123, 123]);
        assert_eq!(px(&after, 93, 34), [255, 0, 0]);
        assert_eq!(px(&after, 94, 34), [156, 24, 24]);
        assert_eq!(px(&after, 90, 35), [107, 115, 115], "…and its darkest row");
        // The monitor's own box: nothing outside (112, 16)..(143, 31) may
        // change between the flicker and its absence — the wall band above the
        // nurse, who sits below y = 36 in both frames.
        let mut outside = Vec::new();
        let mut inside = 0;
        for y in 8..34usize {
            for x in 100..170usize {
                if px(&with_monitor, x, y) != px(&after, x, y) {
                    if (112..144).contains(&x) && (16..32).contains(&y) {
                        inside += 1;
                    } else {
                        outside.push((x, y));
                    }
                }
            }
        }
        assert!(inside > 20, "the monitor itself is drawn ({inside} pixels)");
        assert!(
            outside.is_empty(),
            "nothing changes outside the monitor's box: {outside:?}"
        );
        // Neither sprite rides the camera: scrolling the map under them (a
        // teleport moves the field camera, `coordOffsetEnabled` is FALSE here)
        // leaves them exactly where they were.
        let before = (g.camera.position.x, g.camera.position.y);
        g.teleport(7, 8);
        assert_ne!((g.camera.position.x, g.camera.position.y), before, "the camera moves");
        let scrolled = shot(&mut g);
        assert_eq!(px(&scrolled, 92, 33), [156, 24, 24], "the ball stays put");
    }

    /// The flash's own phase table (M649): at t = 33 the counter is 0 and
    /// entry 8 sits three phases ahead of it (`sPokeballGlowReds`) — the wave
    /// rotates once every 32 frames, three times, before the lock-step flash.
    #[test]
    fn the_center_heal_flashes_its_five_palette_entries() {
        let mut g = game_on("Route4_PokemonCenter_1F", 7, 4);
        assert!(g.run_field_effect("FLDEFF_POKECENTER_HEAL"), "the effect runs");
        let mut input = InputState::new();
        // One party member: the beat runs from *its* ball (frame 0), so the
        // flash starts at frame 32 and the lock-step state at 128.
        while g.poke_heal.is_some_and(|h| h.frame < 33) {
            input.begin_frame();
            g.update(&input);
        }
        let h = g.poke_heal.unwrap();
        assert_eq!(h.total, 1);
        assert_eq!(h.frame, 33);
        assert_eq!(
            [
                h.glow_phase(8),
                h.glow_phase(6),
                h.glow_phase(2),
                h.glow_phase(5),
                h.glow_phase(3)
            ],
            [Some(3), Some(2), Some(1), Some(0), Some(0)],
            "counter 0: entry 8 lags, 5 and 3 lead"
        );
        assert_eq!(h.glow_phase(7), None, "entry 7 is not one of the five");
        assert_eq!(h.glow_phase(0), None, "nor is the transparent one");
        while g.poke_heal.is_some_and(|h| h.frame < 41) {
            input.begin_frame();
            g.update(&input);
        }
        let h = g.poke_heal.unwrap();
        assert_eq!(
            [
                h.glow_phase(8),
                h.glow_phase(6),
                h.glow_phase(2),
                h.glow_phase(5),
                h.glow_phase(3)
            ],
            [Some(0), Some(3), Some(2), Some(1), Some(1)],
            "counter 1: the whole wave is one step on"
        );
        while g.poke_heal.is_some_and(|h| h.frame < 32 + 32 * 3 + 1) {
            input.begin_frame();
            g.update(&input);
        }
        let h = g.poke_heal.unwrap();
        assert_eq!(h.frame, 129, "t = 129: `FlashLast` takes over");
        assert_eq!(
            [
                h.glow_phase(8),
                h.glow_phase(6),
                h.glow_phase(2),
                h.glow_phase(5),
                h.glow_phase(3)
            ],
            [Some(0); 5],
            "all five entries in lock step"
        );
    }

    /// The storage system's own repeat: `ResetForPokeStorage` drops the
    /// global's start delay to 20 (pokemon_storage_system_tasks.c:469, and
    /// never restores it — the naming screen's 16 leak all over again) while
    /// the cursor reads are `JOY_REPT`. A held D-pad therefore walks the box
    /// grid, first step after 20 frames and every 5 after that.
    #[test]
    fn the_pc_storage_repeats_at_its_own_delay() {
        init_keys();
        assert_eq!(key_repeat_start_delay(), 40);
        let mut g = game_on("Route4_PokemonCenter_1F", 11, 2);
        enter_pc_boxes(&mut g);
        assert_eq!(key_repeat_start_delay(), 20, "ResetForPokeStorage's global poke");
        let mut input = InputState::new();
        let mut accepted = Vec::new();
        for frame in 1..=45 {
            input.begin_frame();
            input.press(GbButton::Down);
            let was_main = pc_state(&g)["task"] == "Main";
            g.update(&input);
            if was_main && pc_state(&g)["task"] == "Movement" { accepted.push(frame); }
        }
        // Six movement callbacks plus the completion-observation callback own
        // input. The repeats at 26/36 occur while the task is still moving.
        assert_eq!(accepted, vec![1, 21, 31, 41], "fresh edge, 20-frame delay, 5-frame repeat");
        assert_eq!(pc_state(&g)["slot"].as_u64(), Some(18), "only completed moves commit the physical cell");
        assert_eq!(pc_state(&g)["steps"].as_u64(), Some(2), "the fourth six-frame move is still running");
        init_keys();
    }

    /// M886：存储屏底下那几件的落位与帧号 —— 每帧漂移半像素的底纹（`ScrollBackground`）、
    /// 手形光标的两副 30 帧姿态、它的影子、箱子名的居中公式，以及底图里那几件
    /// 静态件（波形的「off」两帧、两只箱子滚动箭头）。数值全部照真机那一帧核出来
    /// （docs/regression-m886/notes.md）。
    #[test]
    fn the_storage_page_draws_the_drifting_plane_the_hand_and_the_name() {
        fn px(fb: &FrameBuffer, x: usize, y: usize) -> [u8; 3] {
            let i = (y * SCREEN_W as usize + x) * 4;
            [fb.data[i], fb.data[i + 1], fb.data[i + 2]]
        }
        init_keys();
        let mut g = game_on("Route4_PokemonCenter_1F", 11, 2);
        // The scene's own state: an empty party, so the cursor opens on box
        // slot 0 (`InitCursor`: withdraw mode puts the area in the box).
        g.party.clear();
        press(&mut g, GbButton::Up); // face the terminal above (11,1)
        press(&mut g, GbButton::A);
        assert!(g.pc_menu.is_some(), "PC terminal opens");
        for _ in 0..5 {
            press(&mut g, GbButton::A); // M891's chain to the root menu's row 0
        }
        pump_pc_entry(&mut g); // the storage screen's 54-frame turn-on (M654)
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 1, "the storage page");
        assert_eq!(
            g.pc_menu.as_ref().unwrap().storage_frame,
            PC_CRT_FRAMES,
            "the screen's own clock starts with the page's palette swap and \
             runs through the sweep"
        );
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(
                SCREEN_W as u32,
                SCREEN_H as u32,
            ),
            Rgba::rgb(0, 0, 0),
        );
        // Drift 0: the plane's tile row 0 sits on the screen's row 0 (the
        // backdrop is alpha 0 there — the plane shows through).
        g.pc_menu.as_mut().unwrap().storage_frame = 0;
        g.draw(&mut fb);
        for x in 0..8usize {
            assert_eq!(px(&fb, x, 0), pc_source_rgb([255, 222, 206]), "the plane's row 0 at x {x}");
        }
        // Two frames in `ScrollBackground()` has added half a pixel twice: the
        // 16-colour BG rounds that to one pixel of drift, +x and -y, which is
        // the tile's row 31 shifted one column along.
        let mut input = InputState::new();
        for _ in 0..2 {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(g.pc_menu.as_ref().unwrap().storage_frame, 2, "two frames in");
        g.draw(&mut fb);
        let drifted = [
            [255, 222, 206],
            [255, 231, 214],
            [255, 231, 214],
            [255, 239, 231],
            [255, 239, 231],
            [255, 239, 231],
            [255, 239, 231],
            [255, 239, 231],
        ];
        for (x, want) in drifted.iter().enumerate() {
            assert_eq!(px(&fb, x, 0), pc_source_rgb(*want), "the drifted plane at x {x}");
        }
        // The next frame is an *odd* one: the x accumulator has not moved (it
        // is still `k`), but the y subtraction's own truncation puts it one
        // pixel further down — the tile's row 30 rather than 31.
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        assert_eq!(g.pc_menu.as_ref().unwrap().storage_frame, 3, "the odd frame");
        g.draw(&mut fb);
        let odd = [
            [255, 231, 214],
            [255, 239, 231],
            [255, 239, 231],
            [255, 231, 214],
            [255, 231, 214],
            [255, 231, 214],
            [255, 231, 214],
            [255, 231, 214],
        ];
        for (x, want) in odd.iter().enumerate() {
            assert_eq!(px(&fb, x, 0), pc_source_rgb(*want), "the odd frame's plane at x {x}");
        }
        // The hand cursor rests on box slot 0 — `GetCursorCoordsByPos`'s
        // `(pos % 6) * 24 + 100`, `(pos / 6) * 24 + 32`, minus the 32x32
        // frame's own half — in the bouncing anim's first pose (frame 0).
        let cursor = firered_data::mon_markings::hand(0, false);
        let c = (4 * 32 + 20) * 4; // the frame's first opaque pixel (20, 4)
        assert_eq!(px(&fb, 84 + 20, 16 + 4), [148, 148, 172], "the hand's outline");
        assert_eq!(
            px(&fb, 84 + 20, 16 + 4),
            [cursor[c], cursor[c + 1], cursor[c + 2]],
            "…its own art pixel"
        );
        assert_ne!(
            px(&fb, 84 + 20, 16 + 4),
            px(&fb, 84 + 20, 40 + 4),
            "and the cursor's own art below it"
        );
        // The shadow sits at `(x, y + 20)`, 16x16 — its first opaque pixel is
        // the dark grey the ROM's frame shows there.
        assert_eq!(px(&fb, 92 + 6, 44 + 5), [82, 106, 123], "the hand's shadow");
        // 30 frames in the pose flips (`sAnim_Cursor_Bouncing`'s second frame,
        // tile 16 = the sheet's second frame).
        while g.pc_menu.as_ref().unwrap().storage.as_ref().unwrap().fixture_hand_age() < 30 {
            input.begin_frame();
            g.update(&input);
        }
        assert_eq!(g.pc_menu.as_ref().unwrap().storage.as_ref().unwrap().fixture_hand_age(), 30);
        g.draw(&mut fb);
        assert_eq!(px(&fb, 84 + 20, 16 + 5), [148, 148, 172], "the second pose");
        assert_ne!(
            px(&fb, 84 + 20, 16 + 5),
            px(&fb, 84 + 20 + 30, 16 + 5),
            "…which is not the first pose's pixel"
        );
        // The box name is centred at x 160 (`InitBoxTitle`'s
        // `DISPLAY_WIDTH - 64 - GetStringWidth/2` puts the sprite pair's own
        // left edge 16 back), printed at the window's (0, 2) inside the 32x16
        // sprite whose centre is y 28.
        let whites = (18..36usize)
            .flat_map(|y| (140..180usize).map(move |x| (x, y)))
            .filter(|&(x, y)| px(&fb, x, y) == [255, 255, 255])
            .count();
        assert!(whites > 40, "the box name is printed ({whites} px)");
        assert_ne!(px(&fb, 148, 24), [255, 255, 255], "…starting at x 148");
        assert_eq!(px(&fb, 148, 25), [255, 255, 255], "…its first inked row");
        // The arrows and the waveform pair ride the still backdrop: the left
        // arrow's own centre column (`CreateBoxScrollArrows` puts it at the
        // sprite center (92, 28) — 8x16 frames, top-left (88, 20)) and the
        // panel's cyan 「off」 waveform pixel at (8, 6).
        let screen = firered_data::battle_bg::pokemon_storage_screen();
        for (x, y) in [(92usize, 25usize)] {
            let i = (y * SCREEN_W as usize + x) * 4;
            assert_eq!(
                px(&fb, x, y),
                [screen[i], screen[i + 1], screen[i + 2]],
                "the backdrop at ({x}, {y})"
            );
        }
        assert_eq!(px(&fb, 92, 25), [115, 115, 123], "the left arrow's art");
        let wave = firered_data::mon_markings::waveform(0);
        let wi = (16 + 8) * 4;
        assert_eq!(px(&fb, 8, 6), [wave[wi], wave[wi + 1], wave[wi + 2]], "the source off waveform");
        assert_eq!(px(&fb, 8, 6), [90, 189, 238], "RGB5 waveform cyan uses the source floor");
        // The hand rides the *cell* it is on (`GetCursorCoordsByPos`: 24-px
        // steps from (100, 32)): slot 6, the second row's first column, puts
        // its top-left at (84, 40) with its shadow at (92, 68).
        pc_render_cursor(&mut g, crate::storage_cursor::Area::Box, 6);
        g.draw(&mut fb);
        // (The pose is still the bouncing anim's second frame here — frame
        // 1's first opaque pixel is (20, 5), one row below frame 0's.)
        assert_eq!(
            px(&fb, 84 + 20, 40 + 5),
            [148, 148, 172],
            "the hand on row 2's first slot"
        );
        assert_eq!(px(&fb, 92 + 6, 68 + 5), [82, 106, 123], "…and its shadow");
        init_keys();
    }

    /// The real MB_PC chain reaches DEPOSIT and WITHDRAW, then the field
    /// selector's player-PC item screens; physical storage survives save/load.
    #[test]
    fn pokemon_center_pc_storage() {
        let mut g = game_on("Route4_PokemonCenter_1F", 11, 2);
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]));
        enter_pc_option(&mut g, 1); // DEPOSIT: source cursor starts on party 0
        pc_nav(&mut g, GbButton::Down); // party slot 1 = PIDGEY
        pc_choose_action(&mut g, 1); // normal STORE popup row
        pc_choose_deposit_box(&mut g, 0);
        press(&mut g, GbButton::A);
        pc_wait_task(&mut g, "Main");
        assert_eq!(g.pc_boxes[0].mons.len(), 1);
        assert!(g.party.iter().all(|m| m.species != "PIDGEY"), "PIDGEY boxed");
        press(&mut g, GbButton::B);
        leave_pc_storage(&mut g);
        pc_open_root_option(&mut g, 0); // WITHDRAW
        pc_choose_action(&mut g, 2);
        pc_wait_task(&mut g, "Main"); // includes native grab / party / place / hide callbacks
        assert!(g.pc_boxes[0].mons.is_empty());
        assert!(g.party.iter().any(|m| m.species == "PIDGEY"), "PIDGEY back");
        // The field PC's actual selector reaches the player's ITEM STORAGE.
        press(&mut g, GbButton::B);
        leave_pc_storage(&mut g);
        press(&mut g, GbButton::B); // root -> selector
        press(&mut g, GbButton::Down); // RED's PC
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A); // Accessed RED's PC.
        parent029_pc_items(&mut g); // native PlayerPC -> ITEM STORAGE
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 2, "the item submenu");
        press(&mut g, GbButton::Down); // DEPOSIT ITEM
        press(&mut g, GbButton::A);
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 4, "the deposit screen");
        press(&mut g, GbButton::A); // first bag slot = the POTION stack
        assert!(
            g.pc_menu.as_ref().unwrap().quantity.is_some(),
            "a stack asks `Deposit how many?`"
        );
        assert_eq!(g.pc_menu.as_ref().unwrap().quantity.as_ref().unwrap().2, 1);
        press(&mut g, GbButton::Right); // +10 clamps to the stack's size
        assert_eq!(g.pc_menu.as_ref().unwrap().quantity.as_ref().unwrap().2, 3);
        press(&mut g, GbButton::A); // store all three
        // The PC already carries the new game's own POTION (`NewGameInitPCItems`,
        // M883), so the three deposited ones land on top of it.
        assert!(g.pc_items.count("POTION") == 4, "the whole stack moved");
        assert!(g.bag.count("POTION") == 0, "the bag's stack moved out");
        // Back to the submenu, then WITHDRAW ITEM -> the PC's list.
        press(&mut g, GbButton::B);
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 2);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 3, "the withdraw screen");
        press(&mut g, GbButton::A); // the WITHDRAW/GIVE/CANCEL submenu
        assert!(g.pc_menu.as_ref().unwrap().submenu.is_some());
        press(&mut g, GbButton::A); // WITHDRAW -> `Withdraw how many?`
        assert!(g.pc_menu.as_ref().unwrap().quantity.is_some());
        press(&mut g, GbButton::Down); // down from 1 wraps to the stack's max
        assert_eq!(
            g.pc_menu.as_ref().unwrap().quantity.as_ref().unwrap().2,
            4,
            "the PC's stack is the new game's own plus the three deposited"
        );
        press(&mut g, GbButton::A);
        assert!(g.pc_items.count("POTION") == 0, "the PC's whole stack moved out");
        assert!(g.bag.count("POTION") == 4, "…and the bag carries all four");
        // The GIVE branch hands a stored item to a party member
        // (`Task_ItemPcGive`): store one again and give it to the lead.
        g.bag.take("POTION");
        g.pc_items.add("POTION", 1);
        press(&mut g, GbButton::A); // the submenu again
        press(&mut g, GbButton::Down); // GIVE
        press(&mut g, GbButton::A);
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 5, "the party page");
        press(&mut g, GbButton::A); // the lead takes it
        assert_eq!(g.party[0].held_item.as_deref(), Some("POTION"));
        assert!(g.pc_items.count("POTION") == 0, "the PC's stack moved");
        // Close the item screen, submenu, player root and field selector;
        // then verify that a sparse physical cell survives save/load.
        for _ in 0..4 { parent029_pc_press(&mut g, GbButton::B); }
        assert!(g.pc_menu.is_none());
        let saved_mon = firered_data::Mon::new(&g.pokedex, "RATTATA", 3, &["TACKLE"]);
        assert!(g.pc_boxes[0].insert_slot(17, saved_mon).unwrap().is_none());
        let restored = SaveState::from_json(&g.to_save().to_json()).unwrap();
        assert!(restored.pc_boxes[0].mons.iter().any(|m| m.species == "RATTATA"));
        let mut g2 = FireRedGame::new("Route4_PokemonCenter_1F").unwrap();
        g2.load_save(&restored);
        assert_eq!(g2.pc_boxes[0].get_slot(17).unwrap().species, "RATTATA");
        assert!(g2.pc_boxes[0].get_slot(0).is_none(), "save/load keeps the physical hole");
    }

    /// The fourteen source boxes: normal STORE/ChooseBox, title scrolling,
    /// WITHDRAW, full-box refusal, box-menu NAME, confirmed RELEASE and legacy
    /// flat-save migration. Every action uses the actual PC controller.
    #[test]
    fn pc_storage_multi_box_and_release() {
        let mut g = game_on("Route4_PokemonCenter_1F", 11, 2);
        assert_eq!(g.pc_boxes.len(), firered_data::save::TOTAL_PC_BOXES);
        assert_eq!(g.pc_boxes[0].name, "BOX1");
        assert_eq!(g.pc_boxes[13].name, "BOX14");
        assert_eq!(g.pc_boxes[3].wallpaper, 3, "InitPokemonStorage cycles boxId % 4");
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]));
        g.party.push(firered_data::Mon::new(&g.pokedex, "RATTATA", 4, &["TACKLE"]));
        g.dex_seen.push("CHARMANDER".into());
        g.dex_caught.push("CHARMANDER".into());
        enter_pc_option(&mut g, 1);
        // Both deposits follow normal A -> STORE -> ChooseBox. Party
        // compaction owns its callbacks before the next selection is read.
        pc_choose_action(&mut g, 1);
        pc_choose_deposit_box(&mut g, 0);
        press(&mut g, GbButton::A);
        pc_wait_task(&mut g, "Main");
        assert_eq!(g.pc_boxes[0].get_slot(0).unwrap().species, "CHARMANDER");
        pc_choose_action(&mut g, 1);
        pc_choose_deposit_box(&mut g, 1);
        press(&mut g, GbButton::A);
        pc_wait_task(&mut g, "Main");
        assert_eq!(g.pc_boxes[1].get_slot(0).unwrap().species, "PIDGEY");
        press(&mut g, GbButton::B);
        leave_pc_storage(&mut g);
        pc_open_root_option(&mut g, 0);
        pc_change_box(&mut g, 1);
        pc_nav(&mut g, GbButton::Down); // title -> box slot 2
        pc_nav(&mut g, GbButton::Left);
        pc_nav(&mut g, GbButton::Left); // source physical cell 0
        pc_choose_action(&mut g, 2);
        pc_wait_task(&mut g, "Main");
        assert!(g.pc_boxes[1].mons.is_empty(), "withdraw from BOX2");
        assert!(g.party.iter().any(|m| m.species == "PIDGEY"));
        press(&mut g, GbButton::B);
        leave_pc_storage(&mut g);
        // Capacity is a declarative fixture; the attempted deposit still
        // takes the real popup and ChooseBox input route.
        let full = (0..firered_data::save::PC_BOX_CAPACITY)
            .map(|slot| (slot, firered_data::Mon::new(&g.pokedex, "MAGIKARP", 5, &["SPLASH"])))
            .collect();
        pc_box_fixture(&mut g, 2, full);
        pc_open_root_option(&mut g, 1);
        let before_party = serde_json::to_value(&g.party).unwrap();
        pc_choose_action(&mut g, 1);
        pc_choose_deposit_box(&mut g, 2);
        press(&mut g, GbButton::A);
        pc_wait_task(&mut g, "Deposit(4)");
        assert_eq!(g.pc_boxes[2].mons.len(), firered_data::save::PC_BOX_CAPACITY, "full-box deposit is refused");
        assert_eq!(serde_json::to_value(&g.party).unwrap(), before_party, "refusal keeps the party owner");
        press(&mut g, GbButton::A); // acknowledge BOX full -> ChooseBox
        pc_wait_task(&mut g, "Deposit(1)");
        press(&mut g, GbButton::B); // cancel ChooseBox
        pc_wait_task(&mut g, "Main");
        press(&mut g, GbButton::B);
        leave_pc_storage(&mut g);
        pc_open_root_option(&mut g, 2); // MOVE: starts in the box
        pc_change_box(&mut g, 2);
        press(&mut g, GbButton::A); // title -> actual box options
        pc_wait_task(&mut g, "BoxMenu(1)");
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::Down); // NAME
        press(&mut g, GbButton::A);
        pc_wait_task(&mut g, "Name(18)");
        // The native BOX template starts empty. Type MEADOW through its
        // production keyboard, then START selects OK; no fixture xy writes.
        let (mut row, mut col) = (0, 0);
        for (next_row, next_col) in [(2, 0), (0, 4), (0, 0), (0, 3), (2, 2), (3, 3)] {
            while row < next_row { press(&mut g, GbButton::Down); row += 1; }
            while row > next_row { press(&mut g, GbButton::Up); row -= 1; }
            while col < next_col { press(&mut g, GbButton::Right); col += 1; }
            while col > next_col { press(&mut g, GbButton::Left); col -= 1; }
            press(&mut g, GbButton::A);
        }
        press(&mut g, GbButton::Start);
        press(&mut g, GbButton::A);
        pc_wait_task(&mut g, "Main");
        assert_eq!(g.pc_boxes[2].name, "MEADOW", "free-text rename applied");
        pc_change_box(&mut g, 0);
        pc_nav(&mut g, GbButton::Down);
        pc_nav(&mut g, GbButton::Left);
        pc_nav(&mut g, GbButton::Left);
        let before_dex = (g.dex_seen.clone(), g.dex_caught.clone());
        pc_choose_action(&mut g, 7); // RELEASE, rather than a SELECT shortcut
        pc_wait_task(&mut g, "Release(1)");
        assert_eq!(pc_state(&g)["choice"].as_u64(), Some(1), "release defaults to NO");
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        pc_wait_task(&mut g, "Release(4)");
        press(&mut g, GbButton::A); // was released.
        press(&mut g, GbButton::A); // Bye-bye.
        pc_wait_task(&mut g, "Main");
        assert!(g.pc_boxes[0].mons.is_empty(), "released out of BOX1");
        assert_eq!((g.dex_seen.clone(), g.dex_caught.clone()), before_dex, "release keeps the dex record");
        press(&mut g, GbButton::B);
        leave_pc_storage(&mut g);
        press(&mut g, GbButton::B); // root -> selector
        press(&mut g, GbButton::B); // selector -> terminal off
        assert!(g.pc_menu.is_none());
        let mut save = g.to_save();
        save.pc_boxes = Vec::new();
        save.pc_mons = vec![firered_data::Mon::new(&g.pokedex, "SPEAROW", 7, &["PECK"])];
        let mut restored = FireRedGame::new("Route4_PokemonCenter_1F").unwrap();
        restored.load_save(&save);
        assert_eq!(restored.pc_boxes.len(), firered_data::save::TOTAL_PC_BOXES);
        assert_eq!(restored.pc_boxes[0].get_slot(0).unwrap().species, "SPEAROW", "legacy flat mons land in physical box-0 slot 0");
    }

    /// Source box/party cursor geometry and row wrapping, title box scrolling,
    /// and the popup's actual three-page Summary using sparse physical cells.
    #[test]
    fn pc_box_grid_navigation_and_summary() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut g = game_on("Route4_PokemonCenter_1F", 11, 2);
        for species in ["PIDGEY", "RATTATA", "SPEAROW", "CATERPIE"] {
            g.party.push(firered_data::Mon::new(&g.pokedex, species, 5, &["TACKLE"]));
        }
        let mon = firered_data::Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]);
        pc_box_fixture(&mut g, 0, vec![(7, mon)]);
        enter_pc_boxes(&mut g);
        let slot = |g: &FireRedGame| pc_state(g)["slot"].as_u64().unwrap();
        pc_nav(&mut g, GbButton::Right);
        assert_eq!(slot(&g), 1);
        pc_nav(&mut g, GbButton::Down);
        assert_eq!(slot(&g), 7, "box Down advances one six-cell row");
        pc_nav(&mut g, GbButton::Up);
        assert_eq!(slot(&g), 1);
        pc_nav(&mut g, GbButton::Left);
        pc_nav(&mut g, GbButton::Left);
        assert_eq!(slot(&g), 5, "box left edge wraps within its physical row");
        assert_eq!(g.pc_box_cursor, 0, "row wrap does not switch the box");
        pc_nav(&mut g, GbButton::Start);
        assert_eq!(pc_state(&g)["area"].as_u64(), Some(2), "START selects the box title");
        pc_nav(&mut g, GbButton::Left);
        assert_eq!(g.pc_box_cursor, g.pc_boxes.len() - 1, "title Left wraps to the last box");
        pc_nav(&mut g, GbButton::Right);
        assert_eq!(g.pc_box_cursor, 0);
        pc_nav(&mut g, GbButton::Down); // source title -> physical cell 2
        pc_nav(&mut g, GbButton::Left);
        pc_nav(&mut g, GbButton::Down);
        assert_eq!(slot(&g), 7);
        let frame = || FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::rgb(0, 0, 0));
        let mut storage = frame();
        g.draw(&mut storage);
        pc_choose_action(&mut g, 6); // actual SUMMARY popup row
        pc_wait_until(&mut g, "PC Summary setup and palette fade", |g| {
            let state = pc_state(g);
            let ui = &state["summary"];
            !ui.is_null() && ui["flow"].is_null() && ui["fade"]["active"].as_bool() != Some(true)
        });
        let summary = pc_state(&g)["summary"].clone();
        assert_eq!(summary["owner"], "box");
        assert_eq!(summary["index"].as_u64(), Some(7), "sparse physical source cell is retained");
        assert_eq!(summary["max_index"].as_u64(), Some(29));
        assert_eq!(summary["page"], "info");
        let mut shown = frame();
        g.draw(&mut shown);
        let replaced = storage.data.chunks_exact(4).zip(shown.data.chunks_exact(4))
            .filter(|(a, b)| a != b).count();
        assert!(replaced > 1000, "real Summary replaces the storage wallpaper ({replaced} pixels)");
        press(&mut g, GbButton::Right);
        pc_wait_until(&mut g, "Summary page flip", |g| pc_state(g)["summary"]["flip"].is_null());
        assert_eq!(pc_state(&g)["summary"]["page"], "skills");
        press(&mut g, GbButton::B);
        pc_wait_task(&mut g, "Main");
        assert_eq!(slot(&g), 7, "the PC receives its source cell on Summary return");
        press(&mut g, GbButton::B);
        leave_pc_storage(&mut g);
        pc_open_root_option(&mut g, 2);
        // Source button 0 opens the actual party pane in MOVE mode.
        for _ in 0..5 { pc_nav(&mut g, GbButton::Down); }
        assert_eq!(pc_state(&g)["area"].as_u64(), Some(3));
        press(&mut g, GbButton::A);
        pc_wait_task(&mut g, "Main");
        assert_eq!(pc_state(&g)["area"].as_u64(), Some(1));
        assert_eq!(slot(&g), 0);
        pc_nav(&mut g, GbButton::Right);
        assert_eq!(slot(&g), 1, "party Right chooses the saved right-hand column");
        pc_nav(&mut g, GbButton::Down);
        assert_eq!(slot(&g), 2, "party Down advances one source slot");
        pc_nav(&mut g, GbButton::Left);
        assert_eq!(slot(&g), 0);
        pc_nav(&mut g, GbButton::Right);
        assert_eq!(slot(&g), 2, "returning Right restores prevPartyPos");
    }

    /// M884：能开 storage 的是 **MB_PC** 的格子（`MetatileBehavior_IsPC` →
    /// `EventScript_PC`），不是"宝可梦中心某张桌子"：
    ///
    /// * 1F 中心真正的终端在 **(11,1)**（`PokemonCenter_1F_Layout`，从 (11,2)
    ///   面朝上）—— 它开的是 `PcMenu` 的根页（这一屏本身就是"Which PC"菜单的
    ///   入口，端口把两张合并成了一张）；
    /// * 端口原来硬编码的 **(12,7)** 桌子在原作里毫无反应，现在也不开；
    /// * 同一张 layout 的**所有**中心都能开（这里抽 Route4 与 Viridian 各一）；
    /// * 一张普通地板格（例如中心的 (7,4) 柜台前）也不开。
    #[test]
    fn only_mb_pc_tiles_open_the_storage() {
        for map in ["Route4_PokemonCenter_1F", "ViridianCity_PokemonCenter_1F"] {
            let mut g = game_on(map, 11, 2);
            g.actor.set_facing(crate::game::Direction::Up);
            press(&mut g, GbButton::A);
            assert!(g.pc_menu.is_some(), "{map}: the (11,1) terminal opens");
        }
        // The tile the port used to hard-code.
        let mut g = game_on("Route4_PokemonCenter_1F", 12, 8);
        g.actor.set_facing(crate::game::Direction::Up);
        press(&mut g, GbButton::A);
        assert!(g.pc_menu.is_none(), "the old (12,7) desk is not a terminal");
        // Plain floor.
        let mut g = game_on("Route4_PokemonCenter_1F", 7, 4);
        g.actor.set_facing(crate::game::Direction::Up);
        press(&mut g, GbButton::A);
        assert!(g.pc_menu.is_none(), "the counter aisle is not a terminal");
    }

    #[test]
    fn first_sevii_visit_blocks_pc_before_boot_and_reopens_after_repair() {
        for (map, x) in [("OneIsland_PokemonCenter_1F", 9),
                         ("ViridianCity_PokemonCenter_1F", 11)] {
            let mut g = game_on(map, x, 2);
            // Suppress One Island's arrival scene; exercise its actual PC tile.
            g.vars.set("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 1);
            g.set_flag("FLAG_SYS_PC_STORAGE_DISABLED");
            g.vars.set("VAR_0x8004", 0x1234);
            g.actor.set_facing(Direction::Up);
            press(&mut g, GbButton::A);
            assert!(g.pc_menu.is_none(), "{map}: disabled terminal must not boot");
            let mut saw_message = false;
            for _ in 0..1200 {
                let message = g.native_field_message.debug();
                saw_message |= message["source"] ==
                    "OneIsland_PokemonCenter_1F_Text_UsualPCServicesUnavailable";
                assert!(g.pc_menu.is_none());
                assert_eq!(g.vars.get("VAR_0x8004"), 0x1234,
                    "the power-on branch must not run");
                if g.script_run.is_none() && !g.field_controls_locked() { break; }
                scene_text_step(&mut g);
            }
            assert!(saw_message, "{map}: original unavailable message");
            assert!(g.script_run.is_none() && !g.field_controls_locked());
            assert!(g.has_flag("FLAG_SYS_PC_STORAGE_DISABLED"));
            g.clear_flag("FLAG_SYS_PC_STORAGE_DISABLED");
            press(&mut g, GbButton::A);
            assert!(g.pc_menu.is_some(), "{map}: repair restores ordinary boot");
        }
    }

    /// 开一扇关卡的（`MB_PC`）终端，停在 **M890 的选择器**上 —— `pc_menu_on_field`
    /// 再按一次 A 才走到 M889 的根菜单。镜头/背景由 `g.draw` 自己画，这里只要
    /// 菜单那一屏。
    fn pc_menu_on_boot_line() -> FireRedGame {
        let mut g = game_on("ViridianCity_PokemonCenter_1F", 11, 2);
        g.party.clear();
        g.actor.set_facing(crate::game::Direction::Up);
        press(&mut g, GbButton::A);
        let menu = g.pc_menu.as_ref().expect("the (11,1) terminal opens");
        assert_eq!(menu.kind, PcKind::Field, "the field machine's own root");
        assert_eq!(
            menu.msgs,
            vec!["RED booted up the PC.".to_string()],
            "…on `EventScript_PC`'s boot line (M891)"
        );
        assert_eq!(menu.msg_after, PcAfter::Selector);
        g
    }

    /// 从 `MB_PC`（(11,1)，玩家站在 (11,2) 面朝上）摆到箱子页：M891 那条链
    /// 一共六拍 —— #1 开机句、#2 选择器、#3 它的第 0 行、#4 `Accessed Someone's
    /// PC.`、#5 `POKéMON Storage System opened.`、#6 根菜单第 0 行 = WITHDRAW。
    fn enter_pc_boxes(g: &mut FireRedGame) {
        enter_pc_option(g, 0);
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 1, "in the boxes");
    }

    /// 开机那句之后的**选择器**（M891 之后要两拍：第一句 + 它的
    /// `waitbuttonpress`）。
    fn pc_menu_on_selector() -> FireRedGame {
        let mut g = pc_menu_on_boot_line();
        press(&mut g, GbButton::A);
        let menu = g.pc_menu.as_ref().unwrap();
        assert!(menu.msgs.is_empty(), "the boot line is through");
        assert!(menu.selecting, "and CreatePCMenu's selector is up");
        assert_eq!(menu.page, 0, "…which is page 0 as well");
        g
    }

    /// 选择器的第 0 行（`SOMEONE'S PC`）走完那句 `Accessed Someone's PC.` 与
    /// `POKéMON Storage System opened.` 之后 —— M889 那几条单测的起点。
    fn pc_menu_on_field() -> FireRedGame {
        let mut g = pc_menu_on_selector();
        press(&mut g, GbButton::A); // row 0
        assert_eq!(
            g.pc_menu.as_ref().unwrap().msgs,
            vec![
                "Accessed Someone's PC.".to_string(),
                "POKéMON Storage System opened.".to_string()
            ],
            "the storage path's two pages"
        );
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A);
        let menu = g.pc_menu.as_ref().unwrap();
        assert!(menu.msgs.is_empty(), "both pages are through");
        assert!(!menu.selecting, "and the storage root menu is up");
        assert_eq!(menu.page, 0);
        assert_eq!(menu.kind, PcKind::Field, "still the field machine");
        g
    }

    /// 画一帧到干净的 framebuffer 上，返回取色用的闭包 —— M889 的菜单在屏幕
    /// (0,0)–(152,96) 的窗口与 (8,112)–(232,152) 的野外对话框上，取色点都按
    /// 真机那一帧（docs/regression-m889）量好的坐标。
    #[test]
    fn the_storage_root_menu_draws_the_rom_window_and_rows() {
        let mut g = pc_menu_on_field();
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let at = |x: usize, y: usize| {
            let i = (y * SCREEN_W as usize + x) * 4;
            [fb.data[i], fb.data[i + 1], fb.data[i + 2]]
        };
        // The window: `sWindowTemplate_MainMenu` is 17x10 tiles at tilemap
        // (1,1) — px (8,8) 136x80 — in the player's own frame (type 1's ring
        // colours) with `FillWindowPixelBuffer`'s white field inside it.
        assert_eq!(at(2, 50), [140, 140, 206], "the frame's highlight ring");
        assert_eq!(at(4, 4), [115, 107, 132], "…and its dark one");
        assert_eq!(at(76, 94), [41, 49, 49], "the frame's outer shading");
        assert_eq!(at(8, 50), [255, 255, 255], "the window's own field");
        // `PrintTextArray`'s rows: pen (8, 2 + 16i) in window coordinates, so
        // the glyph cells start at (16, 10 + 16i) and their first ink pixel
        // lands one row down and one column in — measured on the ROM's frame
        // as the five rows' first ink at (16, 13/29/45/61) and SEE YA!'s 'S'
        // (16, 77) still white on its cap row.
        for (i, y) in [13usize, 29, 45, 61].iter().enumerate() {
            assert_eq!(at(16, *y), [99, 99, 99], "row {i}'s first ink");
        }
        assert_eq!(at(16, 77), [255, 255, 255], "SEE YA!'s cap row is clear");
        assert_eq!(at(24, 77), [99, 99, 99], "…its ink starts a little in");
        // The ▶ text cursor (`gText_SelectorArrow2`) `Menu_RedrawCursor`
        // prints at (0, 2 + 16i) of the window: px (9, 12) with its shadow
        // trailing at (10, 12) and (9, 21).
        assert_eq!(at(9, 12), [99, 99, 99], "the cursor's first dark pixel");
        assert_eq!(at(10, 12), [214, 214, 206], "…with its light shadow");
        assert_eq!(at(9, 21), [214, 214, 206], "and its tail");
        // The message box under it: the field's own frame (`DrawDialogueFrame`
        // over window 0), white inside, the description's two lines at pen
        // (16, 121) and (16, 136).
        assert_eq!(at(223, 151), [255, 255, 255], "the box's own white");
        assert_eq!(at(16, 124), [99, 99, 99], "the description's first ink");
        assert_eq!(at(17, 124), [214, 214, 206], "…and its shadow");
        assert_eq!(at(16, 139), [99, 99, 99], "the second line's");
    }

    /// M889：光标上下**环绕**（`Task_PCMainMenu` 的 `--tNextOption < 0` →
    /// `OPTIONS_COUNT - 1`、`++tNextOption > OPTIONS_COUNT - 1` → 0），换行时
    /// 底下的描述跟着换；`SEE YA!` 与 B 都收掉终端（`OPTION_EXIT` /
    /// `MENU_B_PRESSED` 走同一条 `DestroyTask`）。
    #[test]
    fn the_storage_root_menu_wraps_and_leaves() {
        let mut g = pc_menu_on_field();
        let row = |g: &FireRedGame| g.pc_menu.as_ref().unwrap().cursor;
        // UP off the top lands on SEE YA!, DOWN off the bottom back on row 0.
        press(&mut g, GbButton::Up);
        assert_eq!(row(&g), 4, "UP wraps to the last row");
        press(&mut g, GbButton::Down);
        assert_eq!(row(&g), 0, "DOWN wraps back to the first");
        // One DOWN: the cursor and the message box both move.  The arrow is
        // drawn at the new row and its old spot is white again; the
        // description's own first glyph changes ("You can deposit…").
        let draw = |g: &mut FireRedGame| {
            let mut fb = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::rgb(0, 0, 0),
            );
            g.draw(&mut fb);
            let mut out = Vec::new();
            // (67, 124): the first pixel where the withdraw line's "withdraw"
            // and the deposit line's "deposit" part (measured off the ROM's
            // two frames).
            for (x, y) in [(9, 12), (9, 28), (67, 124), (16, 124)] {
                let i = (y * SCREEN_W as usize + x) * 4;
                out.push([fb.data[i], fb.data[i + 1], fb.data[i + 2]]);
            }
            out
        };
        let before = draw(&mut g);
        assert_eq!(before[0], [99, 99, 99], "the cursor starts on row 0");
        press(&mut g, GbButton::Down);
        let after = draw(&mut g);
        assert_eq!(row(&g), 1);
        assert_ne!(before[1], after[1], "the ▶ moved down a row");
        assert_eq!(after[1], [99, 99, 99], "…onto DEPOSIT POKéMON");
        assert_ne!(before[2], after[2], "the description reprints");
        assert_eq!(before[3], after[3], "…from its own second word on");
        // A on a row other than SEE YA! enters the storage screen (the port's
        // box page is M346's mixed stand-in — the ROM's deposit and move views
        // are not modelled).
        press(&mut g, GbButton::Down); // MOVE POKéMON
        press(&mut g, GbButton::A);
        assert_eq!(g.pc_menu.as_ref().unwrap().enter, Some(PcEnter::FadeOut(0)));
        assert_eq!(g.pc_menu.as_ref().unwrap().cursor, 0, "the box page's own cursor");
        // SEE YA! and B (`OPTION_EXIT` / `MENU_B_PRESSED`) end the storage
        // system — which since M890 means the script's own
        // `goto EventScript_PCMainMenu`, i.e. the selector comes back (only
        // the selector's LOG OFF ends the terminal).
        let mut g = pc_menu_on_field();
        for _ in 0..4 {
            press(&mut g, GbButton::Down);
        }
        assert_eq!(g.pc_menu.as_ref().unwrap().cursor, 4);
        press(&mut g, GbButton::A);
        assert!(g.pc_menu.as_ref().is_some_and(|p| p.selecting), "SEE YA! -> selector");
        assert_eq!(g.pc_menu.as_ref().unwrap().cursor, 0, "the selector opens on row 0");
        let mut g = pc_menu_on_field();
        press(&mut g, GbButton::B);
        assert!(g.pc_menu.as_ref().is_some_and(|p| p.selecting), "…and so does B");
    }

    /// M890：选择器的行由三个 flag 决定（`CreatePCMenuWindow`，
    /// src/script_menu.c:986-1034）：第 0 行是 `SOMEONE'S PC` 或
    /// `FLAG_SYS_NOT_SOMEONES_PC` 时的 `BILL'S PC`，第 1 行是玩家名字拼的
    /// `{PLAYER}'s PC`，`FLAG_SYS_POKEDEX_GET` 加一行 `PROF. OAK's PC`，
    /// `FLAG_SYS_GAME_CLEAR` 再加 `HALL OF FAME`，最后一行永远是 `LOG OFF`；
    /// 窗口行高两格、宽 13 格（有图鉴 14）。**环绕只看行数**
    /// （`CreateMCMenuInputHandlerTask` 的 `tWrapAround = count > 3`）。
    #[test]
    fn the_pc_selector_rows_follow_the_flags() {
        let mut g = pc_menu_on_selector();
        assert_eq!(
            pc_selector_rows(&g),
            vec!["SOMEONE'S PC", "RED's PC", "LOG OFF"],
            "the savestate's own three rows"
        );
        assert_eq!(pc_selector_width(&g), 13);
        // Three rows: `Menu_ProcessInputNoWrapAround` — the ends stay put.
        press(&mut g, GbButton::Down);
        assert_eq!(g.pc_menu.as_ref().unwrap().cursor, 1);
        press(&mut g, GbButton::Down);
        assert_eq!(g.pc_menu.as_ref().unwrap().cursor, 2);
        press(&mut g, GbButton::Down);
        assert_eq!(g.pc_menu.as_ref().unwrap().cursor, 2, "no wrap at three rows");
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::Up);
        assert_eq!(g.pc_menu.as_ref().unwrap().cursor, 0, "…and none at the top");
        // Bill's PC is the same row under its other name.
        g.set_flag("FLAG_SYS_NOT_SOMEONES_PC");
        assert_eq!(pc_selector_rows(&g)[0], "BILL'S PC");
        g.clear_flag("FLAG_SYS_NOT_SOMEONES_PC");
        // PROF. OAK's PC joins with the dex, the HALL OF FAME with a cleared
        // game — and four rows wrap (`tWrapAround = count > 3`).
        g.set_flag("FLAG_SYS_POKEDEX_GET");
        assert_eq!(
            pc_selector_rows(&g),
            vec!["SOMEONE'S PC", "RED's PC", "PROF. OAK's PC", "LOG OFF"]
        );
        assert_eq!(pc_selector_width(&g), 14, "the window widens with the dex");
        for _ in 0..3 {
            press(&mut g, GbButton::Down);
        }
        assert_eq!(g.pc_menu.as_ref().unwrap().cursor, 3);
        press(&mut g, GbButton::Down);
        assert_eq!(g.pc_menu.as_ref().unwrap().cursor, 0, "four rows wrap");
        press(&mut g, GbButton::Up);
        assert_eq!(g.pc_menu.as_ref().unwrap().cursor, 3, "…both ways");
        g.set_flag("FLAG_SYS_GAME_CLEAR");
        assert_eq!(
            pc_selector_rows(&g),
            vec![
                "SOMEONE'S PC",
                "RED's PC",
                "PROF. OAK's PC",
                "HALL OF FAME",
                "LOG OFF"
            ]
        );
    }

    /// M890：选择器那一屏照真机量出来的落位（docs/regression-m890）：窗口内容
    /// (8,8) 13x6 格 = 104x48（`CreateWindowFromRect(0, 0, 13, 3 * 2)` 把 tilemap
    /// 放在 (1,1)，框画在它外面），三行 pen (16, 10+16i)，▶ 在 (9, 12+16i)，
    /// 底部野外对话框里是 `Text_AccessWhichPC`（pen (16, 121)，与 M889 的描述
    /// 同一支打印机）。
    #[test]
    fn the_pc_selector_draws_the_rom_window_and_prompt() {
        let g = pc_menu_on_selector();
        let mut g = g;
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let at = |x: usize, y: usize| {
            let i = (y * SCREEN_W as usize + x) * 4;
            [fb.data[i], fb.data[i + 1], fb.data[i + 2]]
        };
        // The frame: the same user-frame ring as M889's window, but a shorter
        // box (it ends at y 64, so (2, 70) is the map again).
        assert_eq!(at(2, 30), [140, 140, 206], "the frame's highlight ring");
        assert_eq!(at(3, 30), [115, 107, 132], "…and its dark one");
        assert_eq!(at(6, 30), [255, 255, 255], "the window's own field");
        assert_eq!(at(118, 30), [41, 49, 49], "the right column's outer shading");
        assert_ne!(at(2, 70), [140, 140, 206], "the box stops at three rows");
        // The three rows' first ink (`S`OMEONE'S PC and `R`ED's PC open with a
        // round cap, so their first dark pixel is one column in; `L`OG OFF's
        // is on the cell's own left edge) — the ROM's frame measures
        // 17/17/16 from these same three rows.
        assert_eq!(at(17, 13), [99, 99, 99], "row 0's first ink");
        assert_eq!(at(17, 29), [99, 99, 99], "row 1's first ink");
        assert_eq!(at(16, 45), [99, 99, 99], "row 2's first ink");
        assert_eq!(at(9, 12), [99, 99, 99], "the cursor's first dark pixel");
        assert_eq!(at(10, 12), [214, 214, 206], "…with its light shadow");
        // "Which PC should be accessed?" in the field's own message box.
        assert_eq!(at(16, 124), [99, 99, 99], "the prompt's first ink");
        assert_eq!(at(17, 124), [214, 214, 206], "…and its shadow");
    }

    /// M891：关卡终端那段"开机 → 文案 → 选择器"的小状态机按 `EventScript_PC`
    /// 的拍子走。每一页都是 `Std_MsgboxDefault`（`message` + `waitmessage` +
    /// `waitbuttonpress`）：显示、打完、然后 **A 或 B**
    /// （`WaitForAorBPress`，src/scrcmd.c:1313-1318）翻页，翻完才跑下一拍。
    /// 按 A 的**次数**能对上原作的每一屏：2 拍到选择器、5 拍到根菜单、
    /// 6 拍进箱子。
    #[test]
    fn the_field_terminal_walks_the_scripts_message_beats() {
        // 第一拍是开机句，B 也能翻（`waitbuttonpress` 收 A 和 B）。
        let mut g = pc_menu_on_boot_line();
        press(&mut g, GbButton::B);
        assert!(g.pc_menu.as_ref().unwrap().selecting, "…and the selector is up");
        // 一拍一拍数到根菜单。
        let mut g = pc_menu_on_boot_line();
        press(&mut g, GbButton::A); // #2
        assert!(g.pc_menu.as_ref().unwrap().selecting, "2 A -> 选择器");
        press(&mut g, GbButton::A); // #3 选择器第 0 行
        assert!(g.pc_menu.as_ref().unwrap().msgs[0].starts_with("Accessed"));
        press(&mut g, GbButton::A); // #4
        assert_eq!(
            g.pc_menu.as_ref().unwrap().msgs,
            vec!["POKéMON Storage System opened.".to_string()]
        );
        press(&mut g, GbButton::A); // #5
        let menu = g.pc_menu.as_ref().unwrap();
        assert!(menu.msgs.is_empty() && !menu.selecting, "5 A -> 根菜单");
        assert_eq!(menu.msg_after, PcAfter::StorageMenu);
        press(&mut g, GbButton::A); // #6 根菜单第 0 行
        pump_pc_entry(&mut g);
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 1, "6 A -> 箱子");
        // `FLAG_SYS_NOT_SOMEONES_PC` 只换第 0 行那句话的名字。
        let mut g = pc_menu_on_selector();
        g.set_flag("FLAG_SYS_NOT_SOMEONES_PC");
        press(&mut g, GbButton::A);
        assert_eq!(
            g.pc_menu.as_ref().unwrap().msgs[0],
            "Accessed BILL's PC."
        );
    }

    /// M890：关卡的终端也照 `EventScript_PC` 点灯 —— `setvar VAR_0x8004, 0`
    /// 选**通用**那台机器的 metatile（`PcTurnOnUpdateMetatileId` 读的就是这个
    /// 变量，而卧室那台的脚本会把它留成 1），`AnimatePcTurnOn` 五个状态闪完
    /// 停在亮的 0x063 上；`EventScript_TurnOffPC` 那一侧照样回到灭的 0x062。
    #[test]
    fn the_field_terminal_lights_the_machine_it_was_opened_from() {
        let mut g = game_on("ViridianCity_PokemonCenter_1F", 11, 2);
        // The bedroom's script leaves 1 behind — the field terminal has to
        // overwrite it, or the machine takes the player's-own-PC art.
        g.vars.set("VAR_0x8004", 1);
        g.actor.set_facing(crate::game::Direction::Up);
        assert_eq!(g.map.block_at(11, 1) & 0x3FF, 0x062, "the PC starts off");
        press(&mut g, GbButton::A);
        assert_eq!(g.vars.get("VAR_0x8004"), 0, "the generic machine");
        assert!(g.pc_anim.is_some(), "the flicker task started");
        idle_frames(&mut g, 8);
        assert_eq!(g.map.block_at(11, 1) & 0x3FF, 0x063, "lit on the first state");
        idle_frames(&mut g, 40);
        assert!(g.pc_anim.is_none(), "five states is the whole flicker");
        assert_eq!(g.map.block_at(11, 1) & 0x3FF, 0x063, "and it ends lit");
        // LOG OFF (`EventScript_TurnOffPC`) darkens it again: the boot line
        // (M891) is one page, so it goes first, then the selector's B.
        assert!(g.pc_menu.as_ref().unwrap().msgs.len() == 1, "the boot line");
        press(&mut g, GbButton::B);
        assert!(g.pc_menu.as_ref().is_some_and(|p| p.selecting));
        assert_eq!(g.map.block_at(11, 1) & 0x3FF, 0x063, "still lit");
        press(&mut g, GbButton::B);
        assert!(g.pc_menu.is_none(), "the selector's B is the turn-off");
        assert_eq!(g.map.block_at(11, 1) & 0x3FF, 0x062, "the machine goes dark");
    }

    /// M890：选择器的两条路都通 —— 第 0 行进**存储**（M889 的五根菜单，再往下
    /// 是箱子），第 1 行进**玩家自己的 PC**（M883 的 stand-in 菜单，再往下是
    /// 物品存储那一串屏）；这也把关卡 PC → 物品存储这条路补回来了。两边的收尾
    /// 都是回选择器（`EventScript_PCMainMenu` 那个循环），只有选择器的
    /// `LOG OFF` / B 才关终端。
    #[test]
    fn the_pc_selector_opens_both_paths() {
        // Row 0: the storage system — its two `msgbox` pages (M891) come
        // first, and only their last `waitbuttonpress` runs the `special`.
        let mut g = pc_menu_on_selector();
        press(&mut g, GbButton::A);
        assert!(
            g.pc_menu.as_ref().unwrap().msgs.len() == 2,
            "the storage path's two pages"
        );
        press(&mut g, GbButton::A);
        press(&mut g, GbButton::A);
        assert!(g.pc_menu.as_ref().unwrap().msgs.is_empty());
        assert!(!g.pc_menu.as_ref().unwrap().selecting, "storage root menu up");
        assert_eq!(g.pc_menu.as_ref().unwrap().kind, PcKind::Field);
        press(&mut g, GbButton::A); // WITHDRAW POKéMON
        pump_pc_entry(&mut g);
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 1, "the boxes are up");
        // …and B / NO comes back to the *root menu*, which B then hands back
        // to the selector.
        press(&mut g, GbButton::B);
        leave_pc_storage(&mut g);
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 0);
        press(&mut g, GbButton::B);
        assert!(g.pc_menu.as_ref().unwrap().selecting, "back on the selector");
        // Row 1: the player's own PC — ITEM STORAGE sits one row down in the
        // port's M883 menu, and its screens are the same ones the bedroom's
        // terminal opens.
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::A); // row 1 = the player's PC
        assert_eq!(
            g.pc_menu.as_ref().unwrap().msgs,
            vec!["Accessed RED's PC.".to_string()],
            "its own page"
        );
        assert_eq!(g.pc_menu.as_ref().unwrap().msg_after, PcAfter::PlayerPc);
        press(&mut g, GbButton::A); // …its `waitbuttonpress`
        let menu = g.pc_menu.as_ref().unwrap();
        assert_eq!(menu.kind, PcKind::Bedroom, "the player PC's own menu");
        assert!(menu.nested, "…which the selector owns");
        assert!(!menu.selecting);
        assert_eq!(menu.page, 0);
        parent029_pc_items(&mut g);
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 2, "the item submenu");
        press(&mut g, GbButton::A); // WITHDRAW ITEM -> the list
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 3, "the withdraw list");
        // B out of the item screens walks back up to the player PC's menu,
        // and B there returns to the selector rather than closing.
        press(&mut g, GbButton::B);
        press(&mut g, GbButton::B);
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 0);
        parent029_pc_top(&mut g);
        parent029_pc_press(&mut g, GbButton::B);
        let menu = g.pc_menu.as_ref().unwrap();
        assert!(menu.selecting, "the selector comes back");
        assert_eq!(menu.kind, PcKind::Field, "…and the field machine with it");
        // The selector's own close: B (`SCR_MENU_CANCEL`) and LOG OFF are the
        // same `EventScript_TurnOffPC`.
        press(&mut g, GbButton::B);
        assert!(g.pc_menu.is_none(), "B on the selector ends the terminal");
        let mut g = pc_menu_on_selector();
        press(&mut g, GbButton::Up); // the three rows do not wrap: UP stays put
        assert_eq!(g.pc_menu.as_ref().unwrap().cursor, 0);
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::Down);
        assert_eq!(g.pc_menu.as_ref().unwrap().cursor, 2, "LOG OFF");
        press(&mut g, GbButton::A);
        assert!(g.pc_menu.is_none(), "LOG OFF ends the terminal");
    }

    /// M890：从箱子页退回来时光标回到**当初进去的那一行**
    /// （`sPreviousBoxOption = GetCurrentBoxOption()`，
    /// pokemon_storage_system_tasks.c:398，由 `FieldTask_ReturnToPcMenu`
    /// 交回，:362-370）。
    #[test]
    fn the_storage_root_menu_remembers_the_row_it_left() {
        let mut g = pc_menu_on_field();
        for _ in 0..2 {
            press(&mut g, GbButton::Down); // MOVE POKéMON
        }
        assert_eq!(g.pc_menu.as_ref().unwrap().cursor, 2);
        press(&mut g, GbButton::A);
        pump_pc_entry(&mut g);
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 1, "the boxes");
        press(&mut g, GbButton::B);
        leave_pc_storage(&mut g);
        let menu = g.pc_menu.as_ref().unwrap();
        assert_eq!(menu.page, 0, "back on the root menu");
        assert_eq!(menu.cursor, 2, "…on the row the boxes were entered from");
    }

    /// M889：这一屏是画**在野外之上**的 —— `Task_PCMainMenu` 把两个窗口盖在正
    /// 跑着的地图上（原作那个画面里能看到柜台、地板和角落里的 NPC），所以端口
    /// 也在世界画完之后才落笔：两个窗口之外的那一圈像素必须与没开终端时一字
    /// 不差。卧室那台 PC 不是这样（M883 的面板仍占据整屏）。
    #[test]
    fn the_storage_root_menu_rides_over_the_field() {
        let mut g = pc_menu_on_field();
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let with_menu = fb.data.clone();
        g.pc_menu = None;
        g.draw(&mut fb);
        let field = fb.data.clone();
        let mut differing = 0;
        for y in 0..SCREEN_H as usize {
            for x in 0..SCREEN_W as usize {
                let i = (y * SCREEN_W as usize + x) * 4;
                if with_menu[i..i + 4] != field[i..i + 4] {
                    differing += 1;
                    // Everything that changed is inside the two windows: the
                    // menu's own 136x80 field plus its 8-px frame (the
                    // `sWindowTemplate_MainMenu` 17x10 grid and the border
                    // `DrawStdWindowFrame` lays around it), and the message box
                    // — the field's `sStandardTextBox_WindowTemplates[0]` at
                    // (16, 120) 208x32 with `draw_field_message_frame`'s own
                    // tiles, which reach two tiles left and one above it.
                    let menu = (0..152).contains(&x) && (0..96).contains(&y);
                    let box_ = (112..160).contains(&y);
                    assert!(menu || box_, "({x}, {y}) is outside both windows");
                }
            }
        }
        assert!(differing > 1000, "the menu really is drawn ({differing} px)");
        // BedroomPC also draws its top menu and message over the field.
        let mut b = game_on("PalletTown_PlayersHouse_2F", 1, 2);
        b.pc_menu = Some(PcMenu::new(PcKind::Bedroom));
        b.draw(&mut fb);
        let panel = fb.data.clone();
        b.pc_menu = None;
        b.draw(&mut fb);
        let mut outside = 0;
        for y in 0..SCREEN_H as usize {
            for x in 0..SCREEN_W as usize {
                let i = (y * SCREEN_W as usize + x) * 4;
                if panel[i..i + 4] != fb.data[i..i + 4] {
                    outside += 1;
                    assert!((x < 120 && y < 64) || y >= 112,
                        "bedroom PC changed field pixel outside its windows ({x},{y})");
                }
            }
        }
        assert!(outside > 1000, "the bedroom windows really draw");
    }

    /// M883：新游戏的口袋 PC 里就有 1 个 POTION（`NewGameInitPCItems`，
    /// src/player_pc.c:129-137）——物品 PC 那一屏列的第一行就是它。端口原来
    /// 让 PC 空着，物品存储那一屏只剩 CANCEL 一行。
    #[test]
    fn a_new_game_pc_carries_one_potion() {
        let g = game_on("PalletTown_PlayersHouse_2F", 1, 2);
        assert_eq!(g.pc_items.count("POTION"), 1, "the new game's own PC item");
        assert_eq!(g.pc_items.slots.len(), 1, "and nothing else");
    }

    /// M883：物品 PC 那一屏的底子是 ROM 自己的 BG（`graphics/item_pc/bg.png`
    /// + `bg.bin` 合成成 `item_pc_bg()`：橙色 WITHDRAW/DEPOSIT 牌 + 列表窗纸
    /// + 绿滚动条 + 蓝描述带），光标是 ListMenu 的 ▶ 字形（10 行、深灰 + 浅灰
    /// 影，屏幕 (58, y+2)），描述行是白字 + 深灰影。屏幕上的这几处都是照着
    /// 真机那一帧量出来的（docs/regression-m883）。
    #[test]
    fn the_item_pc_screen_draws_the_rom_background() {
        let mut g = game_on("PalletTown_PlayersHouse_2F", 1, 2);
        // The screen itself: open the menu outright and walk its own pages
        // (0 root -> 2 the item submenu -> 3 the list).  The *entry* — the
        // bedroom script through `AnimatePcTurnOn`, the boot line and
        // `BedroomPC` — is the oracle scene's own end-to-end check.
        g.pc_menu = Some(PcMenu::new(PcKind::Bedroom));
        parent029_pc_items(&mut g); // native top -> the item submenu
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 2, "the submenu");
        press(&mut g, GbButton::A); // WITHDRAW ITEM -> the list
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 3, "the withdraw list");
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(
                SCREEN_W as u32,
                SCREEN_H as u32,
            ),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let at = |x: usize, y: usize| {
            let i = (y * SCREEN_W as usize + x) * 4;
            [fb.data[i], fb.data[i + 1], fb.data[i + 2]]
        };
        // The plaque is the ROM's own orange, not a flat panel.
        let bg = firered_data::battle_bg::item_pc_bg();
        let o = (12 * SCREEN_W as usize + 20) * 4;
        assert_eq!(at(20, 12), [bg[o], bg[o + 1], bg[o + 2]], "the plaque art");
        assert_eq!(at(20, 12), [231, 132, 41], "…its own orange");
        // The ▶ cursor's own two colours on its first row.
        assert_eq!(at(58, 12), [99, 99, 99], "the cursor's dark pixel");
        assert_eq!(at(59, 12), [214, 214, 206], "and its light shadow");
        // The description band prints white over the dark shadow
        // (`sTextColors[3]`) — no panel behind it.
        let whites = (112..160usize)
            .flat_map(|y| (40..240usize).map(move |x| (x, y)))
            .filter(|&(x, y)| at(x, y) == [255, 255, 255])
            .count();
        assert!(whites > 200, "the description is printed ({whites} px)");
        let darks = (112..160usize)
            .flat_map(|y| (40..240usize).map(move |x| (x, y)))
            .filter(|&(x, y)| at(x, y) == [99, 99, 99])
            .count();
        assert!(darks > 200, "…with its own shadow ({darks} px)");
    }

    /// A deposit title must stay inside the plaque instead of leaving
    /// ink beneath the first list row (the two empty lists are identical).
    #[test]
    fn item_pc_deposit_title_stays_out_of_the_list() {
        let mut g = game_on("PalletTown_PlayersHouse_2F", 1, 2);
        g.bag.slots.clear(); g.pc_items.slots.clear();
        g.pc_menu = Some(PcMenu::new(PcKind::Bedroom));
        let mut frames = Vec::new();
        for page in [3, 4] {
            g.pc_menu.as_mut().unwrap().page = page;
            let mut fb = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160), Rgba::BLACK);
            g.draw(&mut fb);
            if let Ok(output) = std::env::var("STUDIO_PC_PLAQUE_OUTPUT") {
                let output = std::path::PathBuf::from(output); std::fs::create_dir_all(&output).unwrap();
                fb.save_png(&output.join(format!("item-pc-{page}.png"))).unwrap();
            }
            frames.push(fb);
        }
        for y in 8..104 { for x in 56..208 {
            let offset = (y * 240 + x) * 4;
            assert_eq!(&frames[0].data[offset..offset+4], &frames[1].data[offset..offset+4], "deposit title leaked into list ({x},{y})");
        }}
        let bg = firered_data::battle_bg::item_pc_bg();
        for band in [9..21,23..35] {
            let mut ink = 0;
            for y in band { for x in 8..48 {
                let offset = (y * 240 + x) * 4;
                if frames[1].data[offset..offset+4] != bg[offset..offset+4] { ink += 1; }
            }}
            assert!(ink > 10, "both title lines remain visible");
        }
    }

    /// M883：物品图标用的是真机的 5 位通道值（PNG 是 8 位，(132, 99, 173) 的
    /// 原值 (131, 98, 172) 已经过 `(c >> 3) << 3 | (c >> 5)`）——物品 PC 那一
    /// 帧里 POTION 瓶身就是这个颜色，端口原本差 1。
    #[test]
    fn item_icon_palettes_carry_the_gba_five_bit_values() {
        let icon = firered_data::ItemDb::shared()
            .icon("POTION")
            .expect("POTION has a picture");
        let mut colours = std::collections::HashSet::new();
        for y in 0..24 {
            for x in 0..24 {
                if let Some(px) = icon.pixel(x, y) {
                    colours.insert([px[0], px[1], px[2]]);
                }
            }
        }
        assert!(
            colours.contains(&[132, 99, 173]),
            "the ROM's own value, got {colours:?}"
        );
        assert!(
            !colours.contains(&[131, 98, 172]),
            "the raw PNG value is gone"
        );
    }

    /// The item icon of every list (bag, mart, item PC) rides
    /// `CreateItemMenuIcon`'s own slot: its 32x32 OAM cell sits at x2 = 24 /
    /// y2 = 140 and the cell's centre-to-corner vector is (-16, -16), so the
    /// 24x24 picture's top-left lands at screen (8, 124). The Berry Pouch's
    /// `y2 = 147` (screen (8, 131)) is a different menu — `item_pc.c` calls the
    /// plain helper, so its icon has to sit at (8, 124) too.
    #[test]
    fn item_pc_icon_rides_the_item_menu_slot() {
        // The bedroom's own menu (M883): the field machine's root is the
        // storage system's five rows since M889, with no ITEM STORAGE row.
        let mut g = game_on("PalletTown_PlayersHouse_2F", 1, 2);
        g.pc_menu = Some(PcMenu::new(PcKind::Bedroom));
        g.bag.add("POTION", 3);
        parent029_pc_items(&mut g); // native top -> WITHDRAW / DEPOSIT
        press(&mut g, GbButton::Down); // DEPOSIT ITEM
        press(&mut g, GbButton::A); // -> the bag's list
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 4, "the deposit screen");
        let mut fb = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(
                SCREEN_W as u32,
                SCREEN_H as u32,
            ),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        // The cursor row's own picture, pixel for pixel, at the ROM's slot.
        let name = g
            .bag
            .slots
            .first()
            .map(|(n, _)| n.clone())
            .expect("a bag item to show");
        let icon = firered_data::ItemDb::shared()
            .icon(&name)
            .expect("the item's own picture");
        // The slot written out: x2 24 and y2 140 minus the 32x32 cell's
        // centre-to-corner (-16, -16).
        let (slot_x, slot_y) = (8i32, 124i32);
        let mut checked = 0;
        for y in 0..24usize {
            for x in 0..24usize {
                let Some(px) = icon.pixel(x, y) else {
                    continue;
                };
                checked += 1;
                let i = ((slot_y + y as i32) as usize * SCREEN_W as usize
                    + (slot_x + x as i32) as usize)
                    * 4;
                assert_eq!(
                    fb.data[i..i + 3],
                    px[..3],
                    "{name}'s picture pixel ({x},{y}) is not at the slot"
                );
            }
        }
        assert!(checked > 40, "the picture has pixels to check ({checked})");
    }

    /// The item PC's list ends in the ROM's own CANCEL row
    /// (`sListMenuItems[nItems]`, index -2): the cursor reaches it, it shows
    /// `gText_ReturnToPC` and A shuts the item screen down
    /// (`Task_ItemPcMain`'s `case -2`).
    #[test]
    fn item_pc_cancel_row_returns_to_the_pc() {
        // The bedroom's own menu (M883): the field machine's root is the
        // storage system's five rows since M889, with no ITEM STORAGE row.
        let mut g = game_on("PalletTown_PlayersHouse_2F", 1, 2);
        g.pc_menu = Some(PcMenu::new(PcKind::Bedroom));
        g.bag.add("POTION", 3);
        parent029_pc_items(&mut g); // native top -> WITHDRAW / DEPOSIT
        press(&mut g, GbButton::Down); // DEPOSIT ITEM
        press(&mut g, GbButton::A); // -> the bag's list
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 4, "the deposit screen");
        let rows = g.bag.slots.len();
        for _ in 0..rows + 2 {
            press(&mut g, GbButton::Down);
        }
        assert_eq!(
            g.pc_menu.as_ref().unwrap().cursor,
            rows,
            "the cursor stops on the CANCEL row"
        );
        // A leaves the item screen for the submenu (`case -2`).
        press(&mut g, GbButton::A);
        let pc = g.pc_menu.as_ref().unwrap();
        assert_eq!((pc.page, pc.cursor), (2, 1), "back at DEPOSIT ITEM");
    }

    /// The item PC's SELECT move mode (`Task_ItemPcMoveItemModeRun`): SELECT
    /// lifts the cursor row, the cursor walks with the swap line under it, A
    /// drops the item at the new slot (`MoveItemSlotInList`) and B, or dropping
    /// it on its own slot (or the one below), just puts it back.
    #[test]
    fn item_pc_select_reorders_the_list() {
        // The bedroom's own menu (M883) — see `item_pc_cancel_row_returns_to_
        // the_pc` for why the field machine no longer offers this row.
        let mut g = game_on("PalletTown_PlayersHouse_2F", 1, 2);
        g.pc_menu = Some(PcMenu::new(PcKind::Bedroom));
        // Seed the actual physical list before its native entry builds it.
        g.pc_items.add("POTION", 3);
        g.pc_items.add("ANTIDOTE", 1);
        g.pc_items.add("REPEL", 2);
        parent029_pc_items(&mut g);
        press(&mut g, GbButton::A);
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 3);
        press(&mut g, GbButton::Select); // lift POTION (slot 0)
        assert_eq!(g.pc_menu.as_ref().unwrap().move_mode, Some(0));
        press(&mut g, GbButton::Down); // walk to ANTIDOTE
        press(&mut g, GbButton::Down); // …and past it
        press(&mut g, GbButton::A); // drop: MoveItemSlotInList(0, 2)
        assert_eq!(g.pc_menu.as_ref().unwrap().move_mode, None);
        let order: Vec<&str> = g.pc_items.slots.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(order, vec!["ANTIDOTE", "POTION", "REPEL"], "POTION moved down");
        // B puts a held item back where it was.
        press(&mut g, GbButton::Select);
        press(&mut g, GbButton::Down);
        press(&mut g, GbButton::B);
        assert_eq!(g.pc_menu.as_ref().unwrap().move_mode, None);
        let order: Vec<&str> = g.pc_items.slots.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(order, vec!["ANTIDOTE", "POTION", "REPEL"], "B left the order alone");
        // Dropping the item on its own slot (or the one below) changes nothing.
        press(&mut g, GbButton::Up); // back onto a real row
        assert_eq!(g.pc_menu.as_ref().unwrap().cursor, 2);
        press(&mut g, GbButton::Select);
        press(&mut g, GbButton::Down); // one below its own slot
        press(&mut g, GbButton::A);
        assert_eq!(g.pc_menu.as_ref().unwrap().move_mode, None);
        let order: Vec<&str> = g.pc_items.slots.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(order, vec!["ANTIDOTE", "POTION", "REPEL"], "same-slot drop");
        // The trailing CANCEL row has nothing to lift.
        for _ in 0..6 {
            press(&mut g, GbButton::Down);
        }
        assert_eq!(
            g.pc_menu.as_ref().unwrap().cursor,
            g.pc_items.slots.len(),
            "the CANCEL row"
        );
        press(&mut g, GbButton::Select);
        assert_eq!(g.pc_menu.as_ref().unwrap().move_mode, None, "CANCEL cannot move");
        assert_eq!(g.pc_menu.as_ref().unwrap().page, 3, "…and it is still the list");
    }
