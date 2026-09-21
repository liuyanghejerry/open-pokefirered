//! `gPaletteFade`'s software walk (M862): `UpdateNormalPaletteFade`
//! (src/palette.c:391-467) blends **one bank a frame** — the BG half on the
//! even calls, the OBJ half on the odd ones — and `y` steps only *after* the
//! OBJ pass, so a fade that walks two units a step has its two banks one step
//! apart on the frames in between. That is what the ROM's own frames show
//! (docs/regression-m861/notes.md measured BG `2·floor(k/2)` against OBJ
//! `2·floor((k-1)/2)` on the registration screen's white-out), and it is the
//! model every screen in the port that used to mix the finished picture with a
//! single coefficient reads its two from now.
//!
//! `BlendPalette` itself lives in src/blend_palette.c:5-24 as
//! `c + (((target - c) * coeff) >> 4)` over 5-bit channels — an *arithmetic*
//! shift, i.e. it floors toward −∞ (what a fade *down* needs). [`blend5`] and
//! [`blend_rgb`] are that, once.

use dotzuki_engine::render::Rgba;

/// Which half of `gPaletteFade_selectedPalettes` a call blends
/// (`gPaletteFade.objPaletteToggle`): the BG palettes or the OBJ ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FadeBank {
    Bg,
    Obj,
}

/// `gPaletteFade.blendColor`: what the fade walks toward.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FadeColor {
    Black,
    White,
    /// `RGB_WHITEALPHA` (the boot notices' own).
    WhiteAlpha,
}

impl FadeColor {
    /// The 5-bit target `BlendPalette` mixes toward.
    pub fn target5(self) -> [i32; 3] {
        match self {
            FadeColor::Black => [0, 0, 0],
            FadeColor::White | FadeColor::WhiteAlpha => [31, 31, 31],
        }
    }
}

/// `BlendPalette`'s own mix for one 5-bit channel: `c + (((target - c) *
/// coeff) >> 4)`, arithmetic shift and all.
pub fn blend5(v: u8, target5: i32, coeff: u8) -> u8 {
    let v5 = (v as i32) >> 3;
    let n5 = v5 + (((target5 - v5) * coeff as i32) >> 4);
    ((n5 << 3) | (n5 >> 2)) as u8
}

/// The same for one pixel, toward `color`'s target.
pub fn blend_rgb(c: Rgba, color: FadeColor, coeff: u8) -> Rgba {
    if coeff == 0 {
        return c;
    }
    let t = color.target5();
    Rgba::new(
        blend5(c.r, t[0], coeff),
        blend5(c.g, t[1], coeff),
        blend5(c.b, t[2], coeff),
        c.a,
    )
}

/// One `UpdatePaletteFade` call's own result: the bank it blended and the
/// coefficient (`gPaletteFade.y`) it blended with.
pub type FadePass = (FadeBank, u8);

/// `gPaletteFade`'s software fade (`BeginNormalPaletteFade` /
/// `UpdateNormalPaletteFade`, src/palette.c:151-190, :391-467).
#[derive(Clone, Copy, Debug)]
pub struct PaletteFade {
    /// `gPaletteFade.y`: the coefficient the last pass applied — the BG bank's
    /// own reading (`bg_coeff`).
    y: u8,
    target: u8,
    /// `gPaletteFade.deltaY`: two units a step unless `BeginNormalPaletteFade`
    /// was handed a negative delay.
    delta: u8,
    delay: u8,
    delay_counter: u8,
    /// The coefficient each bank's palettes *last carried*. `y` steps right
    /// after the OBJ pass, so on the frames after it the walk's own `y` is
    /// already the value the *next* BG pass will take — the two shown values
    /// are what the screen actually reads.
    bg_shown: u8,
    obj_shown: u8,
    color: FadeColor,
    /// The bank the *next* call blends — `gPaletteFade.objPaletteToggle`'s
    /// inverse, so the walk alternates BG, OBJ, BG…
    next: FadeBank,
    /// `gPaletteFade.softwareFadeFinishing`: four calls of grace after the
    /// walk lands (`IsSoftwarePaletteFadeFinishing`, src/palette.c:757-777).
    finishing: u8,
    active: bool,
}

impl PaletteFade {
    /// `BeginNormalPaletteFade` (src/palette.c:151-190): set the walk up and
    /// take its first call on the spot (that is what the function does, and
    /// what every measured frame in the port assumes).
    ///
    /// `obj_first` is where the **globally** alternating toggle happens to
    /// stand. In the ROM `gPaletteFade.objPaletteToggle` is a singleton that
    /// outlives one fade, so which half a fade opens on is a fact about the
    /// calls before it; the port pins it per fade from the ROM's own frames
    /// (the registration screen's white-out opens on the BG half, its close's
    /// fade to black on the OBJ one — docs/regression-m862/notes.md).
    pub fn begin(delay: i32, y: u8, target: u8, color: FadeColor, obj_first: bool) -> Self {
        let mut delta = 2u8;
        let mut delay = delay;
        if delay < 0 {
            delta = delta.saturating_add((-delay).min(255) as u8);
            delay = 0;
        }
        let mut fade = PaletteFade {
            y,
            target,
            delta,
            delay: delay.min(255) as u8,
            delay_counter: delay.min(255) as u8,
            bg_shown: y,
            obj_shown: y,
            color,
            next: if obj_first { FadeBank::Obj } else { FadeBank::Bg },
            finishing: 0,
            active: true,
        };
        fade.tick();
        fade
    }

