// Real callback/input integration around the controlled original-C cleanup trace.
fn fame_exit_fixture(bag: bool, people: usize, pick: bool) -> FireRedGame {
    let mut g = fame_field_fixture();
    g.help.enabled = 1;
    g.help.save_status = 1;
    g.set_flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO");
    for person in 1..people {
        g.fame_checker_bank.update_pick(person, 2);
    }
    if bag {
        field_bag_root(&mut g);
        field_bag_select(&mut g, "FAME_CHECKER");
        field_bag_choice(&mut g, "USE");
    } else {
        fame_field_key(&mut g, &[GbButton::Select]);
    }
    fame_wait(&mut g, "Top");
    if pick {
        fame_field_key(&mut g, &[GbButton::Start]);
        fame_wait(&mut g, "Top");
        for _ in 0..people {
            fame_field_key(&mut g, &[GbButton::Down]);
            fame_wait(&mut g, "Top");
        }
        assert_eq!(fame_help_state(&g)["person"], 255);
        assert_eq!(fame_help_state(&g)["pick"], true);
        fame_field_key(&mut g, &[GbButton::A]);
    } else {
        fame_field_key(&mut g, &[GbButton::B]);
    }
    fame_wait(&mut g, "ReturnCallback");
    g
}

#[test]
fn fame_exit_saved_callbacks_keep_original_final_video_and_bag_loader_order() {
    let rows: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../assets/fame_checker_native/original/exit-cases.json"
    ))
    .unwrap();
    for scenario in rows.as_array().unwrap().chunks_exact(6) {
        let bag = scenario[0]["bag"] == 1;
        let mut g = fame_exit_fixture(
            bag,
            scenario[0]["people"].as_u64().unwrap() as usize,
            scenario[0]["pick"] == 1,
        );
        let tile = g.actor.tile();
        let inventory = g.bag.slots.clone();
        let position = g.bag_menu_memory.main;
        let observed = g
            .native_fame_checker
            .as_ref()
            .unwrap()
            .exit_snapshot()
            .unwrap();
        for key in [
            "map_sizes",
            "window_sizes",
            "built",
            "pending",
            "displayed",
            "vblank",
        ] {
            assert_eq!(
                observed[key], scenario[1][key],
                "scenario {}: {key}",
                scenario[0]["scenario"]
            );
        }
        // Interrupt and main callback are separate boundaries. The final
        // Fame interrupt consumes queued bytes even after its Scene is gone.
        g.native_fame_checker_vblank();
        let observed = g
            .native_fame_checker
            .as_ref()
            .unwrap()
            .exit_snapshot()
            .unwrap();
        for key in [
            "pending",
            "built",
            "displayed",
            "window_vram_hashes",
            "vblank",
        ] {
            assert_eq!(observed[key], scenario[2][key], "final interrupt: {key}");
        }
        // No synthesized VBlank inside the main callback.
        g.update_game_callback(&InputState::new());
        assert_eq!(
            g.native_fame_checker_owns_video(),
            scenario[3]["vblank"] == 1
        );
        if bag {
            assert_eq!(fame_field_task(&g), "ReturnBagLoader");
            assert_eq!(field_bag_state(&g)["callback"], "InitBag");
            assert_eq!(field_bag_state(&g)["main_state"], 0);
        } else {
            assert_eq!(fame_field_task(&g), "FieldReturn");
            assert_eq!(fame_help_state(&g)["state"], 0);
        }
        g.advance_vblank_rng();
        assert_eq!(
            g.native_fame_checker_owns_video(),
            scenario[4]["vblank"] == 1
        );
        g.update_game_callback(&InputState::new());
        assert!(!g.native_fame_checker_owns_video());
        if bag {
            field_bag_ready(&mut g);
        } else {
            fame_wait(&mut g, "");
        }
        assert_eq!(g.actor.tile(), tile);
        assert_eq!(g.bag.slots, inventory);
        assert_eq!(g.bag_menu_memory.main, position);
    }
}

#[test]
fn fame_exit_help_can_suspend_each_saved_parent_before_video_replacement() {
    for (bag, next) in [(false, false), (true, false), (true, true)] {
        let mut g = fame_exit_fixture(bag, 8, true);
        if next {
            g.update(&InputState::new());
        }
        let task = fame_field_task(&g);
        let position = g.bag_menu_memory.main;
        let context = g.help.context;
        init_keys();
        let mut pad = InputState::new();
        fame_help_step(&mut g, &mut pad, 0x200);
        assert_eq!(g.help.video_state, 1);
        for _ in 0..5 {
            fame_help_step(&mut g, &mut pad, 0);
        }
        assert_eq!(g.help.video_state, 5);
        assert_eq!(fame_field_task(&g), task);
        let video = fame_help_state(&g)["video"].clone();
        assert_eq!(video["window_buffers"], 0);
        assert_eq!(video["map_buffers"], 0);
        assert_eq!(video["displayed_sprites"], 0);
        assert_eq!(video["help_bg0"], true);
        let picture = fame_help_picture(&mut g, false);
        assert!(picture == fame_help_picture(&mut g, true));
        // B leaves the root Help menu; original callback restoration runs the
        // saved Bag/field callback in that same granted main callback.
        fame_help_step(&mut g, &mut pad, 2);
        for _ in 0..10 {
            if g.help.video_state == 0 {
                break;
            }
            fame_help_step(&mut g, &mut pad, 0);
        }
        assert_eq!(g.help.video_state, 0);
        assert_eq!(g.help.context, context);
        assert_ne!(fame_field_task(&g), task);
        if bag {
            field_bag_ready(&mut g);
        } else {
            fame_wait(&mut g, "");
        }
        assert_eq!(g.bag_menu_memory.main, position);
    }
}
