use super::*;
use firered_data::object_scripts::{Script, Stmt};
use std::{collections::HashMap, sync::OnceLock};

fn game() -> FireRedGame {
    let mut g = FireRedGame::new("PalletTown").unwrap();
    for flag in ["oak_intro_seen", "pika_intro_seen", "starter_chosen"] {
        g.story_flags.push(flag.into());
    }
    g.set_flag("FLAG_SYS_POKEMON_GET");
    g.text_speed = 2;
    g
}

fn run(engine: ScriptEngine, entry: &str) -> ScriptRun {
    ScriptRun {
        ram: Default::default(),
        engine,
        label: "PictureFixture".into(),
        owner: None,
        frames: vec![(entry.into(), 0)],
        last_trainer: None,
        text_pointer: None,
        wait: ScriptWait::None,
        delay: 0,
    }
}

fn fixture() -> &'static Script {
    static SCRIPT: OnceLock<Script> = OnceLock::new();
    SCRIPT.get_or_init(|| Script {
        runnable: true,
        stmts: HashMap::from([
            (
                "PictureFixture",
                vec![
                    Stmt {
                        cmd: "showmonpic",
                        args: vec!["SPECIES_EEVEE", "10", "3"],
                    },
                    Stmt {
                        cmd: "waitbuttonpress",
                        args: vec![],
                    },
                    Stmt {
                        cmd: "hidemonpic",
                        args: vec![],
                    },
                    Stmt {
                        cmd: "setvar",
                        args: vec!["VAR_TEMP_4", "1"],
                    },
                    Stmt {
                        cmd: "releaseall",
                        args: vec![],
                    },
                    Stmt {
                        cmd: "end",
                        args: vec![],
                    },
                ],
            ),
            (
                "Empty",
                vec![
                    Stmt {
                        cmd: "hidemonpic",
                        args: vec![],
                    },
                    Stmt {
                        cmd: "setvar",
                        args: vec!["VAR_TEMP_4", "1"],
                    },
                    Stmt {
                        cmd: "releaseall",
                        args: vec![],
                    },
                    Stmt {
                        cmd: "end",
                        args: vec![],
                    },
                ],
            ),
        ]),
    })
}

fn declare(g: &mut FireRedGame, engine: ScriptEngine, entry: &str) {
    g.native_script.fixture = Some(("PictureFixture", fixture()));
    g.script_run = Some(run(engine, entry));
    g.script_lock = true;
    if engine == ScriptEngine::Native {
        g.native_script_setup();
    }
    let _ = read_keys(&InputState::new());
}

fn state(g: &FireRedGame, kind: Kind) -> i16 {
    g.field_picture_task(kind).map_or(-1, |id| {
        g.native_field_tasks.pool.slots[usize::from(id)].data[0]
    })
}

