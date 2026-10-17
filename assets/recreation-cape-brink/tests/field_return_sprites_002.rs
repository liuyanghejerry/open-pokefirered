//! Controlled actual-Game local-return courses, independently specified from
//! pokefirered overworld.c1936..1964,1460..1488; sprite.c304..334,897..1020;
//! object_event_anims.h157..190; tileset_anims.c154..191,208..245.
//!
//! All fixture writes and the real Host::begin_field_return entry occur before
//! the first Game.update. Thereafter only physical InputState -> Game.update
//! and pure Game.draw run. This is NOT an NPC/Party-close/Summary course, full
//! task-registry/OAM/BG proof, or an original-ROM frame-duration measurement.
//! Root registers this as a child of field_tutor_game.rs and owns Cargo.
use super::*;
use firered_data::object_animation::ObjectAnimation;
use serde_json::Value;

// These immutable indexed base assets were independently checked during authoring
// against original PNG tile order, not captured from a product GameMap:
// General tiles.png SHA 9ff889d1b9da5383a0cd0c85ac7b791812867804f3a38566b46172087419e0b9
// Pallet secondary SHA 321a23f388126175b34b85cf46c2d8f943daab5ee4d0916129c345b99b9108d2
// Celadon secondary SHA 5e0940ba4067a17e0289d35c5c51a728c2e2e496fc910a30453394ed7da63482
// PNG index tiles concatenated as General + zero-padding to640 + secondary
// exactly equal the two included originalbase assets (720 and896 tiles).
const PALLET_BASE: &[u8] = include_bytes!("../../../firered/assets/maps/PalletTown/tiles.bin");
const CELADON_BASE: &[u8] = include_bytes!("../../../firered/assets/maps/CeladonCity/tiles.bin");
const ORIGINAL_ANIMS: &[u8] = include_bytes!("../../../firered/assets/tileset_anims.bin");

fn original_water(frame: usize) -> &'static [u8] {
    // Original INCBIN water_current_landwatersedge/{0,1}.4bpp, indexed64B/tile.
    // Independent PNG expansion equals these full3072B spans. Original PNG
    // frame0 SHA6d6e97d10cb8a0a8e7c5635c7e641a41ec947696f6ac0d666714f7efaa712927
    // frame1 SHA7170ba98d59e8e895b2c9d475b8933965b6ddc2c7a8352fc725fbb6ad848921a
    // expanded frame0 SHA540a7223211bfc78ea2cdad52c6fbe16b804a1da8ed6562ca59108a42a17d37c
    // expanded frame1 SHA944b53a07dbddc3dcc7d87b2686b24855d1d31a2e8c3b30d832533429a0ebc80
    &ORIGINAL_ANIMS[9216 + frame * 3072..9216 + (frame + 1) * 3072]
}

fn controlled_return(map: &str) -> FireRedGame {
    init_keys();
    let mut game = FireRedGame::new(map).unwrap();
    game.story_flags.extend([
        "oak_intro_seen".into(),
        "pika_intro_seen".into(),
        "starter_chosen".into(),
    ]);
    game.set_flag("FLAG_SYS_POKEMON_GET");
    game.party = vec![Mon::new(&Pokedex::load(), "CHARIZARD", 50, &["EMBER"])];
    game.vars.set("VAR_0x8007", 0);
    game.vars.set("VAR_RESULT", 0);
    game.script_run = None;
    game.dialogue = None;
    game.multichoice = None;
    game.script_lock = true;
    game.script_lock_all = true;
    game.object_animation_control = [Default::default(); 16];
    game.teleport(4, 5);
    game.actor.set_facing(Direction::Up);
    game.actor.set_movement_direction(Direction::Up);
    game.begin_native_field_tutor(16);
    let mut host = game.native_field_tutor.take().unwrap();
    host.begin_field_return(&mut game);
    game.native_field_tutor = Some(host);
    game
}

fn idle(game: &mut FireRedGame) {
    game.update(&InputState::new());
}

fn return_state(game: &FireRedGame) -> Option<u8> {
    game.native_field_tutor.as_ref().map(|host| {
        assert_eq!(host.scene, Scene::FieldReturn);
        host.returning.as_ref().unwrap().state
    })
}

