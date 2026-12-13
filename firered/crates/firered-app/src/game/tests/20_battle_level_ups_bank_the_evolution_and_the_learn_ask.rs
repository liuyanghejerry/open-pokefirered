
    /// M824: a level-up *inside* the battle banks what the field still owes —
    /// the evolution (`gLeveledUpInBattle` → `TryEvolvePokemon`, and only on a
    /// won battle) and the move a full moveset could not take.
    #[test]
    fn battle_level_ups_bank_the_evolution_and_the_learn_ask() {
        let gr = firered_data::Growth::load();
        // (a) CHARMANDER crosses its level-16 evolution mid-fight.
        let mut g = game_on("Route1", 10, 6);
        let mut mon = firered_data::Mon::new(
            &g.pokedex,
            "CHARMANDER",
            15,
            &["SCRATCH", "GROWL", "EMBER", "METAL_CLAW"],
        );
        mon.exp = gr.exp_for_level("CHARMANDER", 16) - 1;
        g.party[0] = mon;
        g.start_trainer_battle("BUG_CATCHER_RICK");
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        if let Some(b) = g.battle.as_mut() {
            b.debug_weaken_enemies(1);
        }
        run_battle_to_completion(&mut g);
        assert_eq!(g.party[0].level, 16, "the level came in the battle");
        let scene=g.evolution_scene.as_ref().expect("TryEvolve starts before field return");
        assert_eq!((scene.idx,scene.from.as_str(),scene.to.as_str()),(0,"CHARMANDER","CHARMELEON"));
        assert!(g.battle_evolution_return.is_some(),"saved battle callback remains suspended");
        assert!(g.field_fade_in.is_none());
        drain_evolutions(&mut g);
        assert_eq!(g.party[0].species, "CHARMELEON", "the scene played it out");

        // (b) …and the move a full set cannot take waits for the summary.
        let mut g2 = game_on("Route1", 10, 6);
        let mut mon = firered_data::Mon::new(
            &g2.pokedex,
            "CHARMANDER",
            18,
            &["SCRATCH", "GROWL", "EMBER", "METAL_CLAW"],
        );
        mon.exp = gr.exp_for_level("CHARMANDER", 19) - 1;
        g2.party[0] = mon;
        g2.start_trainer_battle("BUG_CATCHER_RICK");
        let mut input = InputState::new();
        input.begin_frame();
        g2.update(&input);
        if let Some(b) = g2.battle.as_mut() {
            b.debug_weaken_enemies(1);
        }
        for _ in 0..8000 {
            if g2.battle_move_learning {break;}
            mash_frame(&mut g2, GbButton::A);
        }
        assert!(g2.battle_move_learning,"level-up pauses the ongoing battle");
        assert!(g2.native_battle_learn.is_some());assert!(g2.menu.is_none());
        drive_live_battle_to_summary(&mut g2);
        assert_eq!(g2.party[0].level, 19, "the level came in the battle");
        assert!(g2.battle_evolution_return.is_none());
        assert!(g2.battle.as_ref().unwrap().outcome.is_none());
        assert!(g2.evolution_scene.is_none(),"resolve full moveset before starting evolution");
        assert!(g2.field_fade_in.is_none(),"field return remains held while learning");
        assert_eq!(
            g2.pending_learns,
            vec![(0usize, "SMOKESCREEN".to_string())],
            "the full moveset's move waits for the summary"
        );
        let m = g2.menu.as_ref().expect("the summary page is up");
        assert_eq!(
            m.move_select.as_ref().map(|s| s.name.as_str()),
            Some("SMOKESCREEN")
        );
        assert!(
            g2.party[0].moves.iter().all(|(n, _)| n != "SMOKESCREEN"),
            "nothing placed yet"
        );
        let frame=g2.battle.as_ref().unwrap().frame;
        let tile=g2.actor.tile();
        for _ in 0..120 {g2.update(&InputState::default());}
        assert_eq!(g2.battle.as_ref().unwrap().frame,frame);
        assert_eq!(g2.actor.tile(),tile);
        press(&mut g2,GbButton::Down);press(&mut g2,GbButton::A);
        finish_live_battle_summary_return(&mut g2);
        finish_live_battle_learn_result(&mut g2);
        assert!(!g2.battle_move_learning);assert!(g2.pending_learns.is_empty());
        assert_eq!(g2.battle.as_ref().unwrap().player.moves[1].0,"SMOKESCREEN");
        assert_eq!(g2.party[0].moves[1].0,"SMOKESCREEN");
        assert!(g2.battle.as_ref().unwrap().outcome.is_none());
        run_battle_to_completion(&mut g2);
        drain_evolutions(&mut g2);
        assert_eq!(g2.party[0].moves[1].0,"SMOKESCREEN","finish must preserve the lesson");
    }

    #[test]
    fn live_double_learn_reuses_hm_retry_cancel_and_summary_before_session_close() {
        let mut g=game_on("Route1",10,6);let growth=firered_data::Growth::load();
        let mut partner=firered_data::Mon::new(&g.pokedex,"SNORLAX",50,&["TACKLE"]);
        partner.speed=500;partner.attack=500;
        let mut mon=firered_data::Mon::new(&g.pokedex,"CHARMANDER",18,&["DIVE","GROWL","EMBER","METAL_CLAW"]);
        mon.nickname="FLAME".into();mon.exp=growth.exp_for_level("CHARMANDER",19)-1;mon.speed=400;mon.sp_atk=400;
        g.party=vec![partner,mon];g.vars.set("VAR_RESULT",12345);
        let mut foes=vec![firered_data::Mon::new(&g.pokedex,"RATTATA",5,&["TACKLE"]),
            firered_data::Mon::new(&g.pokedex,"PIDGEY",5,&["TACKLE"])];
        for mon in &mut foes {mon.hp=1;}
        g.double_battle=Some(Box::new(DoubleBattle::new_trainer_shared(&g.pokedex,&g.party,"YOUNG_COUPLE_GIA_JES","GIA & JES",20,foes,&mut g.rng)));
        let mut input=InputState::default();
        for _ in 0..400 {
            if matches!(g.double_battle.as_ref().unwrap().phase,crate::double_battle::DPhase::Choose {..}) {break;}
            mash_frame(&mut g, GbButton::A);
        }
        idle_frames(&mut g,120);
        let db=g.double_battle.as_mut().unwrap();
        db.choose_action_at(&g.pokedex,&g.chart,0,"TACKLE",crate::double_battle::Side::Enemy,0);
        db.choose_action_at(&g.pokedex,&g.chart,1,"EMBER",crate::double_battle::Side::Enemy,1);
        for _ in 0..2000 {
            if g.battle_move_learning {break;}
            mash_frame(&mut g, GbButton::A);
        }
        assert!(g.battle_move_learning);assert_eq!(g.pending_learns,vec![(1,"SMOKESCREEN".into())]);
        let db=g.double_battle.as_ref().unwrap();
        assert!(db.outcome.is_none(),"second enemy and victory must wait for the live lesson");
        assert_eq!(db.enemy[1].mon.hp,1);assert_eq!(db.player[1].mon.moves[2].1,25);
        assert_eq!(g.vars.get("VAR_RESULT"),12345);assert!(g.double_battle.is_some());
        drive_live_battle_to_summary(&mut g);idle_frames(&mut g,2);
        let partner=g.double_battle.as_ref().unwrap().player[0].mon.moves.clone();
        let queue=g.double_battle.as_ref().unwrap().messages.clone();
        press(&mut g,GbButton::A);
        finish_live_battle_summary_return(&mut g);
        assert_eq!(live_learn_projection(&g)["text"]["string_id"], 319);
        for _ in 0..16 {
            let calls = g.rng.calls();
            g.update(&InputState::new());
            assert_eq!(g.rng.calls(), calls + 2, "VBlankIntr + VBlankCB_Battle while the learning script waits");
            assert_eq!(g.double_battle.as_ref().unwrap().rng.calls(), g.rng.calls(),
                "double BattleMainCB2 keeps the live shared RNG synchronized during HM text");
            assert_eq!(g.double_battle.as_ref().unwrap().messages, queue,
                "CB2 cannot execute the next battle action");
        }
        idle_frames(&mut g,400);
        assert_eq!(live_learn_projection(&g)["text"]["waiting_new_ab"], true);
        assert!(g.menu.is_none(), "HM refusal cannot reopen Summary without a fresh confirmation");
        press(&mut g,GbButton::B);
        idle_frames(&mut g,8);
        pump_summary_tasks(&mut g);
        assert!(g.menu.is_some());
        assert_eq!(g.double_battle.as_ref().unwrap().messages,queue);
        idle_frames(&mut g,2);press(&mut g,GbButton::B);finish_live_battle_summary_return(&mut g);idle_frames(&mut g,400);
        press(&mut g,GbButton::B);assert_eq!(live_learn_projection(&g)["phase"], "BufferMove");
        drive_live_battle_to_summary(&mut g);idle_frames(&mut g,2);
        press(&mut g,GbButton::Down);press(&mut g,GbButton::A);
        finish_live_battle_summary_return(&mut g);
        finish_live_battle_learn_result(&mut g);
        assert!(!g.battle_move_learning);assert!(g.pending_learns.is_empty());assert!(g.double_battle.is_some());
        assert_eq!(g.party[1].moves[1].0,"SMOKESCREEN");
        assert_eq!(g.double_battle.as_ref().unwrap().player[1].mon.moves[1].0,"SMOKESCREEN");
        assert_eq!(g.double_battle.as_ref().unwrap().player[0].mon.moves,partner);
        assert_eq!(g.vars.get("VAR_RESULT"),12345);
        if let Ok(path)=std::env::var("FRLG_DOUBLE_LEARN_SCREENSHOT") {
            idle_frames(&mut g,600);
            let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32,SCREEN_H as u32),Rgba::BLACK);
            g.draw(&mut fb);fb.save_png(std::path::Path::new(&path)).unwrap();
        }
        for _ in 0..4000 {
            if g.double_battle.is_none() {break;}
            mash_frame(&mut g, GbButton::A);
        }
        assert!(g.double_battle.is_none());assert_eq!(g.vars.get("VAR_RESULT"),1);
        assert!(g.pending_learns.is_empty(),"no duplicate post-battle lesson");
        assert_eq!(g.party[1].moves[1].0,"SMOKESCREEN");
    }

    // Published-window, palette and choice geometry assertions now live with
    // the shared native printer owner in live_battle_learn/tests.rs.

    #[test]
    fn live_battle_learn_intro_waits_for_each_page_and_delete_no_preserves_the_lesson() {
        let mut g=game_on("Route1",10,6);let growth=firered_data::Growth::load();
        let mut mon=firered_data::Mon::new(&g.pokedex,"CHARMANDER",18,
            &["SCRATCH","GROWL","EMBER","METAL_CLAW"]);
        mon.nickname="FLAME".into();mon.exp=growth.exp_for_level("CHARMANDER",19)-1;
        g.party[0]=mon;g.start_trainer_battle("BUG_CATCHER_RICK");
        g.update(&InputState::default());g.battle.as_mut().unwrap().debug_weaken_enemies(1);
        let mut input=InputState::default();
        for _ in 0..8000 {
            if g.battle_move_learning {break;}
            mash_frame(&mut g, GbButton::A);
        }
        assert!(g.battle_move_learning);let frame=g.battle.as_ref().unwrap().frame;
        let moves=g.party[0].moves.clone();
        for (id,text) in [(16,"FLAME is trying to\nlearn SMOKESCREEN."),
            (17,"But, FLAME can't learn\nmore than four moves.")] {
            idle_frames(&mut g,400);
            assert_eq!(live_learn_projection(&g)["text"]["string_id"],id);
            assert!(g.menu.is_none());
            let mut raw = crate::battle_text::expanded(text);
            raw.extend([0xfb, 0xff]);
            assert_eq!(live_learn_projection(&g)["raw"],serde_json::json!(raw));
            assert_eq!(live_learn_projection(&g)["text"]["waiting_new_ab"],true);
            assert_eq!(g.battle.as_ref().unwrap().frame,frame);
            press(&mut g,GbButton::A);
            assert_eq!(live_learn_projection(&g)["text"]["string_id"],id,
                "the printer confirmation cannot run the next script instruction in the same CB1");
            idle_frames(&mut g,4);
        }
        idle_frames(&mut g,400);
        assert_eq!(live_learn_projection(&g)["phase"],"DeleteInput");
        let mut raw = crate::battle_text::expanded("Delete a move to make\nroom for SMOKESCREEN?");
        raw.push(0xff);
        assert_eq!(live_learn_projection(&g)["raw"],serde_json::json!(raw));
        if let Ok(path)=std::env::var("FRLG_LIVE_LEARN_DELETE_SCREENSHOT") {
            let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32,SCREEN_H as u32),Rgba::BLACK);
            g.draw(&mut fb);fb.save_png(std::path::Path::new(&path)).unwrap();
        }
        press(&mut g,GbButton::Down);press(&mut g,GbButton::A);
        assert_eq!(live_learn_projection(&g)["phase"],"Decline");assert_eq!(g.pending_learns.len(),1);
        assert_eq!(g.party[0].moves,moves);assert_eq!(g.battle.as_ref().unwrap().frame,frame);
        idle_frames(&mut g,400);press(&mut g,GbButton::B); // keep learning
        assert_eq!(live_learn_projection(&g)["phase"],"BufferMove");assert!(g.menu.is_none());
        drive_live_battle_to_summary(&mut g);idle_frames(&mut g,2);
        press(&mut g,GbButton::Down);press(&mut g,GbButton::A);
        finish_live_battle_summary_return(&mut g);
        assert_eq!(g.party[0].moves[1].0,"SMOKESCREEN");
        assert_eq!(g.party[0].nickname,"FLAME");
        assert_eq!(live_learn_projection(&g)["phase"],"Poof");
        let mut sequence = Vec::new();
        for _ in 0..4000 {
            if !g.battle_move_learning { break; }
            let p=live_learn_projection(&g);
            if p["text"]["waiting_new_ab"]==true {
                let id=p["text"]["string_id"].as_u64().unwrap();
                if sequence.last()!=Some(&id) {sequence.push(id);}
                if id==19 {
                    let mut expected=crate::battle_text::expanded("FLAME forgot\nGROWL.");expected.extend([0xfb,0xff]);
                    assert_eq!(p["raw"],serde_json::json!(expected));
                }
                if id==15 {
                    if let Ok(path)=std::env::var("FRLG_LIVE_LEARN_SUCCESS_SCREENSHOT") {
                        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32,SCREEN_H as u32),Rgba::BLACK);
                        g.draw(&mut fb);fb.save_png(std::path::Path::new(&path)).unwrap();
                    }
                }
            }
            mash_frame(&mut g,GbButton::A);
        }
        assert_eq!(sequence,vec![219,19,220,15],"native result pages precede battle resumption in original order");
        assert!(!g.battle_move_learning);assert!(g.pending_learns.is_empty());
        let mut pages=Vec::new();run_battle_to_completion_recording(&mut g,&mut pages);
        assert!(pages.iter().all(|p|!p.contains("Poof!")),"native completion must not replay the legacy result queue");
    }

    #[test]
    fn live_battle_learn_hm_retry_and_stop_confirmation_keep_the_battle_suspended() {
        let mut g=game_on("Route1",10,6);let growth=firered_data::Growth::load();
        let mut mon=firered_data::Mon::new(&g.pokedex,"CHARMANDER",18,
            &["DIVE","SCRATCH","EMBER","METAL_CLAW"]);
        mon.exp=growth.exp_for_level("CHARMANDER",19)-1;g.party[0]=mon;
        g.vars.set("VAR_RESULT",12345);g.start_trainer_battle("BUG_CATCHER_RICK");
        g.update(&InputState::default());g.battle.as_mut().unwrap().debug_weaken_enemies(1);
        let mut input=InputState::default();
        for _ in 0..8000 {
            if g.battle_move_learning {break;}
            mash_frame(&mut g, GbButton::A);
        }
        assert!(g.battle_move_learning);drive_live_battle_to_summary(&mut g);idle_frames(&mut g,2);
        let frame=g.battle.as_ref().unwrap().frame;let moves=g.party[0].moves.clone();
        press(&mut g,GbButton::A);finish_live_battle_summary_return(&mut g);
        assert_eq!(live_learn_projection(&g)["text"]["string_id"],319);
        assert!(g.menu.is_none());assert!(g.battle.as_ref().unwrap().move_learn.is_some());
        if let Ok(path)=std::env::var("FRLG_LIVE_BATTLE_HM_SCREENSHOT") {
            for _ in 0..400 {
                if live_learn_projection(&g)["text"]["waiting_new_ab"]==true {break;}
                g.update(&InputState::default());
            }
            let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32,SCREEN_H as u32),Rgba::BLACK);
            g.draw(&mut fb);fb.save_png(std::path::Path::new(&path)).unwrap();
        }
        idle_frames(&mut g,400);
        assert_eq!(live_learn_projection(&g)["text"]["waiting_new_ab"],true);
        assert!(g.menu.is_none(), "idle frames must not answer the native HM paragraph");
        press(&mut g,GbButton::A);idle_frames(&mut g,8);pump_summary_tasks(&mut g);
        assert!(g.menu.is_some());
        assert_eq!(g.pending_learns,vec![(0,"SMOKESCREEN".into())]);
        assert_eq!(g.party[0].moves,moves);assert_eq!(g.battle.as_ref().unwrap().frame,frame);
        idle_frames(&mut g,2);press(&mut g,GbButton::B);
        finish_live_battle_summary_return(&mut g);
        assert_eq!(live_learn_projection(&g)["phase"],"Decline");idle_frames(&mut g,400);
        press(&mut g,GbButton::B); // NO: keep learning
        assert!(g.battle_move_learning);assert_eq!(live_learn_projection(&g)["phase"],"BufferMove");
        assert_eq!(g.pending_learns.len(),1);assert!(g.menu.is_none());
        drive_live_battle_to_summary(&mut g);
        idle_frames(&mut g,2);press(&mut g,GbButton::B);
        finish_live_battle_summary_return(&mut g);idle_frames(&mut g,400);
        press(&mut g,GbButton::A); // YES: stop, then resume the battle
        assert!(g.battle_move_learning, "the next script opcode owns the result text");
        idle_frames(&mut g,1);
        assert!(g.battle_move_learning, "the native declined paragraph still owns the battle");
        finish_live_battle_learn_result(&mut g);
        assert!(!g.battle_move_learning);assert!(g.pending_learns.is_empty());
        assert!(g.battle.as_ref().unwrap().move_learn.is_none());
        assert_eq!(g.party[0].moves,moves);assert_eq!(g.vars.get("VAR_RESULT"),12345);
        assert!(g.battle.as_ref().unwrap().outcome.is_none());
        run_battle_to_completion(&mut g);drain_evolutions(&mut g);
    }

    /// Winning a wild battle grants the defeated species' effortYield to
    /// every exp receiver (MonGainEVs) — RATTATA yields 1 SPEED.
    #[test]
    fn wild_battles_grant_effort_values() {
        let mut g = game_on("Route1", 10, 6);
        let yield_ = g.pokedex.species("RATTATA").unwrap().ev_yield;
        assert_eq!(yield_[3], 1, "rattata yields 1 speed");
        assert_eq!(g.party[0].evs[3], 0);
        g.pending_encounter = Some(("RATTATA".to_string(), 3));
        let mut input = InputState::new();
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.debug_weaken_enemies(1);
        }
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        assert_eq!(g.party[0].evs[3], 1, "speed effort gained");
        // The share holder earns it from the bench too.
        g.party.push(firered_data::Mon::new(&g.pokedex, "PIDGEY", 5, &["TACKLE"]));
        g.party[1].held_item = Some("EXP_SHARE".into());
        let bench_evs = g.party[1].evs;
        g.pending_encounter = Some(("RATTATA".to_string(), 3));
        input.begin_frame();
        g.update(&input);
        pump_encounter(&mut g);
        if let Some(b) = g.battle.as_mut() {
            b.debug_weaken_enemies(1);
        }
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        assert_eq!(g.party[1].evs[3], bench_evs[3] + 1, "bench share holder gains EVs");
        assert_eq!(g.party[0].evs[3], 2, "field mon gains again");
    }

    /// Shedinja's max HP pins to 1 (CalculateMonStats SPECIES_SHEDINJA).
    #[test]
    fn shedinja_has_one_max_hp() {
        let g = game_on("Route1", 10, 6);
        let shed = firered_data::Mon::new(&g.pokedex, "SHEDINJA", 50, &["SCRATCH"]);
        assert_eq!(shed.max_hp, 1);
        assert_eq!(shed.hp, 1);
    }

    /// The key item's region view must not offer or execute party FLY.
    #[test]
    fn town_map_uses_johto_artwork_and_does_not_offer_kanto_flights() {
        let mut g = game_on("Johto_NewBarkTown", 10, 6);
        g.bag.add("TOWN_MAP", 1);
        g.menu=Some(crate::battle::StartMenu::new(1,true));
        let idx=g.bag.slots.iter().position(|(n,_)| n=="TOWN_MAP").unwrap();
        g.use_bag_item_on(idx,0);
        assert_eq!(g.menu.as_ref().unwrap().world_region,"johto");
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::rgb(0,0,0));
        g.draw(&mut fb);
        assert_eq!(fb.get_pixel(6,18).map(|c| (c.r,c.g,c.b)),Some((147,188,128)),"uses the saved Johto land color");
        press(&mut g,GbButton::A);
        assert_eq!(g.map.name(),"Johto_NewBarkTown");
    }

    #[test]
    fn registered_town_map_browses_the_islands_from_indoors_and_returns_to_field() {
        let mut g = game_on("OneIsland_PokemonCenter_1F", 15, 7);
        g.vars.set("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 4);
        g.escape_warp = Some(("OneIsland".into(), 14, 6));
        g.bag.add("TOWN_MAP",1);
        g.registered_item=Some("TOWN_MAP".into());
        g.set_flag("FLAG_SYS_SEVII_MAP_123");
        press(&mut g,GbButton::Select);
        tm_field_wait(&mut g,"Town Map ready",|g|g.menu.as_ref().and_then(|m|m.native_fly_map.as_ref()).is_some_and(|m|m.ready()));
        let view=|g:&FireRedGame|{let m=g.menu.as_ref().unwrap().native_fly_map.as_ref().unwrap();(m.region,m.section(),m.cursor.x,m.cursor.y)};
        assert_eq!(view(&g),(1,"ONE_ISLAND",1,8));
        press(&mut g,GbButton::Right);
        idle_frames(&mut g,8);
        assert_eq!(view(&g),(1,"KINDLE_ROAD",2,8));
        press(&mut g,GbButton::Start);
        press(&mut g,GbButton::A);
        idle_frames(&mut g,45);
        press(&mut g,GbButton::Up);
        press(&mut g,GbButton::A);
        idle_frames(&mut g,45);
        assert_eq!(view(&g).0,0);
        press(&mut g,GbButton::Select);
        tm_field_wait(&mut g,"registered map returns to the field",|g|g.menu.is_none());
        assert_eq!(g.actor.tile(),(15,7));
    }

    #[test]
    fn town_map_is_read_only_even_with_fly_and_badge() {
        let mut g = game_on("Route1", 10, 6);
        g.party[0].moves.push(("FLY".into(), 15));
        g.set_flag("FLAG_BADGE03_GET");
        g.bag.add("TOWN_MAP", 1);
        field_bag_root(&mut g);
        field_bag_select(&mut g,"TOWN_MAP");field_bag_choice(&mut g,"USE");
        tm_field_wait(&mut g,"read-only region map",|g|g.native_field_bag_yields() && g.menu.as_ref().and_then(|m|m.native_fly_map.as_ref()).is_some_and(|m|m.ready()));
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::TownMap
        ), "TOWN_MAP use opens the region map");
        assert_eq!(g.bag.count("TOWN_MAP"), 1, "never consumed");
        assert!(!g.menu.as_ref().unwrap().fly_map_from_party);
        for _ in 0..3 {
            press(&mut g, GbButton::Down);
            idle_frames(&mut g, 8);
        }
        press(&mut g, GbButton::A);
        assert!(matches!(g.menu.as_ref().unwrap().state, crate::battle::MenuState::TownMap));
        assert_eq!(g.map.name(), "Route1");
        assert_eq!(g.actor.tile(), (10, 6));
        press(&mut g, GbButton::B);
        // UseTownMapFromBag saves CB2_BagMenuFromStartMenu, not START itself.
        field_bag_ready(&mut g);
        assert!(matches!(g.menu.as_ref().unwrap().state, crate::battle::MenuState::Bag));
        // Reusing a menu after a party flight must not retain flight permission.
        g.menu.as_mut().unwrap().fly_map_from_party = true;
        field_bag_select(&mut g,"TOWN_MAP");field_bag_choice(&mut g,"USE");
        tm_field_wait(&mut g,"read-only map reopened",|g|g.native_field_bag_yields()&&g.menu.as_ref().is_some_and(|m|m.state==crate::battle::MenuState::TownMap));
        assert!(!g.menu.as_ref().unwrap().fly_map_from_party);
        press(&mut g, GbButton::A);
        assert_eq!(g.map.name(), "Route1");
    }

    /// The Game Freak designer (Celadon Condominiums 3F): an incomplete
    /// Kanto dex earns the pep talk; all 150 (Mew excluded, pokedex.c:110
    /// HasAllKantoMons) earns the DIPLOMA with the trainer name and count.
    #[test]
    fn diploma_shows_on_complete_kanto_dex() {
        let mut g = game_on("CeladonCity_Condominiums_3F", 3, 9);
        press(&mut g, GbButton::Up); // face the designer (3,8)
        press(&mut g, GbButton::A);
        let text = field082_read_text(&mut g, "designer's incomplete-dex pep talk");
        assert!(text.contains("game designer"), "incomplete dex: {text}");
        field082_finish(&mut g, "designer's first interaction releases");
        // Complete the Kanto dex: 150 entries (skip MEW, national 151).
        let dex = firered_data::Pokedex::load();
        let names: Vec<String> = dex
            .species_names()
            .into_iter()
            .filter(|n| {
                let no = dex.national_no(n);
                no.is_some() && no.unwrap() >= 1 && no.unwrap() <= 150
            })
            .collect();
        assert_eq!(names.len(), 150, "kanto dex minus mew");
        for n in &names {
            g.dex_caught.push(n.clone());
        }
        // Talk again after the first interaction has fully released.
        assert!(g.script_run.is_none(),"the first interaction fully released");
        press(&mut g,GbButton::A);
        until_dialogue(&mut g,120);
        assert!(field082_registered_text(&g).is_some_and(|text|text.contains("Congratulations")), "native congratulations precedes the diploma");
        field029_drive_until(&mut g, "designer's congratulations opens the diploma", |g|g.diploma.is_some());
        // The complete dex opens the full-screen certificate (decomp
        // special ShowDiploma).
        assert!(g.diploma.is_some(), "complete dex: diploma screen opens; trace={:?} dialogue={:?}",g.script_trace_snapshot(),field082_registered_text(&g));
        assert!(
            !g.diploma.as_ref().unwrap().national,
            "KANTO title (150 caught)"
        );
        press(&mut g, GbButton::B);
        assert!(g.diploma.is_some(), "original diploma ignores B, including while loading");
        for _ in 0..600 {
            if g.diploma.as_ref().is_some_and(|d|d.ready()) {break;}
            g.update(&InputState::new());
        }
        assert!(g.diploma.as_ref().is_some_and(|d|d.ready()));
        press(&mut g,GbButton::B);
        assert!(g.diploma.is_some(),"only a fresh A closes the original diploma");
        // Native FONT_NORMAL uses the inherited field text palette.
        use dotzuki_engine::render_config::RenderConfig;
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        g.draw(&mut fb);
        let mut ink = 0u32;
        for i in 0..(SCREEN_W * SCREEN_H) as usize {
            if fb.data[i * 4..i * 4 + 3] == [99, 99, 99] {
                ink += 1;
            }
        }
        assert!(ink > 50, "diploma text rendered ({ink} px)");
        // A starts the fade; the return callback and ExitNonDoor task must
        // complete before input is available again.
        press(&mut g, GbButton::A);
        assert!(g.diploma.is_some());
        for _ in 0..120 {if g.diploma.is_none(){break;}g.update(&InputState::new());}
        assert!(g.diploma.is_none());
        assert!(g.diploma_shown, "flag set");
        for _ in 0..10 { g.update(&InputState::new()); }
        assert!(!g.script_lock, "native script releases the player after dismissal");
        assert!(g.script_run.is_none());
        press(&mut g,GbButton::A);
        field029_drive_until(&mut g,"the diploma remains repeatable",|g|g.diploma.is_some());
    }

    /// The diploma upgrades to the NATIONAL title when the full National
    /// dex (HasAllMons, pokedex.c:123 — Mew/Lugia/Ho-Oh/Celebi/Jirachi/
    /// Deoxys excluded) is caught.
    #[test]
    fn diploma_national_variant() {
        let mut g = game_on("CeladonCity_Condominiums_3F", 3, 9);
        let dex = firered_data::Pokedex::load();
        let names: Vec<String> = dex
            .species_names()
            .into_iter()
            .filter(|n| {
                matches!(
                    dex.national_no(n),
                    Some(no) if (1..=150).contains(&no)
                        || (152..=248).contains(&no)
                        || (252..=384).contains(&no)
                )
            })
            .collect();
        assert_eq!(
            names.len(),
            380,
            "386 minus mew, lugia/ho-oh/celebi, jirachi/deoxys"
        );
        for n in &names {
            g.dex_caught.push(n.clone());
        }
        assert!(g.has_all_kanto_mons());
        assert!(g.has_all_mons(), "national complete");
        // Exactly one species short keeps it KANTO.
        let mut g2 = game_on("CeladonCity_Condominiums_3F", 3, 9);
        for n in &names[..names.len() - 1] {
            g2.dex_caught.push(n.clone());
        }
        assert!(!g2.has_all_mons());
    }

    /// VS SEEKER: charge -> use marks defeated rematchable trainers -> talk
    /// restarts the chain at the next stage -> winning advances the stage.
    #[test]
    fn vs_seeker_rematch_chain() {
        let mut g = game_on("Route3", 29, 11); // face CALVIN (29,10)
        // 1. Beat the base fight.
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g, "original contact callback", |g| g.battle.is_some() || g.double_battle.is_some());
        if let Some(b) = g.battle.as_mut() {
            b.debug_weaken_enemies(1);
        }
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        assert!(g.defeated_trainers.contains(&"YOUNGSTER_CALVIN".to_string()));
        // The initial win qualifies the base row without counting a rematch.
        assert!(g.rematch_wins.iter().any(|(b, w)| b == "YOUNGSTER_CALVIN" && *w == 0));
        field082_finish(&mut g,"base trainer post-battle release before VS Seeker");
        // 2. Uncharged seeker reports the missing steps and marks nobody.
        g.bag.add("VS_SEEKER", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "VS_SEEKER").unwrap();
        let msg = g.use_bag_item_on(idx, 0);
        assert!(msg.is_empty());
        assert!(vs_finish(&mut g).contains("isn't charged"));
        assert!(g.trainer_rematches.bytes().iter().all(|byte| *byte == 0));
        // 3. Charge it fully and use it: CALVIN becomes READY.
        g.vs_seeker_steps = 100;
        // The native animation advances the VBlank RNG before the response.
        g.rng = EncounterRng::from_native_state(0x1983c8aa); // 189 VBlanks, then 30: YES
        let idx = g.bag.slots.iter().position(|(n, _)| n == "VS_SEEKER").unwrap();
        let msg = g.use_bag_item_on(idx, 0);
        assert!(msg.is_empty());
        assert_eq!(complete_vs_seeker_for_test(&mut g), 2);
        let calvin_id = g.npcs.iter().find(|n| n.trainer_id.as_deref() == Some("YOUNGSTER_CALVIN")).unwrap().local_id_num as usize;
        assert_eq!(g.trainer_rematches.get(calvin_id), 1);
        assert_eq!(g.vs_seeker_steps, 0, "the use drains the charge");
        // 4. Talk to CALVIN: the rematch starts against the chain's next
        // stage (YOUNGSTER_CALVIN — his chain replays the base row).
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        field029_drive_until(&mut g,"original Calvin rematch introduction",|g|g.battle.is_some());
        let b = g.battle.as_ref().expect("rematch battle");
        assert_eq!(b.trainer_id.as_deref(), Some("YOUNGSTER_CALVIN"));
        // 5. Win the first rematch: the count advances to 1.
        if let Some(b) = g.battle.as_mut() {
            b.debug_weaken_enemies(1);
        }
        choose_move(&mut g, 0);
        finish_turn(&mut g);
        if g.battle.is_some() {
            run_battle_to_completion(&mut g);
        }
        assert!(
            g.rematch_wins.iter().any(|(b, w)| b == "YOUNGSTER_CALVIN" && *w == 1),
            "rematch stage advanced"
        );
        assert_eq!(g.trainer_rematches.get(calvin_id), 0);
    }

    fn complete_vs_seeker_for_test(g: &mut FireRedGame) -> u8 {
        let mut response = 0;
        for _ in 0..400 {
            let Some(task) = g.vs_seeker_task.as_ref() else { return response; };
            response = response.max(task.response);
            if task.phase == 3 { press(g, GbButton::A); }
            else { g.update(&InputState::new()); }
        }
        panic!("VS Seeker task did not finish: {:?}", g.vs_seeker_task);
    }

    fn vs_seeker_calvin_fixture() -> (FireRedGame, usize, usize) {
        let mut g = game_on("Route3", 29, 11);
        let calvin = g.npcs.iter().position(|n| n.trainer_id.as_deref() == Some("YOUNGSTER_CALVIN")).unwrap();
        for (i, npc) in g.npcs.iter_mut().enumerate() { if i != calvin { npc.active = false; } }
        let local = g.npcs[calvin].local_id_num as usize;
        g.defeated_trainers.push("YOUNGSTER_CALVIN".into());
        g.vs_seeker_steps = 100;
        (g, calvin, local)
    }

    #[test]
    fn vs_seeker_native_probability_and_no_eligible_charge_retention() {
        for (seed, expected) in [(4, false), (118, true)] {
            let (mut g, _, local) = vs_seeker_calvin_fixture();
            g.rng = EncounterRng::new(seed); let rng_clock=rng_clock_checkpoint(&g); // Random()%100 = 29 and 30
            let result = g.use_vs_seeker();
            assert!(result.is_empty());
            let response = complete_vs_seeker_for_test(&mut g);
            assert_eq!(rng_action_draws(&g,rng_clock), 1);
            assert_eq!(g.trainer_rematches.get(local), u8::from(expected));
            assert_eq!(g.has_flag("FLAG_SYS_VS_SEEKER_CHARGING"), expected);
            assert_eq!(response == 2, expected);
            assert_eq!(g.vs_seeker_steps, 0);
        }
        let (mut g, calvin, _) = vs_seeker_calvin_fixture();
        g.npcs[calvin].active = false;
        g.trainer_rematches.set(99, 5);
        let rng_clock=rng_clock_checkpoint(&g);
        let rng = (g.rng.state(), g.rng.calls());
        assert!(g.use_vs_seeker().is_empty());
        assert_eq!(g.native_field_message.debug()["printer"]["raw"],serde_json::json!(vs_seeker::text("NoRange","")));
        assert_eq!(g.vs_seeker_steps, 100);
        assert_eq!(g.trainer_rematches.get(99), 5);
        assert_eq!((g.rng.state(), g.rng.calls()), rng);
        complete_vs_seeker_for_test(&mut g);
        // Unfought trainer gives the original alert response, without RNG.
        g.npcs[calvin].active = true; g.defeated_trainers.clear();
        assert!(g.use_vs_seeker().is_empty());
        assert_eq!(complete_vs_seeker_for_test(&mut g), 1);
        assert_eq!(g.vs_seeker_steps, 0);
        assert_eq!(rng_action_draws(&g,rng_clock), 0);
    }

    #[test]
    fn vs_seeker_duplicate_responses_consume_rng_and_visibility_uses_logical_coords() {
        for (seed, expected) in [(4, false), (118, true)] {
            let (mut g, first, first_local) = vs_seeker_calvin_fixture();
            let second = g.npcs.iter().enumerate().find(|(i, n)| *i != first && n.object_map == g.map.name()).unwrap().0;
            let second_local = g.npcs[second].local_id_num as usize;
            g.npcs[second].trainer_id = Some("YOUNGSTER_CALVIN".into());
            let pointer = g.object_templates.slots().iter().find(|t| t.local_id() as usize == first_local).unwrap().script();
            let template = g.object_templates.slots_mut().iter_mut().find(|t| t.local_id() as usize == second_local).unwrap();
            let mut raw = template.bytes(); raw[12..14].copy_from_slice(&1u16.to_le_bytes());
            *template = firered_data::object_templates::Template::from_bytes(raw);
            template.set_script(pointer);
            g.npcs[second].active = true;
            g.npcs[second].px = (29 * MT) as f32; g.npcs[second].py = (10 * MT) as f32;
            g.reset_object_slots(false);
            let slot = g.object_slot_for(ObjectSlotOwner::Npc(second)).unwrap();
            g.object_movement_coords[slot] = Some(((29, 10), (29, 10)));
            g.rng = EncounterRng::new(seed); let rng_clock=rng_clock_checkpoint(&g);
            assert!(g.use_vs_seeker().is_empty());
            for _ in 0..240 {
                if g.vs_seeker_emotes.len() == 2 { break; }
                g.update(&InputState::new());
            }
            assert_eq!(g.vs_seeker_emotes.len(), 2, "each responding object has its own icon before the message outlives the emotes");
            complete_vs_seeker_for_test(&mut g);
            assert_eq!(rng_action_draws(&g,rng_clock), 2, "duplicates draw even when their answer is overridden");
            assert_eq!(g.trainer_rematches.get(first_local), u8::from(expected));
            assert_eq!(g.trainer_rematches.get(second_local), u8::from(expected));
            // One tile past each inclusive edge is outside the original view.
            for (position, visible) in [((36, 16), true), ((37, 16), false), ((36, 17), false)] {
                g.object_movement_coords[slot] = Some((position, position));
                assert_eq!(g.vs_seeker_visible_trainers().iter().any(|(i, _, _)| *i == second), visible);
            }
            // Existing offscreen duplicate is marked by StartAllRespondantIdleMovements.
            g.vs_seeker_steps = 100; g.rng = EncounterRng::new(118); let rng_clock=rng_clock_checkpoint(&g);
            g.trainer_rematches.clear();
            assert!(g.use_vs_seeker().is_empty());
            complete_vs_seeker_for_test(&mut g);
            assert_eq!(rng_action_draws(&g,rng_clock), 1);
            assert_eq!(g.trainer_rematches.get(second_local), 1);
        }
    }

    #[test]
    fn vs_seeker_reads_mutable_template_script_type_order_and_unspawned_duplicates() {
        let (mut g, calvin, _) = vs_seeker_calvin_fixture();
        let ben = g.npcs.iter().position(|n| n.trainer_id.as_deref() == Some("YOUNGSTER_BEN")).unwrap();
        let ben_local = g.npcs[ben].local_id_num as usize;
        let pointer = g.object_templates.slots()[5].script();
        g.object_templates.slots_mut().iter_mut().find(|t| t.local_id() as usize == ben_local).unwrap().set_script(pointer);
        // The cached BEN identity is deliberately unchanged.
        g.npcs[ben].active = true;
        g.npcs[ben].px = (29 * MT) as f32; g.npcs[ben].py = (10 * MT) as f32;
        g.reset_object_slots(false);
        let slot = g.object_slot_for(ObjectSlotOwner::Npc(ben)).unwrap();
        g.object_movement_coords[slot] = Some(((29, 10), (29, 10)));
        let visible = g.vs_seeker_visible_trainers();
        assert_eq!(visible.iter().map(|(_, local, id)| (*local, id.as_str())).collect::<Vec<_>>(),
            [(6, "YOUNGSTER_CALVIN"), (ben_local, "YOUNGSTER_CALVIN")]);
        g.rng = EncounterRng::new(118); let rng_clock=rng_clock_checkpoint(&g);
        assert!(g.use_vs_seeker().is_empty());
        assert_eq!(complete_vs_seeker_for_test(&mut g), 2);
        assert_eq!(rng_action_draws(&g,rng_clock), 2);
        assert_eq!((g.trainer_rematches.get(6), g.trainer_rematches.get(ben_local)), (1, 1));
        // Propagation includes a matching template without a live object.
        g.npcs[ben].active = false;
        g.trainer_rematches.clear(); g.vs_seeker_steps = 100;
        g.rng = EncounterRng::new(118); let rng_clock=rng_clock_checkpoint(&g);
        assert!(g.use_vs_seeker().is_empty());
        complete_vs_seeker_for_test(&mut g);
        assert_eq!(rng_action_draws(&g,rng_clock), 1);
        assert_eq!(g.trainer_rematches.get(ben_local), 1);
        // A live cached trainer with a non-trainer template is excluded.
        let mut raw = g.object_templates.slots()[5].bytes();
        raw[12..14].copy_from_slice(&0u16.to_le_bytes());
        g.object_templates.slots_mut()[5] = firered_data::object_templates::Template::from_bytes(raw);
        assert!(g.npcs[calvin].active);
        assert!(g.vs_seeker_visible_trainers().is_empty());
        g.vs_seeker_steps = 100;
        let calls = rng_action_draws(&g,rng_clock);
        assert!(g.use_vs_seeker().is_empty());
        assert_eq!(g.native_field_message.debug()["printer"]["raw"],serde_json::json!(vs_seeker::text("NoRange","")));
        assert_eq!((g.vs_seeker_steps, rng_action_draws(&g,rng_clock)), (100, calls));
    }

    #[test]
    fn vs_seeker_use_waits_for_animation_restore_beeps_and_script_wait_before_propagation() {
        for (female, bike, surf, graphics, restored) in [
            (false,false,false,5,0), (false,true,false,6,1),
            (true,false,false,12,7), (true,true,false,13,8),
            (false,false,true,5,2), (true,false,true,12,9),
        ] {
            let (mut g, _, local) = vs_seeker_calvin_fixture();
            g.player_female=female; g.bike_riding=bike; g.player_riding=surf;
            g.actor.set_facing(Direction::Right); g.reset_player_animation();
            let ben = g.npcs.iter().position(|n| n.trainer_id.as_deref()==Some("YOUNGSTER_BEN")).unwrap();
            let ben_local=g.npcs[ben].local_id_num as usize;
            let pointer=g.object_templates.slots()[5].script();
            g.object_templates.slots_mut().iter_mut().find(|t|t.local_id() as usize==ben_local).unwrap().set_script(pointer);
            // Fixture: 189 VBlanks plus the response draw yields Random()%100=30.
            g.rng=EncounterRng::from_native_state(0x1983c8aa); let rng_clock=rng_clock_checkpoint(&g);
            let position=g.actor.tile(); let sound_frame=g.sfx.frame();
            assert!(g.use_vs_seeker().is_empty());
            assert_eq!((g.vs_seeker_steps,rng_action_draws(&g,rng_clock)),(100,0));
            for _ in 0..43 {g.update(&InputState::new());}
            assert_eq!(g.player_animation_graphics,graphics);
            assert!(!g.player_animation.ended);
            assert!(g.sfx.fired_on(sound_frame+31).iter().any(|e|e.id==94));
            assert!(g.sfx.fired_on(sound_frame+42).iter().any(|e|e.id==94));
            g.player_animation.paused=true;
            for _ in 0..100 {g.update(&InputState::new());}
            assert_eq!((g.vs_seeker_steps,rng_action_draws(&g,rng_clock)),(100,0),"no response on a fixed 89-frame deadline");
            assert_eq!(g.actor.tile(),position);
            g.player_animation.paused=false;
            for _ in 0..160 {
                if g.vs_seeker_task.as_ref().unwrap().phase==2 {break;}
                g.update(&InputState::new());
            }
            let task=g.vs_seeker_task.as_ref().unwrap();
            eprintln!("VS response frames={} female={female} bike={bike} surf={surf}",g.sfx.frame()-rng_clock.1);
            assert_eq!((task.phase,task.effect,task.beeps,task.response),(2,3,0,2));
            assert_eq!(g.player_animation_graphics,restored);
            assert_eq!(g.actor.facing(),Direction::Right);
            assert_eq!((g.vs_seeker_steps,rng_action_draws(&g,rng_clock)),(0,1));
            assert_eq!(g.trainer_rematches.get(local),1);
            assert_eq!(g.trainer_rematches.get(ben_local),0,"offscreen propagation waits for task 3");
            let wait=task.wait_slot.unwrap();
            assert!(!g.script_movement_slots[wait].unwrap().finished);
            for _ in 0..47 {g.update(&InputState::new());}
            assert!(g.vs_seeker_task.is_some(),"three native delay_16 actions must finish before release");
            assert_eq!(g.trainer_rematches.get(ben_local),0);
            assert_eq!(complete_vs_seeker_for_test(&mut g),2);
            assert_eq!(g.trainer_rematches.get(ben_local),1);
            assert!(g.player_animation_error.is_none());
            assert_eq!(g.actor.tile(),position);
        }
    }

    #[test]
    fn vs_seeker_idle_restarts_after_scripted_face_but_freeze_preserves_phase() {
        use firered_data::trainer_idle::{Idle, Kind};
        use firered_data::movement::{Instruction as I, Dir};
        for kind in [Kind::Stop, Kind::Jump, Kind::Swim] {
            let (mut g, npc, _) = vs_seeker_calvin_fixture();
            g.npcs[npc].movement = NpcMovement::RaiseHand(kind);
            g.npcs[npc].movement_type = kind.movement_type().into();
            g.npcs[npc].trainer_idle = Some(Idle::new(kind));
            for _ in 0..40 { g.update(&InputState::new()); }
            let old = g.npcs[npc].trainer_idle.unwrap();
            g.freeze_npc(npc);
            for _ in 0..5 { g.update(&InputState::new()); }
            assert_eq!(g.npcs[npc].trainer_idle.unwrap(), old);
            g.unfreeze_npcs();
            assert!(g.queue_script_movement(MovementTask::new(Some(npc), vec![I::Face(Dir::Right), I::StepEnd])));
            for _ in 0..20 {
                g.update(&InputState::new());
                if (!native_movement_pending(&g)) { break; }
            }
            assert!((!native_movement_pending(&g)));
            let idle = g.npcs[npc].trainer_idle.unwrap();
            assert_eq!((idle.movement_step, idle.action_step, idle.action), (0, 0, 255));
            g.unfreeze_npcs();
            for _ in 0..3 { g.update(&InputState::new()); }
            assert_eq!(g.npcs[npc].animation.number, 20, "{kind:?} must restart the hand animation");
            assert!(g.npcs[npc].animation_error.is_none());
        }
    }

    #[test]
    fn trainer_idle_game_callbacks_match_original_cpu_for_all_three_types() {
        use firered_data::trainer_idle::{Idle,Kind};
        let rows:Vec<_>=include_str!("../../../../../docs/regression-trainer-idle-rom/trace.csv")
            .lines().skip(1).map(|l|l.split(',').map(|v|v.parse::<i16>().unwrap()).collect::<Vec<_>>()).collect();
        for (kind,style) in [Kind::Stop,Kind::Jump,Kind::Swim].into_iter().enumerate() {
            let (mut g,npc,_)=vs_seeker_calvin_fixture();
            let n=&mut g.npcs[npc];
            n.movement=NpcMovement::RaiseHand(style);n.movement_type=style.movement_type().into();
            n.trainer_idle=Some(Idle::new(style));n.facing=Direction::Down;n.reset_animation();
            let position=n.tile();
            for (frame,row) in rows.iter().filter(|r|r[0]==kind as i16).enumerate() {
                if frame!=0 {g.update(&InputState::new());}
                let n=&g.npcs[npc];let idle=n.trainer_idle.unwrap();let a=n.animation;
                let actual=[kind as i16,frame as i16,idle.movement_step as i16,idle.action_step as i16,idle.action as i16,
                    idle.timer,idle.jumps,idle.angle,idle.phase,n.sprite_x2,n.jump_z as i16,idle.single_active as i16,
                    idle.disable_anim as i16,a.number as i16,a.command as i16,a.delay as i16,a.loop_counter as i16,
                    a.beginning as i16,a.ended as i16,a.paused as i16,a.image as i16];
                assert_eq!(actual.as_slice(),row.as_slice(),"{style:?} real Game frame {frame}");
                assert_eq!(n.tile(),position);assert!(n.animation_error.is_none());
            }
        }
    }

    #[test]
    fn vs_seeker_last_duplicate_graphics_kind_templates_continue_and_freeze_resume() {
        use firered_data::trainer_idle::Kind;
        let (mut g,calvin,local)=vs_seeker_calvin_fixture();
        let ben=g.npcs.iter().position(|n|n.trainer_id.as_deref()==Some("YOUNGSTER_BEN")).unwrap();
        let ben_local=g.npcs[ben].local_id_num as usize;
        let pointer=g.object_templates.slots()[5].script();
        let template=g.object_templates.slots_mut().iter_mut().find(|t|t.local_id() as usize==ben_local).unwrap();
        let mut raw=template.bytes();raw[1]=firered_data::object_graphics::ObjectGraphics::shared().num("OBJ_EVENT_GFX_SWIMMER_M_WATER").unwrap();
        *template=firered_data::object_templates::Template::from_bytes(raw);template.set_script(pointer);
        g.npcs[ben].active=true;g.npcs[ben].px=(29*MT) as f32;g.npcs[ben].py=(10*MT) as f32;
        g.defeated_trainers.push("YOUNGSTER_BEN".into());g.reset_object_slots(false);
        let slot=g.object_slot_for(ObjectSlotOwner::Npc(ben)).unwrap();g.object_movement_coords[slot]=Some(((29,10),(29,10)));
        g.rng=EncounterRng::new(118);assert!(g.use_vs_seeker().is_empty());complete_vs_seeker_for_test(&mut g);
        for i in [calvin,ben] {assert_eq!(g.npcs[i].movement,NpcMovement::RaiseHand(Kind::Swim));}
        for id in [local,ben_local] {
            let t=g.object_templates.slots().iter().find(|t|t.local_id() as usize==id).unwrap();assert_eq!(t.bytes()[9],0x4f);
        }
        // Save stores movement type/templates; Continue restarts sprite-local
        // action data, as the native recreated objects do.
        let save=g.to_save();let mut continued=game_on("PalletTown",8,9);continued.load_save(&save);
        let i=continued.npcs.iter().position(|n|n.local_id_num as usize==local&&n.active).unwrap();
        assert_eq!(continued.npcs[i].movement,NpcMovement::RaiseHand(Kind::Swim));
        assert!(continued.npcs[i].trainer_idle.is_none());continued.update(&InputState::new());
        assert_eq!(continued.npcs[i].trainer_idle.unwrap().movement_step,1);
        for _ in 0..20 {g.update(&InputState::new());}
        g.freeze_npc(calvin);let old=g.npcs[calvin].trainer_idle.unwrap();
        for _ in 0..20 {g.update(&InputState::new());}
        assert_eq!(g.npcs[calvin].trainer_idle.unwrap(),old);
        g.unfreeze_npcs();g.update(&InputState::new());assert_ne!(g.npcs[calvin].trainer_idle.unwrap(),old);
        press(&mut g,GbButton::Start);assert!(g.menu.is_some());
        let old=g.npcs[calvin].trainer_idle.unwrap();let animation=g.npcs[calvin].animation;
        for _ in 0..20 {g.update(&InputState::new());}
        assert_eq!(g.npcs[calvin].trainer_idle.unwrap(),old);
        assert_eq!(g.npcs[calvin].animation.command,animation.command);
        press(&mut g,GbButton::B);assert!(g.menu.is_none());g.update(&InputState::new());
        assert_ne!(g.npcs[calvin].trainer_idle.unwrap(),old);
    }

    #[test]
    fn vs_seeker_real_expiry_waits_for_landing_resets_templates_and_discards_map_draws() {
        use firered_data::trainer_idle::Kind;
        let (mut g,calvin,local)=vs_seeker_calvin_fixture();
        let ben=g.npcs.iter().position(|n|n.trainer_id.as_deref()==Some("YOUNGSTER_BEN")).unwrap();
        let ben_local=g.npcs[ben].local_id_num as usize;let pointer=g.object_templates.slots()[5].script();
        g.object_templates.slots_mut().iter_mut().find(|t|t.local_id() as usize==ben_local).unwrap().set_script(pointer);
        g.defeated_trainers.push("YOUNGSTER_BEN".into());
        g.rng=EncounterRng::new(118);assert!(g.use_vs_seeker().is_empty());complete_vs_seeker_for_test(&mut g);
        assert_eq!(g.npcs[calvin].movement,NpcMovement::RaiseHand(Kind::Jump));
        for _ in 0..20 {g.update(&InputState::new());}
        g.vs_seeker_ready_steps=99;g.actor.set_facing(Direction::Left);
        let steps=g.total_steps;step(&mut g,GbButton::Left,16);
        assert_eq!(g.total_steps,steps+1);assert_eq!(g.trainer_rematches.bytes(),&[0;100]);
        assert!(g.vs_seeker_reset_pending);assert!(g.npcs[calvin].trainer_idle.unwrap().single_active);
        let clock=rng_clock_checkpoint(&g);g.update(&InputState::new());
        assert!(g.vs_seeker_reset_pending);assert_eq!(rng_action_draws(&g,clock),0,"no face draws before landing");
        for _ in 0..40 {if !g.vs_seeker_reset_pending {break;}g.update(&InputState::new());}
        assert!(!g.vs_seeker_reset_pending);assert_eq!(rng_action_draws(&g,clock),2);
        for id in [local,ben_local] {
            let t=g.object_templates.slots().iter().find(|t|t.local_id() as usize==id).unwrap();
            assert!(!matches!(t.bytes()[9],0x4d|0x4e|0x4f));
        }
        assert!(g.npcs[calvin].trainer_idle.is_none());assert_eq!(g.npcs[calvin].jump_z,0);
        // Map reset consumes per live physical raised object and zeroes offsets.
        g.npcs[calvin].movement=NpcMovement::RaiseHand(Kind::Swim);g.npcs[calvin].movement_type=Kind::Swim.movement_type().into();
        g.npcs[calvin].sprite_x2=-2;g.npcs[calvin].jump_z=-5;
        let calls=g.rng.calls();g.enter_map("Route1",12,6);assert_eq!(g.rng.calls(),calls+1);
        assert!(!g.vs_seeker_reset_pending);
    }

    #[test]
    fn vs_seeker_native_states_continue_map_reset_and_real_step_expiration() {
        let mut g = game_on("PalletTown", 8, 9);
        let mut bytes = [0; 100];
        for (i, value) in bytes.iter_mut().enumerate() { *value = i as u8; }
        g.trainer_rematches = firered_data::rematches::TrainerRematches::from_bytes(bytes);
        g.vs_seeker_steps = 32; g.vs_seeker_ready_steps = 99;
        g.flags.set("FLAG_SYS_VS_SEEKER_CHARGING");
        let json = g.to_save().to_json();
        let save = SaveState::from_json(&json).unwrap();
        let mut continued = game_on("Route1", 12, 6); continued.load_save(&save);
        assert_eq!(continued.trainer_rematches.bytes(), &bytes);
        assert_eq!(continued.vs_seeker_ready_steps, 99);
        assert!(continued.has_flag("FLAG_SYS_VS_SEEKER_CHARGING"));
        continued.actor.set_facing(Direction::Right);
        press(&mut continued, GbButton::Right); idle_frames(&mut continued, 20);
        assert_eq!(continued.actor.tile(), (9, 9));
        assert_eq!(continued.vs_seeker_steps, 32, "bag without VS SEEKER does not charge");
        assert_eq!(continued.vs_seeker_ready_steps, 0);
        assert!(!continued.has_flag("FLAG_SYS_VS_SEEKER_CHARGING"));
        assert_eq!(continued.trainer_rematches.bytes(), &[0; 100]);
        g.enter_map("Route1", 12, 6);
        assert_eq!(g.trainer_rematches.bytes(), &[0; 100]);
        assert_eq!(g.vs_seeker_ready_steps, 0); assert_eq!(g.vs_seeker_steps, 32);
        assert!(!g.has_flag("FLAG_SYS_VS_SEEKER_CHARGING"));
        let mut legacy: serde_json::Value = serde_json::from_str(&json).unwrap();
        legacy.as_object_mut().unwrap().remove("trainer_rematches");
        legacy.as_object_mut().unwrap().remove("vs_seeker_ready_steps");
        let legacy = SaveState::from_json(&legacy.to_string()).unwrap();
        g.load_save(&legacy);
        assert_eq!(g.trainer_rematches.bytes(), &[0; 100]);
        assert_eq!(g.vs_seeker_ready_steps, 0);
    }

    #[test]
    fn rematch_cleanup_uses_unspawned_mutable_templates_before_fade_for_every_outcome() {
        for outcome in [crate::battle::BattleOutcome::Won, crate::battle::BattleOutcome::Lost, crate::battle::BattleOutcome::Drew] {
            let mut g = game_on("Route3", 29, 11);
            let calvin_script = g.object_templates.slots()[5].script();
            // BEN's template now points at CALVIN's native script; no live
            // metadata or sprite-name readiness list may substitute for it.
            g.object_templates.slots_mut()[7].set_script(calvin_script);
            g.trainer_rematches.set(6, 1); g.trainer_rematches.set(8, 5);
            g.trainer_rematches.set(3, 3); g.trainer_rematches.set(99, 5);
            g.vars.set("VAR_LAST_TALKED", 99);
            g.start_trainer_battle("YOUNGSTER_CALVIN"); g.trainer_intro = None;
            g.npcs.clear();
            // Reach the real action menu before isolating the exit callback;
            // the native graphics/controller initialization spans callbacks.
            for _ in 0..4000 {
                if g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()) { break; }
                press(&mut g, GbButton::A);
            }
            assert!(g.battle.as_ref().is_some_and(|b| b.debug_phase_is_menu()));
            assert!(!g.trainer_party_ot_pending);
            g.rng = EncounterRng::new(0);
            g.battle.as_mut().unwrap().outcome = Some(outcome);
            idle_frames(&mut g, 1);
            assert!(g.battle_exit_fade.is_some(), "cleanup coincides with fade start");
            assert!(g.battle.is_some(), "the battle's return callback has not run");
            assert_eq!(g.trainer_rematches.get(6), 0); assert_eq!(g.trainer_rematches.get(8), 0);
            assert_eq!(g.trainer_rematches.get(3), 3); assert_eq!(g.trainer_rematches.get(99), 5);
            assert_eq!(g.rng.calls(), 4, "VBlankIntr + VBlankCB_Battle plus one discarded face draw per matching template, even absent objects");
            idle_frames(&mut g, 1); assert_eq!(g.rng.calls(), 6, "another battle VBlank; fade callbacks do not repeat cleanup");
        }
    }

    #[test]
    fn rematch_only_saved_callback_clears_last_talked_and_normal_battles_preserve_it() {
        for rematch in [false, true] {
            let mut g = game_on("Route3", 29, 11);
            g.start_trainer_battle("YOUNGSTER_CALVIN"); g.trainer_intro = None;
            g.rematch_battle_callback = rematch;
            g.trainer_rematches.set(99, 5); g.vars.set("VAR_LAST_TALKED", 99);
            g.battle.as_mut().unwrap().outcome = Some(crate::battle::BattleOutcome::Won);
            for _ in 0..80 { if g.battle.is_none() { break; } idle_frames(&mut g, 1); }
            assert!(g.battle.is_none());
            assert_eq!(g.trainer_rematches.get(99), if rematch { 0 } else { 5 });
            assert!(!g.rematch_battle_callback);
        }
        // The doubles return path uses the same trainer cleanup/callback
        // distinction. Its existing UI lacks native exit-fade sequencing.
        for rematch in [false, true] {
            let mut g = game_on("Route3", 29, 11); let second = g.party[0].clone(); g.party.push(second);
            let db_party = vec![firered_data::Mon::new(&g.pokedex, "MAGIKARP", 5, &["SPLASH"]); 2];
            let mut db = DoubleBattle::new_trainer(&g.pokedex, &g.party, "YOUNGSTER_CALVIN", "TEST", 0, db_party, 0);
            db.outcome = Some(crate::battle::BattleOutcome::Won);
            g.trainer_rematches.set(6, 1); g.trainer_rematches.set(99, 5);
            g.vars.set("VAR_LAST_TALKED", 99); g.rematch_battle_callback = rematch;
            g.rng = EncounterRng::new(0); g.finish_double(db);
            assert_eq!(g.trainer_rematches.get(6), 0);
            assert_eq!(g.trainer_rematches.get(99), if rematch { 0 } else { 5 });
            assert_eq!(g.rng.calls(), 1); assert!(!g.rematch_battle_callback);
        }
    }

    #[test]
    fn rematch_a_fallback_sets_numeric_last_talked_before_its_saved_callback() {
        let mut g = game_on("Route3", 29, 11);
        let calvin = g.npcs.iter().position(|n| n.trainer_id.as_deref() == Some("YOUNGSTER_CALVIN")).unwrap();
        let local = g.npcs[calvin].local_id_num as usize;
        g.npcs[calvin].script = "Not_A_Compiled_Object_Script".into();
        g.defeated_trainers.push("YOUNGSTER_CALVIN".into());
        g.trainer_rematches.set(local, 1); g.trainer_rematches.set(99, 5);
        g.vars.set("VAR_LAST_TALKED", 99); g.actor.set_facing(Direction::Up);
        press(&mut g, GbButton::A);
        assert!(g.battle.is_some()); assert!(g.rematch_battle_callback);
        assert_eq!(g.vars.get("VAR_LAST_TALKED") as usize, local);
        assert_eq!(g.trainer_rematches.get(local), 1, "battle start keeps readiness");
        g.battle.as_mut().unwrap().outcome = Some(crate::battle::BattleOutcome::Won);
        for _ in 0..80 { if g.battle.is_none() { break; } idle_frames(&mut g, 1); }
        assert!(g.battle.is_none()); assert_eq!(g.trainer_rematches.get(local), 0);
        assert_eq!(g.trainer_rematches.get(99), 5, "the stale unrelated last-talked slot is untouched");
    }

    #[test]
    fn native_rematch_party_uses_individual_flags_and_story_gates_not_win_counts() {
        let mut g = game_on("Route3", 29, 11);
        g.defeated_trainers.push("YOUNGSTER_BEN".into());
        g.rematch_wins.push(("YOUNGSTER_BEN".into(), 99));
        assert_eq!(g.native_rematch_opponent("YOUNGSTER_BEN").as_deref(), Some("YOUNGSTER_BEN"));
        g.flags.set("FLAG_GOT_VS_SEEKER");
        assert_eq!(g.native_rematch_opponent("YOUNGSTER_BEN").as_deref(), Some("YOUNGSTER_BEN_2"));
        g.defeated_trainers.push("YOUNGSTER_BEN_2".into());
        // Slot 2 is SKIP; slot 3 requires Fuchsia, otherwise return slot 1.
        g.flags.set("FLAG_WORLD_MAP_CELADON_CITY");
        assert_eq!(g.native_rematch_opponent("YOUNGSTER_BEN").as_deref(), Some("YOUNGSTER_BEN_2"));
        g.flags.set("FLAG_WORLD_MAP_FUCHSIA_CITY");
        assert_eq!(g.native_rematch_opponent("YOUNGSTER_BEN").as_deref(), Some("YOUNGSTER_BEN_3"));
        g.defeated_trainers.push("YOUNGSTER_BEN_3".into());
        assert_eq!(g.native_rematch_opponent("YOUNGSTER_BEN").as_deref(), Some("YOUNGSTER_BEN_3"));
        g.flags.set("FLAG_SYS_GAME_CLEAR");
        assert_eq!(g.native_rematch_opponent("YOUNGSTER_BEN").as_deref(), Some("YOUNGSTER_BEN_4"));
        g.defeated_trainers.push("YOUNGSTER_BEN_4".into());
        assert_eq!(g.native_rematch_opponent("YOUNGSTER_BEN").as_deref(), Some("YOUNGSTER_BEN_4"));
        assert_eq!(g.native_rematch_opponent("LEADER_BROCK"), None);
    }

    #[test]
    fn initial_win_keeps_first_rematch_and_preserves_saved_progress() {
        let mut g=game_on("Route3",17,5);
        g.party=vec![firered_data::Mon::new(&g.pokedex,"CHARIZARD",80,&["FLAMETHROWER"])];
        press(&mut g,GbButton::Up);press(&mut g,GbButton::A);
        field029_drive_until(&mut g, "original contact callback", |g| g.battle.is_some() || g.double_battle.is_some());
        assert_eq!(g.battle.as_ref().expect("Ben initial NPC battle").trainer_id.as_deref(),Some("YOUNGSTER_BEN"));
        run_battle_to_completion(&mut g);
        assert_eq!(g.rematch_wins.iter().find(|(id,_)|id=="YOUNGSTER_BEN").map(|(_,n)|*n),Some(0));
        let saved=g.to_save();let mut resumed=game_on("Route3",17,5);resumed.load_save(&firered_data::SaveState::from_json(&saved.to_json()).unwrap());
        assert_eq!(resumed.rematch_wins,g.rematch_wins);g=resumed;
        g.bag.add("VS_SEEKER",1);g.vs_seeker_steps=100;
        g.set_flag("FLAG_GOT_VS_SEEKER");g.rng=EncounterRng::new(0);
        let index=g.bag.slots.iter().position(|(id,_)|id=="VS_SEEKER").unwrap();assert!(g.use_bag_item_on(index,0).is_empty());
        assert_eq!(complete_vs_seeker_for_test(&mut g),2);
        press(&mut g,GbButton::Up);press(&mut g,GbButton::A);
        field029_drive_until(&mut g, "original rematch callback", |g|g.battle.is_some());
        assert_eq!(g.battle.as_ref().unwrap().trainer_id.as_deref(),Some("YOUNGSTER_BEN_2"));
        run_battle_to_completion(&mut g);
        assert_eq!(g.rematch_wins.iter().find(|(id,_)|id=="YOUNGSTER_BEN").map(|(_,n)|*n),Some(1));
        let mut legacy=g.to_save();legacy.rematch_wins=vec![("YOUNGSTER_BEN".into(),3)];g.load_save(&legacy);
        assert_eq!(g.rematch_wins,legacy.rematch_wins);
        assert_eq!(g.rematch_table().next_stage("YOUNGSTER_BEN",3).as_deref(),Some("YOUNGSTER_BEN_4"));
    }

    /// BEN's chain climbs: after two rematches the next stage is _3.
    #[test]
    fn vs_seeker_stage_progression() {
        let table = firered_data::rematches::RematchTable::load();
        assert_eq!(table.next_stage("YOUNGSTER_BEN", 0).unwrap(), "YOUNGSTER_BEN_2");
        assert_eq!(table.next_stage("YOUNGSTER_BEN", 1).unwrap(), "YOUNGSTER_BEN_3");
        // Every stage trainer exists in the roster.
        let db = firered_data::TrainerDb::load();
        assert!(db.get("YOUNGSTER_BEN_3").is_some());
    }

    /// AI flags gate behavior: plain CHECK_BAD_MOVE refuses immune moves,
    /// TRY_TO_FAINT grabs a KO, CHECK_VIABILITY biases to the weak player.
    #[test]
    fn ai_flags_drive_move_choice() {
        let d = Pokedex::load();
        let c = firered_data::TypeChart::load();
        let mk = |seed: u32| {
            let party = vec![Mon::new(&d, "CHARMANDER", 30, &["SCRATCH", "TACKLE"])];
            crate::battle::Battle::new(&d, party, "RATTATA", 28, seed)
        };
        // TRY_TO_FAINT: with a KO in hand the AI takes it over anything.
        let mut b = mk(5);
        b.ai_flags = 0b111; // all three
        b.player.hp = 1; // any damaging move KOs
        b.enemy.moves = vec![("TACKLE".into(), 35), ("SWORDS_DANCE".into(), 20)];
        let pick = b.pick_enemy_move(&d, &c);
        assert_eq!(pick, "TACKLE", "KO on the board beats the setup move");
        // CHECK_BAD_MOVE: an immune move is never picked while an
        // alternative exists.
        let mut b = mk(6);
        b.ai_flags = 1;
        b.enemy.moves = vec![("EARTHQUAKE".into(), 10), ("BODY_SLAM".into(), 10)];
        b.player = Mon::new(&d, "PIDGEY", 30, &["TACKLE"]); // FLYING: ground-immune
        let pick = b.pick_enemy_move(&d, &c);
        assert_eq!(pick, "BODY_SLAM", "immune move refused (got {pick})");
        // Plain scoring without flags: the immune EARTHQUAKE and the
        // zero-damage SPLASH both score 0, so the pick is a coin flip
        // (BattleAI_ChooseMoveOrAction:389-408 breaks ties at random) and
        // the immune move can come up.
        let mut picks: Vec<String> = Vec::new();
        for seed in 0..24u32 {
            let mut b = mk(seed);
            b.ai_flags = 0;
            b.player = Mon::new(&d, "PIDGEY", 30, &["TACKLE"]);
            b.enemy.moves = vec![("EARTHQUAKE".into(), 10), ("SPLASH".into(), 40)];
            picks.push(b.pick_enemy_move(&d, &c));
        }
        assert!(
            picks.iter().any(|p| p == "EARTHQUAKE"),
            "no flags: raw scoring may pick the immune move ({picks:?})"
        );
    }

    /// M847：队伍页上剩下的三行 —— FLY / SURF / WATERFALL（原作
    /// `CursorCB_FieldMove` 的三个 arm + 各自的 `SetUpFieldMove_*`，
    /// src/party_menu.c:3929-3990 / 4061-4129）。拒绝语是 `sFieldMoveCursor
    /// Callbacks` 与 `DisplayCantUseSurfMessage` 的那几句，成功就是各自的交接：
    /// 队伍页关掉、飞行图上屏、或者玩家真的上了眼前那格水/爬上山柱。
    #[test]
    fn the_party_page_flies_surfs_and_climbs() {
        // ── SURF ──
        // 眼前没有水（PalletTown 的 (7,16) 朝北是一片草地）：`PARTY_MSG_CANT_SURF_HERE`。
        let mut g = game_on("PalletTown", 7, 16);
        g.party[0].moves.push(("SURF".to_string(), 15));
        g.set_flag("FLAG_BADGE05_GET"); // SURF 是下标 4，第 5 枚徽章
        g.actor.set_facing(Direction::Up); // face inland
        open_mon_menu(&mut g);
        assert_eq!(pick_mon_row(&mut g, "SURF").as_deref(), Some("No SURFING here!"));
        assert_eq!(g.actor.tile(), (7, 16), "the page stayed up and nothing moved");
        // 拒绝的样子是原作那套（M847）：动作窗收掉、句子印在页面自己的条上，
        // A 或 B 把它收走（`Task_CancelAfterAorBPress` → `CursorCB_Cancel1`）。
        assert!(matches!(
            g.menu.as_ref().map(|m| m.state.clone()),
            Some(crate::battle::MenuState::Party)
        ));
        press(&mut g, GbButton::A);
        assert!(g.menu.as_ref().map(|m| m.message.is_empty()).unwrap_or(false));
        // 眼前是急流（双子岛 B4F 的 (11,13) 是 `MB_FAST_WATER`）：
        // `PARTY_MSG_CURRENT_TOO_FAST`。
        let mut f = game_on("SeafoamIslands_B4F", 11, 14);
        f.party[0].moves.push(("SURF".to_string(), 15));
        f.set_flag("FLAG_BADGE05_GET");
        f.actor.set_facing(Direction::Up); // the fast water is (11,13)
        open_mon_menu(&mut f);
        assert_eq!(
            pick_mon_row(&mut f, "SURF").as_deref(),
            Some("The current is much too fast!")
        );
        // 自行车道（17/18 号路）：`PARTY_MSG_ENJOY_CYCLING`。
        let mut cyc = game_on("Route17", 10, 10);
        cyc.party[0].moves.push(("SURF".to_string(), 15));
        cyc.set_flag("FLAG_BADGE05_GET");
        open_mon_menu(&mut cyc);
        assert_eq!(pick_mon_row(&mut cyc, "SURF").as_deref(), Some("Let's enjoy cycling!"));
        // 已经在水上：`PartyHasMonWithSurf` 这时是 FALSE（原作）→
        // `PARTY_MSG_ALREADY_SURFING`。
        let mut s = game_on("PalletTown", 7, 16);
        s.party[0].moves.push(("SURF".to_string(), 15));
        s.set_flag("FLAG_BADGE05_GET");
        s.enter_map("PalletTown",7,17); // Native map load restores the already-surfing avatar.
        s.pending_encounter = None; // 水上那一步可能掷出遭遇，先清掉
        assert!(s.surfing, "`PLAYER_AVATAR_FLAG_SURFING` follows the water tile");
        open_mon_menu(&mut s);
        assert_eq!(pick_mon_row(&mut s, "SURF").as_deref(), Some("You're already SURFING."));
        // 成了：`FieldCallback_Surf`。端口没有冲浪精灵/水花/blob 那一套（见
        // `surf_from_party` 的说明），交接就是"玩家上了眼前那格水"——与走进水里
        // 同一份状态，外加原作那一首 `MUS_SURF`。
        let mut ok = game_on("PalletTown", 7, 16);
        ok.party[0].moves.push(("SURF".to_string(), 15));
        ok.set_flag("FLAG_BADGE05_GET");
        ok.actor.set_facing(Direction::Down); // face the ocean tile (7,17)
        open_mon_menu(&mut ok);
        pick_mon_row(&mut ok, "SURF"); // the row takes over: the page fades first
        // `Task_ClosePartyMenu`'s fade, then `FLDEFF_USE_SURF`'s own chain: the
        // toss, the show-mon beat, the ride's jump and the blob (M849).
        for _ in 0..260 {
            if ok.surf_effect.is_none() && ok.show_mon.is_none() && ok.menu.is_none() {
                break;
            }
            idle_frames(&mut ok, 1);
        }
        ok.pending_encounter = None;
        assert!(ok.surf_effect.is_none(), "the effect ran itself out");
        assert_eq!(ok.actor.tile(), (7, 17), "`UseSurfEffect_1/4`'s tile in front");
        assert!(ok.surfing, "the surfer's own flag");
        assert!(ok.player_riding, "`PLAYER_AVATAR_GFX_RIDE`");
        assert!(ok.surf_blob.is_some(), "`FLDEFF_SURF_BLOB` is on the water");
        assert_eq!(
            ok.sfx.current_bgm(),
            Some(firered_data::sfx::MUS_SURF),
            "`FldEff_UseSurf` hands the music over"
        );
        assert!(!ok.party_has_mon_with_surf(), "nobody can be sent out while surfing");
        // 走回岸上：`CreateStopSurfingTask` 的两件事——旗标落了、地图自己的歌回来
        // （`Overworld_ChangeMusicToDefault`），于是又肯用 SURF 了。上去那一下是
        // `GetJumpSpecialWithEffectMovementAction` 的高弧跳（32 帧，见
        // `the_stop_surfing_hop_lands_the_walker`）。
        step(&mut ok, GbButton::Up, STEP);
        assert!(
            ok.player_riding && ok.surf_blob.is_some(),
            "the hop keeps the ride's own art while it is in the air"
        );
        assert!(!ok.surfing, "the surfer's flag drops as the hop starts");
        assert_ne!(
            ok.sfx.current_bgm(),
            Some(firered_data::sfx::MUS_SURF),
            "and the map's own song comes back right away"
        );
        for _ in 0..60 {
            if ok.stop_surf.is_none() {
                break;
            }
            idle_frames(&mut ok, 1);
        }
        assert_eq!(ok.actor.tile(), (7, 16), "back on the beach");
        assert!(
            !ok.player_riding && ok.surf_blob.is_none(),
            "`Task_WaitStopSurfing`: the walking sheet and `DestroySprite`"
        );
        assert!(ok.party_has_mon_with_surf(), "SURF is usable again");

        // ── FLY ──
        // 洞窟里：`Overworld_MapTypeAllowsTeleportAndFly` 不成 →
        // `PARTY_MSG_CANT_USE_HERE`。
        let mut cave = game_on("MtMoon_1F", 5, 5);
        cave.party[0].moves.push(("FLY".to_string(), 15));
        cave.set_flag("FLAG_BADGE03_GET"); // FLY 是下标 2，第 3 枚徽章
        open_mon_menu(&mut cave);
        assert_eq!(pick_mon_row(&mut cave, "FLY").as_deref(), Some("Can't use that here."));
        // 城镇里：页面交给飞行图（原作的 `CB2_OpenFlyMap`），光标落在玩家自己
        // 所在的分区上（`CreateMapCursor` 起手就查 `GetPlayerPositionOn
        // RegionMap`）。
        let mut fly = game_on("CeruleanCity", 10, 10);
        fly.party[0].moves.push(("FLY".to_string(), 15));
        fly.set_flag("FLAG_BADGE03_GET");
        fly.set_flag("FLAG_WORLD_MAP_CERULEAN_CITY");
        fly.set_flag("FLAG_WORLD_MAP_PEWTER_CITY");
        open_mon_menu(&mut fly);
        pick_mon_row(&mut fly, "FLY");
        // `Task_ClosePartyMenu` 先让页面自己淡黑（`BeginNormalPaletteFade(
        // PALETTES_ALL, -2, 0, 16, RGB_BLACK)`，16 步、每帧 2），落地才换页
        // ——那 8 帧的淡出由 `scripts/field_move_compare.py` 逐帧量。
        idle_frames(&mut fly, 100);
        {
            let m = fly.menu.as_ref().expect("the fly map rides the same menu handle");
            assert!(matches!(m.state, crate::battle::MenuState::TownMap));
            assert_eq!(m.native_fly_map.as_ref().unwrap().section(), "CERULEAN_CITY",
                "the cursor starts on the player's own visited section");
        }
        // B 退回队伍页：光标还在原来那只身上，页面重新印
        // `PARTY_MSG_CHOOSE_MON`（`CB2_ReturnToPartyMenuFromFlyMap` 的
        // `keepCursorPos` + 新的 InitPartyMenu）。
        press(&mut fly, GbButton::B);
        idle_frames(&mut fly, 40);
        pump_menu(&mut fly);
        {
            let m = fly.menu.as_ref().expect("back on the party page");
            assert!(matches!(m.state, crate::battle::MenuState::Party));
            assert_eq!(m.party_cursor, 0, "`keepCursorPos`");
            assert!(m.message.is_empty(), "the page's own line is back");
        }
        // 再进一次：在原作网格上从华蓝 (14,3) 向左十格、向下一格到尼比。
        open_mon_menu(&mut fly);
        pick_mon_row(&mut fly, "FLY");
        idle_frames(&mut fly, 100);
        for _ in 0..10 {press(&mut fly, GbButton::Left);idle_frames(&mut fly,4);}
        press(&mut fly, GbButton::Down);idle_frames(&mut fly,4);
        assert_eq!(fly.menu.as_ref().unwrap().native_fly_map.as_ref().unwrap().section(),"PEWTER_CITY");
        press(&mut fly, GbButton::A);
        idle_frames(&mut fly,40);
        assert!(fly.menu.is_none(), "the destination closes the page");
        assert!(fly.fly_flow.is_some(), "the original field departure owns the screen");
        assert_eq!(fly.map.name(), "CeruleanCity", "selection does not immediately warp");
        for _ in 0..700 {
            if fly.fly_flow.is_none() {break;}
            idle_frames(&mut fly,1);
        }
        assert!(fly.fly_flow.is_none(), "arrival finishes and returns controls");
        assert_eq!(fly.map.name(), "PewterCity", "landed on the section's own warp");
        assert_eq!(fly.actor.tile(), (17, 26), "`sMapFlyDestinations`' heal point");

        // ── WATERFALL ──
        // 站在地上（没在冲浪）：`SetUpFieldMove_Waterfall` 的
        // `IsPlayerSurfingNorth` 不成 → `PARTY_MSG_CANT_USE_HERE`。
        let mut w = game_on("FourIsland_IcefallCave_Entrance", 17, 21);
        w.party[0].moves.push(("WATERFALL".to_string(), 15));
        w.set_flag("FLAG_BADGE07_GET"); // WATERFALL 是下标 6，第 7 枚徽章
        press(&mut w, GbButton::Up); // face the column (x=17, y=14..20)
        open_mon_menu(&mut w);
        assert_eq!(pick_mon_row(&mut w, "WATERFALL").as_deref(), Some("Can't use that here."));
        // 冲浪朝北、有徽章、队里有会 WATERFALL 的：页面关掉，`FldEff_UseWater
        // fall` 的爬升自己走完（放宠那一拍 + 一格 32 帧，见
        // `waterfall_climbs_with_move`）。
        w.surfing = true;
        open_mon_menu(&mut w);
        pick_mon_row(&mut w, "WATERFALL"); // the row takes over: the page fades first
        for _ in 0..900 {
            if w.waterfall.is_none() && w.show_mon.is_none() && w.menu.is_none() {
                break;
            }
            idle_frames(&mut w, 1);
        }
        assert_eq!(w.actor.tile(), (17, 13), "the pool above the column");
        assert!(w.waterfall.is_none(), "the crawl is over");
    }

    /// 队伍页上的**场地技说明条**（`ToggleFieldMoveDescriptionWindow`，
    /// src/party_menu.c:2620-2646）：动作窗的光标停在场地技那一行时，页面左边那
    /// 条 144x24 的"帮助条"（`sFieldMoveDescriptionWindowTemplate`，(0,13) 18×3）
    /// 印出该招式的 `sFieldMoveDescriptionTable` 一行；光标回到 SUMMARY / ITEM /
    /// CANCEL 就收掉。M848 的逐帧对照先在真机上抓到了它（M847 漏了）。
    #[test]
    fn the_action_window_shows_the_field_move_band() {
        let mut g = game_on("PalletTown_ProfessorOaksLab", 5, 5);
        g.party[0].moves.push(("SURF".to_string(), 15));
        g.party[0].moves.push(("FLY".to_string(), 15));
        g.set_flag("FLAG_BADGE03_GET");
        g.set_flag("FLAG_BADGE05_GET");
        open_mon_menu(&mut g);
        // The rows are the ROM's: SUMMARY, SURF, FLY, ITEM, CANCEL.
        let rows = {
            let party: Vec<&firered_data::pokedex::Mon> = g.party.iter().collect();
            g.menu
                .as_ref()
                .map(|m| m.field_party_actions(&party))
                .unwrap_or_default()
        };
        let labels: Vec<&str> = rows.iter().map(|(l, _)| l.as_str()).collect();
        assert_eq!(labels, vec!["SUMMARY", "SURF", "FLY", "ITEM", "CANCEL"]);
        // The band's own lines come from the ROM's table, keyed by the row.
        assert_eq!(
            firered_data::party_menu::field_move_description("SURF"),
            Some("Travel on water.")
        );
        assert_eq!(
            firered_data::party_menu::field_move_description("FLY"),
            Some("Fly to a known town.")
        );
        assert_eq!(
            firered_data::party_menu::field_move_description("SUMMARY"),
            None,
            "a non-move row has no band"
        );
        assert_eq!(
            firered_data::party_menu::field_move_description("CANCEL"),
            None
        );
    }

    /// Dump the field-move party page's frames for the ROM comparison
    /// (`python3 scripts/field_move_compare.py`; writes /tmp/m848, ignored by
    /// default): `cargo test -p firered-app -- --ignored field_move_frame_dump`.
    ///
    /// The state is the ROM capture's own (`tools/mgba/field_move_probe.lua`,
    /// run from the oracle's `mail_text.ss1`): Oak's lab, one CHARMANDER Lv6 at
    /// 22/22 HP holding an ORANGE MAIL — the savestate's own fixture mail, the
    /// same mon the `field_party`/`summary_info` scenes pin (IVs, RASH, male,
    /// OT 11291, exp 205) — with the fixture's four move slots
    /// (SURF/FLY/WATERFALL/TACKLE, so the action window's rows come out
    /// SUMMARY, SURF, FLY, WATERFALL, MAIL, CANCEL) and the three badges those
    /// rows are gated on.
    ///
    /// One beat per logged marker: the party page, the action window, the
    /// cursor walked onto SURF (the description band appears), the refusal that
    /// row gives indoors, and the page again once B takes the refusal away.
    #[test]
    #[ignore]
    fn field_move_frame_dump() {
        use dotzuki_engine::render_config::RenderConfig;
        let dir = std::env::var_os("M848_DIR").map(std::path::PathBuf::from)
            .unwrap_or_else(|| crate::regression_scratch_dir().join("m848"));
        std::fs::create_dir_all(&dir).unwrap();
        let dex = firered_data::Pokedex::load();
        let mut g = game_on("PalletTown_ProfessorOaksLab", 5, 5);
        let mut mon =
            firered_data::Mon::new(&dex, "CHARMANDER", 6, &["SURF", "FLY", "WATERFALL", "TACKLE"]);
        // The ROM mon's own numbers (the visual oracle's own fixture,
        // docs/regression-m453): 22/22 HP, the IVs that give its stats under
        // RASH, male, its OT, met data and exp.
        mon.ivs = [22, 13, 14, 20, 6, 22];
        mon.nature = 19;
        mon.personality = 0x0000_0080;
        firered_data::Growth::load().recalc_stats(&mut mon, &dex);
        assert_eq!(mon.max_hp, 22, "the ROM mon's max HP");
        mon.hp = mon.max_hp;
        mon.ot_name = "AAAAAAA".into();
        mon.ot_id = 11291;
        mon.met_place = "PALLET TOWN".into();
        mon.met_level = 5;
        mon.exp = 205;
        mon.female = Some(false);
        mon.held_item = Some("ORANGE_MAIL".into());
        g.party = vec![mon];
        for flag in ["FLAG_BADGE03_GET", "FLAG_BADGE05_GET", "FLAG_BADGE07_GET"] {
            g.set_flag(flag);
        }

        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        );
        let mut log = String::new();
        let mut frame = 0u32;
        // One beat: `n` frames drawn and written, the marker in the log.
        let mut shoot_n =
            |g: &mut FireRedGame, fb: &mut FrameBuffer, log: &mut String, tag: &str, n: u32| {
            let lo = frame;
            for _ in 0..n {
                g.draw(fb);
                std::fs::write(dir.join(format!("port_{frame:05}.rgba")), &fb.data).unwrap();
                frame += 1;
                // The beats run on a live game: the page's own animations (the
                // cursor's bouncing icon above all) keep ticking, exactly as
                // they do on the hardware between two presses.
                idle_frames(g, 1);
            }
            log.push_str(&format!("{tag} {lo}..{}\n", frame - 1));
        };
        let mut shoot =
            |g: &mut FireRedGame, fb: &mut FrameBuffer, log: &mut String, tag: &str| {
                shoot_n(g, fb, log, tag, 30)
            };

        // START → POKéMON → the party page (its own entry ladder runs first).
        press(&mut g, GbButton::Start);
        pump_menu(&mut g);
        idle_frames(&mut g, 40);
        menu_cursor_to(&mut g, "POKéMON");
        press(&mut g, GbButton::A);
        pump_menu_entry(&mut g);
        idle_frames(&mut g, 40);
        shoot(&mut g, &mut fb, &mut log, "page");
        // A opens the action window.
        press(&mut g, GbButton::A);
        idle_frames(&mut g, 40);
        shoot(&mut g, &mut fb, &mut log, "menu");
        // DOWN onto SURF: the description band comes up.
        press(&mut g, GbButton::Down);
        idle_frames(&mut g, 40);
        shoot(&mut g, &mut fb, &mut log, "cursor_surf");
        // A on SURF: indoors the row refuses with the page's own line.
        press(&mut g, GbButton::A);
        idle_frames(&mut g, 40);
        shoot(&mut g, &mut fb, &mut log, "surf_refusal");
        // B clears it (`Task_CancelAfterAorBPress`).
        press(&mut g, GbButton::B);
        idle_frames(&mut g, 40);
        shoot(&mut g, &mut fb, &mut log, "cleared");
        // …the same window again, on to FLY (row 3): its own band, its own
        // refusal (`Overworld_MapTypeAllowsTeleportAndFly` says no indoors).
        press(&mut g, GbButton::A);
        idle_frames(&mut g, 40);
        press(&mut g, GbButton::Down);
        idle_frames(&mut g, 10);
        press(&mut g, GbButton::Down);
        idle_frames(&mut g, 40);
        shoot(&mut g, &mut fb, &mut log, "cursor_fly");
        press(&mut g, GbButton::A);
        idle_frames(&mut g, 40);
        shoot(&mut g, &mut fb, &mut log, "fly_refusal");
        press(&mut g, GbButton::B);
        idle_frames(&mut g, 40);
        // …and once more onto WATERFALL (row 4), the third of the three rows.
        press(&mut g, GbButton::A);
        idle_frames(&mut g, 40);
        for _ in 0..3 {
            press(&mut g, GbButton::Down);
            idle_frames(&mut g, 10);
        }
        idle_frames(&mut g, 30);
        shoot(&mut g, &mut fb, &mut log, "cursor_waterfall");
        press(&mut g, GbButton::A);
        idle_frames(&mut g, 40);
        shoot(&mut g, &mut fb, &mut log, "waterfall_refusal");

        // The FLY hand-over needs a map that allows it (`Overworld_MapType
        // AllowsTeleportAndFly`): out of the lab and into Pallet Town — the
        // ROM's own drive walks out of the door and lands on (16, 14), the
        // tile below the lab's entrance.
        idle_frames(&mut g, 20);
        g.debug_warp_to("PalletTown", 16, 14).unwrap();
        idle_frames(&mut g, 40);
        press(&mut g, GbButton::Start);
        pump_menu(&mut g);
        idle_frames(&mut g, 40);
        menu_cursor_to(&mut g, "POKéMON");
        press(&mut g, GbButton::A);
        pump_menu_entry(&mut g);
        idle_frames(&mut g, 40);
        shoot(&mut g, &mut fb, &mut log, "town_page");
        press(&mut g, GbButton::A);
        idle_frames(&mut g, 40);
        for _ in 0..2 {
            press(&mut g, GbButton::Down);
            idle_frames(&mut g, 10);
        }
        idle_frames(&mut g, 20);
        shoot(&mut g, &mut fb, &mut log, "town_cursor_fly");
        // A takes the row: `Task_ClosePartyMenu`'s own fade, then the fly map.
        press(&mut g, GbButton::A);
        shoot(&mut g, &mut fb, &mut log, "fly_handover");
        idle_frames(&mut g, 120);
        shoot(&mut g, &mut fb, &mut log, "fly_map");
        // B comes back to the party page (`CB2_ReturnToPartyMenuFromFlyMap`).
        press(&mut g, GbButton::B);
        idle_frames(&mut g, 120);
        shoot(&mut g, &mut fb, &mut log, "fly_back");

        // `FLDEFF_USE_SURF` (M849): back to the shore — the ROM's own drive
        // walks into the lab's door mat with the warp record stamped to
        // Pallet Town's shore, the tile the party page then surfs from.
        idle_frames(&mut g, 20);
        g.debug_warp_to("PalletTown", 7, 16).unwrap();
        idle_frames(&mut g, 40);
        press(&mut g, GbButton::Start);
        pump_menu(&mut g);
        idle_frames(&mut g, 40);
        menu_cursor_to(&mut g, "POKéMON");
        press(&mut g, GbButton::A);
        pump_menu_entry(&mut g);
        idle_frames(&mut g, 40);
        shoot(&mut g, &mut fb, &mut log, "shore_page");
        press(&mut g, GbButton::A);
        idle_frames(&mut g, 40);
        press(&mut g, GbButton::Down);
        idle_frames(&mut g, 40);
        shoot(&mut g, &mut fb, &mut log, "shore_cursor_surf");
        // A takes the row: `Task_ClosePartyMenu`'s fade, then the effect's own
        // chain — the toss, the show-mon beat, the jump and the blob.
        press(&mut g, GbButton::A);
        // …and the effect's own frames, contiguous — the ROM's capture is one
        // run of 61-frame beats from the press, so the port's is too.
        for tag in ["surf_a", "surf_b", "surf_c", "surf_d"] {
            shoot_n(&mut g, &mut fb, &mut log, tag, 61);
        }
        // `CreateStopSurfingTask` (M850): holding up off the water hops the
        // player back onto the shore — the ROM's capture holds the key down
        // and takes 45 + 25 frames from there.
        let mut held_up = InputState::new();
        held_up.press(GbButton::Up);
        for tag in [("stop_surf_a", 45u32), ("stop_surf_b", 25)] {
            let lo = frame;
            for _ in 0..tag.1 {
                held_up.begin_frame();
                g.update(&held_up);
                g.draw(&mut fb);
                std::fs::write(dir.join(format!("port_{frame:05}.rgba")), &fb.data).unwrap();
                frame += 1;
            }
            log.push_str(&format!("{} {lo}..{}\n", tag.0, frame - 1));
        }
        std::fs::write(dir.join("port_frames.log"), log).unwrap();
    }

    /// M849：`FLDEFF_USE_SURF` 的整条链（`Task_FldEffUseSurf`，
    /// src/field_effect.c:2982-3068）——队伍页那一行按下之后：页面自己的淡出
    /// （`Task_ClosePartyMenu`）→ 投掷姿势（`UseSurfEffect_2`，24 帧）→
    /// "放出宝可梦"那一拍（`FLDEFF_FIELD_MOVE_SHOW_MON_INIT`，端口既有的
    /// `ShowMonEffect`）→ 换冲浪精灵 + 跳上水面 + 水花精灵
    /// （`UseSurfEffect_4`），最后玩家站在水面上骑浪（`player_riding` +
    /// `surf_blob`）。
    #[test]
    fn the_surf_effect_plays_the_roms_beats() {
        let mut g = game_on("PalletTown", 7, 16);
        g.party[0].moves.push(("SURF".to_string(), 15));
        g.set_flag("FLAG_BADGE05_GET");
        g.actor.set_facing(Direction::Down);
        open_mon_menu(&mut g);
        pick_mon_row(&mut g, "SURF");
        // The page fades first (`Task_ClosePartyMenu`) — the request is
        // answered the frame after the press, like every menu row.
        let mut faded = false;
        for _ in 0..4 {
            idle_frames(&mut g, 1);
            faded |= g.menu.as_ref().map(|m| m.fade_y()).unwrap_or(0) > 0;
        }
        assert!(faded, "the page folds away through its own fade");
        let mut toss = 0;
        let mut settle = 0;
        let mut window = 0;
        let mut ride_from = None;
        let mut beat_frame = 0;
        for f in 0..400 {
            idle_frames(&mut g, 1);
            if let Some(e) = g.surf_effect.as_ref() {
                if e.step == 1 {
                    if e.wait > 0 {
                        settle += 1;
                    } else if e.toss > 0 {
                        toss += 1;
                    }
                }
                // `UseSurfEffect_3` starts the beat's *init* effect: the surf
                // chain's show-mon beat must not replay the player's toss
                // (`CreateFieldEffectShowMon`'s is for the other field moves).
                if e.step >= 2 && g.show_mon.as_ref().is_some_and(|s| s.toss > 0) {
                    beat_frame += 1;
                }
            }
            if g.show_mon.as_ref().is_some_and(|e| e.open) {
                window += 1;
            }
            if g.player_riding && ride_from.is_none() {
                ride_from = Some(f);
            }
        }
        assert!((24..=25).contains(&toss), "`UseSurfEffect_2`'s own toss: {toss}");
        assert!((7..=8).contains(&settle), "`UseSurfEffect_2`'s own wait: {settle}");
        assert_eq!(beat_frame, 0, "the beat replays no toss on the surf chain");
        assert!(window > 40, "the show-mon window opened for {window} frames");
        assert!(ride_from.is_some(), "the avatar became the surfer");
        assert_eq!(g.actor.tile(), (7, 17), "the tile in front");
        assert!(g.surf_blob.is_some(), "`FLDEFF_SURF_BLOB`");
        assert!(g.surf_effect.is_none() && g.show_mon.is_none(), "the chain ended");
        // The blob's own clock, 48 frames a picture (`ANIMCMD_FRAME(x, 48)`),
        // and the player's bob while the pair's *second* picture shows
        // (`CreateBobbingEffect`).
        let t = g.surf_blob.as_ref().unwrap().t;
        assert_eq!(g.surf_blob_bob(), ((t / 48) % 2) as i32, "bob at t={t}");
        for (elapsed, want) in [(0, 0), (47, 0), (48, 1), (95, 1), (96, 0)] {
            g.surf_blob = Some(SurfBlob { tile: (7, 17), t: elapsed });
            assert_eq!(g.surf_blob_bob(), want, "bob at t={elapsed}");
        }
        // The riding pictures: south 0, north 1, west 2, east 2 flipped.
        for (facing, want) in [
            (Direction::Down, (0, false)),
            (Direction::Up, (1, false)),
            (Direction::Left, (2, false)),
            (Direction::Right, (2, true)),
        ] {
            g.set_player_facing(facing);g.face_player_animation();g.advance_player_animation();
            assert_eq!(g.ride_frames(),want,"native riding face action {facing:?}");
        }
    }

    /// 户外第一次 SURF（M1055）：Route 19 的沙滩 (15,13) 面向南，面前 (15,14)
    /// 是海（`Route19` 的 map.bin：behavior 0x15 = OCEAN_WATER、encounter 2、
    /// elevation 1 对岸上的 3）。徽章（`FLAG_BADGE05_GET`，SURF 的那枚）与
    /// `IsPlayerFacingSurfableFishableWater`（src/field_player_avatar.c:
    /// 1209-1222）都满足时跨步菜单的 SURF 行才给用，EF 演完人站在水面那一格
    /// （`surfing` / `player_riding` / `FLDEFF_SURF_BLOB` 三样一起上来）；
    /// 水上一步走 `PlayerWalkFast` 的 8 帧，向岸上走的是
    /// `CreateStopSurfingTask` 的 special 跳（32 帧，`JumpDistance::Normal.
    /// special_frames`），下一任务回调切回步行图片并移除坐骑。

    /// 海之洞穴 B3F 的水道东岸（M1055）：那一格 (28,14) 的 behavior 是
    /// `MB_IMPASSABLE_NORTH`（0x32）。原作那一步查的是
    /// `IsMetatileDirectionallyImpassable`（src/event_object_movement.c:
    /// 4889-4897）：向南一步看目标格的 `MetatileBehavior_IsNorthBlocked`，
    /// 所以从水道里往南上不了那一格 —— 能上岸的是 x=25/26 那条出水口
    /// （(25,14) 水 elevation 1 → (25,15) 岸 elevation 3，也就是
    /// `IsPlayerFacingSurfableFishableWater` 与 `CreateStopSurfingTask` 要的
    /// 那个 3）。这一格在驱动侧的走法网格里读作可走的 'g'（碰撞位是 0），
    /// 所以 m24 的水道渡口用 (25,14)/(25,15)，不是最短的 (28,14)。
    #[test]
    fn seafoam_b3fs_bank_is_directionally_impassable() {
        let mut g = game_on("SeafoamIslands_B3F", 28, 13);
        g.story_flags.push("seafoam_b3f_current_stopped".into());
        g.enter_map("SeafoamIslands_B3F", 28, 13);
        g.party[0].moves.push(("SURF".to_string(), 15));
        assert_eq!(g.actor.tile(), (28, 13), "in the channel");
        assert_eq!(g.map.behavior_at(28, 13), 0x15, "the channel is ocean water");
        assert_eq!(g.map.behavior_at(28, 14), 0x32,
                   "the bank is MB_IMPASSABLE_NORTH");
        assert_eq!(g.map.elevation_at(28, 13), 1, "the sea's own step");
        assert_eq!(g.map.elevation_at(28, 14), 4, "...and that bank's");
        let collide = Collide {
            registry: &g.registry, map: &g.map, events: &g.events,
            npcs: &g.npcs, from: (28, 13),
            elevation: None, objects: None,
        };
        assert!(g.has_surf(), "the party brought a surfer");
        assert!(collide.directionally_blocked(28, 14),
                "south into MB_IMPASSABLE_NORTH is the ROM's own refusal");
        assert!(collide.is_blocked(28, 14), "...and the step is refused");
        // Collision bits alone still read as floor, but the directed edge
        // layer must tell the driver to reject this crossing.
        let snap = g.debug_map_snapshot();
        let row14: Vec<char> = snap["grid"][14].as_str().unwrap().chars().collect();
        assert_eq!(row14[28], 'g', "the grid reads it as plain floor");
        let edge = |x: usize, y: usize| {
            snap["edges"][y].as_str().unwrap().as_bytes()[x] as char
        };
        assert_ne!(edge(28, 13).to_digit(16).unwrap() & 1, 0,
                   "the south edge into the raised bank is closed");
        assert_eq!(edge(25, 14).to_digit(16).unwrap() & 1, 0,
                   "the actual southern outlet stays open");
        // The outlet the cave's own crossing uses instead: (25,14) is water
        // and (25,15) the bank at elevation 3 — not directionally blocked.
        let out = Collide {
            registry: &g.registry, map: &g.map, events: &g.events,
            npcs: &g.npcs, from: (25, 14),
            elevation: None, objects: None,
        };
        assert!(!out.directionally_blocked(25, 15), "the outlet's own step");
        assert_eq!(out.collision_at(25,15),FieldCollision::ElevationMismatch,"outlet needs a dismount, not an ordinary walk");
        g.teleport(25,14);g.surfing=true;
        assert!(g.can_stop_surfing(Direction::Down),"surfer can dismount through this outlet");
        assert_eq!(g.map.elevation_at(25, 15), 3, "the shore's own step");
    }

    #[test]
    fn surf_interaction_uses_original_yes_no_script_and_party_slot() {
        let mut g=game_on("Route19",15,13);g.set_player_facing(Direction::Down);
        g.set_flag("FLAG_BADGE05_GET");
        g.party.push(firered_data::Mon::new(&g.pokedex,"KRABBY",20,&["SURF"]));
        press(&mut g,GbButton::A);
        assert_eq!(g.script_run.as_ref().map(|r|r.label.as_str()),Some("EventScript_UseSurf"));
        assert!(field082_registered_text(&g).unwrap().contains("Would you like to SURF?"));
        assert_eq!(g.field_effect_args.get(&0),Some(&1));
        assert!(g.script_lock && g.script_lock_all);
        until_choice(&mut g);press(&mut g,GbButton::B);idle_frames(&mut g,2);
        assert!(g.dialogue.is_none() && g.script_run.is_none());
        assert!(!g.script_lock && !g.script_lock_all && g.surf_effect.is_none());
        assert_eq!(g.actor.tile(),(15,13));assert!(!g.surfing);
        press(&mut g,GbButton::A);until_choice(&mut g);press(&mut g,GbButton::A);
        let lines=page_out(&mut g,200);
        assert!(lines.iter().any(|line|line.contains("KRABBY used SURF!")),"{lines:?}");
        assert!(g.surf_effect.is_some());
        assert_eq!(g.surf_effect.as_ref().unwrap().mon,1);
        assert_eq!(g.fade_level,0.0,"shore script does not perform the party return fade");
        idle_frames(&mut g,2);
        assert!(g.npcs.iter().any(|n|n.active && n.animation_pause_before_freeze.is_some()),"Surf task freezes idle objects");
        for _ in 0..400 {idle_frames(&mut g,1);if g.surf_effect.is_none() && g.show_mon.is_none(){break;}}
        assert!(g.surf_effect.is_none() && g.show_mon.is_none());
        assert!(g.surfing && g.player_riding && g.surf_blob.is_some());
        assert_eq!(g.actor.tile(),(15,14));assert!(g.dialogue.is_none() && g.script_run.is_none());
        assert!(g.npcs.iter().all(|n|n.animation_pause_before_freeze.is_none()));
    }

    #[test]
    fn surf_interaction_requires_badge_move_and_shore_and_ignores_rider() {
        for case in 0..4 {
            let mut g=game_on("Route19",15,13);g.set_player_facing(Direction::Down);
            if case!=0 {g.set_flag("FLAG_BADGE05_GET");}
            if case!=1 {g.party[0].moves.push(("SURF".into(),15));}
            if case==2 {g.surfing=true;}
            if case==3 {g.set_player_facing(Direction::Up);}
            press(&mut g,GbButton::A);
            assert!(g.script_run.is_none() && g.dialogue.is_none() && g.surf_effect.is_none(),"invalid Surf case {case}");
        }
    }

    #[test]
    fn surf_interaction_fast_current_refuses_before_badge_gate() {
        let mut g=game_on("SeafoamIslands_B3F",25,13);
        g.party[0].moves.push(("SURF".into(),15));
        let current=(0..g.map.map_height() as i32).flat_map(|y|(0..g.map.map_width() as i32).map(move |x|(x,y)))
            .find(|&(x,y)|y>0 && g.map.behavior_at(x,y)==firered_data::battle_bg::behavior::FAST_WATER).unwrap();
        g.teleport(current.0,current.1-1);g.set_player_facing(Direction::Down);
        assert!(!g.surfing && !g.has_flag("FLAG_BADGE05_GET"));
        press(&mut g,GbButton::A);
        assert_eq!(g.script_run.as_ref().map(|r|r.label.as_str()),Some("EventScript_CurrentTooFast"));
        assert!(field082_registered_text(&g).unwrap().contains("current is much too fast"));
        page_out(&mut g,200);assert!(g.script_run.is_none() && !g.script_lock && g.surf_effect.is_none());
    }

    #[test]
    fn surf_outdoors_carries_the_player_onto_route19s_sea() {
        let mut g = game_on("Route19", 15, 13);
        g.set_flag("FLAG_BADGE05_GET");
        g.party[0].moves.push(("SURF".to_string(), 15));
        g.actor.set_facing(Direction::Down);
        // The beach's own row: sand at (15,13), the sea at (15,14).
        assert!(!g.map.is_blocked(15, 14), "the water is the surf's own road");
        assert_eq!(g.map.elevation_at(15, 13), 3, "the shore's own step");
        assert_eq!(g.map.elevation_at(15, 14), 1, "…and the sea's");
        open_mon_menu(&mut g);
        pick_mon_row(&mut g, "SURF");
        let mut landed = None;
        for f in 0..400 {
            idle_frames(&mut g, 1);
            if g.surf_effect.is_none() && g.show_mon.is_none()
                && g.surf_blob.is_some()
            {
                landed = Some(f);
                break;
            }
        }
        assert!(landed.is_some(), "the surf chain ended");
        assert_eq!(g.actor.tile(), (15, 14), "the tile in front — the sea");
        assert!(g.surfing, "`PLAYER_AVATAR_FLAG_SURFING` is up");
        assert!(g.player_riding, "the avatar is the surfer");
        assert!(g.surf_blob.is_some(), "`FLDEFF_SURF_BLOB` rides along");
        // Surfing selects PlayerWalkFast: eight callbacks per tile. The tile moves
        // on the step's own first frame (the actor walks *into* it), so the
        // clock is the locomotion itself.
        for _ in 0..40 {
            if !g.actor.is_moving() {
                break;
            }
            idle_frames(&mut g, 1);
        }
        let before = g.actor.tile();
        let mut frames = 0;
        let mut input = InputState::new();
        input.press(GbButton::Down);
        input.begin_frame();
        g.update(&input);
        frames += 1;
        while g.actor.is_moving() && frames < 60 {
            input.begin_frame();
            g.update(&input);
            frames += 1;
        }
        assert_eq!(g.actor.tile(), (15, 15), "a step south on the water");
        assert_eq!(frames,8,"native surfing uses PlayerWalkFast, eight callbacks");
        assert_eq!(before, (15, 14), "…from the tile the surf landed on");
        // One press north walks the sea back to (15,14) in eight callbacks,
        // and the *next* press is the shore's own `COLLISION_STOP_SURFING`
        // step: `CreateStopSurfingTask`'s special hop instead of a walk, with
        // the ride coming off at its landing.
        let mut up = InputState::new();
        up.press(GbButton::Up);
        up.begin_frame();
        g.update(&up);
        let mut walk_frames = 1;
        while g.actor.is_moving() && walk_frames < 60 {
            up.begin_frame();
            g.update(&up);
            walk_frames += 1;
        }
        assert_eq!(g.actor.tile(), (15, 14), "the sea walk's own landing");
        assert_eq!(walk_frames,8,"native surfing uses MOVE_SPEED_FAST_1");
        assert!(g.surfing && g.player_riding, "the ride kept through the walk");
        up.begin_frame();
        g.update(&up);
        assert!(g.stop_surf.is_some(), "the shore's step is the special hop");
        let mut hop=1; // starting pad frame already executes callback1
        let mut idle = InputState::new();
        while g.stop_surf.is_some() && hop < 80 {
            idle.begin_frame();
            g.update(&idle);
            hop += 1;
        }
        assert_eq!(hop,33,"32 jump callbacks, then Task_WaitStopSurfing graphics/face callback");
        assert_eq!(g.actor.tile(), (15, 13), "the shore's own landing");
        assert!(
            !g.surfing && !g.player_riding && g.surf_blob.is_none(),
            "the ride comes off on the sand"
        );
    }

    /// B1F 的"出路就是开关的另一态"（M1057）：`FLAG_POKEMON_MANSION_SWITCH_STATE`
    /// 立着时，北半（钥匙房 (5,6) 那一侧）与 (34,29) 楼梯之间被 (33..35, 20..21)
    /// 与 (16, 26..30) 两道墙封死 —— 驱动自己的 BFS 在这张图上直接报 no path
    /// （M1057 的腿因此白屏过三次）；把 (27,5) 的雕像按下来（flag 落），
    /// `ResetSwitch_B1F` 把 (33..35, 20..21) 整行变回地下室地板、同时立起
    /// (12, 8..12) 的竖墙 —— 于是楼梯可达，而钥匙房关在身后。
    #[test]
    fn mansion_basements_way_out_is_the_switches_other_state() {
        // The save comes in with the state already up (m24's route put it
        // there): the floor's own OnLoad replays the set on entry.
        let mut g = game_on("PokemonMansion_B1F", 5, 6);
        g.set_flag("FLAG_POKEMON_MANSION_SWITCH_STATE");
        g.enter_map("PokemonMansion_B1F", 5, 6);
        assert!(
            g.has_flag("FLAG_POKEMON_MANSION_SWITCH_STATE"),
            "the save comes in with the switch up"
        );
        assert!(g.map.is_blocked(34, 20), "the flag-up row walls the stair off");
        assert!(!reachable(&g, (5, 6), (33, 29)), "…and the stair is unreachable");
        // (27,5)'s statue, pressed from (27,6) — the state's own switch.
        g.teleport(27, 6);
        g.actor.set_facing(Direction::Up);
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        press(&mut g, GbButton::A);
        page_out(&mut g, 120);
        assert!(
            !g.has_flag("FLAG_POKEMON_MANSION_SWITCH_STATE"),
            "the flag comes down again"
        );
        assert!(!g.map.is_blocked(34, 20), "the basement's channel opens");
        assert!(reachable(&g, (27, 6), (33, 29)), "and the stair is the way out");
        assert!(
            !reachable(&g, (27, 6), (5, 6)),
            "the key's own room is sealed behind the same flip"
        );
    }

    /// 红莲道馆的六位答题馆员 `trainer_sight_or_berry_tree_id` 都是 0：答对题
    /// 就没人拦你（rules 页的原话"Then get it right!"），只有答错才把人交到
    /// 房间馆员手上（`QuizNIncorrect` -> `Battle<name>`）。M1057 的腿在这张
    /// 地图上穿房间时用 `avoid=False`（走廊会从馆员那一格过），这一条钉住
    /// "走廊里不会有视线战"。
    #[test]
    fn cinnabar_gym_quiz_trainers_watch_nothing() {
        // AVERY (17,5) 站在第一扇门后面的中上房：贴着他站住、走过去、再走回来。
        let mut g = game_on("CinnabarIsland_Gym", 17, 6);
        idle_frames(&mut g, 240);
        assert!(g.battle.is_none(), "the room's trainer has no ray");
        step(&mut g, GbButton::Left, STEP);
        idle_frames(&mut g, 240);
        step(&mut g, GbButton::Right, STEP);
        idle_frames(&mut g, 240);
        assert!(g.battle.is_none(), "walking past the quiz trainer is quiet");
    }

    /// `CanFish` 的那一格（M1055 的顺手量）：Route 19 的沙滩只有 (15,13) 这一
    /// 行面海；(15,14) 的 encounter type 是 2（水），所以 GOOD ROD 在这里能抛。
    /// 城里那口塘是墙围着的（x=8/16、行 18/22 都是块），本片因此把钓鱼点放在
    /// 沙滩上。
    #[test]
    fn route19s_beach_is_the_shores_own_fishing_spot() {
        let mut g = game_on("Route19", 15, 13);
        g.bag.add("GOOD_ROD", 1);
        g.actor.set_facing(Direction::Down);
        assert_eq!(g.map.encounter_type_at(15, 14), 2, "open water in front");
        assert!(g.can_fish(), "the rod's own `CanFish`");
        let idx = g.bag.slots.iter().position(|(n, _)| n == "GOOD_ROD").unwrap();
        assert!(g.use_bag_item_on(idx, 0).is_empty(), "the rod use is silent");
        assert!(g.fishing.is_some(), "`StartFishing` takes the field");
        // The city's own pond: water, but ringed — no tile on foot faces it.
        let mut city = game_on("FuchsiaCity", 8, 19);
        city.bag.add("GOOD_ROD", 1);
        city.actor.set_facing(Direction::Right);
        assert_eq!(city.map.encounter_type_at(9, 19), 2, "the pond is water");
        assert!(city.map.is_blocked(8, 19), "…and the player cannot stand there");
    }

    /// 宝可梦大宅的雕像开关（M1055）：每层的雕像是 bg sign，脚本
    /// `PokemonMansion_EventScript_SecretSwitch`（data/scripts/pokemon_mansion
    /// .inc:1-21）把 `FLAG_POKEMON_MANSION_SWITCH_STATE` 翻一下，再按
    /// `VAR_0x8004` 点名的那一层重写它自己一组 `setmetatile`（第四参数 = 该
    /// 格的碰撞位）。本片存档那条路是：3F 雕像按上去（flag 立）、B1F (24,29)
    /// 按下来、B1F (27,5) 再按上去 —— 12 号走廊（12, 8..12）只在 flag 立着时
    /// 是地板，而它是钥匙房唯一的路；同一状态下 (33..35, 20..21) 反而是墙。
    #[test]
    fn mansion_statues_are_the_saves_own_switch_puzzle() {
        let mut g = game_on("PokemonMansion_3F", 12, 6);
        assert!(!g.has_flag("FLAG_POKEMON_MANSION_SWITCH_STATE"));
        assert!(g.map.is_blocked(17, 11), "the 3F barrier starts up");
        assert!(!g.map.is_blocked(21, 6), "the 3F post's gap starts open");
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        press(&mut g, GbButton::A); // YES
        page_out(&mut g, 120);
        assert!(
            g.has_flag("FLAG_POKEMON_MANSION_SWITCH_STATE"),
            "the statue's own state went up"
        );
        assert!(!g.map.is_blocked(17, 11), "the 3F barrier fell");
        assert!(g.map.is_blocked(21, 6), "the 3F post's gap closed");
        // B1F: `enter_map` runs the floor's own OnLoad, which re-applies the
        // state's set (`call_if_set FLAG_…SWITCH_STATE, …_PressSwitch_B1F`).
        g.enter_map("PokemonMansion_B1F", 24, 30);
        assert!(!g.map.is_blocked(12, 10), "the 12 column starts open");
        assert!(g.map.is_blocked(34, 20), "…and the north-east channel walled");
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        press(&mut g, GbButton::A);
        page_out(&mut g, 120);
        assert!(!g.has_flag("FLAG_POKEMON_MANSION_SWITCH_STATE"), "down again");
        assert!(g.map.is_blocked(12, 10), "the 12 column closed");
        assert!(!g.map.is_blocked(34, 20), "the channel opened");
        g.teleport(27, 6);
        g.actor.set_facing(Direction::Up);
        press(&mut g, GbButton::A);
        until_choice(&mut g);
        press(&mut g, GbButton::A);
        page_out(&mut g, 120);
        assert!(g.has_flag("FLAG_POKEMON_MANSION_SWITCH_STATE"), "up again");
        assert!(
            !g.map.is_blocked(12, 10),
            "the key's own corridor is open"
        );
        // The ball at (5,7): faced from (5,6), the room's north tile.
        g.teleport(5, 6);
        g.actor.set_facing(Direction::Down);
        for _ in 0..400 {
            if g.bag.count("SECRET_KEY") == 1 {
                break;
            }
            if g.dialogue.is_some() || g.script_run.is_none() {
                press(&mut g, GbButton::A);
            } else {
                idle_frames(&mut g, 1);
            }
        }
        assert_eq!(g.bag.count("SECRET_KEY"), 1, "the SECRET KEY lands in the bag");
        assert!(g.has_flag("FLAG_HIDE_POKEMON_MANSION_B1F_SECRET_KEY"));
    }

    /// 本片顺手量的水面遇敌表（M1055）：端口从 ROM 读的那张表里 `Route19` /
    /// `Route20` / `CinnabarIsland` 的水面槽位都是 TENTACOOL（五档，
    /// assets/encounters.json 的 `water` 行），水格本身的 encounter type 是 2
    /// —— 也就是说这两条水路唱的都是它，跟原作一致。
    #[test]
    fn the_sea_routes_water_table_is_tentacool() {
        let tables = firered_data::EncounterTables::load();
        for map in ["Route19", "Route20", "CinnabarIsland"] {
            let mut rng = firered_data::EncounterRng::new(7);
            let mut seen: Vec<String> = Vec::new();
            for _ in 0..40 {
                if let Some((sp, lv)) = tables.roll_water(map, &mut rng) {
                    assert!((5..=40).contains(&lv), "{map}: level {lv}");
                    if !seen.contains(&sp) {
                        seen.push(sp);
                    }
                }
            }
            assert_eq!(seen, vec!["TENTACOOL".to_string()], "{map}'s water slots");
        }
        // …and the shore the surf starts from really is water: the beach's
        // own encounter type (the `CanFish`/`facing_surfable` test above reads
        // the same number off the map data).
        let g = game_on("Route19", 15, 13);
        assert_eq!(g.map.encounter_type_at(15, 14), 2);
        assert!(firered_data::battle_bg::is_surfable(g.map.behavior_at(15, 14)));
    }

    /// WATERFALL (`EventScript_Waterfall` through `GetInteractedWaterScript`,
    /// src/field_control_avatar.c:606-613): facing a waterfall column while
    /// surfing north climbs it — and the gates are the ROM's own ladder:
    /// `FLAG_BADGE07_GET` **and** `IsPlayerSurfingNorth` to get the script at
    /// all, then a mon that knows WATERFALL, and any miss prints the one
    /// `EventScript_CantUseWaterfall` line (M847).
    #[test]
    fn waterfall_continue_restores_surfer_picture_blob_and_dry_map_clears_them() {
        for female in [false,true] {
            let mut g=game_on("PalletTown",8,10);g.player_female=female;
            g.set_player_facing(Direction::Up);
            g.enter_map("FourIsland_IcefallCave_Entrance",17,21);
            assert!(g.surfing && g.player_riding);
            assert_eq!(g.surf_blob.as_ref().unwrap().tile,(17,21));
            assert_eq!(g.actor.facing(),Direction::Down,
                "ordinary map entry uses GetAdjustedInitialDirection's south default");
            // Saving while facing the waterfall is a separate field turn,
            // not an inherited direction from the preceding dry-map warp.
            g.set_player_facing(Direction::Up);
            let save=g.to_save();let mut restored=game_on("PalletTown",8,10);restored.load_save(&save);
            assert_eq!(restored.actor.facing(),Direction::Up,"Continue restores saved facing");
            assert!(restored.surfing && restored.player_riding);
            assert_eq!(restored.surf_blob.as_ref().unwrap().tile,(17,21));
            assert_eq!(restored.player_animation_graphics,if female {9} else {2});
            restored.advance_player_animation();assert_eq!(restored.player_animation.image,1);
            restored.enter_map("PalletTown",8,10);
            assert!(!restored.surfing && !restored.player_riding && restored.surf_blob.is_none());
            let expected=firered_data::object_graphics::ObjectGraphics::shared().num(if female {"OBJ_EVENT_GFX_GREEN_NORMAL"} else {"OBJ_EVENT_GFX_RED_NORMAL"}).unwrap();
            assert_eq!(restored.player_animation_graphics,expected);
        }
    }

    #[test]
    fn waterfall_interaction_cancel_keeps_surfer_and_non_north_refuses() {
        let mut g=game_on("FourIsland_IcefallCave_Entrance",17,21);
        g.surfing=true;g.player_riding=true;g.set_player_facing(Direction::Up);
        g.set_flag("FLAG_BADGE07_GET");g.party[0].moves.push(("WATERFALL".into(),15));
        press(&mut g,GbButton::A);
        assert_eq!(g.script_run.as_ref().map(|r|r.label.as_str()),Some("EventScript_Waterfall"));
        assert!(field082_registered_text(&g).unwrap().contains("Would you like to use WATERFALL?"));
        until_choice(&mut g);press(&mut g,GbButton::B);idle_frames(&mut g,2);
        assert_eq!(g.actor.tile(),(17,21));assert!(g.surfing && g.player_riding);
        assert!(g.waterfall.is_none() && g.script_run.is_none() && g.dialogue.is_none() && !g.script_lock);
        g.teleport(17,19);g.set_player_facing(Direction::Down);
        press(&mut g,GbButton::A);
        assert_eq!(g.script_run.as_ref().map(|r|r.label.as_str()),Some("EventScript_CantUseWaterfall"));
        assert!(field082_registered_text(&g).unwrap().contains("wall of water is crashing down"));
        assert!(g.waterfall.is_none());
    }

    #[test]
    fn waterfall_blob_follows_player_pixels_and_animation_during_climb() {
        let mut g=game_on("FourIsland_IcefallCave_Entrance",17,21);
        g.surfing=true;g.player_riding=true;g.set_player_facing(Direction::Up);
        g.surf_blob=Some(SurfBlob {tile:(17,21),t:0});
        g.waterfall=Some(WaterfallClimb {step:1,left:0,mon:0});g.script_overlay=Some(ScriptOverlay::Waterfall);
        let input=InputState::new();assert!(g.tick_script_overlay(&input));
        assert_eq!(g.actor.py(),335.0);assert_eq!(g.surf_blob.as_ref().unwrap().t,1);
        let sheet=firered_data::maps::SpriteSheet::surf_blob();
        let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(0,0,0,0));
        g.draw_surf_blob(&mut fb,240,300,g.surf_blob.as_ref().unwrap());
        for y in 0..32 {for x in 0..32 {let c=sheet.pixel(2,x,y);if c.a!=0 {
            assert_eq!(fb.get_pixel(24+x as u32,27+y as u32),Some(c),"blob follows fractional tile position");
        }}}
        // Dismount switches to BOB_MON_ONLY: same art stays on the water tile.
        g.stop_surf=Some(StopSurf {left:31,dir:Direction::Up,dest:(17,20)});
        let mut fixed=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::new(0,0,0,0));
        g.draw_surf_blob(&mut fixed,240,300,g.surf_blob.as_ref().unwrap());
        for y in 0..32 {for x in 0..32 {let c=sheet.pixel(2,x,y);if c.a!=0 {
            assert_eq!(fixed.get_pixel(24+x as u32,28+y as u32),Some(c),"dismount blob stays in place");
        }}}
    }

    #[test]
    fn waterfall_step_matches_native_slower_pixels_finish_and_animation_pause() {
        let mut g=game_on("FourIsland_IcefallCave_Entrance",17,21);
        g.surfing=true;g.player_riding=true;g.set_player_facing(Direction::Up);
        g.waterfall=Some(WaterfallClimb {step:1,left:0,mon:0});
        let initial=g.actor.py();
        for row in include_str!("../../../../../docs/regression-field-step-speed-rom/slower.csv").lines().skip(2).take(31) {
            let v:Vec<i32>=row.split(',').map(|x|x.parse().unwrap()).collect();
            assert!(g.tick_waterfall());g.advance_player_animation();
            assert_eq!((g.actor.py()-initial) as i32,v[1],"native Slower callback {}",v[0]);
            assert_eq!(g.waterfall.as_ref().unwrap().step==3,v[5]!=0);
            let a=g.player_animation;
            assert_eq!((a.number,a.command,a.image,a.h_flip,a.paused),(5,0,1,false,v[5]!=0));
            assert_eq!(i32::from(a.delay),if v[0]<31 {60-v[0]} else {30});
            assert_eq!(g.player_animation_error,None);
        }
        assert_eq!(g.actor.tile(),(17,20));
        assert!(g.tick_waterfall());g.advance_player_animation();
        assert_eq!(g.actor.py(),initial-17.0,"next task callback starts next held step immediately");
        assert!(!g.player_animation.paused);
        // At the top, the final movement pauses before the task ends next frame.
        let mut top=game_on("FourIsland_IcefallCave_Entrance",17,14);
        top.surfing=true;top.player_riding=true;top.set_player_facing(Direction::Up);
        top.waterfall=Some(WaterfallClimb {step:1,left:0,mon:0});
        for _ in 0..31 {assert!(top.tick_waterfall());top.advance_player_animation();}
        assert!(top.waterfall.is_some() && top.player_animation.paused);
        assert_eq!(top.actor.tile(),(17,13));assert!(!top.tick_waterfall());assert!(top.waterfall.is_none());
    }

    #[test]
    fn waterfall_climbs_with_move() {
        let mut g=game_on("FourIsland_IcefallCave_Entrance",17,21);
        g.set_player_facing(Direction::Up);
        for case in 0..3 {
            if case>=1 {g.surfing=true;}
            if case>=2 {g.set_flag("FLAG_BADGE07_GET");}
            press(&mut g,GbButton::A);
            assert!(field082_registered_text(&g).unwrap().contains("wall of water is crashing down"));
            page_out(&mut g,200);
            assert_eq!(g.actor.tile(),(17,21));assert!(g.waterfall.is_none());
        }
        g.party[0].moves.push(("WATERFALL".into(),15));
        press(&mut g,GbButton::A);until_choice(&mut g);press(&mut g,GbButton::A);
        let lines=page_out(&mut g,200);
        assert!(lines.iter().any(|line|line.contains("used WATERFALL.")),"{lines:?}");
        assert!(g.waterfall.is_some(),"Task_UseWaterfall owns the field");
        // The beat first (`waterfall_1`/`_2`), then one step a tile: nothing
        // moves while the beat runs.
        idle_frames(&mut g, 1);
        assert!(g.script_overlay_kind() == Some("waterfall"), "the field is locked");
        assert!(g.show_mon.is_some(), "`waterfall_1` starts the beat");
        assert_eq!(
            g.show_mon.as_ref().unwrap().toss,
            0,
            "`FLDEFF_FIELD_MOVE_SHOW_MON_INIT` takes no player toss"
        );
        let mut tiles = Vec::new();
        let mut last = g.actor.tile();
        for f in 0..900 {
            idle_frames(&mut g, 1);
            if g.actor.tile() != last {
                last = g.actor.tile();
                tiles.push((f, last));
            }
            if g.waterfall.is_none() {
                break;
            }
        }
        // Eight steps: y=21 -> 20 (the column's base) -> … -> 13 (the pool
        // above), each 31 held callbacks plus the next task observation, so gaps are the
        // cadence (`WATERFALL_STEP_FRAMES`).
        assert_eq!(
            tiles.iter().map(|(_, t)| *t).collect::<Vec<_>>(),
            (13..=20).rev().map(|y| (17, y)).collect::<Vec<_>>(),
            "one slow tile at a time up the column"
        );
        let gaps: Vec<i32> = tiles.windows(2).map(|w| (w[1].0 - w[0].0) as i32).collect();
        assert!(
            gaps.iter().all(|g| *g==31),
            "native WalkSlower repeats every31 callbacks: {gaps:?}"
        );
        assert_eq!(g.actor.tile(), (17, 13), "stopped above the column");
        assert!(g.waterfall.is_none() && g.script_overlay_kind().is_none(), "the task ended");
    }

    /// M850：冲浪下水那一下（`CreateStopSurfingTask`，src/field_player_avatar.c:
    /// 1573-1640）——`GetJumpSpecialWithEffectMovementAction` 的高弧跳（32 帧、
    /// 每两帧走 1 像素），落地时换回走路的图、水花销毁、场地解锁。
    #[test]
    fn the_stop_surfing_hop_lands_the_walker() {
        let mut g = game_on("PalletTown", 7, 17);
        g.party[0].moves.push(("SURF".to_string(), 15));
        g.set_flag("FLAG_BADGE05_GET");
        g.surfing = true;
        g.player_riding = true;
        g.surf_blob = Some(SurfBlob { tile: (7, 17), t: 0 });
        // The surfer faces the shore he steps out onto: `CanStopSurfing`'s gate
        // is the land tile in front, and the press that turns to it would spend
        // the turn beat before the hop (M994).
        g.actor.set_facing(Direction::Up);
        // A land tile in front (elevation 3) is `CanStopSurfing`'s gate.
        press(&mut g, GbButton::Up);
        assert!(g.stop_surf.is_some(), "the hop started instead of a walk");
        assert!(!g.surfing, "`PLAYER_AVATAR_FLAG_SURFING` goes off at once");
        assert!(!g.actor.is_moving(), "no walk: the hop replaces the step");
        let total = firered_data::movement::JumpDistance::Normal.special_frames();
        assert!(
            g.stop_surf.as_ref().unwrap().left >= total - 2,
            "the press' own frames ran, no more: {}",
            g.stop_surf.as_ref().unwrap().left
        );
        // The arc: the high table at half speed, up 4 then 12 then down.
        // The arc's own samples: every frame the hop is in the air.
        let mut zs = Vec::new();
        let mut frames = 0;
        while g.stop_surf.is_some() {
            idle_frames(&mut g, 1);
            frames += 1;
            zs.push(g.player_jump_z);
            assert!(frames < 64, "the hop is 32 frames");
        }
        assert!((total..=total + 1).contains(&frames), "the hop's own clock: {frames}");
        assert_eq!(zs[0], -4, "`sJumpY_High`'s first step");
        assert!(
            zs.iter().take(16).all(|z| *z <= -4),
            "the high arc's rise reads the table at half speed: {zs:?}"
        );
        assert!(zs.iter().any(|z| *z == -12), "the high arc's apex is -12");
        assert_eq!(*zs.last().unwrap(), 0, "the last frame is back on the ground");
        assert_eq!(g.actor.tile(), (7, 16), "landed on the shore");
        assert!(!g.player_riding, "the walking sheet is back");
        assert!(g.surf_blob.is_none(), "`DestroySprite(fieldEffectSpriteId)`");
        assert_ne!(
            g.sfx.current_bgm(),
            Some(firered_data::sfx::MUS_SURF),
            "`Overworld_ChangeMusicToDefault`"
        );
    }

    fn finish_rope_for_test(g:&mut FireRedGame) {
        for _ in 0..12 {if !g.rope_item_pending {break;} press(g,GbButton::A);}
        assert!(!g.rope_item_pending);
        for _ in 0..600 {if g.rope_task.is_none() {break;} pump_frames(g,1);}
        assert!(g.rope_task.is_none(),"escape task must return field controls");
    }

    #[test]
    fn rope_task_uses_sixty_spin_frames_then_eleven_y2_ascent_callbacks() {
        for facing in [Direction::Down,Direction::Up,Direction::Left,Direction::Right] {
            let mut g=game_on("MtMoon_1F",5,5);g.actor.set_facing(facing);
            g.set_escape_warp("Route4",-1,19,6);
            let steps=g.total_steps;let camera=g.camera.position;
            let slot=g.object_slot_for(ObjectSlotOwner::Player).unwrap();
            let coords=g.object_coordinates[slot];
            g.start_rope_task();assert_eq!(g.rope_task.as_ref().unwrap().data,[0;16]);
            g.update(&InputState::new());
            assert_eq!(g.rope_task.as_ref().unwrap().data[13],64);
            assert_eq!(g.rope_task.as_ref().unwrap().data[15],0);
            for frame in 1..=71 {
                g.update(&InputState::new());
                assert_eq!(g.map.name(),"MtMoon_1F");assert_eq!(g.actor.tile(),(5,5));
                assert_eq!(g.object_coordinates[slot].current,coords.current);
                assert_eq!(g.total_steps,steps);assert_eq!(g.camera.position,camera);
                assert_eq!(g.player_sprite_y_offset,0,"rope changes y2, not base Sprite y");
                assert!(g.script_lock);
                assert_eq!(g.player_jump_z,if frame<=60 {0}else{-(frame-60)*8});
                if frame>=62 {
                    assert_eq!(g.object_priority(ObjectSlotOwner::Player),1);
                    assert!(g.player_elevation.as_ref().unwrap().fixed_priority);
                    assert_eq!(g.rope_sprite_state,Some((1,0,0)));
                }
            }
            assert_eq!(g.rope_task.as_ref().unwrap().stage,RopeStage::WaitForWarp);
            assert_eq!(g.rope_task.as_ref().unwrap().data[6],-88);
        }
    }

    #[test]
    fn rope_task_waits_for_music_weather_and_final_held_face() {
        let mut g=game_on("MtMoon_1F",5,5);g.set_escape_warp("Route4",-1,19,6);
        g.start_rope_task();
        for _ in 0..150 {g.update(&InputState::new());if g.rope_task.as_ref().unwrap().stage==RopeStage::WaitForWarp {break;}}
        g.sfx.bgm(firered_data::sfx::MUS_ROUTE1);g.sfx.fade_out_map_music(0);
        pump_frames(&mut g,80);
        assert_eq!(g.map.name(),"MtMoon_1F");assert!(g.screen_fade.is_none());assert!(!g.sfx.map_music_stopped());
        let raw=g.escape_warp_data;g.sfx.bgm(firered_data::sfx::MUS_DUMMY);
        g.update(&InputState::new());assert_eq!(g.map.name(),"Route4");assert_eq!(g.warp_destination.0,raw.0);
        let slot=g.object_slot_for(ObjectSlotOwner::Player).unwrap();assert!(g.object_invisible[slot]);
        let mut palette_ended_hidden=false;
        for _ in 0..100 {
            if g.screen_fade.is_none() {palette_ended_hidden=true;assert!(g.object_invisible[slot]);}
            if g.rope_task.as_ref().unwrap().stage==RopeStage::Arrival {break;}
            g.update(&InputState::new());
        }
        assert!(palette_ended_hidden && g.object_invisible[slot],"arrival init waits for weather and leaves the player hidden until next task callback");
        g.update(&InputState::new());assert_eq!(g.player_jump_z,-84);assert!(!g.object_invisible[slot]);
        pump_frames(&mut g,17);assert_eq!(g.player_jump_z,-16);
        assert!(g.player_elevation.as_ref().unwrap().fixed_priority,"restore Sprite fields without clearing the native owner bit");
        pump_frames(&mut g,4);assert_eq!(g.player_jump_z,0);assert!(g.rope_task.is_some());assert!(g.script_lock);
        finish_rope_for_test(&mut g);
        assert_eq!(g.actor.facing(),Direction::Down);assert!(!g.script_lock && !g.camera_locked);
        assert!(!g.player_elevation.as_ref().unwrap().fixed_priority);
        assert_eq!(g.held_state(ObjectSlotOwner::Player),Some(HeldMovement::Finished));
        assert!(g.object_slots.into_iter().flatten().all(|owner|!g.object_frozen(owner)));
        press(&mut g,GbButton::Down);pump_frames(&mut g,20);assert_ne!(g.actor.tile(),(19,6));
    }

    #[test]
    fn rope_item_prints_player_text_before_starting_task() {
        let mut g=game_on("MtMoon_1F",5,5);g.set_escape_warp("Route4",-1,19,6);
        g.player_name="RED".into();g.bag.add("ESCAPE_ROPE",1);
        let index=g.bag.slots.iter().position(|(n,_)|n=="ESCAPE_ROPE").unwrap();
        assert_eq!(g.use_bag_item_on(index,0),"");
        assert_eq!(g.bag.count("ESCAPE_ROPE"),0);assert!(g.menu.is_none());
        assert!(g.rope_item_pending && g.rope_task.is_none());
        assert!(g.dialogue.as_ref().unwrap().box_landed(),"item message copies the field window without waiting for a script msgbox task");
        assert_eq!(g.dialogue.as_ref().unwrap().pages[0].lines,["RED used the","ESCAPE ROPE."]);
        pump_frames(&mut g,100);assert_eq!(g.map.name(),"MtMoon_1F");assert!(g.rope_task.is_none());
        finish_rope_for_test(&mut g);assert_eq!(g.map.name(),"Route4");
    }

    #[test]
    fn rope_item_preserves_current_bike_until_the_new_avatar_is_loaded() {
        let mut g=game_on("MtMoon_1F",5,5);g.set_escape_warp("Route4",-1,19,6);
        g.bike_riding=true;g.reset_player_animation();g.bag.add("ESCAPE_ROPE",1);
        let slot=g.bag.slots.iter().position(|(n,_)|n=="ESCAPE_ROPE").unwrap();
        g.use_bag_item_on(slot,0);assert!(g.bike_riding);
        for _ in 0..12 {if !g.rope_item_pending {break;} press(&mut g,GbButton::A);}
        for _ in 0..100 {
            if g.rope_task.as_ref().unwrap().stage==RopeStage::WaitForWarp {break;}
            assert!(g.bike_riding);g.update(&InputState::new());
        }
        assert!(g.bike_riding);finish_rope_for_test(&mut g);assert!(!g.bike_riding);
    }

    #[test]
    fn native_escape_warp_overrides_legacy_tuple_and_keeps_all_bytes_on_continue() {
        use firered_data::escape_warp::EscapeWarp;
        let mut g=game_on("MtMoon_1F",5,5);
        g.escape_warp=Some(("PalletTown".into(),10,10));
        let mut raw=EscapeWarp::default();raw.0[3]=173;
        raw.set_map("PalletTown_PlayersHouse_1F",1,31,7);
        g.escape_warp_data=raw;
        assert_eq!(g.escape_destination(),Some(("PalletTown_PlayersHouse_1F".into(),4,8)),"valid warp event wins over raw coords and legacy tuple");
        g.bag.add("ESCAPE_ROPE",1);
        let index=g.bag.slots.iter().position(|(n,_)|n=="ESCAPE_ROPE").unwrap();
        assert_eq!(g.use_bag_item_on(index,0),"");
        assert_eq!(g.map.name(),"MtMoon_1F");finish_rope_for_test(&mut g);
        assert_eq!((g.map.name(),g.actor.tile(),g.location_warp_id),("PalletTown_PlayersHouse_1F",(4,8),1));
        assert_eq!(g.warp_destination.0,raw.0,"whole original destination copy, including padding");
        assert_eq!(g.escape_warp_data,raw);
        let mut saved=SaveState::from_json(&g.to_save().to_json()).unwrap();
        let mut continued=game_on("Route1",12,6);continued.load_save(&saved);
        assert_eq!(continued.escape_warp_data,raw);
        assert_eq!(continued.escape_destination(),Some(("PalletTown_PlayersHouse_1F".into(),4,8)));
        saved.escape_warp_data=None;
        saved.escape_warp=Some(("Route4".into(),200,7));
        continued.load_save(&saved);
        assert_eq!(continued.escape_warp_data.coords(),(200,7),"legacy data migrates once without replaying an unknown setter");
        let mut saved=continued.to_save();saved.escape_warp=Some(("PalletTown".into(),1,1));
        continued.load_save(&saved);
        assert_eq!(continued.escape_warp_data.coords(),(200,7));
        assert_eq!(continued.escape_warp_data.map(),Some("Route4"));
    }

    #[test]
    fn native_escape_warp_script_formats_and_cold_default() {
        let mut g=game_on("MtMoon_1F",5,5);
        assert_eq!(g.escape_warp_data.0,[0;8]);
        assert!(g.escape_warp.is_none());
        assert_eq!(g.field_move_from_party("DIG",0),None,"native admission depends on header, not presence of a legacy tuple");
        g.pending_choice=None;g.dialogue=None;
        for (args,id,coords) in [
            (vec!["MAP_ROUTE4"],-1,(-1,-1)),
            (vec!["MAP_ROUTE4","0"],0,(-1,-1)),
            (vec!["MAP_ROUTE4","200","32767"],-1,(-56,-1)),
            (vec!["MAP_ROUTE4","1","128","255"],1,(-128,-1)),
            (vec!["MAP_ROUTE4","WARP_ID_NONE","128","255"],-1,(-128,-1))] {
            g.escape_warp_data.0[3]=173;
            g.run_stmt_stub("setescapewarp",args);
            assert_eq!(g.escape_warp_data.warp_id(),id);
            assert_eq!(g.escape_warp_data.coords(),coords);
            assert_eq!(g.escape_warp_data.map(),Some("Route4"));
            assert_eq!(g.escape_warp_data.0[3],173);
        }
    }

    #[test]
    fn escape_header_rejects_dig_and_rope_with_a_stale_valid_destination() {
        for map in ["PalletTown_PlayersHouse_1F", "Route1", "CeruleanCity_PokemonCenter_1F"] {
            let mut g = game_on(map, 4, 6);
            g.set_escape_warp("Route3",-1,4,6);
            g.party[0].moves.push(("DIG".into(),10));
            let saved = g.escape_warp.clone();
            let tile = g.actor.tile();
            open_mon_menu(&mut g);
            assert_eq!(pick_mon_row(&mut g,"DIG").as_deref(),Some("Can't use that here."),"{map}");
            assert!(g.show_mon.is_none());
            g.bag.add("ESCAPE_ROPE",1);
            let index = g.bag.slots.iter().position(|(name,_)|name=="ESCAPE_ROPE").unwrap();
            assert_eq!(g.use_bag_item_on(index,0),"Can't use that here!","{map}");
            assert_eq!(g.bag.count("ESCAPE_ROPE"),1);
            assert_eq!(g.map.name(),map);
            assert_eq!(g.actor.tile(),tile);
            assert_eq!(g.escape_warp,saved);
        }
    }

    /// ESCAPE ROPE / DIG: an outdoor->indoor warp records the escape warp
    /// (UpdateEscapeWarp); the rope warps back there and is consumed.
    #[test]
    fn escape_rope_returns_to_the_entrance() {
        // MountMoon_Square? Use a known indoor: MtMoon_1F entered from
        // Route4 — walk the door warp to record the escape warp.
        let mut g = game_on("Route4", 19, 6);
        step(&mut g, GbButton::Up, STEP); // door warp (19,5) into MtMoon_1F
        assert!(g.map.name().starts_with("MtMoon"), "{}", g.map.name());
        assert!(g.escape_warp.is_some(), "outdoor->indoor records the escape warp");
        assert_eq!(g.escape_warp_data.coords(),(19,6),"north-facing entry adds the native southward return delta");
        // Let the door transition finish, then keep the destination's normal
        // music playing. Native BGMusicStopped checks transition state, not
        // whether the BGM loop itself is silent.
        pump_frames(&mut g,180);
        g.sfx.bgm(firered_data::sfx::id_of(GameMap::music(g.map.name())).expect("MtMoon map music"));
        assert_eq!(g.warp_destination.map(),Some("MtMoon_1F"));
        assert!(g.sfx.map_music_stopped());
        // Use the rope: back on Route4 at the recorded tile.
        g.bag.add("ESCAPE_ROPE", 1);
        let idx = g.bag.slots.iter().position(|(n, _)| n == "ESCAPE_ROPE").unwrap();
        let msg = g.use_bag_item_on(idx, 0);
        let _ = msg;
        assert_eq!(g.map.name(),"MtMoon_1F");finish_rope_for_test(&mut g);
        assert_eq!(g.map.name(), "Route4", "rope task warped to the outdoor tile");
        assert!(g.bag.count("ESCAPE_ROPE") == 0, "rope consumed");
        // On the map again, re-entering updates the escape warp to the new
        // position — and outdoors an escape warp is already set, but using
        // the rope inside only.
        let mut g2 = game_on("PalletTown_PlayersHouse_1F", 4, 6);
        g2.set_escape_warp("PalletTown",-1,8,9);
        g2.bag.add("ESCAPE_ROPE", 1);
        let idx = g2.bag.slots.iter().position(|(n, _)| n == "ESCAPE_ROPE").unwrap();
        let msg2 = g2.use_bag_item_on(idx, 0);
        assert_eq!(g2.map.name(), "PalletTown_PlayersHouse_1F", "header disallows escape despite a stored destination");
        assert_eq!(msg2, "Can't use that here!");
        assert_eq!(g2.bag.count("ESCAPE_ROPE"),1);
    }

    /// The darkness mask: dark draws are black far from the player and
    /// identical to a lit draw inside the radius-24 circle (flash level 4
    /// of sFlashLevelToRadius).
    #[test]
    fn cave_darkness_draws_mask() {
        use dotzuki_engine::render_config::RenderConfig;
        let fb = || FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::rgb(0, 0, 0));
        let mut g = game_on("RockTunnel_1F", 12, 33);
        let mut dark = fb();
        g.draw(&mut dark);
        // Light it and redraw.
        g.party[0].moves.push(("FLASH".to_string(), 20));
        g.set_flag("FLAG_BADGE01_GET");
        assert_eq!(g.field_move_from_party("FLASH", 0), None);
        field029_wait_until(&mut g, "Flash finishes the scanline transition", |g|
            g.flash_active && g.flash_screen.level == 0 && !g.field_controls_locked());
        let mut lit = fb();
        g.draw(&mut lit);
        assert_ne!(dark.data, lit.data, "dark mask changes the frame");
        // Screen corner: pitch black in the dark frame (far outside the
        // light circle), and the player-centered circle stays untouched.
        let corner = |fb: &FrameBuffer| fb.data[..3].to_vec();
        assert_eq!(corner(&dark), vec![0u8, 0, 0], "corner is black");
        assert_ne!(corner(&lit), vec![0u8, 0, 0], "corner is lit without the mask");
    }

    /// SOFTBOILED（场地用）的端口老实现随 M812 删掉了：它按"队伍首位"当用者、
    /// 回一半上限且不付费，和原作的 `Task_TryUseSoftboiledOnPartyMon` 对不上。
    /// 现在这条规则只在队伍页那条路上（`softboiled_spends_the_users_hp_on_a_member`）。

    /// All tiers share the same 128-step chance. Real frames also spend one
    /// VBlank draw each, so measure the additional walking draw separately.
    #[test]
    fn friendship_grows_with_steps() {
        let mut g=game_on("PalletTown_PlayersHouse_2F",5,6); // original room has no NPCs
        g.party[0].met_location=Some(255);g.party[0].pokeball=4;
        for (i,friendship) in [50,150,200].into_iter().enumerate() {
            g.party[0].friendship=friendship;g.vars.set("VAR_HAPPINESS_STEP_COUNTER",127);
            g.rng=EncounterRng::from_native_state(0);
            let mut input=InputState::new();input.press(GbButton::Right);let mut callbacks=0;
            for _ in 0..40 {
                callbacks+=1;g.update(&input);input.begin_frame();
                if !g.actor.is_moving()&&g.actor.tile()==(6+i as i32,6) {break;}
            }
            assert_eq!(g.actor.tile(),(6+i as i32,6));
            assert_eq!(g.vars.get("VAR_HAPPINESS_STEP_COUNTER"),0);
            assert!([friendship,friendship+1].contains(&g.party[0].friendship),"50% chance in every tier");
            assert_eq!(g.rng.calls(),callbacks+1,"one VBlank per callback plus one walking draw");
        }
        g.party[0].friendship=150;g.rng=EncounterRng::from_native_state(3);
        g.adjust_friendship(0,FriendshipEvent::Walking);
        assert_eq!(g.party[0].friendship,150,"odd retail draw rejects the increase");
        assert_eq!(g.rng.calls(),1,"a failed chance still spends its draw");
    }

    /// FAME CHECKER: the Pewter gym sign grants BROCK page 0
    /// (famechecker FAMECHECKER_BROCK, 0 in the decomp scripts); the
    /// FAME_CHECKER item opens the screen showing met people.
    #[test]
    fn fame_checker_records_and_opens() {
        let mut g = game_on("PewterCity", 11, 17); // face the gym sign (11,16)
        press(&mut g, GbButton::Up);
        press(&mut g, GbButton::A);
        // Fully dismiss the sign dialogue (multi-line/`\l` text paginates:
        // each scroll waits for a press and then animates a line).
        close_dialogue(&mut g);
        field082_finish(&mut g, "gym sign must release before opening FAME CHECKER");
        assert!(
            g.story_flags.iter().any(|f| f == "fame_BROCK_0"),
            "gym sign records BROCK page 0"
        );
        // The screen shows the met person; the unmet ones are hidden.
        g.bag.add("FAME_CHECKER", 1);
        press(&mut g, GbButton::Start); // open the start menu (the item
        pump_menu(&mut g);              // routes the state into it)
        let idx = g
            .bag
            .slots
            .iter()
            .position(|(n, _)| n == "FAME_CHECKER")
            .unwrap();
        let msg = g.use_bag_item_on(idx, 0);
        let _ = msg;
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::Fame
        ), "FAME_CHECKER use opens the screen");
        assert_eq!(g.bag.count("FAME_CHECKER"), 1, "never consumed");
        // Input is admitted after the native loader/fade, and closing owns
        // its fade before calling the saved menu callback.
        for _ in 0..120 {
            if g.native_fame_checker.as_ref().is_some_and(|s|s.debug()["task"]=="Top") {break;}
            idle_frames(&mut g,1);
        }
        assert_eq!(g.native_fame_checker.as_ref().unwrap().debug()["task"],"Top");
        press(&mut g, GbButton::B);
        for _ in 0..120 {if g.native_fame_checker.is_none(){break;}idle_frames(&mut g,1);}
        assert!(g.native_fame_checker.is_none());
        assert!(matches!(
            g.menu.as_ref().unwrap().state,
            crate::battle::MenuState::Root
        ));
    }

    /// Enemy item use (battle_ai_switch_items.c ShouldUseItem): a trainer
    /// drinks its HYPER_POTION below a quarter HP, spending the turn, and a
    /// FULL_HEAL on a status — the full rule set lives in `battle::tests`.
    #[test]
    fn trainer_ai_uses_items() {
        let d = Pokedex::load();
        let c = firered_data::TypeChart::load();
        let party = vec![Mon::new(&d, "CHARMANDER", 30, &["SCRATCH"])];
        let mut b = crate::battle::Battle::new_trainer(
            &d,
            party,
            vec![Mon::new(&d, "RATTATA", 28, &["TACKLE"])],
            "TESTER".into(),
            5,
        );
        b.trainer_items = crate::battle::TrainerItems::from_names(&["HYPER_POTION", "FULL_HEAL"]);
        // Below 1/4 HP: the potion fires and heals 200 (the ROM's param).
        b.enemy.max_hp = 400;
        b.enemy.hp = 30;
        let steps = b.plan_turn(&d, &c, "SCRATCH");
        assert!(
            // The ROM's display spelling ("HYPER POTION"), not the constant.
            steps.iter().any(|s| matches!(s, crate::battle::Step::ShowTextPage(_, t) if t.contains("HYPER POTION"))),
            "potion message expected"
        );
        assert_eq!(b.trainer_items.len(), 1, "potion consumed");
        assert!(b.enemy.hp > 200, "healed well past the 1/4 trigger ({})", b.enemy.hp);
        // FULL_HEAL: statused mon gets cured. (It sits in slot 1, which the
        // budget rule only lets the AI reach while the party is small: this
        // battle has one enemy mon, so `validMons(1) > (2-1)+1` is false.)
        b.enemy.hp = 100;
        b.debug_set_enemy_status(firered_data::StatusCondition::Poison);
        b.enemy.status = Some(firered_data::StatusCondition::Poison);
        let steps = b.plan_turn(&d, &c, "SCRATCH");
        assert!(
            steps.iter().any(|s| matches!(s, crate::battle::Step::ShowTextPage(_, t) if t.contains("cured poison"))),
            "full heal message expected"
        );
        assert!(matches!(b.enemy_status, firered_data::StatusCondition::None));
        assert!(b.trainer_items.is_empty());
    }


    /// The switch AI (battle_ai_switch_items.c:302-356): once the player has
    /// shown a move the bench mon shrugs off, the countered foe swaps its
    /// active mon out for the super-effective counter.
    #[test]
    fn ai_switches_on_bad_matchup() {
        let d = Pokedex::load();
        let c = firered_data::TypeChart::load();
        let mut switched = None;
        for seed in 0..40u32 {
            let party = vec![Mon::new(&d, "CHARMANDER", 30, &["EMBER"])];
            let mut b = crate::battle::Battle::new_trainer(
                &d,
                party,
                vec![
                    // NORMAL hits are 1× here; the bench holds the counter.
                    Mon::new(&d, "ODDISH", 28, &["TACKLE"]),
                    Mon::new(&d, "SQUIRTLE", 28, &["WATER_GUN"]),
                ],
                "TESTER".into(),
                seed,
            );
            b.ai_flags = 0b111;
            // The player's EMBER is 0.5× against the water counter.
            b.debug_set_player_last_move("EMBER");
            let steps = b.plan_turn(&d, &c, "EMBER");
            if steps.iter().any(|s| {
                matches!(s, crate::battle::Step::ShowText(t) if t.contains("switch out"))
            }) {
                switched = Some(b);
                break;
            }
        }
        let b = switched.expect("the countered foe swaps in");
        assert_eq!(b.enemy.species, "SQUIRTLE", "the SE counter came in");
        assert_eq!(b.enemy_queue[0].species, "ODDISH", "ODDISH returned to the bench");
    }


    /// Teachy TV: the old man's lesson hands it over once the catching battle
    /// is over (`giveitem ITEM_TEACHY_TV` inside the lesson's own run,
    /// ViridianCity/scripts.inc:232-236); the key item teaches battle basics.
    #[test]
    fn teachy_tv_granted_after_tutorial() {
        let mut g = game_on("ViridianCity", 20, 7); // the tutorial lane tile
        g.vars.set("VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN", 1);
        g.enter_map("ViridianCity", 20, 7); // original standing-by-road object setup
        step(&mut g, GbButton::Down, STEP); // the scene fires on the lane
        field029_drive_until(&mut g, "tutorial lane introduction", |g|g.battle.is_some());
        assert!(g.battle.is_some(), "the lesson's WEEDLE battle");
        run_battle_to_completion(&mut g);
        let _ = drive_scene_pressing(&mut g, 4000);
        assert!(g.script_run.is_none() && !g.script_lock,
            "tutorial must release the field: {}", field082_diagnostic(&g));
        assert_eq!(g.vars.get("VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN"), 2);
        assert!(g.story_flags.iter().any(|f| f == "old_man_tutorial_done"));
        assert!(g.bag.count("TEACHY_TV") == 1, "teachy tv granted once");
        // Talking again: no duplicate.
        field082_tap(&mut g, GbButton::A);
        let repeat = field082_read_text(&mut g, "tutorial man after completion");
        assert!(repeat.contains("weakening") && repeat.contains("catch"), "{repeat}");
        let _ = drive_scene_pressing(&mut g, 2400);
        assert!(g.script_run.is_none() && !g.script_lock);
        assert!(g.bag.count("TEACHY_TV") == 1, "no second copy");
    }

    /// A mail's own words, seeded the way the EASY CHAT writer would.
    fn mail_words(list: &[&str]) -> firered_data::pokedex::MonMail {
        firered_data::pokedex::MonMail::new(list.iter().map(|w| w.to_string()).collect())
    }

    /// A 240x160 frame for the drawing assertions below.
    fn fb240() -> FrameBuffer {
        FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::rgb(0, 0, 0),
        )
    }

    /// One pixel of a test frame.
    fn px(fb: &FrameBuffer, x: i32, y: i32) -> [u8; 3] {
        let i = (y as usize * SCREEN_W as usize + x as usize) * 4;
        [fb.data[i], fb.data[i + 1], fb.data[i + 2]]
    }

    /// One frame of the MAIL view's own flow (`ShowMailCB_*`): the fade steps
    /// itself, and A or B takes the screen once it is up.
    fn mail_frames(g: &mut FireRedGame, frames: u32) {
        let mut input = InputState::new();
        input.begin_frame();
        for _ in 0..frames {
            g.update(&input);
        }
    }