#[test]
fn picture_services_and_commands_match_original_c_resource_lifecycle() {
    let cases: serde_json::Value =
        serde_json::from_str(include_str!("../tests/fixtures/field_pictures/cases.json")).unwrap();
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        for (case, row) in cases.as_array().unwrap().iter().enumerate() {
            let mut g = game();
            let mut run = run(engine, "PictureFixture");
            g.vars.set("VAR_0x8005", 10);
            g.vars.set("VAR_0x8006", 3);
            for (op, expected) in row["operations"]
                .as_array()
                .unwrap()
                .iter()
                .zip(row["states"].as_array().unwrap())
            {
                g.field_pictures.events.clear();
                let answer: i32 = match op.as_str().unwrap() {
                    "show" => g.show_field_mon_picture("EEVEE".into(), 10, 3).into(),
                    "hide" => g.hide_field_picture(Kind::Mon).into(),
                    "fossil" | "invalid_fossil" => {
                        g.vars
                            .set("VAR_0x8004", if op == "fossil" { 142 } else { 1 });
                        g.open_museum_fossil_picture().into()
                    }
                    "close_fossil" => g.hide_field_picture(Kind::Fossil).into(),
                    "cancel" => {
                        g.cancel_field_mon_picture();
                        -1
                    }
                    "tick" => {
                        g.tick_native_field_tasks();
                        -1
                    }
                    "show_command" | "hide_command" => {
                        let (command, args): (&str, &[&str]) = if op == "show_command" {
                            ("showmonpic", &["SPECIES_EEVEE", "10", "3"])
                        } else {
                            ("hidemonpic", &[])
                        };
                        let flow =
                            g.execute_script_statement(&mut run, command, args, None, &|_| false);
                        match flow {
                            ScriptFlow::Continue => 0,
                            ScriptFlow::Wait => 1,
                            _ => panic!("picture script failed"),
                        }
                    }
                    _ => panic!("unknown oracle operation {op}"),
                };
                let m = &g.field_pictures.pictures[0];
                let f = &g.field_pictures.pictures[1];
                let observed = serde_json::json!({
                    "answer":answer,"mon_state":state(&g,Kind::Mon),
                    "fossil_state":state(&g,Kind::Fossil),
                    "mon_sprite":u8::from(m.sprite.is_some()),"mon_window":u8::from(m.window.is_some()),
                    "fossil_sprite":u8::from(f.sprite.is_some()),"fossil_window":u8::from(f.window.is_some()),
                    "wait":u8::from(g.field_picture_task(Kind::Mon).is_none()),
                    "events":g.field_pictures.events.concat(),
                    "cries":g.sfx.recent().iter().filter(|e|e.cry_mode.is_some()).count(),
                });
                assert_eq!(&observed, expected, "{engine:?} case{case} {op}");
                assert!(
                    g.native_script.error.is_none(),
                    "{:?}",
                    g.native_script.error
                );
                for kind in [Kind::Mon, Kind::Fossil] {
                    if let Some(id) = g.field_picture_task(kind) {
                        assert_eq!(g.native_field_tasks.pool.slots[id as usize].priority, 80);
                    }
                    if let Some(sprite) = &g.field_pictures.pictures[kind.index()].sprite {
                        assert_eq!(
                            g.field_sprite_slots[sprite.id as usize],
                            Some(FieldSpriteOwner::Picture(kind))
                        );
                    }
                }
            }
        }
    }
}

fn draw(g: &mut FireRedGame) -> Vec<u8> {
    let mut fb = FrameBuffer::new(
        dotzuki_engine::render_config::RenderConfig::new(240, 160),
        Rgba::BLACK,
    );
    let rng = (g.rng.state(), g.rng.calls());
    g.draw(&mut fb);
    let pixels = fb.data.clone();
    g.draw(&mut fb);
    assert_eq!(fb.data, pixels, "drawing is read only");
    assert_eq!((g.rng.state(), g.rng.calls()), rng);
    if let Ok(dir) = std::env::var("FRLG_FIELD_COLOR_CAPTURE_DIR") {
        fb.save_png(
            &std::path::Path::new(&dir).join(format!("picture-stage-{}.png", state(g, Kind::Mon))),
        )
        .unwrap();
    }
    pixels
}

