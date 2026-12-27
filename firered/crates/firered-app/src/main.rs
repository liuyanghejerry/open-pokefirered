// The platform-specific wiring (window loop, PNG/trace harness) lives here;
// the game modules are declared by lib.rs so the web build (`firered-web`)
// shares the identical FireRedGame + TitleScreen flow. On native the bin
// reaches them through the `firered_app` library target.

use std::path::PathBuf;

use clap::Parser;
use dotzuki_app::{run, GameWindowConfig};
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_engine::render_config::RenderConfig;
use dotzuki_renderer::input::{GbButton, InputState};

#[cfg(test)]
#[path = "tests/input_platform_boot_input_tests.rs"]
mod input_platform_boot_input_tests;
use firered_app::debug_proto;
use firered_app::game::FireRedGame;
use firered_data::{GBA_SCREEN_HEIGHT, GBA_SCREEN_WIDTH};

#[derive(Parser)]
#[command(name = "firered", about = "Pokémon FireRed — Pallet Town overworld")]
struct Cli {
    /// Window scale factor (1-6, default: 3 for GBA resolution).
    #[arg(long, default_value = "3")]
    scale: u32,

    /// Map to load (name from assets/maps/index.json, default: PalletTown).
    #[arg(long, default_value = "PalletTown")]
    map: String,

    /// Headless: render to a PNG and exit (no window).
    #[arg(long)]
    screenshot: Option<PathBuf>,

    /// With --screenshot: simulate this many update frames before capturing.
    #[arg(long, default_value = "0")]
    frames: u32,

    /// With --screenshot: hold a direction while stepping (up/down/left/right).
    #[arg(long)]
    hold: Option<String>,

    /// With --screenshot: show the collision/tile debug overlay.
    #[arg(long)]
    debug: bool,

    /// With --screenshot: skip the top-layer-over-player pass (walk-behind off).
    #[arg(long)]
    skip_top: bool,

    /// With --screenshot: spawn the player at metatile "X,Y".
    #[arg(long)]
    spawn: Option<String>,

    /// With --screenshot: open dialogue with an NPC (face right, press A,
    /// reveal the first page) before capturing.
    #[arg(long)]
    talk: bool,

    /// With --screenshot: open the mart shop (face up, press A).
    #[arg(long)]
    shop: bool,

    /// With --screenshot: open the start menu BAG page.
    #[arg(long)]
    bagmenu: bool,

    /// With --screenshot: open the start menu TRAINER CARD page.
    #[arg(long)]
    card: bool,

    /// With --screenshot: open the POKéDEX's table of contents (the dex is
    /// granted first — a fresh save has none, and the row is gated on it).
    #[arg(long)]
    dex: bool,

    /// With --screenshot: go one row further than `--dex` — the table of
    /// contents' NUMERICAL MODE list.
    #[arg(long)]
    dex_list: bool,

    /// With --screenshot: one more A than `--dex-list` — the mon page of the
    /// list's row N (the ▶ walks down N times first; 0 = No001).
    #[arg(long, num_args = 0..=1, default_missing_value = "0", value_name = "N")]
    dex_mon: Option<usize>,

    /// With --screenshot: one more A than `--dex-mon` — the habitat page of
    /// the same row.
    #[arg(long)]
    dex_area: bool,

    /// With --screenshot + --dex-list: which of the table of contents' rows
    /// to open (numerical, atoz, type, lightest, smallest).
    #[arg(long, value_name = "MODE", default_value = "numerical")]
    dex_order: String,

    /// With --screenshot + --dex: open the habitat page of row N (0 =
    /// GRASSLAND, 1 = FOREST, … the nine habitat rows' own order).
    #[arg(long, value_name = "N", conflicts_with = "dex_list")]
    dex_category: Option<usize>,

    /// With --screenshot + --dex-category: press RIGHT so the habitat page
    /// flips to its next page (M672).
    #[arg(long)]
    dex_flip: bool,

    /// With --screenshot: also write the visible window's per-cell tilemap
    /// entries (one line per 8x8 tile: screen tile, map cell, metatile, tile,
    /// palette, flips) — the port-side half of a cell-by-cell comparison with
    /// the ROM's own BG tilemaps (`tools/mgba/pond_probe.lua`).
    #[arg(long, value_name = "OUT.txt")]
    debug_tilemap: Option<PathBuf>,

    /// With --screenshot: force a battle (Lv2 PIDGEY) and show the action menu.
    #[arg(long)]
    battle: bool,

    /// With --screenshot + --battle: open the move-select list instead of the
    /// action menu.
    #[arg(long)]
    moves: bool,

    /// With --screenshot + --battle: open the bag menu.
    #[arg(long)]
    bag: bool,

    /// With --screenshot + --battle: show the catch-confirmation message.
    #[arg(long)]
    ball: bool,

    /// Run one move's animation script headlessly and write a per-frame
    /// capture into DIR (frame_NNNN.png + meta.json with the SFX plan).
    #[arg(long, value_name = "MOVE,DIR", num_args = 2)]
    move_anim: Option<Vec<String>>,

    /// Audit EVERY move's animation: run the interpreter and write one JSON
    /// {move: {frames, sfx, ...}} — the differential harness's oracle.
    #[arg(long, value_name = "OUT.json")]
    move_anim_audit: Option<PathBuf>,

    /// M571 lifetime audit: for every move, measure how many frames the
    /// declared default-lifetime fallbacks own — once by zeroing every
    /// default at once (the per-move model_share), then once per fallback
    /// template/task (the ranking that decides what to port next).
    #[arg(long, value_name = "OUT.json")]
    move_anim_lifetime_audit: Option<PathBuf>,

    /// Capture the ball-throw frame sequence into DIR: a wild battle, one
    /// POKE_BALL throw with a fixed seed, one PNG per frame plus
    /// meta.json (choreography phases + SFX trigger frames) — the
    /// item-animation-frames capture entry for the differential harness.
    #[arg(long, value_name = "DIR")]
    ball_flow: Option<PathBuf>,

    /// With --screenshot --load PATH: start from the given save file (.json or .sav).
    #[arg(long)]
    load: Option<String>,

    /// With --screenshot --save PATH: write the save file (.json or .sav) before capturing.
    /// With --debug-port --save PATH: where the debug `save` command writes.
    #[arg(long)]
    save: Option<String>,

    /// Import a native 128 KiB GBA .sav/.srm file (write JSON to --save if provided, or validate and exit).
    #[arg(long, value_name = "IN.sav")]
    import_sav: Option<PathBuf>,

    /// Export a save (--load IN.json/.sav, --import-sav IN.sav, or fresh map) to a native 128 KiB GBA .sav file and exit.
    #[arg(long, value_name = "OUT.sav")]
    export_sav: Option<PathBuf>,

    /// Shared directory for multi-instance link / wireless Mystery Gift coordination.
    #[arg(long, value_name = "DIR")]
    link_dir: Option<PathBuf>,