    /// One `UpdatePaletteFade` call: `None` when this call blended nothing
    /// (a delay frame, the finishing tail, or an inactive fade).
    pub fn tick(&mut self) -> Option<FadePass> {
        if !self.active {
            return None;
        }
        if self.finishing > 0 {
            // `IsSoftwarePaletteFadeFinishing`: four calls, then the fade is
            // done.
            if self.finishing >= 4 {
                self.active = false;
            } else {
                self.finishing += 1;
            }
            return None;
        }
        if self.next == FadeBank::Bg {
            // `delayCounter` only runs on the BG half.
            if self.delay_counter < self.delay {
                self.delay_counter += 1;
                return None;
            }
            self.delay_counter = 0;
        }
        let bank = self.next;
        let pass = (bank, self.y);
        match bank {
            FadeBank::Bg => self.bg_shown = self.y,
            FadeBank::Obj => self.obj_shown = self.y,
        }
        self.next = match bank {
            FadeBank::Bg => FadeBank::Obj,
            FadeBank::Obj => FadeBank::Bg,
        };
        if bank == FadeBank::Obj {
            // `if (!gPaletteFade.objPaletteToggle)`: the step waits for the
            // OBJ pass.
            if self.y == self.target {
                self.finishing = 1;
            } else if self.y < self.target {
                self.y = (self.y + self.delta).min(self.target);
            } else {
                self.y = self.y.saturating_sub(self.delta).max(self.target);
            }
        }
        Some(pass)
    }

    /// The coefficient the **BG** bank's palettes carry.
    pub fn bg_coeff(&self) -> u8 {
        self.bg_shown
    }

    /// The coefficient the **OBJ** bank's palettes carry: one step behind on
    /// the frames the BG half has just taken.
    pub fn obj_coeff(&self) -> u8 {
        self.obj_shown
    }

    /// The walk's own `y` (`gPaletteFade.y`).
    pub fn y(&self) -> u8 {
        self.y
    }

    pub fn target(&self) -> u8 {
        self.target
    }

    pub fn color(&self) -> FadeColor {
        self.color
    }

    pub fn active(&self) -> bool {
        self.active
    }

