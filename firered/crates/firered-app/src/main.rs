mod battle;
mod game;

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
}

fn main() {
    env_logger::init();

    let cli = Cli::parse();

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
}

impl TitleScreen {
    fn new(game: FireRedGame) -> Self {
        let has_save = std::path::Path::new("save.json").is_file();
        Self { game, cursor: 0, has_save, started: false }
    }
}

impl GameLoop for TitleScreen {
    type Fb = FrameBuffer;

    fn update(&mut self, input: &InputState) {
        if self.started {
            self.game.update(input);
            return;
        }
        let entries = if self.has_save { 2 } else { 1 };
        if input.is_just_pressed(GbButton::Up) || input.is_just_pressed(GbButton::Down) {
            self.cursor = (self.cursor + 1) % entries;
        }
        if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::Start) {
            if self.cursor == 0 || !self.has_save {
                // NEW GAME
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
        for py in 0..GBA_SCREEN_HEIGHT {
            for px in 0..GBA_SCREEN_WIDTH {
                fb.set_pixel(px, py, Rgba::rgb(0x18, 0x28, 0x48));
            }
        }
        // Real FireRed title logo bitmap (256x64), scaled to 224px wide.
        const LOGO: &[u8] = include_bytes!("../../../assets/title_logo.bin");
        const W: usize = 256;
        const H: usize = 64;
        const DW: usize = 224;
        let ox = ((GBA_SCREEN_WIDTH as usize - DW) / 2) as i32;
        let oy = 16 as i32;
        for y in 0..H {
            for x in 0..DW {
                let src_x = x * W / DW;
                let i = (y * W + src_x) * 4;
                let px = &LOGO[i..i + 4];
                if px[3] != 0 {
                    // Keyed background is RGB(0,255,41); the 256->224
                    // downscale above is nearest-neighbor, so background
                    // pixels keep that exact color.
                    if px[0] == 0 && px[1] == 255 && px[2] == 41 {
                        continue;
                    }
                    fb.set_pixel((ox + x as i32) as u32, (oy + y as i32) as u32, Rgba::new(px[0], px[1], px[2], 255));
                }
            }
        }
        // Menu entries below the logo.
        let mut y = 96 as i32;
        let mut i = 0usize;
        if self.cursor == 0 {
            crate::battle::draw_cursor(fb, 56, y);
        }
        crate::battle::draw_text(fb, 70, y, "NEW GAME", Rgba::rgb(0xF8, 0xF8, 0xF8));
        i += 1;
        if self.has_save {
            y += 20;
            if self.cursor == i {
                crate::battle::draw_cursor(fb, 56, y);
            }
            crate::battle::draw_text(fb, 70, y, "CONTINUE", Rgba::rgb(0xF8, 0xF8, 0xF8));
        }
        crate::battle::draw_text(
            fb,
            40,
            GBA_SCREEN_HEIGHT as i32 - 24,
            "SELECT  A:ok",
            Rgba::rgb(0x98, 0xB8, 0xD8),
        );
    }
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
    save_to: Option<&str>,
) {
    let mut game = FireRedGame::new(map_name).unwrap_or_else(|e| {
        eprintln!("Unknown map '{map_name}': {e}.\nAvailable: {:?}", firered_data::GameMap::available());
        std::process::exit(1);
    });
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
        game.grant_exp("PIDGEY".to_string(), 30);
        game.grant_exp("PIDGEY".to_string(), 30);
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