    /// Headless TCP debug server (requires the `debug-server` feature):
    /// command-driven closed-loop mode for the Python regression harness —
    /// no frame advances without a driver command. Implies headless.
    #[arg(long)]
    debug_port: Option<u16>,

    /// With --screenshot: show the Pewter Gym Brock battle menu.
    #[arg(long)]
    gym: bool,

    /// With --screenshot --gym: stop on the battle intro (the leader's
    /// portrait in the enemy slot) instead of skipping to the action menu.
    #[arg(long)]
    gym_intro: bool,

    /// With --screenshot: grant chips of exp to the lead and show the level-up
    /// / learn / evolution banner afterwards (drawn on the menu overlay).
    #[arg(long)]
    levelup: bool,

    /// With --screenshot: open the start menu party-status page.
    #[arg(long)]
    menu: bool,

    /// With --screenshot: render the title screen (NEW GAME/CONTINUE) instead
    /// of the map.
    #[arg(long)]
    title: bool,

    /// With --screenshot: render the boot chain's own screens (the © notice,
    /// src/intro.c) instead of the map.
    #[arg(long)]
    boot: bool,

    /// With --boot: tap buttons on the boot clock — "1750:A,2060:DOWN,2120:A"
    /// (a tap is one frame held, so it reads as the ROM's `JOY_NEW`). Several
    /// buttons on one frame join with '+', e.g. "1750:A+START".
    #[arg(long, value_name = "FRAME:KEY,...")]
    boot_input: Option<String>,

    /// With --boot or --title and --screenshot, capture every display frame
    /// from just before the last scheduled input, including the startup owner.
    #[arg(long, requires = "screenshot")]
    startup_capture: Option<PathBuf>,

    /// With --screenshot: start the new-game cut-scene (controls guide +
    /// Pikachu pages + Oak speech) instead of the overworld.
    #[arg(long)]
    intro: bool,

    /// Run a debug-protocol script (line commands: tap/press/release/hold/
    /// wait/step/state/shot/teleport/seed/newgame/load/note) headlessly and
    /// print the JSONL trace. Use "-" to read the script from stdin.
    #[arg(long)]
    script: Option<String>,

    /// With --script: write the JSONL trace here instead of stdout.
    #[arg(long)]
    trace: Option<PathBuf>,

    /// With --script: start with a CHARMANDER Lv5 lead (the standard
    /// test setup — battles/sight can fire; a fresh save has no party).
    #[arg(long)]
    party: bool,

    /// Compare two JSONL traces by game state and print the first
    /// divergence (record index, frame, differing field paths). Exits 1 if
    /// they differ — the 1:1 comparison entry point.
    #[arg(long, num_args = 2, value_names = ["A", "B"])]
    diff: Option<Vec<PathBuf>>,

    /// With --diff: also compare the per-record framebuffer hash (render
    /// regression mode — cross-engine traces should leave this off).
    #[arg(long)]
    diff_fb: bool,

    /// With --diff: comma-separated st fields to restrict the comparison to
    /// (cross-engine mode, e.g. mid,x,y,money,party against an mGBA trace).
    #[arg(long)]
    diff_fields: Option<String>,
}

fn run_move_anim_audit(out: &PathBuf) {
    // Whole-roster move-animation audit: run every move's decomp script
    // through the interpreter and dump the frame plans (the differential
    // harness recomputes these from the command streams).
    let db = firered_data::move_anims::MoveAnimsDb::shared();
    let mut report = serde_json::Map::new();
    for name in db.move_names() {
        let Some(mut anim) = firered_app::move_anim::MoveAnim::new(db, name, true, false, 0) else {
            continue;
        };
        let mut guard = 0;
        while !anim.is_done() && guard < 2000 {
            anim.tick();
            guard += 1;
        }
        report.insert(
            name.to_string(),
            serde_json::json!({
                "frames": anim.frame,
                "terminated": anim.is_done(),
                "sfx": anim
                    .sfx_log
                    .iter()
                    .map(|e| vec![e.frame as i64, e.song as i64, e.pan as i64])
                    .collect::<Vec<Vec<i64>>>(),
            }),
        );
    }
    let n = report.len();
    std::fs::write(
        out,
        serde_json::to_string_pretty(&serde_json::Value::Object(report)).expect("json"),
    )
    .expect("write audit");
    println!("wrote move-anim audit for {n} moves to {}", out.display());
}

/// Run one move's animation to completion and report its frame count.
fn move_anim_frames(
    db: &firered_data::move_anims::MoveAnimsDb,
    name: &str,
    zero_all: bool,
    zeroed: &[String],
) -> Option<u32> {
    let mut anim = firered_app::move_anim::MoveAnim::new(db, name, true, false, 0)?;
    anim.zero_all_defaults = zero_all;
    anim.zeroed = zeroed.to_vec();
    let mut guard = 0;
    while !anim.is_done() && guard < 2000 {
        anim.tick();
        guard += 1;
    }
    Some(anim.frame)
}

