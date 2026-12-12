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

/// BLDY sees the expanded RGB555 palette entry. Terrain textures can
/// store a slightly different low three bits for the same palette colour.
pub(crate) fn darken_rgb555(c: Rgba, amount: u32) -> Rgba {
    if amount == 0 { return c; }
    let channel = |v: u8, shift| {
        let expanded = (v & 0xf8) | (v >> 5);
        blend_byte(u32::from(expanded), shift, false, amount) as u8
    };
    Rgba::new(channel(c.r, 0), channel(c.g, 8), channel(c.b, 16), c.a)
}

/// One channel of the brightness registers' own walk, in the oracle's domain:
/// mGBA's 32-bit build holds BGR8 colours (red in bits 0-7, green 8-15, blue
/// 16-23) and its `_brighten` / `_darken` (`src/gba/renderers/
/// software-private.h`) mask a channel out, mix it **at its own shift** and
/// mask it back. The shift is what makes the arithmetic inexact: the green and
/// the blue leave a carry/borrow in the byte below them and the mask drops it.
/// A white screen darkened by one is `(240, 239, 239)` and not `(240, 240,
/// 240)` — exactly what the ROM's own frames show (docs/regression-m1006 §2),
/// and one 5-bit bucket away from what a per-channel 8-bit walk gives.
///
/// `v` is the expanded colour's byte, `shift` its position in the packed word
/// (0 / 8 / 16), `lift` the lighten toward the byte's white (vs the darken
/// toward black) and `amount` the bldy (0..16).
pub(crate) fn blend_byte(v: u32, shift: u32, lift: bool, amount: u32) -> u32 {
    let mask = 0xFFu32 << shift;
    let a = v << shift;
    let out = if lift {
        a + ((mask - a) * amount) / 16
    } else {
        a - (a * amount) / 16
    };
    (out & mask) >> shift
}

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
    /// Native RGB555 blend target, e.g. the wild encounter silhouette.
    Rgb555(u16),
}

