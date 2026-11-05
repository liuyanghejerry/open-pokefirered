//! The emote bubbles (`MovementAction_Emote*` → `FLDEFF_*_ICON`):
//! `src/event_object_movement.c:7068-7100` starts the field effect,
//! `src/trainer_see.c:647-655` is its sprite template, the graphics are
//! `graphics/misc/emoticons.png` (extracted to `assets/field_effects/`), and
//! each emote's animation is three frames of **4 / 4 / 52**
//! (`sAnimCmd_ExclamationMark1` …, `src/trainer_see.c:604-638`) — a bubble
//! lives 60 frames.

/// One emote's 16×16 RGBA frames (3 of them) plus the count of frames it is
/// displayed for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Emote {
    Exclamation,
    DoubleExclamation,
    X,
    Smile,
    Question,
}

impl Emote {
    /// The animation's own clock: `ANIMCMD_FRAME(0, 4) ANIMCMD_FRAME(1, 4)
    /// ANIMCMD_FRAME(2, 52)` = 60 frames (`src/trainer_see.c:604-609`).
    pub const LIFETIME: u32 = 4 + 4 + 52;

    /// The three frame durations, in order.
    pub const FRAME_TICKS: [u32; 3] = [4, 4, 52];

    /// `SetIconSpriteData(…, FLDEFF_*_ICON, 0)` picks the animation
    /// (`src/trainer_see.c:657-680`): the exclamation mark is effect 0, the
    /// double one 1, … — the order of `sSpriteAnimTable_Emoticons`
    /// (`:639-645`).
    pub fn from_effect(id: u16) -> Option<Emote> {
        match id {
            0 => Some(Emote::Exclamation),
            1 => Some(Emote::DoubleExclamation),
            2 => Some(Emote::X),
            3 => Some(Emote::Smile),
            4 => Some(Emote::Question),
            _ => None,
        }
    }

    /// The three native animation slots. EmoteSheet::frame resolves the
    /// sSpriteImages_Emoticons indirection before reading the PNG frame.
    pub fn frames(self) -> [usize; 3] {
        match self {
            Emote::Exclamation => [0, 1, 2],
            Emote::X => [3, 4, 5],
            Emote::DoubleExclamation => [6, 7, 8],
            Emote::Smile => [9, 10, 11],
            Emote::Question => [12, 13, 14],
        }
    }

    /// SpriteCB_TrainerIcons integrates velocity -5, increasing it until
    /// the displacement returns to zero. `t` counts completed callbacks.
    pub fn bounce_y_at(t: u32) -> i32 {
        let t = t.min(11) as i32;
        t * (t - 11) / 2
    }

    /// Which of the three frames is showing `t` frames into the bubble.
    pub fn frame_at(self, t: u32) -> usize {
        let f = self.frames();
        if t < Self::FRAME_TICKS[0] {
            f[0]
        } else if t < Self::FRAME_TICKS[0] + Self::FRAME_TICKS[1] {
            f[1]
        } else {
            f[2]
        }
    }
}

/// The extracted sheet: 16×16 RGBA frames, `frames()` of them.
pub struct EmoteSheet {
    pub pixels: &'static [u8],
    pub frame_px: usize,
    pub frames: usize,
}

const SHEET: &[u8] = include_bytes!("../../../assets/field_effects/emoticons.bin");

