//! Register as a TitleScreen child: no new production accessor or cwd slot read.
use super::*;
use crate::game::{init_keys, input_keys_snapshot};
use crate::input_keys::SourceKeys;

fn bounded(test: impl FnOnce() + Send + 'static) {
    let result = std::thread::Builder::new().name("help-title-fixture".into())
        .stack_size(16 * 1024 * 1024).spawn(test).unwrap().join();
    if let Err(panic) = result { std::panic::resume_unwind(panic); }
}

fn cold_title(mode: u8, seen: bool) -> (TitleScreen, SaveState) {
    let mut game = FireRedGame::new("ViridianCity_PokemonCenter_1F").unwrap();
    game.teleport(7, 8);
    let field = game.to_save();
    let mut globals = field.clone();
    globals.map = "PewterCity".into();
    globals.x = 8;
    globals.y = 9;
    globals.player_name = "ALEX".into();
    globals.button_mode = mode;
    if seen {
        globals.flags.push("FLAG_SYS_SAW_HELP_SYSTEM_INTRO".into());
    }
    let loaded = Ok(globals);
    game.import_help_save_globals(Some(&loaded));
    init_keys();
    (TitleScreen::new(game), field)
}
struct Pad {
    input: InputState,
    expected: SourceKeys,
}
impl Pad {
    fn new() -> Self {
        Self {
            input: InputState::new(),
            expected: input_keys_snapshot(),
        }
    }
    fn frame(&mut self, title: &mut TitleScreen, raw: u16) {
        self.input.begin_frame();
        self.input.set_from_bitmask(raw);
        self.expected.read_raw(raw, title.game.button_mode);
        let calls = title.game.rng.calls();
        let state = title.game.rng.state();
        title.update(&self.input);
        assert_eq!(title.game.rng.calls(), calls + 1, "one main VBlank per Title/HELP callback");
        assert_eq!(title.game.rng.state(), state.wrapping_mul(0x41c64e6d).wrapping_add(0x6073));
        assert_eq!(
            input_keys_snapshot(),
            self.expected,
            "actual Title public ReadKeys once"
        );
    }
}
fn settle(title: &mut TitleScreen, pad: &mut Pad) {
    for _ in 0..1600 {
        if !title.startup_running() {
            break;
        }
        assert_eq!(title.game.help.enabled, 0, "cold startup does not enable before RUN");
        pad.frame(title, 0);
        if !title.startup_running() {
            assert_eq!(title.game.help.enabled, 1, "RUN enables in that same callback");
        }
    }
    assert!(!title.startup_running(), "bounded real title startup");
    assert_eq!(title.game.help.context, 1);
    assert_eq!(title.game.help.enabled, 1);
}

#[test]
fn actual_title_cold_save_globals_skip_welcome_without_loading_the_saved_world() {
    bounded(|| {
        let (mut title, field) = cold_title(0, true);
        let mut pad = Pad::new();
        settle(&mut title, &mut pad);
        assert_eq!(title.game.to_save().map, field.map);
        assert_eq!(title.game.to_save().party, field.party);
        assert_eq!(
            title.game.to_save().flags,
            field.flags,
            "cold HELP globals are not a world load"
        );
        assert!(title.game.debug_help_owner()["seen_intro_flag"]
            .as_bool()
            .unwrap());
        let frozen = (
            title.frame,
            title.timer,
            title.rng,
            title.embers.len(),
            title.spawn_delay,
        );
        let play = title.game.play_frames;
        let calls = title.game.rng.calls();
        let mut saved = FrameBuffer::new(
            dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::BLACK);
        title.draw(&mut saved);
        assert!(saved.data.chunks_exact(4).any(|pixel| pixel != &saved.data[..4]),
                "record the actual populated title, not a uniform placeholder");
        for tick in 0..46 {
            pad.frame(&mut title, 0x200);
            if tick == 0 {
                let mut held = FrameBuffer::new(
                    dotzuki_engine::render_config::RenderConfig::new(240, 160), Rgba::BLACK);
                title.draw(&mut held);
                assert_eq!(held.data, saved.data, "state1 displays last actual title underlay");
            }
            assert_eq!(
                (
                    title.frame,
                    title.timer,
                    title.rng,
                    title.embers.len(),
                    title.spawn_delay
                ),
                frozen,
                "normal Title task/VBlank callback content remains suspended"
            );
            assert_eq!(
                title.game.rng.calls(),
                calls + tick + 1,
                "main VBlank Random remains live"
            );
            assert_eq!(
                title.game.play_frames, play,
                "title play clock is stopped before Continue"
            );
        }
        assert_eq!(
            (title.game.help.video_state, title.game.help.menu_state),
            (5, 0)
        );
        assert_eq!(
            title.game.help.seen_intro, 0,
            "saved intro flag doesn't set session byte"
        );
        pad.frame(&mut title, 0);
        pad.frame(&mut title, 2);
        assert_eq!(title.game.help.video_state, 6);
        for _ in 0..3 {
            pad.frame(&mut title, 0);
        }
        assert_eq!(title.game.help.video_state, 0);
        assert_eq!(
            title.frame,
            frozen.0 + 1,
            "state8→0 runs Title callback in this same frame"
        );
        assert_eq!(title.game.to_save().party, field.party);
    });
}

#[test]
fn actual_title_cold_saved_lr_and_la_gate_help_before_continue() {
    for mode in [1, 2] {
        bounded(move || {
            let (mut title, field) = cold_title(mode, false);
            let mut pad = Pad::new();
            settle(&mut title, &mut pad);
            pad.frame(&mut title, 0x200);
            assert_eq!(title.game.help.video_state, 0);
            assert_eq!(input_keys_snapshot().held_raw, 0x200);
            assert_eq!(
                input_keys_snapshot().held,
                if mode == 2 { 0x201 } else { 0x200 }
            );
            assert_eq!(title.game.to_save().map, field.map);
            assert_eq!(title.game.to_save().party, field.party);
        });
    }
}

