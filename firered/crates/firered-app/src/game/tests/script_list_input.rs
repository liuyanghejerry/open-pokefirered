fn open_powder_list_for_input_course() -> FireRedGame {
    let mut g=game_on("CeruleanCity_House5",7,5);
    g.set_flag("FLAG_SYS_GOT_BERRY_POUCH");
    g.set_flag("FLAG_GOT_POWDER_JAR");
    field029_tap(&mut g,GbButton::Up);
    field029_tap(&mut g,GbButton::A);
    field029_drive_until(&mut g,"powder list input course",|g|
        g.script_overlay_kind()==Some("list_menu"));
    assert_eq!(g.vars.get("VAR_0x8004"),5,"original powder list ID");
    g
}
fn script_list_position(g:&FireRedGame)->(usize,usize) {
    let Some(ScriptOverlay::ListMenu{cursor,top})=g.script_overlay else {
        panic!("original list must retain input: {}",g.debug_state());
    };(cursor,top)
}
#[test]
fn script_list_uses_original_bounds_centered_scroll_repeat_and_ignores_start() {
    let mut g=open_powder_list_for_input_course();
    field029_tap(&mut g,GbButton::Up);
    field029_tap(&mut g,GbButton::Start);
    assert_eq!(script_list_position(&g),(0,0));
    for _ in 0..4 {field029_tap(&mut g,GbButton::Down);}
    assert_eq!(script_list_position(&g),(4,0));
    field029_tap(&mut g,GbButton::Down);
    assert_eq!(script_list_position(&g),(5,1));
    for _ in 0..10 {field029_tap(&mut g,GbButton::Down);}
    assert_eq!(script_list_position(&g),(11,5),"bottom does not wrap");
    for _ in 0..14 {field029_tap(&mut g,GbButton::Up);}
    assert_eq!(script_list_position(&g),(0,0),"top does not wrap");
    let mut held=InputState::new();held.press(GbButton::Down);
    for _ in 0..60 {g.update(&held);}
    g.update(&InputState::new());
    assert!(script_list_position(&g).0>1,"held D-pad repeats through actual ReadKeys");
    field029_tap(&mut g,GbButton::B);
    field029_scene_done(&mut g,"powder input course releases");
    assert_eq!(g.list_menu_saved,None);
    assert!(!g.powder_window);
}
#[test]
fn script_list_simultaneous_a_b_selects_row_and_exit_row_destroys_list() {
    let mut g=open_powder_list_for_input_course();
    let mut both=InputState::new();both.press(GbButton::A);both.press(GbButton::B);
    g.update(&both);g.update(&InputState::new());
    assert_eq!(g.vars.get("VAR_RESULT"),0,"ListMenu_ProcessInput gives fresh A priority");
    assert_eq!(g.list_menu_saved,None,"powder selected row destroys its list");
    field029_choice(&mut g,"powder A+B reaches exchange confirmation");
    field029_tap(&mut g,GbButton::B);
    field029_drive_until(&mut g,"powder NO recreates list",|g|
        g.script_overlay_kind()==Some("list_menu"));
    assert_eq!(script_list_position(&g),(0,0));
    for _ in 0..11 {field029_tap(&mut g,GbButton::Down);}
    field029_tap(&mut g,GbButton::A);
    assert_eq!(g.vars.get("VAR_RESULT"),11,"EXIT is its own positive row, not B's 127");
    field029_scene_done(&mut g,"powder EXIT releases");
    assert_eq!(g.list_menu_saved,None);
    assert!(!g.powder_window);
}
#[test]
fn powder_exchange_original_item_id_receipt_debit_and_full_bag_nonpayment() {
    for full in [false,true] {
        let mut g=game_on("CeruleanCity_House5",7,5);
        g.set_flag("FLAG_SYS_GOT_BERRY_POUCH");
        g.set_flag("FLAG_GOT_POWDER_JAR");
        g.berry_powder=50;
        if full {assert!(g.bag.add("ENERGY_POWDER",999));}
        let before=g.bag.count("ENERGY_POWDER");
        field029_tap(&mut g,GbButton::Up);
        field029_tap(&mut g,GbButton::A);
        field029_drive_until(&mut g,"funded powder exchange list",|g|
            g.script_overlay_kind()==Some("list_menu"));
        field029_tap(&mut g,GbButton::A);
        field029_choice(&mut g,"funded powder price confirmation");
        assert_eq!((g.vars.get("VAR_0x8008"),g.vars.get("VAR_0x8009")),(30,50));
        field029_tap(&mut g,GbButton::A);
        if full {
            let text=field029_scene_done(&mut g,"full bag ends exchange without payment").join(" ");
            assert!(text.contains("full"),"{text}");
            assert_eq!(g.bag.count("ENERGY_POWDER"),before);
            assert_eq!(g.berry_powder,50);
        } else {
            let text=field029_drive_until(&mut g,"item receipt precedes trade-more question",field082_choice_ready).join(" ");
            assert!(text.contains("ENERGYPOWDER"),"{text}");
            assert_eq!(g.bag.count("ENERGY_POWDER"),before+1);
            assert_eq!(g.berry_powder,0);
            assert_eq!(g.bag.count("NONE"),0);
            field029_tap(&mut g,GbButton::B);
            field029_scene_done(&mut g,"no further powder exchange releases");
        }
        assert!(!g.powder_window);
        assert!(g.script_overlay.is_none());
    }
}