/// M571: how much of each move's planned duration is owned by the declared
/// default lifetimes (the still-guessed sprite/task callbacks). Two questions
/// are answered from the same run set:
///
/// - per move: `frames` with the defaults as declared, `no_default_frames`
///   with *every* default zeroed, and `model_share = (frames -
///   no_default_frames) / frames` — the share of the duration that exists
///   only because of the guess;
/// - per fallback name: the same delta with just that one template/task
///   zeroed, summed over every move that spawns it — the ranking that says
///   which callback to port next (frames owned, not spawn count).
fn run_move_anim_lifetime_audit(out: &PathBuf) {
    let db = firered_data::move_anims::MoveAnimsDb::shared();
    let moves: Vec<&str> = db.move_names().to_vec();

    // Pass 1: baseline + the all-defaults-zeroed counterfactual + the set of
    // fallback names in play.
    let mut base: Vec<(String, u32, u32)> = Vec::new();
    let mut fallbacks: std::collections::BTreeMap<String, (&'static str, usize)> =
        Default::default();
    for name in &moves {
        let Some(frames) = move_anim_frames(db, name, false, &[]) else {
            continue;
        };
        let no_default = move_anim_frames(db, name, true, &[]).unwrap_or(frames);
        let mut anim = firered_app::move_anim::MoveAnim::new(db, name, true, false, 0).expect("anim");
        let mut guard = 0;
        while !anim.is_done() && guard < 2000 {
            anim.tick();
            guard += 1;
        }
        for rec in &anim.spawn_log {
            if rec.default_lifetime {
                let e = fallbacks.entry(rec.name.clone()).or_insert((rec.kind, 0));
                e.1 += 1;
            }
        }
        base.push(((*name).to_string(), frames, no_default));
    }

    // Pass 2: one run per fallback name, zeroing only it.
    let mut per_template: Vec<serde_json::Value> = Vec::new();
    for (tname, (kind, spawns)) in &fallbacks {
        let zeroed = vec![tname.clone()];
        let mut covered = 0i64;
        let mut touched = 0usize;
        for (name, frames, _) in &base {
            let Some(with) = move_anim_frames(db, name, false, &zeroed) else {
                continue;
            };
            let delta = *frames as i64 - with as i64;
            if delta != 0 {
                covered += delta;
                touched += 1;
            }
        }
        per_template.push(serde_json::json!({
            "name": tname,
            "kind": kind,
            "spawns": spawns,
            "moves_touched": touched,
            "covered_frames": covered,
        }));
    }
    per_template.sort_by_key(|v| {
        std::cmp::Reverse(v["covered_frames"].as_i64().unwrap_or(0))
    });

    let mut move_rows: Vec<serde_json::Value> = base
        .iter()
        .map(|(name, frames, no_default)| {
            let model = (*frames).saturating_sub(*no_default);
            let share = if *frames == 0 {
                0.0
            } else {
                (model as f64) / (*frames as f64)
            };
            serde_json::json!({
                "move": name,
                "frames": frames,
                "no_default_frames": no_default,
                "model_frames": model,
                "model_share": (share * 1000.0).round() / 1000.0,
            })
        })
        .collect();
    move_rows.sort_by_key(|v| {
        std::cmp::Reverse(v["model_frames"].as_i64().unwrap_or(0))
    });

    let dominated = move_rows
        .iter()
        .filter(|v| v["model_share"].as_f64().unwrap_or(0.0) > 0.5)
        .count();
    let report = serde_json::json!({
        "meta": {
            "purpose": "how much of each move's planned duration is owned by the declared default lifetimes (un-ported sprite/task callbacks)",
            "definition": "model_share = (frames - no_default_frames) / frames, where no_default_frames runs the same script with every fallback lifetime zeroed; per-template covered_frames zeroes that one fallback only",
            "moves_total": move_rows.len(),
            "fallback_names": per_template.len(),
            "model_dominated_gt50": dominated,
        },
        "templates": per_template,
        "moves": move_rows,
    });
    std::fs::write(
        out,
        serde_json::to_string_pretty(&report).expect("json"),
    )
    .expect("write audit");
    println!(
        "wrote lifetime audit: {} moves, {} fallback names, {} model-dominated (>0.5)",
        report["meta"]["moves_total"],
        report["meta"]["fallback_names"],
        dominated
    );
}

fn run_move_anim_capture(move_name: &str, dir: &PathBuf) {
    // One move's animation, rendered headlessly: a minimal battle backdrop
    // (two battler anchors) with the interpreter's sprites/shake, one PNG
    // per frame plus meta.json.
    let db = firered_data::move_anims::MoveAnimsDb::shared();
    let mut anim = match firered_app::move_anim::MoveAnim::new(db, move_name, true, false, 0) {
        Some(a) => a,
        None => {
            eprintln!("move {move_name} has no animation script");
            std::process::exit(1);
        }
    };
    std::fs::create_dir_all(dir).expect("create move-anim dir");

    let mut fb = FrameBuffer::new(
        RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT),
        Rgba::BLACK,
    );
    let mut frames = Vec::new();
    let bg = Rgba::rgb(0xF8, 0xF0, 0xE0);
    while !anim.is_done() && anim.frame < 2000 {
        anim.tick();
        fb.clear(bg);
        draw_capture_anchor(&mut fb, 200, 44, Rgba::rgb(0x90, 0xB0, 0x68));
        draw_capture_anchor(&mut fb, 64, 118, Rgba::rgb(0x68, 0x90, 0xB0));
        let (edx, edy, pdx, pdy) = anim.mon_shake();
        let (ldx, ldy, lpdx, lpdy) = anim.mon_sprite_offsets();
        draw_capture_anchor(
            &mut fb,
            (200 + edx + ldx) as usize,
            (44 + edy + ldy) as usize,
            Rgba::rgb(0x78, 0x98, 0x50),
        );
        draw_capture_anchor(
            &mut fb,
            (64 + pdx + lpdx) as usize,
            (118 + pdy + lpdy) as usize,
            Rgba::rgb(0x50, 0x78, 0x98),
        );
        let gfx = firered_data::move_anim_gfx::MoveAnimGfx::shared();
        for sp in anim.sprites() {
            let side = sp.anchor_override.unwrap_or(sp.side);
            let (cx, cy): (i32, i32) = if side as i32 == firered_app::move_anim::ANIM_TARGET {
                (200, 44)
            } else {
                (64, 118)
            };
            let (x, y) = (cx + sp.x as i32, cy + sp.y as i32);
            match sp.kind {
                firered_app::move_anim::SpriteKind::HitSplat
                | firered_app::move_anim::SpriteKind::Particle => {
                    if !firered_app::battle::draw_anim_sprite(&mut fb, gfx, sp, x, y) {
                        let c = Rgba::rgb(
                            (sp.tag as u8).wrapping_mul(37).max(0x60),
                            (sp.tag as u8).wrapping_mul(73).max(0x50),
                            (sp.tag as u8).wrapping_mul(101).max(0x50),
                        );
                        for dy in -1i32..=1 {
                            for dx in -1i32..=1 {
                                if dx.abs() + dy.abs() <= 1 {
                                    let (px, py) = (x + dx, y + dy);
                                    if (0..GBA_SCREEN_WIDTH as i32).contains(&px)
                                        && (0..GBA_SCREEN_HEIGHT as i32).contains(&py)
                                    {
                                        fb.set_pixel(px as u32, py as u32, c);
                                    }
                                }
                            }
                        }
                    }
                }
                firered_app::move_anim::SpriteKind::MonMove => {}
            }
        }
        let path = dir.join(format!("frame_{:04}.png", anim.frame - 1));
        fb.save_png(&path).expect("save frame");
        frames.push(path.file_name().unwrap().to_string_lossy().to_string());
    }
    let meta = serde_json::json!({
        "move": move_name,
        "frames": frames,
        "total_frames": anim.frame,
        "sfx": anim
            .sfx_log
            .iter()
            .map(|e| vec![e.frame as i64, e.song as i64, e.pan as i64])
            .collect::<Vec<Vec<i64>>>(),
    });
    std::fs::write(
        dir.join("meta.json"),
        serde_json::to_string_pretty(&meta).expect("json"),
    )
    .expect("write meta");
    println!(
        "wrote {} frames of {} to {}",
        frames.len(),
        move_name,
        dir.display()
    );
}

fn draw_capture_anchor(
    fb: &mut FrameBuffer,
    cx: usize,
    cy: usize,
    c: Rgba,
) {
    for dy in -16i32..=15 {
        for dx in -16i32..=15 {
            let (px, py) = (cx as i32 + dx, cy as i32 + dy);
            if (0..GBA_SCREEN_WIDTH as i32).contains(&px) && (0..GBA_SCREEN_HEIGHT as i32).contains(&py) {
                fb.set_pixel(px as u32, py as u32, c);
            }
        }
    }
}