fn open_help(title: &mut TitleScreen, pad: &mut Pad) {
    pad.frame(title, 0x200);
    assert_eq!(title.game.help.video_state, 1);
    for state in 2..=5 {
        pad.frame(title, 0);
        assert_eq!(title.game.help.video_state, state);
    }
}

fn close_main_help(title: &mut TitleScreen, pad: &mut Pad) {
    assert_eq!(title.game.help.menu_state, 0);
    for _ in 0..3 { pad.frame(title, 0); }
    pad.frame(title, 0x100);
    assert_eq!(title.game.help.video_state, 6);
    for state in [7, 8, 0] {
        pad.frame(title, 0);
        assert_eq!(title.game.help.video_state, state);
    }
}

#[test]
fn cold_unseen_welcome_updates_cached_and_current_flags_without_slot_write() {
    bounded(|| {
        let (mut title, _) = cold_title(0, false);
        let mut pad = Pad::new();
        settle(&mut title, &mut pad);
        open_help(&mut title, &mut pad);
        assert_eq!(title.game.help.menu_state, 9);
        assert_eq!(title.game.help.seen_intro, 1);
        assert_eq!(title.game.debug_help_owner()["seen_intro_flag"], true);
        assert!(title.game.to_save().flags.iter().any(|flag| flag == "FLAG_SYS_SAW_HELP_SYSTEM_INTRO"));
        assert!(!title.started);
    });
}

#[test]
fn invalid_and_empty_imports_use_default_help_mode_and_first_welcome() {
    for invalid in [false, true] {
        bounded(move || {
            let mut game = FireRedGame::new("PalletTown").unwrap();
            game.button_mode = 2;
            if invalid {
                game.import_help_save_globals(Some(&Err("synthetic invalid slot".into())));
            } else { game.import_help_save_globals(None); }
            // Explicit import sets the initialized flag before Title::new,
            // so its load-once routine never accesses the actual user slot.
            init_keys();
            let mut title = TitleScreen::new(game);
            assert_eq!(title.game.button_mode, 0);
            assert_eq!(title.game.help.save_status, if invalid { 2 } else { 0 });
            assert_eq!(title.game.debug_help_owner()["startup_owner"], false);
            let mut pad = Pad::new();
            settle(&mut title, &mut pad);
            open_help(&mut title, &mut pad);
            assert_eq!(title.game.help.menu_state, 9);
        });
    }
}

#[test]
fn warm_title_cache_is_loaded_once_and_session_seen_is_not_reset() {
    bounded(|| {
        let (mut first, _) = cold_title(0, false);
        first.game.help.seen_intro = 1;
        let owner = first.game.debug_help_owner();
        first.game.load_cold_help_save_globals_once(); // Initialized: no actual slot read.
        assert_eq!(first.game.debug_help_owner(), owner);
        let TitleScreen { game, .. } = first;
        let mut second = TitleScreen::new(*game);
        assert_eq!(second.game.help.seen_intro, 1);
        assert_eq!(second.game.help.save_status, 1);
        assert_eq!(second.game.debug_help_owner(), owner);
        let mut pad = Pad::new();
        settle(&mut second, &mut pad);
        open_help(&mut second, &mut pad);
        assert_eq!(second.game.help.menu_state, 0, "session_seen skips an unchanged unseen file flag");
        close_main_help(&mut second, &mut pad);
        second.restart_title(); // Actual main-menu B owner retains HELP enabled.
        assert_eq!(second.game.help.enabled, 1);
        assert_eq!(second.game.help.seen_intro, 1);
        assert_eq!(second.game.debug_help_owner(), owner);
        pad.frame(&mut second, 0); // Warm startup case0 -> case1, HELP stays enabled.
        let frozen = (second.frame, second.timer, second.startup.init, second.startup.state,
                      second.startup.scene, second.rng, second.spawn_timer);
        open_help(&mut second, &mut pad);
        for _ in 0..3 {
            pad.frame(&mut second, 0);
            assert_eq!((second.frame, second.timer, second.startup.init, second.startup.state,
                        second.startup.scene, second.rng, second.spawn_timer), frozen);
        }
        close_main_help(&mut second, &mut pad);
        assert_eq!(second.frame, frozen.0 + 1);
        assert_eq!(second.startup.init, frozen.2 + 1, "warm startup loads once after state8 release");
    });
}

#[test]
fn title_run_enables_once_and_idle_restart_disables_in_its_handover_callback() {
    bounded(|| {
        let (mut title, _) = cold_title(0, true);
        let mut pad = Pad::new();
        settle(&mut title, &mut pad);
        title.game.help.disable();
        pad.frame(&mut title, 0);
        assert_eq!(title.game.help.enabled, 0, "settled RUN must not enable unconditionally every frame");
        title.game.enable_help_for_current_playback();
        title.timer = TITLE_TIMER_FRAMES - 1;
        title.timer_alive = true;
        pad.frame(&mut title, 0);
        assert!(title.restart.is_some());
        assert_eq!(title.game.help.enabled, 1, "source RESTART begins while HELP is still enabled");
        for _ in 0..400 {
            pad.frame(&mut title, 0);
            if title.boot_restart {
                assert_eq!(title.game.help.enabled, 0, "Title itself disables before external take_boot_restart");
                return;
            }
            assert_eq!(title.game.help.enabled, 1);
        }
        panic!("bounded original restart did not hand over");
    });
}
