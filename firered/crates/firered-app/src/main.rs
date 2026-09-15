mod ball_anim;
mod move_anim;
mod party_menu;
mod summary;
mod bag_use;
mod berry_pouch;
mod battle;
mod double_battle;
mod easy_chat;
mod debug_proto;
#[cfg(feature = "debug-server")]
mod debug_srv;
mod game;
mod learn_move;
mod mail_view;
mod sfx;
// The Game Corner's slot machine (`src/slot_machine.c`, M525).
mod slot_machine;
#[cfg(feature = "audio")]
mod audio;

use std::path::PathBuf;

use clap::Parser;
use dotzuki_app::{run, GameWindowConfig};
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_engine::render_config::RenderConfig;
use dotzuki_renderer::input::{GbButton, InputState};
use dotzuki_renderer::window::GameLoop;
use firered_data::{GBA_SCREEN_HEIGHT, GBA_SCREEN_WIDTH};

use crate::game::FireRedGame;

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

    /// With --screenshot --load PATH: start from the given save file.
    #[arg(long)]
    load: Option<String>,

    /// With --screenshot --save PATH: write the save file before capturing.
    /// With --debug-port --save PATH: where the debug `save` command writes.
    #[arg(long)]
    save: Option<String>,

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
        let Some(mut anim) = crate::move_anim::MoveAnim::new(db, name, true, false, 0) else {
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
    let mut anim = crate::move_anim::MoveAnim::new(db, name, true, false, 0)?;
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
        let mut anim = crate::move_anim::MoveAnim::new(db, name, true, false, 0).expect("anim");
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
    let mut anim = match crate::move_anim::MoveAnim::new(db, move_name, true, false, 0) {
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
            let (cx, cy): (i32, i32) = if side as i32 == crate::move_anim::ANIM_TARGET {
                (200, 44)
            } else {
                (64, 118)
            };
            let (x, y) = (cx + sp.x as i32, cy + sp.y as i32);
            match sp.kind {
                crate::move_anim::SpriteKind::HitSplat
                | crate::move_anim::SpriteKind::Particle => {
                    if !crate::battle::draw_anim_sprite(&mut fb, gfx, sp, x, y) {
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
                crate::move_anim::SpriteKind::MonMove => {}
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

    if let Some(paths) = &cli.diff {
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
    if let Some(port) = cli.debug_port {
        // Headless command-driven debug mode (M356): build the game, wire
        // the save target, and hand over to the TCP loop. `--load` boots
        // from a save file (restart-persistence checks); `--party` seeds
        // the standard CHARMANDER test lead like the --script mode.
        let game = if let Some(sp) = &cli.load {
            crate::game::FireRedGame::load_from_file(std::path::Path::new(sp)).unwrap_or_else(|e| {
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
        game.debug_save_path = cli.save.as_ref().map(std::path::PathBuf::from);
        if let Err(e) = debug_srv::run_headless_debug(game, port) {
            eprintln!("debug server error: {e}");
            std::process::exit(1);
        }
        return;
    }
    #[cfg(not(feature = "debug-server"))]
    if cli.debug_port.is_some() {
        eprintln!("--debug-port requires building with `--features debug-server`.");
        std::process::exit(2);
    }

    if let Some(script_path) = &cli.script {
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
        return;
    }

    // --ball-flow implies the screenshot path (it needs the scripted
    // battle setup, not the window loop).
    let screenshot_path = cli
        .screenshot
        .clone()
        .or_else(|| cli.ball_flow.as_ref().map(|_| PathBuf::from("/tmp/ball_flow_entry.png")));
    if let Some(path) = screenshot_path {
        if let Some(sp) = &cli.load {
            match crate::game::FireRedGame::load_from_file(std::path::Path::new(sp)) {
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
        if cli.title {
            // Headless title-screen render: the same frame the windowed TUI
            // shows at startup, before NEW GAME/CONTINUE is confirmed.
            // --frames advances the title first (ember particles + blink
            // phase), so captures can be aligned with the ROM's timeline.
            let game = match FireRedGame::new(&cli.map) {
                Ok(g) => g,
                Err(e) => {
                    eprintln!("Unknown map '{}': {}.", cli.map, e);
                    std::process::exit(1);
                }
            };
            let mut ts = TitleScreen::new(game);
            let input = InputState::new();
            for _ in 0..cli.frames {
                ts.update(&input);
            }
            let mut fb = FrameBuffer::new(
                RenderConfig::new(GBA_SCREEN_WIDTH, GBA_SCREEN_HEIGHT),
                Rgba::BLACK,
            );
            ts.draw(&mut fb);
            return finish_screenshot(&path, &fb);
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
        return;
    }

    let config = GameWindowConfig {
        title: "Pokémon FireRed — Pallet Town".to_string(),
        scale: cli.scale,
        resizable: true,
        width: GBA_SCREEN_WIDTH,
        height: GBA_SCREEN_HEIGHT,
    };

    // `mut` is for the audio hand-off below, which only exists with the
    // feature on (M512).
    #[cfg_attr(not(feature = "audio"), allow(unused_mut))]
    let mut game = match FireRedGame::new(&cli.map) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("Unknown map '{}': {}.\nAvailable: {:?}", cli.map, e, firered_data::GameMap::available());
            std::process::exit(1);
        }
    };
    // The windowed run is the only path that opens the sound device (M512):
    // it needs the `audio` feature, and without a device it stays silent
    // instead of failing.
    #[cfg(feature = "audio")]
    println!("audio: {}", game.enable_audio());

    match run(config, TitleScreen::new(game)) {
        Ok(()) => println!("FireRed overworld exited normally"),
        Err(e) => eprintln!("Error: {}", e),
    }
}

/// Title screen wrapper: NEW GAME / CONTINUE, then hands control to the
/// overworld (decomp main menu NEW GAME + continue).
struct TitleScreen {
    game: FireRedGame,
    cursor: usize,
    has_save: bool,
    started: bool,
    menu_open: bool,
    frame: u32,
    /// Title ember particles (Task_FlameSpawner port).
    rng: u32,
    spawn_timer: u32,
    spawn_delay: u32,
    spawn_offset: u32,
    embers: Vec<TitleEmber>,
}

/// One drifting ember on the title screen — the decomp's
/// SpriteCallback_TitleScreenFlame: fixed-point position (<<4), constant
/// velocity, ~57-frame life (the flame anim runs 3+6*9 frames).
#[derive(Clone, Copy)]
struct TitleEmber {
    sx: i32,
    sy: i32,
    vx: i32,
    vy: i32,
    age: u32,
}

/// Per-frame anim indices of sSpriteAnim_Flame (FIRERED): frame 0 for
/// 3 frames, then frames 1..9 for 6 frames each.
const EMBER_ANIM_START: [u32; 10] = [0, 3, 9, 15, 21, 27, 33, 39, 45, 51];
const EMBER_LIFE: u32 = 57;
/// sFlameXPositions (title_screen.c) — the 15 follower spawn columns.
const FLAME_X_POSITIONS: [u32; 15] = [4, 16, 26, 32, 48, 200, 216, 224, 232, 60, 76, 92, 108, 128, 144];

impl TitleScreen {
    fn new(mut game: FireRedGame) -> Self {
        // `m4aSongNumStart(MUS_TITLE)` when the title screen is set up
        // (src/title_screen.c:389), and the set piece's own monster cry
        // (`PlayCry_Normal(TITLE_SPECIES, 0)`, src/title_screen.c:708-716;
        // `TITLE_SPECIES` is CHARIZARD in FireRed, src/title_screen.c:31).
        game.sfx.bgm(firered_data::sfx::MUS_TITLE);
        game.sfx
            .cry("CHARIZARD", firered_data::cries::CryMode::Normal, 0);
        let has_save = std::path::Path::new("save.json").is_file();
        Self {
            game,
            cursor: 0,
            has_save,
            started: false,
            menu_open: false,
            frame: 0,
            rng: 30840,
            spawn_timer: 0,
            spawn_delay: 0,
            spawn_offset: 0,
            embers: Vec::new(),
        }
    }

    /// TitleScreen_rand: ISO_RANDOMIZE1 LCG, high 16 bits.
    fn title_rand(&mut self) -> u32 {
        self.rng = self.rng.wrapping_mul(1103515245).wrapping_add(24691);
        self.rng >> 16
    }

    /// Task_FlameSpawner case 1: one spawn burst every `spawn_delay`
    /// frames (0 on the first call — the decomp's tDelay starts at 0),
    /// a lead flame at a random column plus 15 followers on the
    /// sFlameXPositions grid, ~50% of leads suppressed (blank flames).
    fn spawn_ember_burst(&mut self) {
        self.title_rand(); // advanced and discarded, as in the decomp
        self.spawn_delay = 18;
        let mut vx = (self.title_rand() % 4) as i32 - 2;
        let mut vy = (self.title_rand() % 8) as i32 - 16;
        let y = (self.title_rand() % 3 + 116) as i32;
        let x = (self.title_rand() % 240) as i32;
        if self.title_rand() % 16 >= 8 {
            self.embers.push(TitleEmber { sx: x * 16, sy: y * 16, vx, vy, age: 0 });
        }
        for &dx in &FLAME_X_POSITIONS {
            self.embers.push(TitleEmber {
                sx: (self.spawn_offset as i32 + dx as i32) * 16,
                sy: y * 16,
                vx,
                vy,
                age: 0,
            });
            vx = (self.title_rand() % 4) as i32 - 2;
            vy = (self.title_rand() % 8) as i32 - 16;
        }
        self.spawn_offset = (self.spawn_offset + 1) % 4;
    }

    /// SpriteCallback_TitleScreenFlame + anim aging.
    fn update_embers(&mut self) {
        for e in &mut self.embers {
            e.age += 1;
            e.sx -= e.vx;
            e.sy += e.vy;
        }
        self.embers.retain(|e| {
            e.age < EMBER_LIFE
                && (e.sx >> 4) >= -8
                && (e.sy >> 4) >= 16
                && (e.sy >> 4) <= 200
        });
    }
}

impl GameLoop for TitleScreen {
    type Fb = FrameBuffer;

    fn update(&mut self, input: &InputState) {
        self.frame = self.frame.wrapping_add(1);
        if self.started {
            self.game.update(input);
            return;
        }
        if self.spawn_timer >= self.spawn_delay {
            self.spawn_timer = 0;
            self.spawn_ember_burst();
        }
        self.spawn_timer += 1;
        self.update_embers();
        if !self.has_save {
            // No save: START/A goes straight into the new game (the
            // original never shows a menu without a CONTINUE entry).
            if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::Start) {
                // Leaving the title fades its own music out:
                // `FadeOutBGM(4)` (src/title_screen.c:722-730).
                self.game.sfx.fade_music(4, false);
                self.game.start_intro();
                self.started = true;
            }
            return;
        }
        if !self.menu_open {
            // Title art + steady PRESS START. START/A opens the full-screen
            // CONTINUE/NEW GAME page (decomp Task_TitleScreen menu).
            if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::Start) {
                self.menu_open = true;
                self.cursor = 0; // CONTINUE preselected
            }
            return;
        }
        if input.is_just_pressed(GbButton::B) {
            self.menu_open = false;
            return;
        }
        let entries = if self.has_save { 2 } else { 1 };
        if input.is_just_pressed(GbButton::Up) || input.is_just_pressed(GbButton::Down) {
            self.cursor = (self.cursor + 1) % entries;
        }
        if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::Start) {
            if self.cursor == 0 {
                // CONTINUE: carry the saved state into the overworld.
                match std::fs::read_to_string("save.json") {
                    Ok(raw) => match firered_data::SaveState::from_json(&raw) {
                        Ok(state) => {
                            self.game.load_save(&state);
                            self.started = true;
                            return;
                        }
                        Err(e) => {
                            eprintln!("save.json invalid: {e}");
                        }
                    },
                    Err(e) => {
                        eprintln!("save.json unreadable: {e}");
                    }
                }
            }
            // NEW GAME (or a failed CONTINUE load): the intro runs first;
            // the bedroom loads when it ends.
            self.game.start_intro();
            self.started = true;
        }
    }

    fn draw(&mut self, fb: &mut FrameBuffer) {
        if self.started {
            self.game.draw(fb);
            return;
        }
        // Baked static title plate: the full original frame (wordmark,
        // FIRERED VERSION banner, Charizard art, flower field, PRESS START,
        // copyright bar) median-composited from 9 real ROM frames so no
        // drifting ember is frozen into it (M359).
        const BG: &[u8] = include_bytes!("../../../assets/title_screen.bin");
        blit_rgba(
            fb,
            BG,
            GBA_SCREEN_WIDTH as usize,
            GBA_SCREEN_HEIGHT as usize,
            0,
            0,
        );

        // Drifting ember particles (the ROM's flame field), drawn over the
        // plate exactly like the decomp's OBJ layer.
        const FL: &[u8] = include_bytes!("../../../assets/title_flames.bin");
        const S: usize = 16;
        for e in &self.embers {
            let (gx, gy) = (e.sx >> 4, e.sy >> 4);
            let mut fi = 0usize;
            for (i, start) in EMBER_ANIM_START.iter().enumerate() {
                if e.age >= *start {
                    fi = i;
                }
            }
            let base = fi * S * S * 4;
            for py in 0..S {
                for px in 0..S {
                    let si = base + (py * S + px) * 4;
                    if FL[si + 3] != 0 {
                        let dx = gx + px as i32;
                        let dy = gy + py as i32;
                        if dx >= 0
                            && dy >= 0
                            && dx < GBA_SCREEN_WIDTH as i32
                            && dy < GBA_SCREEN_HEIGHT as i32
                        {
                            fb.set_pixel(
                                dx as u32,
                                dy as u32,
                                Rgba::new(FL[si], FL[si + 1], FL[si + 2], 255),
                            );
                        }
                    }
                }
            }
        }

        if self.menu_open {
            // Full-screen menu page, captured from the original: the
            // CONTINUE page carries the save summary panel, the NEW GAME
            // page the gray button — selection is the page styling itself.
            let page = if self.cursor == 0 {
                include_bytes!("../../../assets/title_menu_continue.bin")
            } else {
                include_bytes!("../../../assets/title_menu_new.bin")
            };
            blit_rgba(
                fb,
                page,
                GBA_SCREEN_WIDTH as usize,
                GBA_SCREEN_HEIGHT as usize,
                0,
                0,
            );
        }
    }
}

/// Blit an opaque RGBA buffer 1:1 into the frame buffer.
fn blit_rgba(fb: &mut FrameBuffer, data: &[u8], w: usize, h: usize, ox: usize, oy: usize) {
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            let px = ox + x;
            let py = oy + y;
            if px < GBA_SCREEN_WIDTH as usize && py < GBA_SCREEN_HEIGHT as usize {
                fb.set_pixel(px as u32, py as u32, Rgba::new(data[i], data[i + 1], data[i + 2], 255));
            }
        }
    }
}

/// Copy a w×h crop from an RGBA buffer (row stride `sw`) to (ox,oy), skipping
/// Animated FireRed title flames: a row of 16x16 sprites along the bottom edge,
/// Bottom-centre "©2004 GAME FREAK inc." line (the © glyph is not in the
/// Headless render harness for visual verification.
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
        // Start menu -> PLAYER (TRAINER CARD) page: Down x3, A.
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
        input.press(GbButton::Down);
        game.update(&input);
        input.release(GbButton::Down);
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
        let phase = |g: &crate::game::FireRedGame| {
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
        let meta = crate::battle::debug_ball_flow_meta(&game);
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
        let mut b = crate::battle::Battle::new_trainer(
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
        game.battle = Some(b);
        if !gym_intro {
            // Skip the intro to the menu.
            input.begin_frame();
            input.press(GbButton::A);
            game.update(&input);
            input.release(GbButton::A);
        }
    }

    if levelup {
        let foes = vec![("PIDGEY".to_string(), 30u8, vec![0usize])];
        game.grant_exp_from_foes(&foes, false);
        game.grant_exp_from_foes(&foes, false);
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
    finish_screenshot(path, &fb);
}

fn finish_screenshot(path: &PathBuf, fb: &FrameBuffer) {
    match fb.save_png(path) {
        Ok(()) => println!("wrote {}", path.display()),
        Err(e) => eprintln!("failed to write {}: {e}", path.display()),
    }
}