impl EmoteSheet {
    pub fn shared() -> &'static EmoteSheet {
        static SHEET_ONCE: std::sync::OnceLock<EmoteSheet> = std::sync::OnceLock::new();
        SHEET_ONCE.get_or_init(|| EmoteSheet { pixels: crate::studio_ui_art::sheet("field_emotes").unwrap_or(SHEET), frame_px: 16, frames: 15 })
    }

    /// The RGBA bytes of one frame.
    pub fn frame(&self, index: usize) -> Option<&'static [u8]> {
        if index >= self.frames {
            return None;
        }
        // trainer_see.c sSpriteImages_Emoticons swaps the X and double-!
        // rows relative to the PNG. Custom sheets retain the same PNG layout.
        const SOURCES: [usize; 15] = [0, 1, 2, 6, 7, 8, 3, 4, 5, 9, 10, 11, 12, 13, 14];
        let source = *SOURCES.get(index)?;
        let stride = self.frame_px * self.frame_px * 4;
        self.pixels.get(source * stride..(source + 1) * stride)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_sprite_image_table_and_every_emote_frame_match_png_pixels() {
        let data: serde_json::Value = serde_json::from_str(include_str!(
            "../../../assets/vs_seeker_native/emotes.json"
        )).unwrap();
        let sheet = EmoteSheet { pixels: SHEET, frame_px: 16, frames: 15 };
        for (name, emote) in [("Exclamation", Emote::Exclamation),
            ("DoubleExclamation", Emote::DoubleExclamation), ("X", Emote::X),
            ("Smile", Emote::Smile), ("Question", Emote::Question)] {
            let expected = &data["animations"][name];
            for tick in 0..Emote::LIFETIME {
                let phase = if tick < 4 {0} else if tick < 8 {1} else {2};
                let frame = emote.frame_at(tick);
                assert_eq!(frame as u64, expected[phase][0].as_u64().unwrap());
                assert_eq!(Emote::FRAME_TICKS[phase] as u64, expected[phase][1].as_u64().unwrap());
                let hash = sheet.frame(frame).unwrap().iter().fold(2166136261u32,
                    |hash, byte| (hash ^ u32::from(*byte)).wrapping_mul(16777619));
                assert_eq!(format!("{hash:08x}"), data["frames"][frame]["rgba_fnv32"].as_str().unwrap(),
                    "{name} tick {tick}: native frame {frame}");
            }
        }
    }

    /// The sheet is the ROM's own 3 × 5 layout, and every emote's three
    /// frames are inside it.
    #[test]
    fn the_sheet_holds_fifteen_frames() {
        let sheet = EmoteSheet::shared();
        assert_eq!(sheet.frames, 15);
        assert_eq!(sheet.pixels.len(), 15 * 16 * 16 * 4);
        assert!(sheet.frame(14).is_some());
        assert!(sheet.frame(15).is_none());
        for e in [
            Emote::Exclamation,
            Emote::X,
            Emote::DoubleExclamation,
            Emote::Smile,
            Emote::Question,
        ] {
            for f in e.frames() {
                assert!(sheet.frame(f).is_some(), "{e:?} frame {f}");
            }
            // A frame with ink in it (not an empty tile).
            let px = sheet.frame(e.frames()[2]).unwrap();
            assert!(
                px.chunks(4).any(|c| c[3] > 0),
                "{e:?}'s held frame has pixels"
            );
        }
    }

    /// The animation is 4 / 4 / 52 (`src/trainer_see.c:604-609`): the bubble
    /// pops on its first frame, swaps once, then holds the third for 52.
    #[test]
    fn the_bubble_lives_sixty_frames() {
        let e = Emote::Exclamation;
        assert_eq!(Emote::LIFETIME, 60);
        assert_eq!(e.frame_at(0), 0);
        assert_eq!(e.frame_at(3), 0);
        assert_eq!(e.frame_at(4), 1);
        assert_eq!(e.frame_at(7), 1);
        assert_eq!(e.frame_at(8), 2);
        assert_eq!(e.frame_at(59), 2);
    }

    #[test]
    fn icon_bounce_matches_native_callback_integration() {
        let (mut displacement, mut velocity) = (0, -5);
        for callbacks in 0..60 {
            assert_eq!(Emote::bounce_y_at(callbacks), displacement);
            displacement += velocity;
            if displacement != 0 { velocity += 1; } else { velocity = 0; }
        }
    }

    /// `FLDEFF_*_ICON` ids map to the emotes in the table's own order.
    #[test]
    fn effect_ids_pick_the_right_emote() {
        assert_eq!(Emote::from_effect(0), Some(Emote::Exclamation));
        assert_eq!(Emote::from_effect(1), Some(Emote::DoubleExclamation));
        assert_eq!(Emote::from_effect(2), Some(Emote::X));
        assert_eq!(Emote::from_effect(3), Some(Emote::Smile));
        assert_eq!(Emote::from_effect(4), Some(Emote::Question));
        assert_eq!(Emote::from_effect(5), None);
    }
}