fn map_tiles(game: &FireRedGame) -> Vec<u8> {
    (0..game.map.tile_count())
        .flat_map(|i| game.map.tile(i as u16).unwrap().iter().copied())
        .collect()
}

fn water_tiles(game: &FireRedGame) -> Vec<u8> {
    (416..464)
        .flat_map(|i| game.map.tile(i).unwrap().iter().copied())
        .collect()
}

fn logical_grid(game: &FireRedGame) -> (u16, usize, usize, Vec<(u16, Option<u16>)>) {
    let (w, h) = (game.map.map_width(), game.map.map_height());
    let mut grid = Vec::new();
    for y in -4..h as i32 + 4 {
        for x in -4..w as i32 + 4 {
            grid.push((game.map.block_at(x, y), game.map.backup_block_at(x, y)));
        }
    }
    (game.map.layout_id(), w, h, grid)
}

#[derive(Debug, PartialEq)]
struct Observation {
    host: Value,
    player: ObjectAnimation,
    player_advanced: bool,
    npcs: Vec<ObjectAnimation>,
    tile_counters: Vec<(String, u16)>,
    pending: Vec<(String, usize, [u8; 64])>,
    tiles: Vec<u8>,
    grid: (u16, usize, usize, Vec<(u16, Option<u16>)>),
    play_frames: u64,
}

fn observe(game: &FireRedGame) -> Observation {
    let mut tile_counters: Vec<_> = game
        .tileset_anim_counters
        .iter()
        .map(|(name, counter)| (name.clone(), *counter))
        .collect();
    tile_counters.sort();
    Observation {
        host: game
            .native_field_tutor
            .as_ref()
            .map_or(Value::Null, |h| h.debug()),
        player: game.player_animation,
        player_advanced: game.player_animation_advanced,
        npcs: game.npcs.iter().map(|n| n.animation).collect(),
        tile_counters,
        pending: game.return_field_tileset_copies.clone(),
        tiles: map_tiles(game),
        grid: logical_grid(game),
        play_frames: game.to_save().play_frames,
    }
}

fn draw_is_pure(game: &mut FireRedGame) {
    let before = observe(game);
    let mut framebuffer = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    game.draw(&mut framebuffer);
    assert_eq!(observe(game), before, "first draw must not advance/publish");
    let pixels = framebuffer.data.clone();
    game.draw(&mut framebuffer);
    assert_eq!(
        observe(game),
        before,
        "second draw must not advance/publish"
    );
    assert_eq!(
        framebuffer.data, pixels,
        "draw has no extra animation/VBlank"
    );
}

fn expected_north_face(field_callbacks: usize) -> ObjectAnimation {
    // Original sAnim_FaceNorth is FRAME(1,16), JUMP(0). Recreated player uses
    // SeekSpriteAnim(0), which leaves delay16 before the first AnimateSprite.
    // Each unpaused ContinueAnim decrements once; JUMP reloads15 after zero.
    // This literal C-derived arithmetic does not invoke ObjectAnimation.advance.
    ObjectAnimation {
        number: 1,
        command: 0,
        delay: if field_callbacks == 0 {
            16
        } else {
            ((16 - field_callbacks % 16) % 16) as u8
        },
        loop_counter: 0,
        beginning: false,
        ended: false,
        paused: false,
        image: 1,
        sprite_h_flip: false,
        sprite_v_flip: false,
        h_flip: false,
        v_flip: false,
    }
}

