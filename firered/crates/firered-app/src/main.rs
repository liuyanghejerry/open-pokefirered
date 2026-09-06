mod battle;
mod double_battle;
mod debug_proto;
mod game;

use std::path::PathBuf;

use clap::Parser;
use dotzuki_app::{run, GameWindowConfig};
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_engine::render_config::RenderConfig;
use dotzuki_renderer::input::{GbButton, InputState};
use dotzuki_renderer::window::GameLoop;
use firered_data::{GBA_SCREEN_HEIGHT, GBA_SCREEN_WIDTH, LatinFont};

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

    /// With --screenshot --load PATH: start from the given save file.
    #[arg(long)]
    load: Option<String>,

    /// With --screenshot --save PATH: write the save file before capturing.
    #[arg(long)]
    save: Option<String>,

    /// With --screenshot: show the Pewter Gym Brock battle menu.
    #[arg(long)]
    gym: bool,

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

fn main() {
    env_logger::init();

    let cli = Cli::parse();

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

    if let Some(path) = cli.screenshot {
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
            let game = match FireRedGame::new(&cli.map) {
                Ok(g) => g,
                Err(e) => {
                    eprintln!("Unknown map '{}': {}.", cli.map, e);
                    std::process::exit(1);
                }
            };
            let mut ts = TitleScreen::new(game);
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
            cli.intro,
            cli.save.as_deref(),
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

    let game = match FireRedGame::new(&cli.map) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("Unknown map '{}': {}.\nAvailable: {:?}", cli.map, e, firered_data::GameMap::available());
            std::process::exit(1);
        }
    };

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
}