#[test]
fn script_list_arrow_callback_runs_once_and_recreation_resets_its_phase() {
    let mut g=game_on("CeruleanCity_House1",6,6);
    field029_tap(&mut g,GbButton::Up);
    field029_tap(&mut g,GbButton::A);
    field029_drive_until(&mut g,"badge list arrow creation",|g|
        g.script_overlay_kind()==Some("list_menu"));
    let fresh=g.script_list_arrows.as_ref().unwrap().debug();
    assert_eq!(fresh["up_phase"],0);
    assert_eq!(fresh["down_phase"],0);
    assert_eq!(fresh["up_visible"],false);
    assert_eq!(fresh["down_visible"],false);
    idle_frames(&mut g,1);
    let first=g.script_list_arrows.as_ref().unwrap().debug();
    assert_eq!(first["up_phase"],8);
    assert_eq!(first["down_phase"],-8);
    assert_eq!(first["up_visible"],false);
    assert_eq!(first["down_visible"],true);
    let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
    g.draw_list_menu(&mut fb,0,0);
    g.draw_list_menu(&mut fb,0,0);
    assert_eq!(g.script_list_arrows.as_ref().unwrap().debug(),first,"draws never advance callbacks");
    for _ in 0..3 {field029_tap(&mut g,GbButton::Down);}
    let mut active=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
    g.draw(&mut active);
    field029_tap(&mut g,GbButton::A);
    assert!(g.script_list_arrows.is_none(),"suspend destroys both scroll indicators");
    let mut suspended=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
    g.draw(&mut suspended);
    // Task_SuspendListMenu keeps the window/cursor; only the arrow sprites
    // are removed. This left pane excludes the centered arrow art.
    for y in 12..60 {for x in 10..25 {
        let o=(y*240+x)*4;
        assert_eq!(&active.data[o..o+4],&suspended.data[o..o+4],"suspended badge pane pixel{x},{y}");
    }}
    field029_drive_until(&mut g,"badge resume recreates arrow pair",|g|
        g.script_overlay_kind()==Some("list_menu"));
    assert_eq!(g.script_list_arrows.as_ref().unwrap().debug(),fresh);
    idle_frames(&mut g,1);
    let resumed=g.script_list_arrows.as_ref().unwrap().debug();
    assert_eq!(resumed["up_visible"],true);
    assert_eq!(resumed["down_visible"],true);
    field029_tap(&mut g,GbButton::B);
    assert!(g.script_list_arrows.is_none());
    field029_scene_done(&mut g,"badge arrow cancel releases field");
}

