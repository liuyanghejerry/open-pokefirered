//! Title screen: NEW GAME / CONTINUE, then hands control to the overworld.
//!
//! Split out of the old bin-only main.rs so both the native window (`main.rs`)
//! and the web build (`firered-web`) drive the identical flow. The native
//! `GameLoop` impl is gated off wasm32 (`dotzuki_renderer::window` does not
//! exist there — same gating convention as dotzuki-app); the web crate
//! implements `dotzuki_web::GameLoop` for a thin newtype instead.
//!
//! Save presence and the CONTINUE load go through [`crate::storage`] so the
//! web build reads the browser's localStorage instead of `save.json`.

use crate::game::FireRedGame;
use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::{GBA_SCREEN_HEIGHT, GBA_SCREEN_WIDTH};
use dotzuki_renderer::input::{GbButton, InputState};
#[cfg(not(target_arch = "wasm32"))]
use dotzuki_renderer::window::GameLoop;

/// Title screen wrapper: NEW GAME / CONTINUE, then hands control to the
/// overworld (decomp main menu NEW GAME + continue).
pub struct TitleScreen {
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
    pub fn new(mut game: FireRedGame) -> Self {
        // `m4aSongNumStart(MUS_TITLE)` when the title screen is set up
        // (src/title_screen.c:389), and the set piece's own monster cry
        // (`PlayCry_Normal(TITLE_SPECIES, 0)`, src/title_screen.c:708-716;
        // `TITLE_SPECIES` is CHARIZARD in FireRed, src/title_screen.c:31).
        game.sfx.bgm(firered_data::sfx::MUS_TITLE);
        game.sfx
            .cry("CHARIZARD", firered_data::cries::CryMode::Normal, 0);
        let has_save = crate::storage::has_save();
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

impl TitleScreen {
    /// Advance one GB frame: ember particles + menu flow until a menu
    /// entry starts the game, then the overworld takes over.
    pub fn update(&mut self, input: &InputState) {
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
                match crate::storage::read_save() {
                    Some(Ok(raw)) => match firered_data::SaveState::from_json(&raw) {
                        Ok(state) => {
                            self.game.load_save(&state);
                            self.started = true;
                            return;
                        }
                        Err(e) => {
                            log::error!("save invalid: {e}");
                        }
                    },
                    Some(Err(e)) => {
                        log::error!("save unreadable: {e}");
                    }
                    None => {
                        log::warn!("CONTINUE with no save present");
                    }
                }
            }
            // NEW GAME (or a failed CONTINUE load): the intro runs first;
            // the bedroom loads when it ends.
            self.game.start_intro();
            self.started = true;
        }
    }

    /// Draw the current screen: title plate + embers, the CONTINUE/NEW GAME
    /// menu page, or the live game once started.
    pub fn draw(&mut self, fb: &mut FrameBuffer) {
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

// The native window loop drives TitleScreen through
// `dotzuki_renderer::window::run`; the module does not exist on wasm32, so
// the impl is native-only and the web crate forwards its own
// `dotzuki_web::GameLoop` to the inherent `update`/`draw` above.
#[cfg(not(target_arch = "wasm32"))]
impl GameLoop for TitleScreen {
    type Fb = FrameBuffer;

    fn update(&mut self, input: &InputState) {
        TitleScreen::update(self, input)
    }

    fn draw(&mut self, fb: &mut FrameBuffer) {
        TitleScreen::draw(self, fb)
    }
}