fn main() {
    env_logger::init();

    let cli = Cli::parse();
    if let Some(ref ldir) = cli.link_dir {
        let _ = std::fs::create_dir_all(ldir);
        let abs = ldir.canonicalize().unwrap_or_else(|_| ldir.clone());
        std::env::set_var("FIRERED_LINK_DIR", abs);
    }

    if let Some(out) = &cli.move_anim_audit {
        run_move_anim_audit(out);
        return;
    }
    if let Some(out) = &cli.move_anim_lifetime_audit {
        run_move_anim_lifetime_audit(out);
        return;
    }
    if let Some(args) = &cli.move_anim {
        let mut it = args.iter();
        let mv = it.next().expect("move name");
        let dir = PathBuf::from(it.next().expect("capture dir"));
        run_move_anim_capture(mv, &dir);
        return;
    }

    if cli.import_sav.is_some() || cli.export_sav.is_some() {
        run_sav_convert(&cli);
        return;
    }

    if let Some(paths) = &cli.diff {
        run_trace_diff(&cli, paths);
        return;
    }

    #[cfg(feature = "debug-server")]
    if let Some(port) = cli.debug_port {
        run_debug_server(&cli, port);
        return;
    }
    #[cfg(not(feature = "debug-server"))]
    if cli.debug_port.is_some() {
        eprintln!("--debug-port requires building with `--features debug-server`.");
        std::process::exit(2);
    }

    if let Some(script_path) = &cli.script {
        run_script(&cli, script_path);
        return;
    }

    // --ball-flow implies the screenshot path (it needs the scripted
    // battle setup, not the window loop).
    let screenshot_path = cli
        .screenshot
        .clone()
        .or_else(|| cli.ball_flow.as_ref().map(|dir| dir.join("ball_flow_entry.png")));
    if let Some(path) = screenshot_path {
        run_screenshot(&cli, &path);
        return;
    }

    // Window creation/event handling stays on the process's main thread.
    run_windowed(&cli);
}

// Keep mode-local game/screen values out of the dispatcher frame. Without
// these call boundaries, native debug builds reserve every mode's large
// temporaries before even parsing --help, exceeding Linux's default stack.
#[inline(never)]
fn run_sav_convert(cli: &Cli) {
    let state = if let Some(in_sav) = &cli.import_sav {
        let bytes = std::fs::read(in_sav).unwrap_or_else(|e| {
            eprintln!("cannot read {}: {e}", in_sav.display());
            std::process::exit(1);
        });
        firered_data::SaveState::from_gba_sav_bytes(&bytes).unwrap_or_else(|e| {
            eprintln!("invalid GBA .sav {}: {e}", in_sav.display());
            std::process::exit(1);
        })
    } else if let Some(load_path) = &cli.load {
        let g = FireRedGame::load_from_file(std::path::Path::new(load_path)).unwrap_or_else(|e| {
            eprintln!("failed to load {load_path}: {e}");
            std::process::exit(1);
        });
        g.to_save()
    } else {
        let g = FireRedGame::new(&cli.map).unwrap_or_else(|e| {
            eprintln!("Unknown map '{e}'");
            std::process::exit(1);
        });
        g.to_save()
    };

    if let Some(save_path) = &cli.save {
        let p = std::path::Path::new(save_path);
        if firered_app::storage::is_binary_gba_sav_path(p) {
            let existing = std::fs::read(p).ok();
            let out = state.write_gba_sav_slot(existing.as_deref());
            std::fs::write(p, out).unwrap_or_else(|e| {
                eprintln!("cannot write {save_path}: {e}");
                std::process::exit(1);
            });
        } else {
            std::fs::write(p, state.to_json()).unwrap_or_else(|e| {
                eprintln!("cannot write {save_path}: {e}");
                std::process::exit(1);
            });
        }
    }
    if let Some(out_sav) = &cli.export_sav {
        let existing = std::fs::read(out_sav).ok();
        let out = state.write_gba_sav_slot(existing.as_deref());
        std::fs::write(out_sav, out).unwrap_or_else(|e| {
            eprintln!("cannot write {}: {e}", out_sav.display());
            std::process::exit(1);
        });
    }
    println!(
        "OK map={} pos=({},{}) player={} party={}",
        state.map,
        state.x,
        state.y,
        state.player_name,
        state.party.len()
    );
}

#[inline(never)]
fn run_trace_diff(cli: &Cli, paths: &[PathBuf]) {
    // Trace differ: pure file comparison, no game boot needed.
    let read = |p: &PathBuf| -> Vec<serde_json::Value> {
        let raw = std::fs::read_to_string(p)
            .unwrap_or_else(|e| {
                eprintln!("cannot read {}: {e}", p.display());
                std::process::exit(2);
            });
        raw.lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| serde_json::from_str(l).expect("trace line is JSON"))
            .collect()
    };
    let fields: Vec<String> = cli
        .diff_fields
        .as_deref()
        .map(|f| f.split(',').map(str::trim).filter(|s| !s.is_empty()).map(String::from).collect())
        .unwrap_or_default();
    let report = debug_proto::diff_traces(&read(&paths[0]), &read(&paths[1]), cli.diff_fb, &fields);
    if report.equal {
        println!("traces identical ({} records)", read(&paths[0]).len());
        std::process::exit(0);
    }
    println!(
        "DIVERGE record {} (frame {:?}){}",
        report.first_record.unwrap_or(0),
        report.frame,
        if report.length_mismatch { " [length mismatch]" } else { "" }
    );
    for p in &report.paths {
        println!("  ~ {p}");
    }
    std::process::exit(1);
}

#[cfg(feature = "debug-server")]
#[inline(never)]
fn run_debug_server(cli: &Cli, port: u16) {
    // Headless command-driven debug mode (M356): build the game, wire
    // the save target, and hand over to the TCP loop. `--load` boots
    // from a save file (restart-persistence checks); `--party` seeds
    // the standard CHARMANDER test lead like the --script mode.
    let game = if let Some(sp) = &cli.load {
        firered_app::game::FireRedGame::load_from_file(std::path::Path::new(sp)).unwrap_or_else(|e| {
            eprintln!("failed to load {sp}: {e}");
            std::process::exit(1);
        })
    } else {
        let mut g = FireRedGame::new(&cli.map).unwrap_or_else(|e| {
            eprintln!("Unknown map '{e}'");
            std::process::exit(1);
        });
        if cli.party {
            let dex = firered_data::Pokedex::load();
            g.party.push(firered_data::Mon::new(
                &dex,
                "CHARMANDER",
                5,
                &["SCRATCH", "GROWL"],
            ));
        }
        g
    };
    let mut game = game;
    game.debug_harness.save_path = cli.save.as_ref().map(std::path::PathBuf::from);
    if let Err(e) = firered_app::debug_srv::run_headless_debug(game, port) {
        eprintln!("debug server error: {e}");
        std::process::exit(1);
    }
}