#[test]
fn silph_real_pad_initial_position_cancel_exit_and_same_floor_preserve_destination() {
    for (floor,total,top) in [(11,0,0),(6,5,1),(4,7,3),(2,9,5),(1,10,5)] {
        for exit_row in [false,true] {
            let mut g=game_on("SilphCo_Elevator",0,3);
            let map=format!("SilphCo_{floor}F");
            g.dynamic_warp_dest=Some((map.clone(),22,3));
            let destination=g.dynamic_warp_dest.clone();
            field029_tap(&mut g,GbButton::Up);field029_tap(&mut g,GbButton::A);
            field029_drive_until(&mut g,"Silph initial list",|g|g.script_overlay_kind()==Some("list_menu"));
            assert_eq!(script_list_position(&g),(total,top));
            assert_eq!(g.vars.get("VAR_RESULT")as usize,total-top,"special returns row, not absolute index");
            if exit_row {
                for _ in total..11 {field029_tap(&mut g,GbButton::Down);}
                field029_tap(&mut g,GbButton::A);
            } else {field029_tap(&mut g,GbButton::B);}
            field029_scene_done(&mut g,"Silph cancellation releases");
            assert_eq!(g.dynamic_warp_dest,destination);
            assert!(g.elevator_floor_window.is_none());
            assert!(g.script_list_arrows.is_none());
            assert_eq!(g.map.name(),"SilphCo_Elevator");
        }
    }
    let mut g=game_on("SilphCo_Elevator",2,4);
    field029_tap(&mut g,GbButton::A);
    assert!(g.elevator_menu.is_none(),"off-pad A must not open a synthetic floor menu");
    assert!(g.script_run.is_none());
    let mut g=game_on("SilphCo_Elevator",0,3);
    g.dynamic_warp_dest=Some(("SilphCo_4F".into(),22,3));
    field029_tap(&mut g,GbButton::Up);field029_tap(&mut g,GbButton::A);
    field029_drive_until(&mut g,"Silph same floor list",|g|g.script_overlay_kind()==Some("list_menu"));
    field029_tap(&mut g,GbButton::A);
    field029_scene_done(&mut g,"Silph same floor releases without ride");
    assert!(g.camera_shake.is_none());
    assert!(!g.has_flag("FLAG_TEMP_2"),"same-floor branch skips AnimateElevator");
}

#[test]
fn all_427_original_elevator_initial_positions_reset_globals_and_return_visible_row() {
    let mut g=game_on("SilphCo_Elevator",0,3);
    let mut count=0;
    for line in include_str!("../../../../../assets/field_message_native/elevator-position-native/trace.csv").lines().skip(1) {
        let v:Vec<_>=line.split(',').collect();
        g.dynamic_warp_dest=Some((v[0].into(),0,0));
        g.elevator_list_position=(9,9);
        let result=g.init_elevator_floor_select_menu_pos();
        assert_eq!(g.elevator_list_position,(v[1].parse().unwrap(),v[2].parse().unwrap()),"original map{}",v[0]);
        assert_eq!(result,v[3].parse::<u16>().unwrap(),"original return for{}",v[0]);
        count+=1;
    }
    assert_eq!(count,427);
}

#[test]
fn silph_actual_floor_door_entry_records_original_dynamic_warp_and_initial_list_position() {
    let mut g=game_on("SilphCo_1F",22,4);
    step(&mut g,GbButton::Up,STEP);pump_warp(&mut g);
    assert_eq!(g.map.name(),"SilphCo_Elevator");
    assert_eq!(g.dynamic_warp_dest.as_ref().map(|(m,_,_)|m.as_str()),Some("SilphCo_1F"));
    assert_eq!(g.dynamic_warp_dest_id,Some(4));
    step(&mut g,GbButton::Up,STEP);
    step(&mut g,GbButton::Left,STEP*2);
    step(&mut g,GbButton::Up,STEP);
    assert_eq!(g.actor.tile(),(0,3));
    field029_tap(&mut g,GbButton::Up);field029_tap(&mut g,GbButton::A);
    field029_drive_until(&mut g,"Silph natural entry list",|g|g.script_overlay_kind()==Some("list_menu"));
    assert_eq!(script_list_position(&g),(10,5));
    field029_tap(&mut g,GbButton::B);
    field029_scene_done(&mut g,"Silph natural entry cancel");
    assert_eq!(g.dynamic_warp_dest_id,Some(4));
}

