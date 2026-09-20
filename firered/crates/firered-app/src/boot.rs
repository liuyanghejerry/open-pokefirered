//! The boot chain's own screens (src/intro.c): the © notice before the GAME
//! FREAK logo, the logo, and the opening movie — and only then the title.
//!
//! `CB2_InitCopyrightScreenAfterBootup` → `SetUpCopyrightScreen` (:916-995) →
//! `CB2_SetUpIntro` → the intro sequence → `CB2_InitTitleScreen`. The port
//! has the © notice so far; the logo and the movie are the next slices.

use crate::game::FireRedGame;
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::InputState;
use firered_data::{GBA_SCREEN_HEIGHT, GBA_SCREEN_WIDTH};

/// `BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, RGB_BLACK)` at setup and
/// its 0→16 twin at state 140: one unit per frame, so sixteen frames each way.
const FADE_FRAMES: u32 = 16;
/// `SetUpCopyrightScreen`'s own `case 140`: the notice holds until then.
const HOLD_UNTIL: u32 = 140;

/// The © notice (`SetUpCopyrightScreen`): a static BG0 picture that fades in
/// from black, holds, and fades out into the intro.
pub struct BootScreens {
    game: FireRedGame,
    /// `gMain.state`'s own clock for this screen.
    t: u32,
}

impl BootScreens {
    pub fn new(game: FireRedGame) -> Self {
        Self { game, t: 0 }
    }

    /// One frame of the boot chain. `Some(game)` once it is over and the title
    /// should take the field (the intro movie is not built yet, so the ©
    /// notice hands straight over — documented in the notes).
    pub fn update(&mut self, _input: &InputState) -> Option<FireRedGame> {
        self.t += 1;
        if self.t >= HOLD_UNTIL + FADE_FRAMES {
            let game = std::mem::replace(&mut self.game, FireRedGame::new("PalletTown").ok()?);
            return Some(game);
        }
        None
    }

    /// The screen's own picture with the ROM's fade on top.
    pub fn draw(&self, fb: &mut FrameBuffer) {
        let black = Rgba::BLACK;
        for y in 0..GBA_SCREEN_HEIGHT as u32 {
            for x in 0..GBA_SCREEN_WIDTH as u32 {
                fb.set_pixel(x, y, black);
            }
        }
        let px = firered_data::boot::COPYRIGHT_RGBA;
        for y in 0..GBA_SCREEN_HEIGHT as usize {
            for x in 0..GBA_SCREEN_WIDTH as usize {
                let i = (y * GBA_SCREEN_WIDTH as usize + x) * 4;
                if px[i + 3] == 0 {
                    continue;
                }
                fb.set_pixel(
                    x as u32,
                    y as u32,
                    Rgba::new(px[i], px[i + 1], px[i + 2], 255),
                );
            }
        }
        // The palette blend: 16 units in (t 0..16), a hold, then 16 out.
        let level = if self.t < FADE_FRAMES {
            (FADE_FRAMES - self.t) as f32 / FADE_FRAMES as f32
        } else if self.t >= HOLD_UNTIL {
            ((self.t - HOLD_UNTIL) as f32 / FADE_FRAMES as f32).min(1.0)
        } else {
            0.0
        };
        if level > 0.0 {
            let keep = ((1.0 - level) * 256.0) as u32;
            for p in fb.data.chunks_exact_mut(4) {
                p[0] = (p[0] as u32 * keep / 256) as u8;
                p[1] = (p[1] as u32 * keep / 256) as u8;
                p[2] = (p[2] as u32 * keep / 256) as u8;
            }
        }
    }
}

/// The windowed run's root loop: the boot chain owns the screen until it is
/// over, then hands the game to the title (`CB2_InitCopyrightScreenAfterBootup`
/// → … → `CB2_InitTitleScreen`, src/intro.c:1000-1016).
pub enum Root {
    Boot(BootScreens),
    Title(crate::title::TitleScreen),
}

impl Root {
    pub fn new(game: FireRedGame) -> Self {
        Root::Boot(BootScreens::new(game))
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl dotzuki_renderer::window::GameLoop for Root {
    type Fb = FrameBuffer;

    fn update(&mut self, input: &InputState) {
        if let Root::Boot(b) = self {
            if let Some(game) = b.update(input) {
                *self = Root::Title(crate::title::TitleScreen::new(game));
            }
            return;
        }
        if let Root::Title(t) = self {
            t.update(input);
        }
    }

    fn draw(&mut self, fb: &mut FrameBuffer) {
        match self {
            Root::Boot(b) => b.draw(fb),
            Root::Title(t) => t.draw(fb),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boot() -> BootScreens {
        BootScreens::new(FireRedGame::new("PalletTown").unwrap())
    }

    /// The ROM's clock: the notice fades in over sixteen frames, holds to
    /// state 140, fades out over sixteen more — and only then does the title
    /// get the field.
    #[test]
    fn the_copyright_screen_holds_the_rom_timeline() {
        let mut b = boot();
        let input = InputState::new();
        for frame in 1..HOLD_UNTIL + FADE_FRAMES {
            assert!(b.update(&input).is_none(), "frame {frame} is still the notice");
        }
        assert!(b.update(&input).is_some(), "the notice hands over");
    }

    /// The picture is the ROM's own: the © lines' pixels are there, and the
    /// fade levels follow the timeline (black at both ends, clear in the
    /// middle).
    #[test]
    fn the_copyright_screen_draws_the_rom_picture() {
        let mut b = boot();
        let input = InputState::new();
        use dotzuki_engine::render_config::RenderConfig;
        let mut fb = FrameBuffer::new(
            RenderConfig::new(GBA_SCREEN_WIDTH as u32, GBA_SCREEN_HEIGHT as u32),
            Rgba::BLACK,
        );
        // Frame 0 is fully black (the fade's start).
        b.draw(&mut fb);
        assert!(fb.data.chunks_exact(4).all(|p| p[0] == 0 && p[1] == 0 && p[2] == 0));
        // Mid-hold: the notice's own pixels are up.
        for _ in 0..60 {
            b.update(&input);
        }
        b.draw(&mut fb);
        let lit = fb
            .data
            .chunks_exact(4)
            .filter(|p| p[0] > 0x80 && p[1] > 0x80 && p[2] > 0x80)
            .count();
        assert!(lit > 800, "the © lines are drawn: {lit} bright pixels");
        // Past the fade-out it is black again.
        for _ in 0..(HOLD_UNTIL + FADE_FRAMES - 60) {
            b.update(&input);
        }
        b.draw(&mut fb);
        assert!(fb.data.chunks_exact(4).all(|p| p[0] == 0 && p[1] == 0 && p[2] == 0));
    }
}
