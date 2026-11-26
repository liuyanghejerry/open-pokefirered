//! Actual outer-update HELP integration. Register as a help_game.rs child.
//! Scene/save facts are explicit private fixtures; input history is always real.
use super::*;
use crate::input_keys::SourceKeys;

fn isolated(f: impl FnOnce() + Send + 'static) {
    std::thread::spawn(f)
        .join()
        .expect("isolated HELP runtime thread");
}
fn center() -> FireRedGame {
    let mut game = FireRedGame::new("ViridianCity_PokemonCenter_1F").expect("real Center");
    game.import_help_save_globals(None); // No read from the user's cwd save slot.
    game.teleport(7, 8);
    init_keys();
    game
}
struct Pad {
    input: InputState,
    model: SourceKeys,
}
impl Pad {
    fn new() -> Self {
        Self {
            input: InputState::new(),
            model: input_keys_snapshot(),
        }
    }
    fn next(&mut self, raw: u16, mode: u8) {
        self.input.begin_frame();
        self.input.set_from_bitmask(raw);
        self.model.read_raw(raw, mode);
    }
    fn game(&mut self, game: &mut FireRedGame, raw: u16) {
        self.next(raw, game.button_mode);
        game.update(&self.input);
        assert_eq!(
            input_keys_snapshot(),
            self.model,
            "exactly one ReadKeys for actual Game.update raw={raw:#x}"
        );
    }
    fn tap(&mut self, game: &mut FireRedGame, raw: u16) {
        self.game(game, raw);
        self.game(game, 0);
    }
}
fn active_main(game: &mut FireRedGame, pad: &mut Pad) {
    pad.game(game, 0x200);
    assert_eq!(game.help.video_state, 1);
    for state in 2..=5 {
        pad.game(game, 0);
        assert_eq!(game.help.video_state, state);
    }
    if game.help.menu_state == 9 {
        pad.tap(game, 1);
    }
    assert_eq!((game.help.video_state, game.help.menu_state), (5, 0));
}
fn close_main(game: &mut FireRedGame, pad: &mut Pad) {
    pad.game(game, 2);
    assert_eq!(game.help.video_state, 6);
    for state in [7, 8, 0] {
        pad.game(game, 0);
        assert_eq!(game.help.video_state, state);
    }
}
fn world_callback_fields(game: &FireRedGame) -> serde_json::Value {
    let state = game.debug_server_state();
    serde_json::json!({
        "map":state["map"],"x":state["x"],"y":state["y"],
        "px":state["px"],"py":state["py"],"dir":state["dir"],
        "moving":state["moving"],"script":state["script"],
        "locked":state["locked"],"locked_all":state["locked_all"],
        "steps":state["steps"],"party":state["party"],"bag":state["bag"],
        "player_animation":state["player_animation"],"camera_objects":state["camera_objects"],
        "banner":state["banner"],"dlg":state["dlg"],"menu":state["menu"],
    })
}