#[test]
fn picture_script_waits_for_tasks_and_published_oam_before_resuming() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = game();
        declare(&mut g, engine, "PictureFixture");
        g.update(&InputState::new());
        assert_eq!(
            state(&g, Kind::Mon),
            1,
            "new task runs in the creation callback"
        );
        assert!(g.field_pictures.pictures[0].visible_window.is_none());
        assert!(g.field_pictures.pictures[0].visible_sprite.is_none());
        g.update(&InputState::new());
        assert!(g.field_pictures.pictures[0].visible_window.is_some());
        assert!(g.field_pictures.pictures[0].visible_sprite.is_some());
        let open = draw(&mut g);
        let mut a = InputState::new();
        a.press(GbButton::A);
        g.update(&a);
        for _ in 0..5 {
            if state(&g, Kind::Mon) == 3 {
                break;
            }
            g.update(&InputState::new());
        }
        assert_eq!(state(&g, Kind::Mon), 3, "state2 freed the sprite");
        let p = &g.field_pictures.pictures[0];
        assert!(p.sprite.is_none() && p.window.is_some());
        assert!(p.visible_sprite.is_some(), "old OAM remains until VBlank");
        assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
        g.update(&InputState::new());
        assert_eq!(state(&g, Kind::Mon), -1);
        let p = &g.field_pictures.pictures[0];
        assert!(p.sprite.is_none() && p.window.is_none());
        assert!(
            p.visible_sprite.is_none() && p.visible_window.is_some(),
            "window lasts one extra publication"
        );
        assert_ne!(draw(&mut g), open);
        assert_eq!(g.vars.get("VAR_TEMP_4"), 0);
        g.update(&InputState::new());
        assert!(g.field_pictures.pictures[0].visible_window.is_none());
        assert_eq!(
            g.vars.get("VAR_TEMP_4"),
            0,
            "successful PicboxWait returns before bytecode"
        );
        g.update(&InputState::new());
        assert_eq!(g.vars.get("VAR_TEMP_4"), 1);
        assert!(g.script_run.is_none());
        assert!(!g.script_lock);
    }
}

#[test]
fn hidemonpic_without_a_task_does_not_insert_a_wait() {
    for engine in [ScriptEngine::Legacy, ScriptEngine::Native] {
        let mut g = game();
        declare(&mut g, engine, "Empty");
        g.update(&InputState::new());
        assert_eq!(g.vars.get("VAR_TEMP_4"), 1);
        assert!(g.script_run.is_none());
    }
}

#[test]
fn picture_cancel_only_removes_mon_and_map_reload_retires_all_resources() {
    let mut g = game();
    assert!(g.show_field_mon_picture("EEVEE".into(), 2, 2));
    g.vars.set("VAR_0x8004", 141);
    g.vars.set("VAR_0x8005", 15);
    g.vars.set("VAR_0x8006", 3);
    assert!(g.open_museum_fossil_picture());
    g.update(&InputState::new());
    g.update(&InputState::new());
    let fossil_id = g.field_pictures.pictures[1].sprite.as_ref().unwrap().id;
    g.native_cancel_field_picture_printer().unwrap();
    assert!(g.field_pictures.mon().is_none());
    assert_eq!(g.field_pictures.fossil(), Some(("KABUTOPS", 15, 3)));
    assert!(g.field_picture_task(Kind::Fossil).is_some());
    assert_eq!(
        g.field_sprite_slots[fossil_id as usize],
        Some(FieldSpriteOwner::Picture(Kind::Fossil))
    );
    g.enter_map("ViridianCity", 10, 10);
    assert!(g.field_pictures.fossil().is_none());
    assert!(
        g.field_pictures.pictures.iter().all(|p| p.sprite.is_none()
            && p.visible_sprite.is_none()
            && p.visible_window.is_none())
    );
    assert!(g.field_picture_task(Kind::Fossil).is_none());
    assert!(
        !g.field_sprite_slots
            .iter()
            .any(|s| matches!(s, Some(FieldSpriteOwner::Picture(_))))
    );
}

#[test]
fn picture_show_keeps_existing_resource_but_each_command_plays_its_own_cry() {
    let mut g = game();
    let mut run = run(ScriptEngine::Legacy, "PictureFixture");
    for species in ["SPECIES_EEVEE", "SPECIES_FLAREON"] {
        assert!(matches!(
            g.execute_script_statement(
                &mut run,
                "showmonpic",
                &[species, "10", "3"],
                None,
                &|_| false
            ),
            ScriptFlow::Continue
        ));
    }
    assert_eq!(g.field_pictures.mon().map(|m| m.0.as_str()), Some("EEVEE"));
    assert_eq!(
        g.sfx
            .recent()
            .iter()
            .filter(|e| e.cry_mode.is_some())
            .map(|e| e.name.as_ref())
            .collect::<Vec<_>>(),
        vec!["EEVEE", "FLAREON"]
    );
    let picture = &g.field_pictures.pictures[0];
    assert_eq!(picture.sprite.as_ref().unwrap().center, (120, 64));
    assert_eq!(picture.window.as_ref().unwrap().origin, (80, 24));
}

