    use super::*;
    #[test]
    fn native_fly_maps_keep_regions_separate_and_use_grid_input() {
        let mut game=FireRedGame::new("PalletTown").unwrap();
        for row in firered_data::region_map::native_fly_destinations() {game.set_flag(&row.visit_flag);}
        for (section,count) in [("PALLET_TOWN",13),("ONE_ISLAND",3),("FOUR_ISLAND",2),("SIX_ISLAND",2)] {
            let mut menu=crate::battle::StartMenu::new(1,true);
            menu.native_fly_map=crate::fly_map::FlyMap::new(section,"",(0,0),(1,1),false,4,
                crate::fly_map::flag_names().filter(|flag|game.has_flag(flag)).map(str::to_owned).collect());
            menu.open_fly_map_from_party(Some(section));game.menu=Some(menu);
            crate::debug_proto::run_script(&mut game,"step 100\n").unwrap();
            let menu=game.menu.as_ref().unwrap();
            assert_eq!(menu.fly_destinations().len(),count);
            let map=menu.native_fly_map.as_ref().unwrap();
            assert!(map.ready());assert_eq!(map.section(),section);
            // A full game draw must equal the opaque native screen, regardless
            // of the hidden field or prior framebuffer contents.
            let config=dotzuki_engine::render_config::RenderConfig::new(240,160);
            let mut expected=FrameBuffer::new(config,Rgba::rgb(255,0,255));
            map.draw(&mut expected);
            let mut actual=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(0,255,0));
            game.draw_game_frame(&mut actual);
            assert_eq!(actual.data,expected.data,"opaque FLY screen for {section}");
        }
        // A request for a visited place on a different region must still fail.
        let old=game.actor.tile();
        game.menu.as_mut().unwrap().request=Some(crate::battle::MenuAction::FlyTo("PALLET_TOWN"));
        crate::debug_proto::run_script(&mut game,"step 1\n").unwrap();
        assert_eq!(game.map.name(),"PalletTown");assert_eq!(game.actor.tile(),old);
        assert!(game.menu.is_some());
    }

    #[test]
    fn fly_list_and_confirm_both_require_a_visited_destination() {
        let mut game = FireRedGame::new("PalletTown").unwrap();
        for row in firered_data::region_map::native_fly_destinations() {
            game.clear_flag(&row.visit_flag);
        }
        game.set_flag("FLAG_WORLD_MAP_VIRIDIAN_CITY");
        let mut menu = crate::battle::StartMenu::new(1, true);
        menu.state = crate::battle::MenuState::TownMap;
        menu.fly_map_from_party = true;
        menu.world_region = "kanto".into();
        game.menu = Some(menu);
        crate::debug_proto::run_script(&mut game, "step 40\n").unwrap();
        let menu = game.menu.as_ref().unwrap();
        assert_eq!(menu.fly_destinations().iter().map(|s| s.id).collect::<Vec<_>>(),
            ["VIRIDIAN_CITY"]);
        // A stale request must not bypass the same live flag check.
        let position = game.actor.tile();
        game.menu.as_mut().unwrap().request = Some(crate::battle::MenuAction::FlyTo("INDIGO_PLATEAU"));
        crate::debug_proto::run_script(&mut game, "step 1\n").unwrap();
        assert_eq!(game.map.name(), "PalletTown");
        assert_eq!(game.actor.tile(), position);
        game.clear_flag("FLAG_WORLD_MAP_VIRIDIAN_CITY");
        crate::debug_proto::run_script(&mut game, "step 1\n").unwrap();
        assert!(game.menu.as_ref().unwrap().fly_destinations().is_empty());
    }