#[test]
fn actual_game_help_suspends_world_callbacks_but_keys_vblank_rng_and_playtime_continue() {
    isolated(|| {
        let mut game = center();
        let mut pad = Pad::new();
        pad.game(&mut game, 0);
        assert_eq!(game.help.context, 16);
        let frozen = world_callback_fields(&game);
        let play = game.play_frames;
        let calls = game.rng.calls();
        let mut expected_rng = game.rng.clone();
        // Opening plus45 held callbacks traverses the real 40/5 repeat
        // boundary while the welcome screen ignores shoulders.
        for tick in 0..46 {
            expected_rng.next(65536);
            pad.game(&mut game, 0x200);
            assert_eq!(world_callback_fields(&game), frozen);
            assert_eq!(game.rng.state(), expected_rng.state());
            assert_eq!(game.rng.calls(), calls + tick + 1);
            assert_eq!(game.play_frames, play + tick + 1);
            assert!(game.sfx.tasks_suspended());
            assert_eq!(game.sfx.bgm_volume(), 128);
        }
        assert_eq!(game.help.menu_state, 9);
        assert!(game.has_flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO"));
        pad.game(&mut game, 0);
        pad.tap(&mut game, 1);
        assert_eq!(game.help.menu_state, 0);
        close_main(&mut game, &mut pad);
        assert!(!game.sfx.tasks_suspended());
        assert_eq!(game.sfx.bgm_volume(), 256);
        let resumed = game.play_frames;
        pad.game(&mut game, 0);
        assert_eq!(
            game.play_frames,
            resumed + 1,
            "normal callback resumes in the state8→0 callback and the next callback"
        );
    });
}

#[test]
fn actual_game_welcome_main_submenu_qa_return_and_l_r_b_close_ownership() {
    isolated(|| {
        let mut game = center();
        let mut pad = Pad::new();
        active_main(&mut game, &mut pad);
        assert_eq!(
            game.help.items[0].index, 3,
            "Center's first original main topic is About"
        );
        pad.tap(&mut game, 1);
        assert_eq!((game.help.menu_state, game.help.level), (3, 1));
        for _ in 0..2 {
            pad.game(&mut game, 0);
        }
        assert_eq!(game.help.input_delay, 0);
        pad.tap(&mut game, 1);
        assert_eq!((game.help.menu_state, game.help.level), (6, 2));
        pad.tap(&mut game, 2);
        assert_eq!((game.help.menu_state, game.help.level), (3, 1));
        for _ in 0..2 {
            pad.game(&mut game, 0);
        }
        pad.tap(&mut game, 2);
        assert_eq!((game.help.menu_state, game.help.level), (0, 0));
        close_main(&mut game, &mut pad);
        assert_eq!(game.help.context, 16);
        for key in [0x200, 0x100] {
            active_main(&mut game, &mut pad);
            assert_eq!(
                game.help.menu_state, 0,
                "session seen flag suppresses welcome"
            );
            pad.game(&mut game, key);
            assert_eq!(
                game.help.video_state, 6,
                "fresh physical shoulder closes the actual main HELP"
            );
            for _ in 0..3 {
                pad.game(&mut game, 0);
            }
            assert_eq!(game.help.video_state, 0);
        }
    });
}

#[test]
fn actual_game_option_modes_gate_global_help_and_la_keeps_both_physical_new_edges() {
    isolated(|| {
        for mode in [0, 1, 2] {
            let mut game = center();
            let mut save = game.to_save();
            save.button_mode = mode;
            game.load_save(&save); // Explicit loaded option fixture, no new source fallback.
            let mut pad = Pad::new();
            pad.game(&mut game, 0);
            pad.game(&mut game, 0x200);
            assert_eq!(game.help.video_state != 0, mode == 0);
            assert_eq!(input_keys_snapshot().held_raw, 0x200);
            assert_eq!(
                input_keys_snapshot().held,
                if mode == 2 { 0x201 } else { 0x200 }
            );
            if mode == 2 {
                pad.game(&mut game, 0x201);
                assert_eq!(input_keys_snapshot().new_raw, 1);
                assert_eq!(
                    input_keys_snapshot().new_keys,
                    1,
                    "physical A freshly pressed while L already mapped held A"
                );
                pad.game(&mut game, 0);
                pad.game(&mut game, 1);
                pad.game(&mut game, 0x201);
                assert_eq!(input_keys_snapshot().new_raw, 0x200);
                assert_eq!(
                    input_keys_snapshot().new_keys,
                    0x201,
                    "physical L freshly pressed while physical A stays held"
                );
            }
        }
    });
}

#[test]
fn real_map_caller_restores_r_toggle_and_real_start_option_caller_owns_context() {
    isolated(|| {
        let expected = [
            ("PalletTown_PlayersHouse_2F", 14),
            ("PalletTown_ProfessorOaksLab", 15),
            ("ViridianCity_PokemonCenter_1F", 16),
            ("ViridianCity_Mart", 17),
            ("PewterCity_Gym", 18),
            ("PalletTown_RivalsHouse", 19),
            ("Route1", 20),
            ("ViridianForest", 21),
        ];
        for (map, context) in expected {
            let mut game = FireRedGame::new(map).expect("real source map");
            game.import_help_save_globals(None);
            game.help.r_toggle_disabled = 1; // Controlled original toggle service state.
            game.set_help_context_for_map(); // Actual production caller, not pure map result.
            assert_eq!(game.help.context, context, "{map}");
            assert_eq!(game.help.r_toggle_disabled, 0);
        }
        let mut game = center();
        let mut pad = Pad::new();
        pad.tap(&mut game, 8);
        for _ in 0..80 {
            let menu = game.debug_state()["menu"].clone();
            if menu["state"] == "root" && menu["locked"] == false {
                break;
            }
            pad.game(&mut game, 0);
        }
        assert_eq!(game.help.context, 16, "START root retains its map context");
        let rows = game.debug_state()["menu"]["root_items"]
            .as_array()
            .expect("actual root rows")
            .clone();
        let option = rows
            .iter()
            .position(|row| row == "OPTION")
            .expect("real OPTION row");
        for _ in 0..option {
            pad.tap(&mut game, 128);
        }
        pad.tap(&mut game, 1);
        for _ in 0..100 {
            if game.help.context == 13 {
                break;
            }
            pad.game(&mut game, 0);
        }
        assert_eq!(
            game.help.context, 13,
            "actual OPTION entry calls its scene context"
        );
    });
}

#[test]
fn help_seen_intro_roundtrips_a_private_save_and_reopens_main_without_welcome() {
    isolated(|| {
        let mut game = center();
        let baseline = game.to_save();
        game.load_save(&baseline);
        assert!(!game.has_flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO"));
        let mut pad = Pad::new();
        active_main(&mut game, &mut pad);
        close_main(&mut game, &mut pad);
        let path = std::env::temp_dir().join(format!(
            "firered-help-private-{}-{}.json",
            std::process::id(),
            game.rng.state()
        ));
        assert!(!path.exists(), "private save must be a fresh evidence copy");
        game.save_to_file(&path).expect("private native save");
        let loaded = FireRedGame::load_from_file(&path).expect("actual private process-load path");
        std::fs::remove_file(&path).expect("remove only this test's private save");
        let mut loaded = loaded;
        let globals = Ok(loaded.to_save());
        loaded.import_help_save_globals(Some(&globals));
        loaded.leave_help_startup_owner(); // Real loaded field uses its own flags.
        assert!(loaded.has_flag("FLAG_SYS_SAW_HELP_SYSTEM_INTRO"));
        assert_eq!(
            loaded.help.seen_intro, 0,
            "session byte is not persisted in SaveState"
        );
        let saved = loaded.to_save();
        assert_eq!(saved.party, baseline.party);
        assert_eq!(saved.bag, baseline.bag);
        assert_eq!(saved.pc_boxes, baseline.pc_boxes);
        let mut loaded_pad = Pad::new();
        loaded_pad.game(&mut loaded, 0);
        loaded_pad.game(&mut loaded, 0x200);
        for _ in 0..4 {
            loaded_pad.game(&mut loaded, 0);
        }
        assert_eq!((loaded.help.video_state, loaded.help.menu_state), (5, 0));
    });
}

#[test]
fn actual_boot_and_title_public_updates_read_once_and_cold_boot_keeps_counter_watch() {
    isolated(|| {
        let mut game = center();
        let mut save = game.to_save();
        save.button_mode = 1;
        game.load_save(&save);
        let mut pad = Pad::new();
        set_watched_keys_mask(4);
        pad.model = input_keys_snapshot();
        for _ in 0..7 {
            pad.game(&mut game, 4);
        }
        let before = input_keys_snapshot();
        assert!(before.watched_pressed);
        let mut boot = crate::boot::BootScreens::new(game);
        pad.model.init_keys();
        assert_eq!(
            input_keys_snapshot(),
            pad.model,
            "actual cold Boot owns original InitKeys only"
        );
        assert_eq!(input_keys_snapshot().counter, before.counter);
        assert_eq!(input_keys_snapshot().watched_mask, 4);
        assert!(input_keys_snapshot().watched_pressed);
        for _ in 0..7 {
            pad.next(0x200, 1);
            boot.update(&pad.input);
            assert_eq!(input_keys_snapshot(), pad.model);
        }
        let before_title = input_keys_snapshot();
        let mut title_game = FireRedGame::new("ViridianCity_PokemonCenter_1F").unwrap();
        title_game.import_help_save_globals(None);
        title_game.load_save(&save);
        let mut title = crate::title::TitleScreen::new(title_game);
        assert_eq!(
            input_keys_snapshot(),
            before_title,
            "actual Title constructor is a handoff, not another InitKeys owner"
        );
        pad.model = before_title;
        for _ in 0..7 {
            pad.next(0x200, 1);
            title.update(&pad.input);
            assert_eq!(
                input_keys_snapshot(),
                pad.model,
                "actual Title public callback reads once"
            );
        }
    });
}