    /// Whether the walk is in its finishing tail (the fade has landed but the
    /// ROM keeps the register for four more calls).
    pub fn finishing(&self) -> bool {
        self.finishing > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The walk's own cadence: one bank a frame, `y` stepping only after the
    /// OBJ pass — so a fade that opens on the BG half shows `y` in the BG one
    /// call before the OBJ has it (the ROM's own frames,
    /// docs/regression-m862/notes.md).
    #[test]
    fn one_bank_a_frame_and_y_steps_after_the_obj_pass() {
        let mut f = PaletteFade::begin(0, 0, 16, FadeColor::White, false);
        // `begin` took its first call: the BG half with y = 0.
        assert_eq!(f.bg_coeff(), 0);
        assert_eq!(f.obj_coeff(), 0);
        // Next call: the OBJ half still carries 0, and *now* y steps to 2 —
        // but no bank has taken 2 yet, so the screen still reads 0/0.
        assert_eq!(f.tick(), Some((FadeBank::Obj, 0)));
        assert_eq!(f.bg_coeff(), 0, "the BG bank has not taken 2 yet");
        assert_eq!(f.obj_coeff(), 0);
        // The BG pass applies 2; the OBJ catches up on the call after it.
        assert_eq!(f.tick(), Some((FadeBank::Bg, 2)));
        assert_eq!(f.bg_coeff(), 2);
        assert_eq!(f.obj_coeff(), 0, "the OBJ bank is one step behind");
        assert_eq!(f.tick(), Some((FadeBank::Obj, 2)));
        assert_eq!(f.obj_coeff(), 2);
        assert_eq!(f.tick(), Some((FadeBank::Bg, 4)));
        assert_eq!(f.bg_coeff(), 4, "and the walk has stepped again");
    }

    /// A fade that opens on the OBJ half (`obj_first`): the walk steps its `y`
    /// on the very first call, but the *BG* bank has not taken that value yet
    /// — which is what makes the registration screen's close start with the
    /// page's own colours and dim a frame later
    /// (docs/regression-m862/notes.md).
    #[test]
    fn a_fade_that_opens_on_the_obj_half_leaves_the_bg_at_its_start() {
        let mut f = PaletteFade::begin(0, 0, 16, FadeColor::Black, true);
        assert_eq!(f.y(), 2, "the OBJ pass's own step already landed");
        assert_eq!(f.bg_coeff(), 0, "but the BG bank still carries 0");
        assert_eq!(f.obj_coeff(), 0);
        assert_eq!(f.tick(), Some((FadeBank::Bg, 2)));
        assert_eq!(f.bg_coeff(), 2);
        assert_eq!(f.obj_coeff(), 0);
    }

    /// The two banks really do differ on the frames in between: BG and OBJ
    /// one step apart, which is what the port's single-coefficient mixes
    /// could never show.
    #[test]
    fn the_two_banks_are_one_step_apart_in_between() {
        let mut f = PaletteFade::begin(0, 0, 16, FadeColor::White, false);
        let mut pairs = vec![(f.bg_coeff(), f.obj_coeff())];
        while f.active() {
            f.tick();
            pairs.push((f.bg_coeff(), f.obj_coeff()));
        }
        assert!(
            pairs.iter().any(|(bg, obj)| bg != obj),
            "some frame has to carry the two apart: {pairs:?}"
        );
        // The BG leads: it never trails the OBJ by more than the step, and the
        // OBJ never leads at all.
        for (bg, obj) in &pairs {
            assert!(bg >= obj, "the OBJ bank never leads: {pairs:?}");
            assert!(bg - obj <= 2, "and never more than one step behind");
        }
    }

    /// `y` lands on the target, the *next* OBJ pass flips the walk into its
    /// four-call finishing tail (`IsSoftwarePaletteFadeFinishing`), and only
    /// then does it go inactive.
    #[test]
    fn the_walk_lands_and_finishes() {
        let mut f = PaletteFade::begin(0, 0, 4, FadeColor::Black, false);
        let mut calls = 0;
        while !f.finishing() {
            f.tick();
            calls += 1;
            assert!(calls < 40, "the walk never landed: y = {}", f.y());
        }
        assert_eq!(f.y(), 4, "it landed on the target");
        let mut tail = 0;
        while f.active() {
            f.tick();
            tail += 1;
            assert!(tail < 8, "the finishing tail never ran out");
        }
        assert_eq!(tail, 4, "four calls of grace (src/palette.c:757-777)");
    }

    /// The delay counter runs on the BG half only, and it *slows* the walk
    /// rather than holding it: `BeginNormalPaletteFade` arms it at `delay`, so
    /// the first call applies, and every BG pass after that has to climb back
    /// to `delay` before another one lands (`UpdateNormalPaletteFade`'s first
    /// branch — the OBJ passes keep their own cadence throughout).
    #[test]
    fn the_delay_counter_runs_on_the_bg_half() {
        fn calls_to_target(delay: i32) -> (usize, usize) {
            let mut f = PaletteFade::begin(delay, 0, 16, FadeColor::Black, false);
            let (mut calls, mut idle) = (0, 0);
            while f.y() < 16 {
                if f.tick().is_none() {
                    idle += 1;
                }
                calls += 1;
                assert!(calls < 200, "the walk never landed");
            }
            (calls, idle)
        }
        let (plain, plain_idle) = calls_to_target(0);
        let (slow, slow_idle) = calls_to_target(2);
        assert_eq!(plain_idle, 0, "with no delay every call blends something");
        assert!(slow > plain, "a delayed fade takes more calls: {slow} vs {plain}");
        assert!(
            slow_idle > 1,
            "because its BG half sits out those calls: {slow_idle} idle"
        );
    }

    /// `BlendPalette`'s arithmetic: 5-bit channels, arithmetic shift (it
    /// floors toward −∞ — a fade down needs that), and `coeff` 0/16 are the
    /// two fixed points.
    #[test]
    fn blend5_is_the_roms_arithmetic() {
        // (26 → 31) at 8/16: 26 + ((5 * 8) >> 4) = 26 + 2 = 28.
        assert_eq!(blend5(26 << 3, 31, 8), (28 << 3) | (28 >> 2));
        // Toward black at 1/16: 26 + ((0 - 26) >> 4) = 26 + (-2) = 24 (the
        // shift floors: -26 >> 4 is -2, not -1).
        assert_eq!(blend5(26 << 3, 0, 1), (24 << 3) | (24 >> 2));
        // Coefficient 0 changes nothing (on a value that is already 5-bit).
        let five_bit = (25 << 3) | (25 >> 2);
        assert_eq!(blend5(five_bit, 31, 0), five_bit);
        assert_eq!(blend5(200, 31, 16), (31 << 3) | (31 >> 2), "16 is the target");
        let white = Rgba::new(200, 100, 50, 255);
        let mixed = blend_rgb(white, FadeColor::White, 16);
        assert_eq!((mixed.r, mixed.g, mixed.b), (255, 255, 255));
    }
}