#[inline(never)]
fn run_script(cli: &Cli, script_path: &str) {
    // Headless scripted replay -> JSONL state trace (M264 debug protocol).
    let script = if script_path == "-" {
        use std::io::Read;
        let mut s = String::new();
        std::io::stdin().read_to_string(&mut s).expect("stdin readable");
        s
    } else {
        std::fs::read_to_string(script_path)
            .unwrap_or_else(|e| {
                eprintln!("cannot read script {script_path}: {e}");
                std::process::exit(2);
            })
    };
    let mut game = FireRedGame::new(&cli.map).unwrap_or_else(|e| {
        eprintln!("Unknown map '{}': {e}.", cli.map);
        std::process::exit(1);
    });
    if cli.party {
        let dex = firered_data::Pokedex::load();
        game.party.push(firered_data::Mon::new(
            &dex,
            "CHARMANDER",
            5,
            &["SCRATCH", "GROWL"],
        ));
    }
    let recs = debug_proto::run_script(&mut game, &script).unwrap_or_else(|e| {
        eprintln!("script error: {e}");
        std::process::exit(2);
    });
    let mut out = String::new();
    for r in &recs {
        out.push_str(&r.to_string());
        out.push('\n');
    }
    match &cli.trace {
        Some(path) => {
            std::fs::write(path, out).unwrap_or_else(|e| {
                eprintln!("cannot write {}: {e}", path.display());
                std::process::exit(2);
            });
            eprintln!("{} records -> {}", recs.len(), path.display());
        }
        None => print!("{out}"),
    }
}

#[inline(never)]
fn run_screenshot(cli: &Cli, path: &PathBuf) {
    if let Some(sp) = &cli.load {
        return run_loaded_screenshot(sp, path);
    }
    if cli.boot {
        return run_boot_screenshot(cli, path);
    }
    if cli.title {
        return run_title_screenshot(cli, path);
    }
    screenshot(
        &path,
        &cli.map,
        cli.frames,
        cli.hold.as_deref(),
        cli.debug,
        cli.skip_top,
        cli.spawn.as_deref(),
        cli.talk,
        cli.shop,
        cli.bagmenu,
        cli.card,
        cli.dex || cli.dex_list || cli.dex_mon.is_some() || cli.dex_area || cli.dex_category.is_some(),
        cli.dex_order.as_str(),
        cli.dex_category,
        cli.dex_flip,
        cli.dex_list || cli.dex_mon.is_some() || cli.dex_area,
        cli.dex_mon.or(cli.dex_area.then_some(0)),
        cli.dex_area,
        cli.debug_tilemap.as_deref(),
        cli.battle,
        cli.moves,
        cli.bag,
        cli.ball,
        cli.levelup,
        cli.menu,
        cli.gym,
        cli.gym_intro,
        cli.intro,
        cli.save.as_deref(),
        cli.ball_flow.as_ref(),
    );
}

#[inline(never)]
fn run_loaded_screenshot(sp: &str, path: &PathBuf) {
    match firered_app::game::FireRedGame::load_from_file(std::path::Path::new(sp)) {
        Ok(mut game) => {
            let mut fb = FrameBuffer::new(
                RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT),
                Rgba::BLACK,
            );
            game.draw(&mut fb);
            return finish_screenshot(&path, &fb);
        }
        Err(e) => {
            eprintln!("failed to load {}: {e}", sp);
            std::process::exit(1);
        }
    }
}

#[inline(never)]
fn run_boot_screenshot(cli: &Cli, path: &PathBuf) {
    run_startup_screenshot(cli, path, false);
}

#[inline(never)]
fn run_title_screenshot(cli: &Cli, path: &PathBuf) {
    run_startup_screenshot(cli, path, true);
}