impl FadeColor {
    /// The 5-bit target `BlendPalette` mixes toward.
    pub fn target5(self) -> [i32; 3] {
        match self {
            FadeColor::Black => [0, 0, 0],
            FadeColor::White | FadeColor::WhiteAlpha => [31, 31, 31],
            FadeColor::Rgb555(rgb) => [i32::from(rgb & 31), i32::from((rgb >> 5) & 31), i32::from((rgb >> 10) & 31)],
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
    blend_rgb_target(c, color.target5(), coeff)
}

/// The same for one pixel, toward an explicit 5-bit RGB555 target: the move
/// animation scripts hand `BeginNormalPaletteFade` a raw RGB555 `blendColor`
/// (`gSimplePaletteBlendSpriteTemplate`'s arg 4, the scripts' own `RGB_BLACK`),
/// not one of the screen fades' three names, so whoever renders those fades
/// mixes toward the triple itself (M875).
pub fn blend_rgb_target(c: Rgba, target5: [i32; 3], coeff: u8) -> Rgba {
    if coeff == 0 {
        return c;
    }
    Rgba::new(
        blend5(c.r, target5[0], coeff),
        blend5(c.g, target5[1], coeff),
        blend5(c.b, target5[2], coeff),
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
    /// The 5-bit target the walk mixes toward: `color`'s own three names for
    /// every fade that came in through [`PaletteFade::begin`]; the raw RGB555
    /// `blendColor` of a move animation script for
    /// [`PaletteFade::begin_target5`] (which keeps `color` at `Black` — the
    /// walk itself never reads either, only the caller's renderer does).
    target5: [i32; 3],
    /// The bank the *next* call blends — `gPaletteFade.objPaletteToggle`'s
    /// inverse, so the walk alternates BG, OBJ, BG…
    next: FadeBank,
    /// `gPaletteFade.softwareFadeFinishing`: five calls of grace after the
    /// walk lands (`IsSoftwarePaletteFadeFinishing`, src/palette.c:757-777 —
    /// the landing pass sets the flag with the counter at 0 and the call that
    /// finds it at 4 clears the fade).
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
        Self::start(delay, y, target, color.target5(), color, obj_first)
    }

    /// `BeginNormalPaletteFade` where the caller carries the colour itself:
    /// the move animation scripts' `blendColor` is a raw RGB555 word (M875),
    /// and the walk only ever needed the coefficient.
    pub fn begin_target5(
        delay: i32,
        y: u8,
        target: u8,
        target5: [i32; 3],
        obj_first: bool,
    ) -> Self {
        Self::start(delay, y, target, target5, FadeColor::Black, obj_first)
    }

    /// Construct the real owner before its caller invokes UpdatePaletteFade.
    /// The opening host owns actual unfaded/faded/PLTT arrays and the transfer
    /// pending gate; using begin() here would silently consume that first pass.
    pub(crate) fn begin_native_unstepped(delay: i32, y: u8, target: u8,
        color: FadeColor, obj_first: bool) -> Self {
        // BeginNormalPaletteFade takes an s8. PaletteFadeControl stores
        // deltaY in four bits and both delay counters in six bits.
        let delay = delay as i8;
        let delta = if delay < 0 { (2 + delay.unsigned_abs()) & 15 } else { 2 };
        let delay = delay.max(0) as u8 & 63;
        Self { y, target, delta, delay,
            delay_counter: delay, bg_shown: y, obj_shown: y,
            color, target5: color.target5(),
            next: if obj_first { FadeBank::Obj } else { FadeBank::Bg },
            finishing: 0, active: true }
    }

    fn start(
        delay: i32,
        y: u8,
        target: u8,
        target5: [i32; 3],
        color: FadeColor,
        obj_first: bool,
    ) -> Self {
        let mut fade = Self::begin_native_unstepped(delay, y, target, color, obj_first);
        fade.target5 = target5;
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
            // `IsSoftwarePaletteFadeFinishing`: the landing pass *set* the
            // flag, and the counter it reads runs 0 → 4 across the calls
            // after it — so five of them pass before `active` clears (the
            // sixth call's `counter == 4` branch). `finishing` here counts
            // from 1 on the landing pass itself, hence the `5`.
            if self.finishing >= 5 {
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

    /// The 5-bit target `BlendPalette` mixes toward.
    pub fn target5(&self) -> [i32; 3] {
        self.target5
    }

    /// Whether the *next* call blends the BG half: `gPaletteFade
    /// .objPaletteToggle` is a ROM-wide singleton, so a fade that begins
    /// while an earlier one is done opens on whatever half that one's last
    /// pass left (M875 threads that through one animation's own fades).
    pub fn next_is_bg(&self) -> bool {
        self.next == FadeBank::Bg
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

/// BeginFastPaletteFade(FAST_FADE_OUT_TO_BLACK), palette.c:519-688.
/// Mutates each RGB555 channel by -2 on alternating banks, rather than
/// multiplying an unfaded palette by a normal-fade coefficient.
#[derive(Clone, Copy, Debug)]
pub struct FastBlackFade {
    bg_reduction: u8,
    obj_reduction: u8,
    y: u8,
    next: FadeBank,
    finishing: u8,
    active: bool,
}

impl FastBlackFade {
    pub fn begin(obj_first: bool) -> Self {
        let mut fade = Self { bg_reduction: 0, obj_reduction: 0, y: 31,
            next: if obj_first { FadeBank::Obj } else { FadeBank::Bg },
            finishing: 0, active: true };
        fade.tick(); // BeginFastPaletteFadeInternal calls UpdatePaletteFade.
        fade
    }

    pub fn tick(&mut self) {
        if !self.active { return; }
        if self.finishing != 0 {
            if self.finishing == 5 { self.active = false; }
            else { self.finishing += 1; }
            return;
        }
        match self.next {
            FadeBank::Bg => {
                self.bg_reduction = (self.bg_reduction + 2).min(32);
                self.next = FadeBank::Obj;
            }
            FadeBank::Obj => {
                self.obj_reduction = (self.obj_reduction + 2).min(32);
                self.next = FadeBank::Bg;
                self.y = self.y.saturating_sub(2);
                if self.y == 0 {
                    // The final pass CpuFill32s BOTH banks black.
                    self.bg_reduction = 32;
                    self.obj_reduction = 32;
                    self.finishing = 1;
                }
            }
        }
    }

    pub fn active(&self) -> bool { self.active }
    pub fn bg_reduction(&self) -> u8 { self.bg_reduction }
    pub fn obj_reduction(&self) -> u8 { self.obj_reduction }
    pub fn bg_pixel(&self, c: Rgba) -> Rgba { subtract_rgb555(c, self.bg_reduction) }
    pub fn obj_pixel(&self, c: Rgba) -> Rgba { subtract_rgb555(c, self.obj_reduction) }
}

pub fn subtract_rgb555(c: Rgba, reduction: u8) -> Rgba {
    if reduction == 0 { return c; }
    let channel = |v: u8| { let n = (v >> 3).saturating_sub(reduction); (n << 3) | (n >> 2) };
    Rgba::new(channel(c.r), channel(c.g), channel(c.b), c.a)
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
    /// five-call finishing tail (`IsSoftwarePaletteFadeFinishing`), and only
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
        assert_eq!(tail, 5, "five calls of grace (src/palette.c:757-777)");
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
    fn background_brightness_expands_the_palette_colour_before_applying_bldy() {
        // Different baked low bits, same RGB555 input on the display.
        for value in [246, 247] {
            let c = darken_rgb555(Rgba::rgb(value, value, value), 1);
            assert_eq!((c.r, c.g, c.b), (232, 231, 231));
        }
        let c = darken_rgb555(Rgba::rgb(255, 255, 255), 15);
        assert_eq!((c.r, c.g, c.b), (16, 15, 15));
    }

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

    #[test]
    fn fast_black_subtracts_channels_and_waits_for_both_banks() {
        for obj_first in [false, true] {
            let mut fade = FastBlackFade::begin(obj_first);
            let mut bg_passes = usize::from(!obj_first);
            let mut obj_passes = usize::from(obj_first);
            let mut next_obj = !obj_first;
            while obj_passes < 16 {
                for v in 0u8..32 {
                    let input = Rgba::new((v << 3)|(v >> 2),255,0,97);
                    for (got, passes) in [(fade.bg_pixel(input),bg_passes),(fade.obj_pixel(input),obj_passes)] {
                        let n = v.saturating_sub((passes*2) as u8);
                        let white = 31u8.saturating_sub((passes*2) as u8);
                        assert_eq!(got,Rgba::new((n<<3)|(n>>2),(white<<3)|(white>>2),0,97));
                    }
                }
                assert!(fade.active());
                if next_obj { obj_passes += 1; } else { bg_passes += 1; }
                next_obj = !next_obj;
                fade.tick();
            }
            assert_eq!((fade.bg_reduction(),fade.obj_reduction()),(32,32));
            for _ in 0..4 { assert!(fade.active()); fade.tick(); }
            assert!(fade.active());
            fade.tick();
            assert!(!fade.active());
            fade.tick();
            assert_eq!(fade.obj_pixel(Rgba::rgb(255,255,255)),Rgba::BLACK);
        }
        let c=Rgba::rgb(66,66,66);
        assert_eq!(subtract_rgb555(c,2),Rgba::rgb(49,49,49));
        assert_ne!(subtract_rgb555(c,2),blend_rgb(c,FadeColor::Black,2));
    }

    /// M875: a move animation script hands the walk a raw RGB555 `blendColor`
    /// (`gSimplePaletteBlendSpriteTemplate`'s arg 4 — the scripts' own
    /// `RGB_BLACK` / `RGB_WHITE`), and the renderer mixes toward those 5-bit
    /// channels with `BlendPalette`'s own arithmetic.  `FadeColor`'s three
    /// names are the same call with their own target triple.
    #[test]
    fn a_raw_rgb555_target_mixes_like_the_named_ones() {
        let c = Rgba::new(200, 100, 50, 255);
        assert_eq!(
            blend_rgb_target(c, [0, 0, 0], 16),
            Rgba::new(0, 0, 0, 255),
            "coefficient 16 is the target itself"
        );
        let white = blend_rgb_target(c, [31, 31, 31], 16);
        assert_eq!((white.r, white.g, white.b), (255, 255, 255));
        // Toward black at 1/16: 5-bit 26 → 24, floor (−26 >> 4 = −2).
        assert_eq!(
            blend_rgb_target(Rgba::new(26 << 3, 0, 0, 255), [0, 0, 0], 1).r,
            (24 << 3) | (24 >> 2)
        );
        // A coefficient of 0 is the pixel itself, whatever the target.
        assert_eq!(blend_rgb_target(c, [31, 0, 31], 0), c);
        // The named path *is* the raw one.
        assert_eq!(
            blend_rgb(c, FadeColor::Black, 5),
            blend_rgb_target(c, FadeColor::Black.target5(), 5)
        );
    }

    /// M875: `BeginNormalPaletteFade` with a raw target carries it as 5-bit
    /// channels, and the walk's own `y`/`obj_first` are the same as the named
    /// path's.
    #[test]
    fn begin_target5_carries_the_raw_colour() {
        let f = PaletteFade::begin_target5(2, 0, 9, [0, 0, 0], false);
        assert_eq!(f.target5(), [0, 0, 0]);
        assert_eq!(f.y(), 0, "the walk opens where it was armed");
        // `begin` took the fade's first call on the spot, and that call was
        // the BG half (obj_first = false), so the *next* one is the OBJ's.
        assert!(!f.next_is_bg(), "the Begin's own call took the BG half");
        assert!(f.active());
        let g = PaletteFade::begin_target5(2, 0, 9, [0, 0, 0], true);
        assert!(g.next_is_bg(), "obj_first = true leaves the BG half next");
    }
}

/// FadeScreen's weather-owned fade-in. Rain/snow/shade/drought advance
/// fadeScreenCounter independently of gPaletteFade, ignoring delay and its
/// finishing tail (field_weather.c FadeInScreen_RainShowShade/Drought).
/// Fog horizontal keeps one additional task call before reporting idle.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WeatherFadeIn {
    counter: u8,
    fog_horizontal: bool,
}
impl WeatherFadeIn {
    pub fn for_weather(weather: &str) -> Option<Self> {
        match weather {
            "WEATHER_RAIN" | "WEATHER_RAIN_THUNDERSTORM" | "WEATHER_DOWNPOUR"
            | "WEATHER_SNOW" | "WEATHER_SHADE" | "WEATHER_DROUGHT" =>
                Some(Self {counter:0,fog_horizontal:false}),
            "WEATHER_FOG_HORIZONTAL" => Some(Self {counter:0,fog_horizontal:true}),
            _ => None,
        }
    }
    pub fn active(&self) -> bool {
        self.counter < 16 || (self.fog_horizontal && self.counter == 16)
    }
    /// The visible palette is the preceding weather pass: GBA VBlank copies
    /// it before this frame's tasks. Preserve that ordering for immediate draw.
    pub fn tick(&mut self) -> u8 {
        let visible=16u8.saturating_sub(self.counter);
        if self.active() {self.counter+=1;}
        visible
    }
}

#[cfg(test)]
mod weather_fade_tests {
    use super::WeatherFadeIn;
    #[test]
    fn weather_fade_uses_sixteen_steps_without_palette_tail() {
        for weather in ["WEATHER_RAIN","WEATHER_RAIN_THUNDERSTORM","WEATHER_DOWNPOUR",
            "WEATHER_SNOW","WEATHER_SHADE","WEATHER_DROUGHT"] {
            let mut f=WeatherFadeIn::for_weather(weather).unwrap();
            for coeff in (1..=16).rev() {assert!(f.active());assert_eq!(f.tick(),coeff);}
            assert!(!f.active());assert_eq!(f.tick(),0);
        }
        let mut fog=WeatherFadeIn::for_weather("WEATHER_FOG_HORIZONTAL").unwrap();
        for _ in 0..16 {fog.tick();}
        assert!(fog.active());assert_eq!(fog.tick(),0);assert!(!fog.active());
        for weather in ["WEATHER_NONE","WEATHER_SUNNY","WEATHER_SUNNY_CLOUDS",
            "WEATHER_VOLCANIC_ASH","WEATHER_SANDSTORM","WEATHER_FOG_DIAGONAL","WEATHER_UNDERWATER"] {
            assert!(WeatherFadeIn::for_weather(weather).is_none());
        }
    }
}
