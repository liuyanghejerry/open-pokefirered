//! The battle Poké Balls (src/pokeball.c `gBallSpriteSheets`): twelve 16x16
//! sheets, three frames each, as extracted by `extract_battle_balls`.
//!
//! The frames are the ones the ROM's ball sprite plays: 0 is the closed ball,
//! 1 the sheet's own opening frame (`StartSpriteAnim(sprite, 1)` when the ball
//! opens) and 2 the lid-off shell `LoadBallGfx` decompresses over the sheet's
//! third frame from `gOpenPokeballGfx` (graphics/interface/ball_open.png).
//! Frames are RGBA, index 0 transparent, 16x16.

pub const FRAME_W: usize = 16;
pub const FRAME_H: usize = 16;
pub const FRAME_BYTES: usize = FRAME_W * FRAME_H * 4;
pub const FRAMES: usize = 3;

/// One ball's sheet as `FRAMES` 16x16 RGBA frames.
pub type BallArt = &'static [u8; FRAME_BYTES * FRAMES];

macro_rules! ball_sheet {
    ($name:literal) => {
        include_bytes!(concat!("../../../assets/battle_balls/", $name, ".bin"))
    };
}

/// The sheet for a ball's art name (the decomp's `graphics/interface/ball`
/// file stem). Unknown names fall back to the Poké Ball, the kind the ROM's
/// `ItemIdToBallId` defaults to.
pub fn art(name: &str) -> BallArt {
    match name {
        "great" => ball_sheet!("great"),
        "ultra" => ball_sheet!("ultra"),
        "master" => ball_sheet!("master"),
        "safari" => ball_sheet!("safari"),
        "net" => ball_sheet!("net"),
        "dive" => ball_sheet!("dive"),
        "nest" => ball_sheet!("nest"),
        "repeat" => ball_sheet!("repeat"),
        "timer" => ball_sheet!("timer"),
        "luxury" => ball_sheet!("luxury"),
        "premier" => ball_sheet!("premier"),
        _ => ball_sheet!("poke"),
    }
}

/// One frame of a sheet (0 closed, 1 opening, 2 shell).
pub fn frame(name: &str, index: usize) -> &'static [u8] {
    let art = art(name);
    let start = index.min(FRAMES - 1) * FRAME_BYTES;
    &art[start..start + FRAME_BYTES]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Poké Ball's closed frame is the 12x12 disc sitting at (2, 2) of
    /// its canvas, and its colours are the ROM's own (the ball's red reads
    /// (214, 41, 41) on the ROM's screen, docs/regression-m449).
    #[test]
    fn poke_ball_frame_is_the_rom_art() {
        let f = frame("poke", 0);
        let px = |x: usize, y: usize| {
            let o = (y * FRAME_W + x) * 4;
            (f[o], f[o + 1], f[o + 2], f[o + 3])
        };
        assert_eq!(px(0, 0), (0, 0, 0, 0), "the canvas corner is transparent");
        assert_eq!(px(8, 4), (214, 41, 41, 255), "the ball's red top");
        assert_eq!(px(6, 11), (255, 255, 255, 255), "its white bottom");
        assert_eq!(px(1, 8), (0, 0, 0, 0), "the disc's edge is transparent");
    }

    /// Every kind ships three distinct 16x16 frames, and the shell frame is
    /// the same art on each sheet (the ROM loads one open shell for all of
    /// them).
    #[test]
    fn all_kinds_share_the_shell_frame() {
        let names = [
            "poke", "great", "ultra", "master", "safari", "net", "dive", "nest", "repeat",
            "timer", "luxury", "premier",
        ];
        let shell = frame("poke", 2);
        for name in names {
            let a = art(name);
            assert_eq!(a.len(), FRAME_BYTES * FRAMES);
            assert_ne!(frame(name, 0), frame(name, 1), "{name}: closed vs opening");
            assert_eq!(frame(name, 2), shell, "{name}: the shared open shell");
        }
        // An unknown name is the Poké Ball (`ItemIdToBallId`'s default).
        assert_eq!(art("nonsense"), art("poke"));
    }
}
