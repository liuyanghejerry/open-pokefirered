//! Game callback boundaries around the independent source-qualified viewer.
//! These tests never read/write fixed storage: preloaded controller snapshots
//! are explicitly unit fixtures, not fresh-play or persisted-I/O acceptance.
use super::*;
use crate::hall_of_fame_pc::{Effect as HofEffect, HallOfFamePc, Owner};

fn game() -> FireRedGame {
    let mut game = FireRedGame::new("ViridianCity_PokemonCenter_1F").unwrap();
    game.player_name = "RED".into();
    game.teleport(7, 8);
    game.story_flags.extend([
        "oak_intro_seen".into(),
        "pika_intro_seen".into(),
        "starter_chosen".into(),
    ]);
    game.set_flag("FLAG_SYS_GAME_CLEAR");
    game.clear_flag("FLAG_SYS_POKEDEX_GET");
    game.script_run = None;
    game.cutscene = None;
    game.dialogue = None;
    game.reset_map_name_popup();
    game.script_lock = true;
    game.help.enable(false);
    game.help.set_context_dont_check_battle(27);
    game.help_owner_key = Some("pc:27".into());
    game.game_stats.set("GAME_STAT_ENTERED_HOF", 85);
    game.game_stats.set("GAME_STAT_SAVED_GAME", 12);
    let mut mon = Mon::new(&game.pokedex, "CHARIZARD", 58, &["EMBER"]);
    mon.nickname = "FLARE".into();
    mon.hp = 1;
    mon.ot_id = 0x12345678;
    mon.personality = 0x43218765;
    mon.champion_ribbon = false;
    game.party = vec![mon];
    game.pc_menu = Some(PcMenu::new(PcKind::Field));
    game
}
fn key(button: GbButton) -> InputState {
    let mut input = InputState::new();
    input.press(button);
    input
}
fn choose_hof(game: &mut FireRedGame) {
    let mut pc = game.pc_menu.take().unwrap();
    pc.cursor = 3;
    assert!(pc.update(&key(GbButton::A), game));
    game.pc_menu = Some(pc);
}
fn preserved(game: &FireRedGame) -> serde_json::Value {
    serde_json::json!({"party":game.party,"bag":game.bag,"money":game.money,"pc_boxes":game.pc_boxes,
        "legacy":game.hall_of_fame,"records":game.hall_of_fame_records,"stats":game.game_stats.saved_pairs(),
        "player":game.player_name,"female":game.player_female,"tid":game.trainer_id,
        "last_heal":game.last_heal,"last_heal_warp":game.last_heal_warp,
        "continue_warp":game.continue_game_warp,"continue_status":game.continue_game_warp_status})
}
fn install_preloaded_info_callback(game: &mut FireRedGame) {
    let team = firered_data::hall_of_fame::HallOfFameTeam::from_party(&game.party, &game.pokedex);
    game.begin_hall_of_fame_pc();
    let mut view = HallOfFamePc::new(game.game_stats.get("GAME_STAT_ENTERED_HOF") as u16);
    while view.owner() == Owner::FieldPrefix {
        view.field_callback();
    }
    for _ in 0..100 {
        view.tick(&InputState::new());
        for effect in view.take_effects() {
            assert_eq!(
                effect,
                HofEffect::ReadBank,
                "fixture stops before any sound/return effect"
            );
            view.provide_bank(Ok(vec![Some(team)]));
        }
        if view.debug_state()["task"] == "PrintMonInfo" {
            game.hall_of_fame_pc = Some(Box::new(view));
            return;
        }
    }
    panic!("preloaded source controller did not reach Info callback");
}
fn framebuffer() -> FrameBuffer {
    FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::new(0, 0, 0, 0),
    )
}
fn black5(color: Rgba, coefficient: u8) -> Rgba {
    // An untouched host palette retains its raw exported RGBA bytes. Positive
    // blends use the native 5-bit arithmetic below, exactly once per winner.
    if coefficient == 0 {
        return color;
    }
    let channel = |value: u8| {
        let value = i32::from(value >> 3);
        let result = value + (((-value) * i32::from(coefficient)) >> 4);
        ((result << 3) | (result >> 2)) as u8
    };
    Rgba::new(
        channel(color.r),
        channel(color.g),
        channel(color.b),
        color.a,
    )
}