impl TitleScreen {
    fn new(game: FireRedGame) -> Self {
        let has_save = std::path::Path::new("save.json").is_file();
        Self { game, cursor: 0, has_save, started: false, menu_open: false, frame: 0 }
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
        if !self.menu_open {
            // Original flow: title art + blinking PRESS START. Press A/Start
            // to open the NEW GAME / CONTINUE menu.
            if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::Start) {
                self.menu_open = true;
            }
            return;
        }
        let entries = if self.has_save { 2 } else { 1 };
        if input.is_just_pressed(GbButton::Up) || input.is_just_pressed(GbButton::Down) {
            self.cursor = (self.cursor + 1) % entries;
        }
        if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::Start) {
            if self.cursor == 0 || !self.has_save {
                // NEW GAME: the controls-guide + Pikachu + Oak-speech
                // cut-scene runs first; the bedroom loads when it ends.
                self.game.start_intro();
                self.started = true;
                return;
            }
            // CONTINUE: carry the saved state into the overworld.
            match std::fs::read_to_string("save.json") {
                Ok(raw) => match firered_data::SaveState::from_json(&raw) {
                    Ok(state) => {
                        self.game.load_save(&state);
                        self.started = true;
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
    }

    fn draw(&mut self, fb: &mut FrameBuffer) {
        if self.started {
            self.game.draw(fb);
            return;
        }
        // Baked title background: teal sky + flower field + orange frame + the
        // real Charizard box art (240x160 RGBA, opaque).
        const BG: &[u8] = include_bytes!("../../../assets/title_screen.bin");
        blit_rgba(
            fb,
            BG,
            GBA_SCREEN_WIDTH as usize,
            GBA_SCREEN_HEIGHT as usize,
            0,
            0,
        );

        // Real FireRed title wordmark (source clip x=3..168, y=3..63) centred
        // over the sky. Green key (0,255,41) and alpha 0 pixels are dropped.
        const LOGO: &[u8] = include_bytes!("../../../assets/title_logo.bin");
        blit_rgba_rect(fb, LOGO, 256, 3, 3, 166, 61, (GBA_SCREEN_WIDTH as usize - 166) / 2, 10);

        // The green "FIRERED VERSION" banner (source clip x=180..250, y=1..38)
        // sits just below the wordmark, centred and over the sky as in the
        // original title.
        blit_rgba_rect(fb, LOGO, 256, 180, 1, 71, 38, (GBA_SCREEN_WIDTH as usize - 71) / 2, 64);

        // Animated flames along the bottom edge (FireRed title effect).
        draw_flames(fb, self.frame);

        if self.menu_open {
            // NEW GAME / CONTINUE menu, centred over the field.
            let cx = (GBA_SCREEN_WIDTH as usize / 2) as i32;
            let mut y = 104i32;
            let mut i = 0usize;
            if self.cursor == 0 {
                crate::battle::draw_cursor(fb, cx - 34, y);
            }
            crate::battle::draw_text(fb, cx - 20, y, "NEW GAME", Rgba::rgb(0xF8, 0xF8, 0xF8));
            i += 1;
            if self.has_save {
                y += 20;
                if self.cursor == i {
                    crate::battle::draw_cursor(fb, cx - 34, y);
                }
                crate::battle::draw_text(fb, cx - 20, y, "CONTINUE", Rgba::rgb(0xF8, 0xF8, 0xF8));
            }
        } else {
            // Blinking PRESS START, matching the original title.
            if (self.frame / 16) % 2 == 0 {
                let s = "PRESS START";
                let w = text_width(s);
                let x = ((GBA_SCREEN_WIDTH as i32 - w) / 2).max(0);
                crate::battle::draw_text(fb, x, 126, s, Rgba::rgb(0xF8, 0xF8, 0xF8));
            }
            draw_copyright(fb, 148);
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
/// alpha-0 pixels and the green title-logo key.
fn blit_rgba_rect(
    fb: &mut FrameBuffer,
    data: &[u8],
    sw: usize,
    sx: usize,
    sy: usize,
    w: usize,
    h: usize,
    ox: usize,
    oy: usize,
) {
    for y in 0..h {
        for x in 0..w {
            let i = ((sy + y) * sw + (sx + x)) * 4;
            if data[i + 3] != 0 {
                if data[i] == 0 && data[i + 1] == 255 && data[i + 2] == 41 {
                    continue;
                }
                let px = ox + x;
                let py = oy + y;
                if px < GBA_SCREEN_WIDTH as usize && py < GBA_SCREEN_HEIGHT as usize {
                    fb.set_pixel(px as u32, py as u32, Rgba::new(data[i], data[i + 1], data[i + 2], 255));
                }
            }
        }
    }
}

/// Animated FireRed title flames: a row of 16x16 sprites along the bottom edge,
/// each cycling through the baked 10-frame strip (assets/title_flames.bin).
fn draw_flames(fb: &mut FrameBuffer, frame: u32) {
    const FL: &[u8] = include_bytes!("../../../assets/title_flames.bin");
    const S: usize = 16;
    // Only the yellow->orange flame frames (0..=5); the later green ember frames
    // read as the wrong colour, so they are skipped.
    const NF: usize = 6;
    const XS: [usize; 9] = [6, 32, 58, 84, 110, 136, 162, 188, 214];
    let y = 138usize;
    let base = ((frame / 6) as usize) % NF;
    for (i, &x) in XS.iter().enumerate() {
        let fi = (base + i) % NF;
        for py in 0..S {
            for px in 0..S {
                let si = ((fi * S * S) + py * S + px) * 4;
                if FL[si + 3] != 0 {
                    let gx = x + px;
                    let gy = y + py;
                    if gx < GBA_SCREEN_WIDTH as usize && gy < GBA_SCREEN_HEIGHT as usize {
                        fb.set_pixel(gx as u32, gy as u32, Rgba::new(FL[si], FL[si + 1], FL[si + 2], 255));
                    }
                }
            }
        }
    }
}

/// Width in pixels of a string in the game's Latin font (used to centre text).
fn text_width(s: &str) -> i32 {
    let mut w = 0i32;
    for ch in s.chars() {
        match LatinFont::code(ch as u8) {
            Some(c) => w += LatinFont::width(c) as i32 + 1,
            None => w += 8,
        }
    }
    w
}

/// Bottom-centre "©2004 GAME FREAK inc." line (the © glyph is not in the
/// Latin set, so it is drawn as a small ring).
fn draw_copyright(fb: &mut FrameBuffer, y: i32) {
    let txt = "2004 GAME FREAK inc.";
    let total = text_width(txt) + 10;
    let x = ((GBA_SCREEN_WIDTH as i32 - total) / 2).max(0);
    let ccx = x + 4;
    let ccy = y + 4;
    for dy in -3i32..=3 {
        for dx in -3i32..=3 {
            let d = dx * dx + dy * dy;
            if (8..=14).contains(&d) {
                let px = ccx + dx;
                let py = ccy + dy;
                if (0..GBA_SCREEN_WIDTH as i32).contains(&px) && (0..GBA_SCREEN_HEIGHT as i32).contains(&py) {
                    fb.set_pixel(px as u32, py as u32, Rgba::rgb(0xF8, 0xF8, 0xF8));
                }
            }
        }
    }
    crate::battle::draw_text(fb, x + 10, y, txt, Rgba::rgb(0xF8, 0xF8, 0xF8));
}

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
    intro: bool,
    save_to: Option<&str>,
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
        input.begin_frame();
        game.update(&input); // battle created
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
        game.battle = Some(b);
        // Skip the intro to the menu.
        input.begin_frame();
        input.press(GbButton::A);
        game.update(&input);
        input.release(GbButton::A);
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