// Keep the persistent owner small in both the CLI and the real window loop.
// Large Game/Title construction and ownership handoffs live in cold callees;
// they must not reserve their temporary stack slots while Game is updating.
#[inline(never)]
fn run_startup_screenshot(cli: &Cli, path: &PathBuf, from_title: bool) {
    use std::io::Write;
    let mut root = match firered_app::boot::Root::for_map(&cli.map, from_title) {
        Ok(root) => root,
        Err(e) => {
            eprintln!("Unknown map '{}': {}.", cli.map, e);
            std::process::exit(1);
        }
    };
    let taps = match cli.boot_input.as_deref() {
        Some(spec) => parse_boot_input(spec),
        None => BootInput { frames: Vec::new() },
    };
    let mut input = InputState::new();
    let mut fb = FrameBuffer::new(
        RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT),
        Rgba::BLACK,
    );
    let mut capture = cli.startup_capture.as_ref().map(|dir| {
        std::fs::create_dir_all(dir).expect("create startup capture directory");
        let trace = std::fs::File::create(dir.join("frames.jsonl")).expect("create startup trace");
        (dir, std::io::BufWriter::new(trace))
    });
    let capture_from = taps.frames.len().saturating_sub(2).max(1) as u32;
    for frame in 1..=cli.frames {
        input.begin_frame();
        input.set_from_bitmask(taps.at(frame));
        root.tick(&input);
        if let Some((dir, trace)) = capture.as_mut().filter(|_| frame >= capture_from) {
            let state = match &root {
                firered_app::boot::Root::Boot(_) => String::from(r#"{"scene":"boot"}"#),
                firered_app::boot::Root::Title(t) => t.runtime_debug_snapshot_json(),
            };
            writeln!(trace, r#"{{"frame":{frame},"state":{state}}}"#).expect("write startup trace");
            root.draw_frame(&mut fb);
            fb.save_png(&dir.join(format!("{frame}.png"))).expect("capture startup frame");
        }
    }
    if let Some((_, mut trace)) = capture { trace.flush().expect("flush startup trace"); }
    root.draw_frame(&mut fb);
    finish_screenshot(path, &fb);
}

// Audio setup remains before BootScreens::new, just as in run_windowed.
#[inline(never)]
fn new_window_root(map: &str) -> Result<firered_app::boot::Root, String> {
    #[cfg_attr(not(feature = "audio"), allow(unused_mut))]
    let mut game = FireRedGame::new(map)?;
    #[cfg(feature = "audio")]
    println!("audio: {}", game.enable_audio());
    Ok(firered_app::boot::Root::new(game))
}

#[inline(never)]
fn run_windowed(cli: &Cli) {
    let config = GameWindowConfig {
        title: "Pokémon FireRed — Pallet Town".to_string(),
        scale: cli.scale,
        resizable: true,
        width: GBA_SCREEN_WIDTH,
        height: GBA_SCREEN_HEIGHT,
    };

    let root = match new_window_root(&cli.map) {
        Ok(root) => root,
        Err(e) => {
            eprintln!("Unknown map '{}': {}.\nAvailable: {:?}", cli.map, e, firered_data::GameMap::available());
            std::process::exit(1);
        }
    };
    match run(config, root) {
        Ok(()) => println!("FireRed overworld exited normally"),
        Err(e) => eprintln!("Error: {}", e),
    }
}

/// Copy a w×h crop from an RGBA buffer (row stride `sw`) to (ox,oy), skipping
/// Animated FireRed title flames: a row of 16x16 sprites along the bottom edge,
/// Bottom-centre "©2004 GAME FREAK inc." line (the © glyph is not in the
/// Headless render harness for visual verification.
#[inline(never)]
fn screenshot(
    path: &PathBuf,
    map_name: &str,
    frames: u32,
    hold: Option<&str>,
    debug: bool,
    skip_top: bool,
    spawn: Option<&str>,
    talk: bool,
    shop: bool,
    bagmenu: bool,
    card: bool,
    dex: bool,
    dex_order: &str,
    dex_category: Option<usize>,
    dex_flip: bool,
    dex_list: bool,
    dex_mon: Option<usize>,
    dex_area: bool,
    debug_tilemap: Option<&std::path::Path>,
    battle: bool,
    moves: bool,
    bag: bool,
    #[allow(unused)] // consumed via the battle screenshot path
    ball: bool,
    levelup: bool,
    menu: bool,
    gym: bool,
    gym_intro: bool,
    intro: bool,
    save_to: Option<&str>,
    ball_flow: Option<&PathBuf>,
) {
    let mut game = FireRedGame::new(map_name).unwrap_or_else(|e| {
        eprintln!("Unknown map '{map_name}': {e}.\nAvailable: {:?}", firered_data::GameMap::available());
        std::process::exit(1);
    });
    if intro {
        game.start_intro();
    }
    game.overlay_top = !skip_top;
    if let Some(s) = spawn {
        if let Some((x, y)) = s.split_once(',') {
            if let (Ok(x), Ok(y)) = (x.trim().parse(), y.trim().parse()) {
                game.teleport(x, y);
            }
        }
    }
    let mut input = InputState::new();

    let held = hold.and_then(|h| match h.to_ascii_lowercase().as_str() {
        "up" => Some(GbButton::Up),
        "down" => Some(GbButton::Down),
        "left" => Some(GbButton::Left),
        "right" => Some(GbButton::Right),
        _ => None,
    });
    if debug {
        // Toggle the overlay once via a Select just-press.
        input.begin_frame();
        input.press(GbButton::Select);
        game.update(&input);
        input.release(GbButton::Select);
    }
    if let Some(b) = held {
        input.press(b);
    }
    for _ in 0..frames {
        input.begin_frame();
        game.update(&input);
    }
    if talk {
        // Face right, press A, let the typewriter reveal the whole page.
        input.release(GbButton::Up);
        input.release(GbButton::Down);
        input.release(GbButton::Left);
        input.press(GbButton::Right);
        input.begin_frame();
        game.update(&input);
        input.release(GbButton::Right);
        input.begin_frame();
        input.press(GbButton::A);
        game.update(&input);
        input.release(GbButton::A);
        for _ in 0..600 {
            input.begin_frame();
            game.update(&input);
        }
        // Leave the first page fully typed (continue arrow showing).
    }
    if shop {
        // Face up and press A on the clerk: shop opens with the stock list.
        input.release(GbButton::Up);
        input.release(GbButton::Down);
        input.release(GbButton::Left);
        input.press(GbButton::Up);
        input.begin_frame();
        game.update(&input);
        input.release(GbButton::Up);
        input.begin_frame();
        input.press(GbButton::A);
        game.update(&input);
        input.release(GbButton::A);
        input.begin_frame();
        game.update(&input);
    }

    if bagmenu {
        // Start menu -> BAG page (Down once, A).
        input.release(GbButton::Up);
        input.release(GbButton::Down);
        input.release(GbButton::Left);
        input.release(GbButton::Right);
        input.begin_frame();
        input.press(GbButton::Start);
        game.update(&input);
        input.release(GbButton::Start);
        input.begin_frame();
        input.press(GbButton::Down);
        game.update(&input);
        input.release(GbButton::Down);
        input.begin_frame();
        input.press(GbButton::A);
        game.update(&input);
        input.release(GbButton::A);
        input.begin_frame();
        game.update(&input);
    }

    if card {
        // The reference frame's own fixture (`tools/mgba/card_probe.lua`'s
        // savestate): name AAAAAAA, IDNo.11291, ₽3000, 0:01 — so a pixel
        // comparison sees the rendering, not the save data.
        game.player_name = "AAAAAAA".to_string();
        game.trainer_id = 11291;
        game.money = 3000;
        game.play_frames = 60 * 60;
        // Start menu -> PLAYER (TRAINER CARD) page: Down x3, A. The menu's
        // own entry (fade-out, black hold, fade-in) ignores input while it
        // runs, so let it finish before the cursor walks.
        input.release(GbButton::Up);
        input.release(GbButton::Down);
        input.release(GbButton::Left);
        input.release(GbButton::Right);
        input.begin_frame();
        input.press(GbButton::Start);
        game.update(&input);
        input.release(GbButton::Start);
        for _ in 0..90 {
            input.begin_frame();
            game.update(&input);
        }
        for _ in 0..3 {
            input.begin_frame();
            input.press(GbButton::Down);
            game.update(&input);
            input.release(GbButton::Down);
            for _ in 0..10 {
                input.begin_frame();
                game.update(&input);
            }
        }
        input.begin_frame();
        input.press(GbButton::A);
        game.update(&input);
        input.release(GbButton::A);
        for _ in 0..120 {
            input.begin_frame();
            game.update(&input);
        }
    }

    if dex {
        // Start menu -> POKéDEX (the first row). The row is gated on the
        // flag (`got_pokedex`), so grant it before opening; then idle long
        // enough for the screen's own entry animation to settle.
        if !game.story_flags.iter().any(|f| f == "got_pokedex") {
            game.story_flags.push("got_pokedex".into());
        }
        // The reference capture's own fixture (`tools/mgba/dex_probe.lua`):
        // national dex 1, 2, 3, 10, 13, 16, 19, 21, 29 and 32 seen *and*
        // caught — every one of them a grassland or forest species, which is
        // what leaves the other seven habitats greyed out on the frame.
        const PROBE_SPECIES: [&str; 10] = [
            "BULBASAUR",
            "IVYSAUR",
            "VENUSAUR",
            "CATERPIE",
            "WEEDLE",
            "PIDGEY",
            "RATTATA",
            "SPEAROW",
            "NIDORAN_F",
            "NIDORAN_M",
        ];
        for sp in PROBE_SPECIES {
            if !game.dex_seen.iter().any(|s| s == sp) {
                game.dex_seen.push(sp.to_string());
            }
            if !game.dex_caught.iter().any(|s| s == sp) {
                game.dex_caught.push(sp.to_string());
            }
        }
        input.release(GbButton::Up);
        input.release(GbButton::Down);
        input.release(GbButton::Left);
        input.release(GbButton::Right);
        input.begin_frame();
        input.press(GbButton::Start);
        game.update(&input);
        input.release(GbButton::Start);
        // The START menu's own entry (fade-out, black hold, fade-in) ignores
        // input while it runs, so let it finish before the A press.
        for _ in 0..120 {
            input.begin_frame();
            game.update(&input);
        }
        input.begin_frame();
        input.press(GbButton::A);
        game.update(&input);
        input.release(GbButton::A);
        for _ in 0..240 {
            input.begin_frame();
            game.update(&input);
        }
        if let Some(category) = dex_category {
            // The habitat rows sit behind the toc's first heading block: the
            // ▶ walks `category + 1` rows down (NUMERICAL MODE first, then the
            // nine habitats).
            for _ in 0..=category {
                input.begin_frame();
                input.press(GbButton::Down);
                game.update(&input);
                input.release(GbButton::Down);
                input.begin_frame();
                game.update(&input);
            }
            input.begin_frame();
            input.press(GbButton::A);
            game.update(&input);
            input.release(GbButton::A);
            for _ in 0..140 {
                input.begin_frame();
                game.update(&input);
            }
            if dex_flip {
                input.begin_frame();
                input.press(GbButton::Right);
                game.update(&input);
                input.release(GbButton::Right);
                // The same `--frames` value then drives the flip's own
                // frames (the warm-up loop above ran before the presses).
                for _ in 0..frames {
                    input.begin_frame();
                    game.update(&input);
                }
            }
        }
        if dex_list {
            // Walk the contents' ▶ down to the wanted row first (rows 1..14
            // are the six that have a list behind them, in `DEX_TOC_ROWS`
            // order), then A opens it.
            let row = match dex_order {
                "atoz" => 11,
                "type" => 12,
                "lightest" => 13,
                "smallest" => 14,
                _ => 0,
            };
            for _ in 0..row {
                input.begin_frame();
                input.press(GbButton::Down);
                game.update(&input);
                input.release(GbButton::Down);
                input.begin_frame();
                game.update(&input);
            }
            input.begin_frame();
            input.press(GbButton::A);
            game.update(&input);
            input.release(GbButton::A);
            for _ in 0..120 {
                input.begin_frame();
                game.update(&input);
            }
        }
        if let Some(row) = dex_mon {
            // And one more on the list's own row (No001 by default; caught in
            // the fixture) opens the mon page.
            for _ in 0..row {
                input.begin_frame();
                input.press(GbButton::Down);
                game.update(&input);
                input.release(GbButton::Down);
                input.begin_frame();
                game.update(&input);
            }
            input.begin_frame();
            input.press(GbButton::A);
            game.update(&input);
            input.release(GbButton::A);
            for _ in 0..120 {
                input.begin_frame();
                game.update(&input);
            }
            if dex_area {
                // And one more on the mon page opens its habitat page.
                input.begin_frame();
                input.press(GbButton::A);
                game.update(&input);
                input.release(GbButton::A);
                for _ in 0..120 {
                    input.begin_frame();
                    game.update(&input);
                }
            }
        }
    }

    if battle {
        // Force a wild PIDGEY, skip the intro to the action menu.
        input.release(GbButton::Up);
        input.release(GbButton::Down);
        input.release(GbButton::Left);
        input.release(GbButton::Right);
        game.pending_encounter = Some(("PIDGEY".to_string(), 2));
        // The encounter plays its 33-frame blink (M270 EncounterIntro) before
        // the battle screen exists; idle through it, then a frame to build.
        for _ in 0..40 {
            input.begin_frame();
            game.update(&input);
        }
        input.begin_frame();
        input.press(GbButton::A);
        game.update(&input); // intro -> menu
        input.release(GbButton::A);
        if moves && !bag {
            // FIGHT -> move-select list.
            input.begin_frame();
            input.press(GbButton::A);
            game.update(&input);
            input.release(GbButton::A);
        }
        if bag {
            // BAG menu.
            input.begin_frame();
            input.press(GbButton::Down);
            game.update(&input);
            input.release(GbButton::Down);
            input.begin_frame();
            input.press(GbButton::A);
            game.update(&input);
            input.release(GbButton::A);
        }
    }
    if let Some(dir) = ball_flow {
        // item-animation-frames capture: wild battle → one POKE_BALL throw
        // (fixed seed) → one PNG per frame + meta.json. The differential
        // harness compares this against the ROM-side reference sequence.
        std::fs::create_dir_all(dir).expect("create ball-flow dir");
        input.release(GbButton::Up);
        input.release(GbButton::Down);
        input.release(GbButton::Left);
        input.release(GbButton::Right);
        // Only a ball in the bag, so the first slot is the throw.
        game.bag.slots = vec![("POKE_BALL".into(), 5)];
        game.pending_encounter = Some(("RATTATA".to_string(), 2));
        // The encounter blink (33 frames) builds the battle; its intro — the
        // ball tray, the healthbox slide-in — runs on its own for a while and
        // then takes A presses to page through to the action menu (the same
        // drive the visual oracle uses).
        let idle = InputState::new();
        for _ in 0..900 {
            game.update(&idle);
            if game.battle.is_some() {
                break;
            }
        }
        let phase = |g: &firered_app::game::FireRedGame| {
            g.battle.as_ref().map(|b| b.debug_phase()).unwrap_or("none")
        };
        for _ in 0..40 {
            game.update(&idle);
            if phase(&game) == "menu" {
                break;
            }
        }
        for _ in 0..40 {
            if phase(&game) == "menu" {
                break;
            }
            input.begin_frame();
            input.press(GbButton::A);
            game.update(&input);
            input.release(GbButton::A);
            for _ in 0..10 {
                game.update(&idle);
            }
        }
        // BAG menu, then throw the first POKE_BALL.
        input.begin_frame();
        input.press(GbButton::Down);
        game.update(&input);
        input.release(GbButton::Down);
        input.begin_frame();
        input.press(GbButton::A);
        game.update(&input);
        input.release(GbButton::A);
        // Throw the first POKE_BALL.
        input.begin_frame();
        input.press(GbButton::A);
        game.update(&input);
        input.release(GbButton::A);
        let meta = firered_app::battle::debug_ball_flow_meta(&game);
        let mut frame_no = 0u32;
        let mut frame_files = Vec::new();
        let mut out = FrameBuffer::new(
            RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT),
            Rgba::BLACK,
        );
        loop {
            let has_anim = game
                .battle
                .as_ref()
                .and_then(|b| b.ball_anim.as_ref())
                .is_some();
            if !has_anim {
                break;
            }
            game.draw(&mut out);
            let path = dir.join(format!("frame_{frame_no:04}.png"));
            out.save_png(&path).expect("save frame");
            frame_files.push(format!("frame_{frame_no:04}.png"));
            frame_no += 1;
            let done = game
                .battle
                .as_ref()
                .and_then(|b| b.ball_anim.as_ref())
                .map(|a| a.is_done())
                .unwrap_or(true);
            game.update(&idle);
            if done {
                break;
            }
        }
        // One more frame with the result text showing.
        game.draw(&mut out);
        let path = dir.join(format!("frame_{frame_no:04}.png"));
        out.save_png(&path).expect("save final frame");
        frame_files.push(format!("frame_{frame_no:04}.png"));
        let meta = serde_json::json!({
            "frames": frame_files,
            "choreo": meta.0,
            "sfx": meta.1,
        });
        std::fs::write(
            dir.join("meta.json"),
            serde_json::to_string_pretty(&meta).expect("meta json"),
        )
        .expect("write meta");
        println!("wrote {} frames to {}", frame_files.len(), dir.display());
        return;
    }

    if menu {
        input.begin_frame();
        input.press(GbButton::Start);
        game.update(&input);
        input.release(GbButton::Start);
        input.begin_frame();
        input.press(GbButton::A); // POKéMON -> party page
        game.update(&input);
        input.release(GbButton::A);
    }

    if gym {
        // Start a Brock trainer battle and land on the action menu.
        let db = firered_data::TrainerDb::load();
        let mons = db.build_party(&firered_data::Pokedex::load(), "LEADER_BROCK");
        let mut b = firered_app::battle::Battle::new_trainer(
            &firered_data::Pokedex::load(),
            game.party.clone(),
            mons,
            "BROCK".into(),
            0xABCDEF,
        );
        input.release(GbButton::Up);
        input.release(GbButton::Down);
        input.release(GbButton::Left);
        input.release(GbButton::Right);
        b.bag = game.bag.clone();
        // A gym leader battle: BATTLE_TERRAIN_LEADER for the screen, and the
        // leader's roster portrait for the intro (battle_bg.c:32).
        b.terrain = firered_data::BattleTerrain::Leader.id();
        b.trainer_pic = db.get("LEADER_BROCK").and_then(|t| t.pic.clone());
        game.battle = Some(Box::new(b));
        if !gym_intro {
            // Skip the intro to the menu.
            input.begin_frame();
            input.press(GbButton::A);
            game.update(&input);
            input.release(GbButton::A);
        }
    }

    if levelup {
        // The level-up capture: a fainted PIDGEY's exp, granted the way a
        // battle's own `Cmd_getexp` does it (M824 shares the settlement with
        // the battle engines) — twice, so the levels stack for the shot.
        let dex = firered_data::Pokedex::load();
        let growth = firered_data::Growth::load();
        let yield_ = dex.species("PIDGEY").map(|s| s.ev_yield).unwrap_or([0; 6]);
        let base = dex
            .species("PIDGEY")
            .map(|s| growth.exp_gain(s.exp_yield, 30))
            .unwrap_or(0);
        for _ in 0..2 {
            let awards = firered_data::battle::exp_awards(
                &game.party,
                base,
                &[0usize],
                false,
            );
            for award in awards {
                let macho =
                    game.party[award.slot].held_item.as_deref() == Some("MACHO_BRACE");
                let mon = &mut game.party[award.slot];
                firered_data::growth::gain_evs_with_pokerus(&mut mon.evs, &yield_, macho, mon.pokerus);
                let _ = growth.grant_exp(&mut game.party[award.slot], award.gained, &dex);
            }
        }
    }

    if let Some(sp) = save_to {
        match game.save_to_file(std::path::Path::new(sp)) {
            Ok(()) => println!("saved {}", sp),
            Err(e) => eprintln!("failed to save {sp}: {e}"),
        }
    }

    let mut fb = FrameBuffer::new(
        RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT),
        Rgba::BLACK,
    );
    game.draw(&mut fb);
    if let Some(out) = debug_tilemap {
        if let Err(e) = std::fs::write(out, game.debug_tilemap()) {
            eprintln!("failed to write {}: {e}", out.display());
            std::process::exit(1);
        }
        println!("wrote {}", out.display());
    }
    finish_screenshot(path, &fb);
}