#[test]
fn hof_pc_game_selector_reply_queues_next_script_callback_and_prefix_keeps_live_field() {
    let mut game = game();
    choose_hof(&mut game);
    assert!(game.hall_of_fame_pc_pending);
    assert!(game.hall_of_fame_pc.is_none());
    assert_eq!((game.help.context, game.help.context_backup), (27, 0));
    assert!(game
        .sfx
        .recent()
        .iter()
        .any(|event| event.id == firered_data::sfx::SE_SELECT));
    assert!(!game
        .sfx
        .recent()
        .iter()
        .any(|event| event.id == firered_data::sfx::SE_PC_LOGIN));
    let mut expected = framebuffer();
    draw_pc_field_box(&mut expected, PC_SELECT_PROMPT);
    let mut actual = framebuffer();
    game.draw_pc_overlay(&mut actual);
    assert_eq!(
        actual.data, expected.data,
        "selection task removed rows immediately, retaining only window0"
    );
    game.update_processed(&InputState::new());
    let view = game.hall_of_fame_pc.as_ref().unwrap();
    assert_eq!(view.owner(), Owner::FieldPrefix);
    assert_eq!(view.debug_state()["callback"], 1);
    assert_eq!((game.help.context, game.help.context_backup), (31, 27));
    assert_eq!(view.field_fade_coeffs(), (0, 0));
    assert_eq!(
        game.sfx
            .recent()
            .iter()
            .filter(|event| event.id == firered_data::sfx::SE_PC_LOGIN)
            .count(),
        1
    );
    assert!(game.screen_fade.is_none());
    assert_eq!(
        game.fade_level, 0.0,
        "old approximate fade must not run in addition to native half-bank fade"
    );
    let before_clock = game.play_frames;
    game.update_processed(&InputState::new());
    let (bg, obj) = game.hall_of_fame_pc.as_ref().unwrap().field_fade_coeffs();
    assert_eq!((bg, obj), (2, 0));
    let mut expected = framebuffer();
    draw_pc_field_box(&mut expected, PC_SELECT_PROMPT);
    for pixel in expected.data.chunks_exact_mut(4) {
        if pixel[3] != 0 {
            let c = black5(Rgba::new(pixel[0], pixel[1], pixel[2], pixel[3]), bg);
            pixel[..3].copy_from_slice(&[c.r, c.g, c.b]);
        }
    }
    let mut actual = framebuffer();
    game.draw_pc_overlay(&mut actual);
    assert_eq!(
        actual.data, expected.data,
        "BG-only prompt is blended exactly once, independently of unfaded OBJ"
    );
    assert_eq!(game.play_frames, before_clock + 1);
    // Independent composition from raw BG/OBJ planes checks native priority
    // arbitration and each winning palette's coefficient over a full frame.
    let cam_x = game.actor.px().round() as i32 - 120;
    let cam_y = game.actor.py().round() as i32 - 80;
    let bounds = (
        cam_x.div_euclid(MT) - 1,
        cam_y.div_euclid(MT) - 1,
        (cam_x + 240).div_euclid(MT) + 1,
        (cam_y + 160).div_euclid(MT) + 1,
    );
    let mut backgrounds = [framebuffer(), framebuffer(), framebuffer()];
    for my in bounds.1..=bounds.3 {
        for mx in bounds.0..=bounds.2 {
            for (n, plane) in backgrounds.iter_mut().enumerate() {
                game.draw_metatile_bg(plane, mx, my, cam_x, cam_y, n);
            }
        }
    }
    let mut objects = framebuffer();
    let mut priorities = vec![4; 240 * 160];
    game.draw_field_sprites_with_priorities(&mut objects, cam_x, cam_y, Some(&mut priorities));
    let mut expected = framebuffer();
    let (mut object_pixels, mut background_pixels) = (0, 0);
    for y in 0..160u32 {
        for x in 0..240u32 {
            let object = objects.get_pixel(x, y).unwrap();
            let op = priorities[(y * 240 + x) as usize];
            let nearest = backgrounds.iter().enumerate().find_map(|(n, plane)| {
                let c = plane.get_pixel(x, y).unwrap();
                (c.a != 0).then_some((n as u8 + 1, c))
            });
            let (color, is_obj) = match nearest {
                Some((bp, color)) if object.a == 0 || op > bp => (color, false),
                _ if object.a != 0 => (object, true),
                _ => (Rgba::BLACK, false),
            };
            if is_obj {
                object_pixels += 1;
            } else {
                background_pixels += 1;
            }
            expected.set_pixel(x, y, black5(color, if is_obj { obj } else { bg }));
        }
    }
    let mut actual = framebuffer();
    game.draw_native_field(&mut actual, cam_x, cam_y, bounds, &[], None);
    assert!(object_pixels > 0 && background_pixels > 0);
    assert_eq!(
        actual.data, expected.data,
        "no combined-frame fade may erase the native BG/OBJ half-pass difference"
    );
}

#[test]
fn hof_pc_game_hof_callback_freezes_field_and_help_keeps_its_outer_clock() {
    let mut game = game();
    install_preloaded_info_callback(&mut game);
    game.sfx.enable_external_audio();
    let old = preserved(&game);
    let actor = game.actor.tile();
    let objects = game.debug_state()["npcs"].clone();
    let tiles = game.tileset_anim_counters.clone();
    let clock = game.play_frames;
    let rng = game.rng.calls();
    for _ in 0..4 {
        game.update_processed(&InputState::new());
    }
    assert_eq!(game.play_frames, clock + 4);
    assert_eq!(game.rng.calls(), rng + 4);
    assert_eq!(game.actor.tile(), actor);
    assert_eq!(game.debug_state()["npcs"], objects);
    assert_eq!(game.tileset_anim_counters, tiles);
    assert_eq!(preserved(&game), old);
    assert_eq!(
        game.hall_of_fame_pc.as_ref().unwrap().debug_state()["number"],
        85
    );
    let cry = game
        .sfx
        .recent()
        .iter()
        .find(|event| event.source == crate::sfx::SfxSource::Cry)
        .unwrap();
    assert_eq!(cry.volume, 120);
    assert_eq!(cry.name, "CHARIZARD");
    assert_eq!(game.help.context, 31);
    assert_eq!(
        game.help.enabled, 1,
        "viewer does not inherit induction's HELP disable"
    );
    let controller = game.hall_of_fame_pc.as_ref().unwrap().debug_state();
    let clock = game.play_frames;
    let rng = game.rng.calls();
    game.button_mode = 0;
    game.update_processed(&key(GbButton::L));
    assert_eq!(game.help.video_state, 1);
    assert_eq!(
        game.hall_of_fame_pc.as_ref().unwrap().debug_state(),
        controller
    );
    assert_eq!((game.play_frames, game.rng.calls()), (clock + 1, rng + 1));
    assert!(game.hof_test_saves.is_empty());
}