#[test]
fn silph_legacy_origin_only_save_reads_the_same_dynamic_floor_without_rewriting_it() {
    let mut g=game_on("SilphCo_Elevator",0,3);
    g.dynamic_warp_dest=None;g.dynamic_warp_dest_id=None;
    g.dynamic_warp_origin=Some(("SilphCo_4F".into(),22,4));g.dynamic_warp_origin_id=Some(6);
    let save=g.to_save();let mut cold=game_on("Route1",10,10);cold.load_save(&save);
    assert_eq!(cold.init_elevator_floor_select_menu_pos(),4);
    assert_eq!(cold.elevator_list_position,(3,4));
    cold.run_stmt_stub("special",vec!["GetElevatorFloor"]);
    assert_eq!(cold.vars.get("VAR_ELEVATOR_FLOOR"),7);
    assert_eq!(cold.dynamic_warp_dest,None,"read legacy split-slot state without rewriting raw saves");
    assert_eq!(cold.dynamic_warp_origin,save.dynamic_warp_origin);
}

#[test]
fn original_elevators_all_walkable_off_pad_a_directions_never_open_legacy_selectors() {
    let mut cases=0;
    for map in ["SilphCo_Elevator","RocketHideout_Elevator","CeladonCity_DepartmentStore_Elevator","TrainerTower_Elevator"] {
        let template=game_on(map,0,3);
        let tiles:Vec<_>=(0..template.map.map_height()as i32).flat_map(|y|
            (0..template.map.map_width()as i32).map(move|x|(x,y))).collect();
        for (x,y) in tiles {
            if template.map.is_blocked(x,y) {continue;}
            for (button,dir,dx,dy) in [(GbButton::Up,Direction::Up,0,-1),(GbButton::Down,Direction::Down,0,1),
                (GbButton::Left,Direction::Left,-1,0),(GbButton::Right,Direction::Right,1,0)] {
                if template.events.bg_at(x+dx,y+dy).is_some() {continue;}
                for unlocked in [false,true] {
                    let mut g=game_on(map,x,y);
                    if unlocked {g.set_flag("FLAG_CAN_USE_ROCKET_HIDEOUT_LIFT");}
                    g.actor.set_facing(dir);
                    let _=button; // direction is fixture setup; A is the real tested input
                    field029_tap(&mut g,GbButton::A);
                    assert!(g.elevator_menu.is_none(),"{map} off-pad{x},{y}/{dir:?}/key{unlocked}");
                    assert!(g.script_overlay.is_none()&&g.multichoice.is_none(),"off-pad selector {map}/{x},{y}");
                    assert!(g.script_run.is_none(),"off-pad script {map}/{x},{y}");
                    cases+=1;
                }
            }
        }
    }
    assert!(cases>=100,"all native room tiles/directions: {cases}");
}

#[test]
fn all_original_elevator_panels_keep_their_scripts_and_rocket_key_gate() {
    for (map,x,y,dir) in [("SilphCo_Elevator",0,3,Direction::Up),
        ("RocketHideout_Elevator",0,3,Direction::Up),
        ("CeladonCity_DepartmentStore_Elevator",0,3,Direction::Up),
        ("CeladonCity_DepartmentStore_Elevator",3,1,Direction::Right),
        ("TrainerTower_Elevator",0,3,Direction::Up)] {
        let mut g=game_on(map,x,y);g.set_flag("FLAG_CAN_USE_ROCKET_HIDEOUT_LIFT");
        g.actor.set_facing(dir);field029_tap(&mut g,GbButton::A);
        field029_drive_until(&mut g,"original elevator pad",|g|
            g.script_overlay_kind()==Some("list_menu")||g.multichoice.is_some());
        assert!(g.elevator_menu.is_none(),"{map} uses its original script");
        field029_tap(&mut g,GbButton::B);
        field029_scene_done(&mut g,"original elevator pad cancel");
    }
    let mut g=game_on("RocketHideout_Elevator",0,3);
    g.actor.set_facing(Direction::Up);field029_tap(&mut g,GbButton::A);
    let text=field029_scene_done(&mut g,"rocket lift still needs the key").join(" ");
    assert!(text.to_ascii_lowercase().contains("key"),"{text}");
    assert!(g.multichoice.is_none()&&g.elevator_menu.is_none());
    assert!(g.dynamic_warp_dest.is_none());
}