/// `--boot-input` 的排班表：每个开机帧按住哪些键。
struct BootInput {
    /// 长度 = 最后一个按键帧 + 1；`mask` 是 `GbButton::bit_mask` 的或。
    frames: Vec<u16>,
}

impl BootInput {
    fn at(&self, frame: u32) -> u16 {
        self.frames.get(frame as usize).copied().unwrap_or(0)
    }
}

/// `"1750:A,2060:DOWN,2120:A"` → 排班表。同一帧多个键用 `+` 连
/// （`"1750:A+START"`）。空串 = 什么都不按；任何一格读不出来就报错退出（和
/// CLI 其它参数一个风格）。
fn parse_boot_input(spec: &str) -> BootInput {
    let mut frames: Vec<u16> = Vec::new();
    for item in spec.split(',') {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        let Some((frame, keys)) = item.split_once(':') else {
            eprintln!("--boot-input: '{item}' is not FRAME:KEY (e.g. 1750:A).");
            std::process::exit(1);
        };
        let Ok(frame) = frame.trim().parse::<usize>() else {
            eprintln!("--boot-input: '{frame}' is not a frame number.");
            std::process::exit(1);
        };
        if frame == 0 {
            eprintln!("--boot-input: frames are 1-based; '{item}' asks for frame 0.");
            std::process::exit(1);
        }
        let mut mask = 0u16;
        for key in keys.split('+') {
            let key = key.trim().to_ascii_uppercase();
            let button = match key.as_str() {
                "A" => GbButton::A,
                "B" => GbButton::B,
                "SELECT" => GbButton::Select,
                "START" => GbButton::Start,
                "RIGHT" => GbButton::Right,
                "LEFT" => GbButton::Left,
                "UP" => GbButton::Up,
                "DOWN" => GbButton::Down,
                "L" => GbButton::L,
                "R" => GbButton::R,
                other => {
                    eprintln!("--boot-input: unknown button '{other}' (A/B/SELECT/START/UP/DOWN/LEFT/RIGHT/L/R).");
                    std::process::exit(1);
                }
            };
            mask |= button.bit_mask();
        }
        if frames.len() <= frame {
            frames.resize(frame + 1, 0);
        }
        frames[frame] = mask;
    }
    BootInput { frames }
}

fn finish_screenshot(path: &PathBuf, fb: &FrameBuffer) {
    match fb.save_png(path) {
        Ok(()) => println!("wrote {}", path.display()),
        Err(e) => eprintln!("failed to write {}: {e}", path.display()),
    }
}