#[test]
fn controlled_local_loader_and_every_field_callback_animate_once_including_retirement() {
    let mut game = controlled_return("PalletTown");
    // Deliberately stale clock/task projections are initial controlled input.
    // ResumeMap must retire ScriptMovement before on_resume; state2 resets
    // counters without calling UpdateTilesetAnimations during loader0..4.
    game.tileset_anim_counters.insert("general".into(), 73);
    game.movements.push(MovementTask::new(
        None,
        vec![
            firered_data::movement::Instruction::Face(firered_data::movement::Dir::Left),
            firered_data::movement::Instruction::StepEnd,
        ],
    ));
    for stage in 0..=4 {
        assert_eq!(return_state(&game), Some(stage));
        idle(&mut game);
        assert_eq!(return_state(&game), Some(stage + 1));
        assert_eq!(
            game.player_animation,
            expected_north_face(0),
            "local stage{stage} cannot AnimateSprites"
        );
        assert!(!game.player_animation_advanced, "local stage{stage}");
        assert!(
            game.movements.is_empty(),
            "ResumeMap ResetTasks retires old ScriptMovement"
        );
        if stage < 2 {
            assert_eq!(game.tileset_anim_counters.get("general"), Some(&73));
        } else {
            assert!(
                game.tileset_anim_counters.is_empty(),
                "loader must not tick tilesets"
            );
        }
        assert!(game.return_field_tileset_copies.is_empty());
        draw_is_pure(&mut game);
    }
    let mut field_callbacks = 0;
    let mut observed_retirement = false;
    for _ in 0..128 {
        assert_eq!(return_state(&game), Some(5));
        field_callbacks += 1;
        idle(&mut game);
        assert_eq!(
            game.player_animation,
            expected_north_face(field_callbacks),
            "one AnimateSprite per actual field CB {field_callbacks}"
        );
        assert!(game.player_animation_advanced);
        assert_eq!(
            game.tileset_anim_counters.get("general"),
            Some(&(field_callbacks as u16))
        );
        assert!(game.player_animation_error.is_none());
        draw_is_pure(&mut game);
        if game.native_field_tutor.is_none() {
            assert!(game.script_overlay.is_none());
            observed_retirement = true;
            break;
        }
    }
    assert!(
        observed_retirement,
        "gate must eventually enable script without a guessed timer"
    );
    assert!(
        field_callbacks > 1,
        "course must include a real waiting window"
    );
}

#[test]
fn controlled_return_queues_original_water_bytes_then_actual_next_update_vblank_publishes() {
    let mut game = controlled_return("PalletTown");
    for _ in 0..5 {
        idle(&mut game);
    }
    assert_eq!(return_state(&game), Some(5));
    // Original General callback is due at counter%16==1, source frame timer/16.
    // At17 it queues full frame1 after palette, whereas published frame0 remains.
    for field_callback in 1..=17 {
        assert_eq!(return_state(&game), Some(5));
        idle(&mut game);
        assert_eq!(
            game.tileset_anim_counters.get("general"),
            Some(&field_callback)
        );
    }
    assert_ne!(original_water(0), original_water(1));
    assert_eq!(
        water_tiles(&game),
        original_water(0),
        "current main must not perform FieldVB copy"
    );
    let queued: Vec<_> = game
        .return_field_tileset_copies
        .iter()
        .filter(|(map, tile, _)| map == "PalletTown" && (416..464).contains(tile))
        .collect();
    assert_eq!(
        queued.len(),
        48,
        "original48 tile payload, not an operation counter"
    );
    for (index, (map, tile, pixels)) in queued.into_iter().enumerate() {
        assert_eq!(map, "PalletTown");
        assert_eq!(*tile, 416 + index);
        assert_eq!(
            pixels.as_slice(),
            &original_water(1)[index * 64..(index + 1) * 64]
        );
    }
    draw_is_pure(&mut game);
    assert_eq!(water_tiles(&game), original_water(0));
    // No explicit VBlank call, timestep adjustment or state setter here.
    idle(&mut game);
    assert_eq!(game.tileset_anim_counters.get("general"), Some(&18));
    assert_eq!(
        water_tiles(&game),
        original_water(1),
        "update-start actual FieldVB publishes previous CB17 queue"
    );
    assert!(
        !game
            .return_field_tileset_copies
            .iter()
            .any(|(map, tile, _)| map == "PalletTown" && (416..464).contains(tile)),
        "CB18 queues its own source phase, not the prior water jobs"
    );
    draw_is_pure(&mut game);
}

