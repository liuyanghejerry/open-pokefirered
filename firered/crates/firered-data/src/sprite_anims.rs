//! The ROM's `union AnimCmd` sprite-animation tables.
//!
//! `AnimateSprites` (src/sprite.c:890) runs one animation step per sprite per
//! frame: `BeginAnim` (:905) enters the table at command 0, and every later
//! frame `ContinueAnim` (:939) counts the live frame down and then steps. The
//! tables themselves are `ANIMCMD_FRAME(imageValue, duration)` /
//! `ANIMCMD_JUMP(target)` in the C source — `imageValue` is a *tile offset*
//! into the sprite's sheet, so a 32x32 frame at offset 16 is drawn 32 pixels
//! further down a 32-pixel-wide sheet.
//!
//! Only the commands the tables below actually use are modelled; add
//! `ANIMCMD_END`/`ANIMCMD_LOOP` when a table needs them.

/// One command of an `AnimCmd` table. The ROM's union overloads `type`: a
/// non-negative value is a frame's `imageValue`, and the negatives are the
/// control commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimCmd {
    /// `ANIMCMD_FRAME(imageValue, duration)` — hold this frame for
    /// `duration` ticks.
    Frame { image: i16, duration: u8 },
    /// `ANIMCMD_JUMP(target)` — continue at command `target`.
    Jump { target: i16 },
    /// `ANIMCMD_END` — the animation stops (the ROM steps back onto the
    /// previous command and sets `animEnded`).
    End,
}

impl AnimCmd {
    pub const fn frame(image: i16, duration: u8) -> Self {
        Self::Frame { image, duration }
    }

    pub const fn jump(target: i16) -> Self {
        Self::Jump { target }
    }
}

/// `sPikachuIntro_PikachuBody_Anim` (src/oak_speech.c:479): the 32x32 body
/// bobs on a one-second cycle — frame 0, then the 1px-lower frame 16.
pub const PIKACHU_BODY_ANIM: &[AnimCmd] =
    &[AnimCmd::frame(0, 30), AnimCmd::frame(16, 30), AnimCmd::jump(0)];

/// `sPikachuIntro_PikachuEars_Anim` (src/oak_speech.c:486): six seconds still,
/// then two ear flicks (frame 8) three seconds apart. Cycle 612 ticks.
pub const PIKACHU_EARS_ANIM: &[AnimCmd] = &[
    AnimCmd::frame(0, 60),
    AnimCmd::frame(0, 60),
    AnimCmd::frame(0, 60),
    AnimCmd::frame(0, 60),
    AnimCmd::frame(0, 60),
    AnimCmd::frame(0, 60),
    AnimCmd::frame(8, 12),
    AnimCmd::frame(0, 12),
    AnimCmd::frame(8, 12),
    AnimCmd::frame(0, 60),
    AnimCmd::frame(0, 60),
    AnimCmd::frame(0, 60),
    AnimCmd::frame(8, 12),
    AnimCmd::frame(0, 12),
    AnimCmd::frame(8, 12),
    AnimCmd::jump(0),
];

/// `sPikachuIntro_PikachuEyes_Anim` (src/oak_speech.c:506): five seconds
/// still, then two blinks (frame 2) some three seconds apart. Cycle 528.
pub const PIKACHU_EYES_ANIM: &[AnimCmd] = &[
    AnimCmd::frame(0, 60),
    AnimCmd::frame(0, 60),
    AnimCmd::frame(0, 60),
    AnimCmd::frame(0, 60),
    AnimCmd::frame(0, 60),
    AnimCmd::frame(2, 8),
    AnimCmd::frame(0, 8),
    AnimCmd::frame(2, 8),
    AnimCmd::frame(0, 60),
    AnimCmd::frame(0, 60),
    AnimCmd::frame(0, 60),
    AnimCmd::frame(2, 8),
    AnimCmd::frame(0, 8),
    AnimCmd::frame(2, 8),
    AnimCmd::jump(0),
];