#[test]
fn hof_pc_game_return_dispatch_local_stages_fade_guard_and_delayed_help_restore_preserve_payload() {
    let mut game = game();
    let old = preserved(&game);
    let map = game.map.name().to_owned();
    let tile = game.actor.tile();
    install_preloaded_info_callback(&mut game);
    game.update_processed(&InputState::new());
    game.update_processed(&key(GbButton::B));
    for _ in 0..100 {
        if game.hall_of_fame_pc_return.is_some() {
            break;
        }
        game.update_processed(&InputState::new());
    }
    assert_eq!(
        game.hall_of_fame_pc_return
            .as_ref()
            .map(|(stage, _)| *stage),
        Some(-1),
        "Hof task only schedules CB2_ReturnToField; it cannot run dispatch or Local0 now"
    );
    for next in 0..=5i8 {
        game.update_processed(&InputState::new());
        assert_eq!(
            game.hall_of_fame_pc_return
                .as_ref()
                .map(|(stage, _)| *stage),
            Some(next),
            "dispatch then Local0..4 each require their own callback"
        );
        assert_eq!(
            game.help.context,
            if next < 3 { 31 } else { 16 },
            "Local2 restores source POKECENTER map context; it does not restore PC27 yet"
        );
    }
    assert!(game.hall_of_fame_pc.is_none());
    assert_eq!(game.map.name(), map);
    assert_eq!(game.actor.tile(), tile);
    let pc = game.pc_menu.as_ref().unwrap();
    assert!(pc.selecting && pc.hof_return_wait);
    assert_eq!(pc.cursor, 0);
    assert!(game
        .hall_of_fame_pc_return
        .as_ref()
        .unwrap()
        .1
        .as_ref()
        .unwrap()
        .active());
    game.update_processed(&key(GbButton::A));
    assert_eq!(game.help.context, 16);
    assert!(game.pc_menu.as_ref().unwrap().hof_return_wait);
    assert!(
        !game.hall_of_fame_pc_pending,
        "native multichoice input is blocked while return fade remains active"
    );
    for _ in 0..80 {
        if game.hall_of_fame_pc_return.is_none() {
            break;
        }
        game.update_processed(&InputState::new());
    }
    assert!(game.hall_of_fame_pc_return.is_none());
    assert!(game.pc_menu.as_ref().unwrap().hof_return_wait);
    assert_eq!(game.help.context, 16);
    assert_eq!(preserved(&game), old);
    assert!(game.hof_test_saves.is_empty());
    choose_hof(&mut game);
    assert_eq!(
        game.help.context, 16,
        "selection only enables the waiting script; RestoreHelpContext belongs to next ScriptRun"
    );
    game.update_processed(&InputState::new());
    assert_eq!(
        (game.help.context, game.help.context_backup),
        (31, 27),
        "waiting HOF script restores27 before the new HOF script backs it up again"
    );
    assert!(game.hall_of_fame_pc.is_some());
    assert_eq!(preserved(&game), old);
}

#[test]
fn hof_pc_game_clear_without_dex_has_original_five_fixed_rows_but_thirteen_tile_width() {
    let mut game = game();
    assert!(!game.has_flag("FLAG_SYS_POKEDEX_GET"));
    assert_eq!(
        pc_selector_rows(&game),
        [
            "SOMEONE'S PC",
            "RED's PC",
            "PROF. OAK's PC",
            "HALL OF FAME",
            "LOG OFF"
        ]
    );
    assert_eq!(
        pc_selector_width(&game),
        13,
        "source width checks DEX while row count checks GAME_CLEAR independently"
    );
    game.clear_flag("FLAG_SYS_GAME_CLEAR");
    assert_eq!(pc_selector_rows(&game).len(), 3);
    game.begin_hall_of_fame_pc();
    assert!(game.hall_of_fame_pc.is_none());
    assert_eq!(game.help.context, 27);
    let mut pc = PcMenu::new(PcKind::Field);
    pc.cursor = 2;
    assert!(
        !pc.update(&key(GbButton::A), &mut game),
        "pre-clear row2 is LOG OFF, never the HOF entry"
    );
    assert!(!game.hall_of_fame_pc_pending);
    assert!(game.hall_of_fame_pc.is_none());
}
