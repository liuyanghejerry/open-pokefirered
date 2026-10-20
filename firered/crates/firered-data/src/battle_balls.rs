//! The battle Poké Balls (src/pokeball.c `gBallSpriteSheets`): twelve 16x16
//! sheets, three frames each, as extracted by `extract_battle_balls`.
//!
//! The frames are the ones the ROM's ball sprite plays: 0 is the closed ball,
//! 1 the sheet's own opening frame (`StartSpriteAnim(sprite, 1)` when the ball
//! opens). Frame 2 retains the sheet's own art for Dive, Luxury and Premier;
//! for the other nine kinds `LoadBallGfx` overlays `gOpenPokeballGfx` indices
//! (graphics/interface/ball_open.png), retaining that kind's own palette.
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
    let native: BallArt = match name {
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
    };
    let canonical = match name {
        "great" | "ultra" | "master" | "safari" | "net" | "dive" | "nest" | "repeat" | "timer" | "luxury" | "premier" => name,
        _ => "poke",
    };
    crate::studio_ui_art::sheet(&format!("battle_ball_{canonical}"))
        .and_then(|raw| raw.try_into().ok())
        .unwrap_or(native)
}

/// One frame of a sheet (0 closed, 1 opening, 2 shell).
pub fn frame(name: &str, index: usize) -> &'static [u8] {
    let art = art(name);
    let start = index.min(FRAMES - 1) * FRAME_BYTES;
    &art[start..start + FRAME_BYTES]
}

/// The ball-open burst's sprite (`gBattleAnimSpriteGfx_Particles` with
/// `gBattleAnimSpritePal_CircleImpact`, `LoadBallParticleGfx`): eight 8x8
/// frames the ball kinds pick from (`sBallParticleAnimNums`).
pub const PARTICLE_BYTES: usize = 8 * 8 * 4;
pub const PARTICLE_FRAMES: usize = 8;

pub fn particles() -> &'static [u8] {
    crate::studio_ui_art::sheet("battle_ball_particles")
        .unwrap_or(include_bytes!("../../../assets/battle_balls/particles.bin"))
}

/// One 8x8 burst frame.
pub fn particle_frame(index: usize) -> &'static [u8] {
    let art = particles();
    let start = index.min(PARTICLE_FRAMES - 1) * PARTICLE_BYTES;
    &art[start..start + PARTICLE_BYTES]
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

    /// Complete sheets produced by executing the original LoadBallGfx with
    /// decoded GBA tile/palette resources, independently of the converter.
    /// This covers all 36 frames, including the three overlay exceptions and
    /// each kind's palette. See the fixture README for declared host leaves.
    #[test]
    fn all_ball_frames_match_original_load_ball_gfx() {
        macro_rules! golden {
            ($name:literal) => {
                ($name, include_bytes!(concat!(
                    "../../../assets/recreation-battle-pp/ball-open-native/expected/",
                    $name, ".rgba"
                )) as &[u8])
            };
        }
        let cases = [
            golden!("poke"), golden!("great"), golden!("ultra"), golden!("master"),
            golden!("safari"), golden!("net"), golden!("dive"), golden!("nest"),
            golden!("repeat"), golden!("timer"), golden!("luxury"), golden!("premier"),
        ];
        for (name, expected) in cases {
            let a = art(name);
            assert_eq!(a.len(), FRAME_BYTES * FRAMES);
            assert_ne!(frame(name, 0), frame(name, 1), "{name}: closed vs opening");
            for index in 0..FRAMES {
                let start = index * FRAME_BYTES;
                assert_eq!(frame(name, index), &expected[start..start + FRAME_BYTES],
                    "{name}: frame {index} must match original LoadBallGfx");
            }
        }
        // An unknown name is the Poké Ball (`ItemIdToBallId`'s default).
        assert_eq!(art("nonsense"), art("poke"));
    }

    /// The burst sprite is the orange/white circle-impact art: the regular
    /// ball's first frame is a diagonal streak whose orange reads (255, 173, 0)
    /// on the ROM's screen (docs/regression-m450).
    #[test]
    fn burst_frames_are_the_circle_impact_art() {
        let f = particle_frame(0);
        let px = |x: usize, y: usize| {
            let o = (y * 8 + x) * 4;
            (f[o], f[o + 1], f[o + 2], f[o + 3])
        };
        assert_eq!(px(0, 0), (0, 0, 0, 0), "the frame's corner is transparent");
        assert_eq!(px(2, 1), (255, 173, 0, 255), "the streak's orange tip");
        assert_eq!(px(1, 2), (255, 255, 255, 255), "and its white body");
        assert_eq!(f.len(), PARTICLE_BYTES);
        // Frame 1 is the vertical streak, frame 2 the horizontal one.
        assert_ne!(particle_frame(1), particle_frame(2));
    }
}