#[test]
fn picture_allocates_native_4bpp_bg0_tilemap_and_separate_obj_palette_banks() {
    let mut g = game();
    g.frame_type = 3;
    assert!(g.show_field_mon_picture("EEVEE".into(), 2, 2));
    g.vars.set("VAR_0x8004", 142); // AERODACTYL
    g.vars.set("VAR_0x8005", 15);
    g.vars.set("VAR_0x8006", 3);
    assert!(g.open_museum_fossil_picture());

    // Before VBlank, VRAM BG0 map is still clear while CPU BG0 map has both 10x10 frames.
    assert!(g.field_pictures.vram_bg0_map.iter().all(|&e| e == 0));
    let top_left_mon = g.field_pictures.cpu_bg0_map[2 * 32 + 2];
    assert_eq!(top_left_mon, (u16::from(STD_WINDOW_PALETTE_NUM) << 12) | STD_WINDOW_BASE_TILE_NUM);
    let interior_mon = g.field_pictures.cpu_bg0_map[3 * 32 + 3];
    assert_eq!(interior_mon, (u16::from(PIC_WINDOW_PALETTE_NUM) << 12) | PIC_WINDOW_BASE_BLOCK);

    let (mon_pal, tag, mon_fb, mon_len) = {
        let mon_spr = g.field_pictures.pictures[0].sprite.as_ref().unwrap();
        (mon_spr.palette_num, mon_spr.palette_tag, mon_spr.studio_rgba_fallback.is_none(), mon_spr.tiles_4bpp.len())
    };
    let (fos_pal, fos_len) = {
        let fos_spr = g.field_pictures.pictures[1].sprite.as_ref().unwrap();
        (fos_spr.palette_num, fos_spr.tiles_4bpp.len())
    };
    assert_ne!(mon_pal, FOSSIL_PIC_PAL_NUM, "dynamic mon tag avoids fixed fossil slot 13");
    assert_eq!(fos_pal, FOSSIL_PIC_PAL_NUM, "museum fossil uses OBJ_PLTT_ID(13)");
    assert!(mon_fb, "retail 4bpp mon needs no RGBA fallback");
    assert_eq!(mon_len, 2048);
    assert_eq!(fos_len, 2048);

    // Publish to VBlank and verify PhotoFlash blends BG window with BG coeff and
    // OBJ sprite with OBJ coeff independently.
    g.field_pictures.build_oam();
    g.field_pictures.vblank();
    assert_eq!(g.field_pictures.vram_bg0_map[2 * 32 + 2], top_left_mon);
    let unfaded = draw(&mut g);
    g.start_photo_flash();
    // Advance until BG and OBJ visual coefficients diverge during the flash.
    for _ in 0..8 {
        if let Some(flash) = &g.photo_flash {
            let (bg, obj) = flash.visual_coeffs();
            if bg != obj {
                break;
            }
        }
        g.tick_photo_flash_field();
    }
    let (bg_c, obj_c) = g.photo_flash.as_ref().unwrap().visual_coeffs();
    assert_ne!(bg_c, obj_c, "photo flash exercises independent BG vs OBJ coefficients");
    let flashed = draw(&mut g);
    assert_ne!(flashed, unfaded);

    // Freeing the mon sprite releases its dynamic OBJ palette tag while keeping fossil slot 13.
    assert!(g.field_pictures.obj_palette_tags.contains(&tag));
    g.cancel_field_mon_picture();
    assert!(!g.field_pictures.obj_palette_tags.contains(&tag));
    assert_eq!(g.field_pictures.cpu_bg0_map[2 * 32 + 2], 0, "mon BG0 rect cleared");
    assert_ne!(g.field_pictures.cpu_bg0_map[3 * 32 + 15], 0, "fossil BG0 rect preserved");
}