fn assert_loader_base_restore(layout: Option<u16>, original_base: &[u8]) {
    let mut game = controlled_return("PalletTown");
    if let Some(layout) = layout {
        assert!(game.map.apply_layout(layout));
    }
    // Original public gMapLayouts index84 is CeladonCity. It changes the
    // secondary pair from PalletTown while preserving this map's header/name.
    assert_eq!(game.map.layout_id(), layout.unwrap_or(78));
    assert_eq!(game.map.tile_count() * 64, original_base.len());
    let mut view =
        firered_data::map_view::SavedMapView::from_bytes(&std::array::from_fn::<_, 512, _>(|i| {
            (i * 29 + 7) as u8
        }))
        .unwrap();
    game.map.restore_saved_view((4, 5), &mut view);
    game.map.set_block(2, 2, 0x2abc);
    assert_eq!(game.map.block_at(2, 2), 0x2abc);
    for tile in 0..game.map.tile_count() {
        game.map.set_tile(tile, &[15; 64]);
    }
    game.tileset_anim_counters.insert("general".into(), 101);
    game.return_field_tileset_copies
        .push(("PalletTown".into(), 17, [11; 64]));
    let logical_before = logical_grid(&game);
    let corrupted = map_tiles(&game);
    assert_ne!(corrupted, original_base);
    for stage in 0..=1 {
        assert_eq!(return_state(&game), Some(stage));
        idle(&mut game);
        assert_eq!(
            map_tiles(&game),
            corrupted,
            "local{stage} is not InitViewGraphics"
        );
        assert_eq!(logical_grid(&game), logical_before);
        assert!(
            game.return_field_tileset_copies.is_empty(),
            "state0 discards stale pre-return queue"
        );
    }
    assert_eq!(return_state(&game), Some(2));
    idle(&mut game);
    assert_eq!(return_state(&game), Some(3));
    assert_eq!(
        map_tiles(&game),
        original_base,
        "InitMapView copies active-layout originalbase graphics only"
    );
    assert_eq!(
        logical_grid(&game),
        logical_before,
        "graphics reset preserves layout/grid/runtime block/saved padding"
    );
    assert!(game.tileset_anim_counters.is_empty());
    assert!(game.return_field_tileset_copies.is_empty());
    draw_is_pure(&mut game);
}

#[test]
fn controlled_local_state2_restores_default_layout_originalbase_without_grid_loss() {
    assert_loader_base_restore(None, PALLET_BASE);
}

#[test]
fn controlled_local_state2_restores_swapped_layout_originalbase_without_grid_loss() {
    assert_loader_base_restore(Some(84), CELADON_BASE);
}

#[test]
fn controlled_final_continue_callback_runs_one_real_frame_transition_before_owner_release() {
    let mut game = controlled_return("PalletTown");
    // Initial valid Overworld entry context, explicitly controlled instead of
    // replaying the fade for this final-callback edge. No writes after update.
    let returning = game
        .native_field_tutor
        .as_mut()
        .unwrap()
        .returning
        .as_mut()
        .unwrap();
    returning.state = 5;
    returning.weather_main_ready = true;
    returning.weather_fading_in = false;
    returning.weather_coefficient = 0;
    game.tileset_anim_counters.insert("general".into(), 16);
    game.player_animation_graphics = 0;
    game.player_animation = ObjectAnimation {
        number: 5, // Original ANIM_STD_GO_NORTH.
        command: 0,
        delay: 0,
        beginning: false,
        image: 5,
        ..ObjectAnimation::default()
    };
    // Original GoNorth: FRAME(5,8), FRAME(1,8), FRAME(6,8), FRAME(1,8), JUMP0.
    let expected = ObjectAnimation {
        number: 5,
        command: 1,
        delay: 7,
        beginning: false,
        image: 1,
        ..ObjectAnimation::default()
    };
    idle(&mut game);
    assert!(
        game.native_field_tutor.is_none(),
        "ContinueScript predicate retires the owner"
    );
    assert!(game.script_overlay.is_none());
    assert!(game.player_animation_advanced);
    assert_eq!(
        game.player_animation, expected,
        "enable callback still has exactly one real AnimateSprite, neither zero nor two"
    );
    assert_eq!(game.tileset_anim_counters.get("general"), Some(&17));
    assert_eq!(water_tiles(&game), original_water(0));
    assert!(
        game.return_field_tileset_copies
            .iter()
            .any(|(map, tile, _)| map == "PalletTown" && *tile == 416),
        "final callback preserves its genuine tileset payload after owner release"
    );
    draw_is_pure(&mut game);
    idle(&mut game);
    assert!(game.native_field_tutor.is_none());
    assert_eq!(
        water_tiles(&game),
        original_water(1),
        "actual next outer VBlank must drain final field queue even after Tutor retires"
    );
    assert!(game.return_field_tileset_copies.is_empty());
    draw_is_pure(&mut game);
}
