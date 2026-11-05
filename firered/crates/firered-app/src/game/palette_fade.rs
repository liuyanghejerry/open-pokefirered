use super::*;

/// `fadescreen`'s own state (`ScrCmd_fadescreen` → `FadeScreen`,
/// src/field_weather.c:691-757): `gPaletteFade`'s 16-step blend toward black or
/// white. `UpdatePaletteFade` (src/palette.c:396-430) alternates the BG and OBJ
/// palettes, so one step lands every two frames at the default speed (`delay`
/// adds that many frames per step, which `fadescreenspeed` uses), and the
/// script is held until the blend is done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScreenFade {
    /// `FADE_*` (include/constants/field_weather.h:19-22): 0 from black,
    /// 1 to black, 2 from white, 3 to white.
    pub mode: u8,
    /// `gPaletteFade.y`: the blend, 0..=16 sixteenths.
    pub y: u8,
    /// Frames until the next step (one countdown frame plus the speed bonus:
    /// a step lands every two frames, the BG/OBJ alternation).
    pub frames: u8,
    /// `gPaletteFade_delay`: `fadescreenspeed`'s extra frames per step.
    pub speed: u8,
}

/// The ROM's *software* palette fade (`BeginNormalPaletteFade` +
/// `UpdateNormalPaletteFade` + `BlendPalette`, src/palette.c:151/393 and
/// src/blend_palette.c:5): `y` starts at `startY`, every palette entry is
/// blended toward the blend colour (black, for every screen that opens or
/// closes with one) and then `y` steps by `deltaY` (2, or more with the
/// negative-delay form) toward `targetY` until it lands there. The blend is
/// 5-bit *signed*: `c + (((blend - c) * y) >> 4)` — for black that is
/// `c - ceil(c * y / 16)`, which is what the ROM's own fade frames show
/// (docs/regression-m640).
#[derive(Debug, Clone, Copy)]
pub(crate) struct PaletteFade {
    pub(super) y: i32,
    pub(super) target: i32,
    pub(super) delta: i32,
    /// `gPaletteFade.delayCounter` / `gPaletteFade_delay`: frames to sit out
    /// before each step, used by the slower screen transitions.
    pub(super) delay: i32,
    pub(super) delay_counter: i32,
    /// `gPaletteFade.objPaletteToggle`: each update blends *one* half of the
    /// palettes (BG on the even passes, OBJ on the odd ones) and only the
    /// odd pass carries the `y` step, so a fade's visible rate is `deltaY`
    /// every two frames — which is what the ROM's own frames show
    /// (docs/regression-m642).
    pub(super) obj_toggle: bool,
    /// `gPaletteFade.active`.
    pub(crate) active: bool,
}

impl PaletteFade {
    pub(crate) fn settled(y: i32) -> Self {
        let mut fade = Self::begin(y, y);
        fade.active = false;
        fade
    }

    /// `BeginNormalPaletteFade(PALETTES_ALL, delay, start, target, RGB_BLACK)`:
    /// `deltaY` starts at 2 and a *negative* delay trades itself for speed
    /// (`deltaY += -delay`, `delay = 0`), which is how the bag and the party
    /// screen fade twice as fast (`delay = -2` → `deltaY = 4`,
    /// src/item_menu.c:510/924, src/party_menu.c:597/611).
    pub(crate) fn begin(start: i32, target: i32) -> Self {
        Self::begin_with_delay(start, target, 0)
    }

    pub(crate) fn begin_with_delay(start: i32, target: i32, delay: i32) -> Self {
        let (delta, delay) = if delay < 0 {
            (2 + -delay, 0)
        } else {
            (2, delay)
        };
        Self {
            y: start,
            target,
            delta,
            delay,
            delay_counter: delay,
            // `BeginNormalPaletteFade` runs one update itself, which leaves
            // the toggle on the OBJ half.
            obj_toggle: true,
            active: true,
        }
    }

    pub(crate) fn y(&self) -> i32 {
        self.y
    }

    /// One `UpdatePaletteFade`: the frame *at* the current `y` is the one the
    /// caller draws, then `y` steps — unless a delay is still counting down
    /// (`UpdateNormalPaletteFade`'s own `delayCounter` gate).
    pub(crate) fn tick(&mut self) {
        if !self.active {
            return;
        }
        // The delay gate only sits on the BG half (`UpdateNormalPaletteFade`).
        if !self.obj_toggle {
            if self.delay_counter < self.delay {
                self.delay_counter += 1;
                return;
            }
            self.delay_counter = 0;
        }
        self.obj_toggle = !self.obj_toggle;
        if !self.obj_toggle {
            // The OBJ half carries the step.
            if self.y == self.target {
                self.active = false;
                return;
            }
            let step = if self.y < self.target { self.delta } else { -self.delta };
            self.y = (self.y + step).clamp(
                self.y.min(self.target),
                self.y.max(self.target),
            );
        }
    }
}

/// `BlendPalette(_, 16, y, RGB_WHITE)` over a whole frame — the other half of
/// the ROM's software fade (`src/blend_palette.c:5-20`: `c + ((31 - c) * y) >> 4`
/// in 5-bit, then the GBA's own expansion). The intro's white lead-ins are this
/// blend, and doing it in 8-bit instead leaves every pixel a unit or two off.
pub(crate) fn apply_white_fade(fb: &mut FrameBuffer, y: i32) {
    if y <= 0 {
        return;
    }
    let y = y.min(16) as u32;
    for px in fb.data.chunks_exact_mut(4) {
        for c in 0..3 {
            let v5 = (px[c] as u32) >> 3;
            let n5 = v5 + (((31 - v5) * y) >> 4);
            px[c] = ((n5 << 3) | (n5 >> 2)) as u8;
        }
    }
}

pub(crate) fn apply_black_fade(fb: &mut FrameBuffer, y: i32) {
    if y <= 0 {
        return;
    }
    let y = y.min(16) as u32;
    for px in fb.data.chunks_exact_mut(4) {
        for c in 0..3 {
            let v5 = (px[c] as u32) >> 3;
            let n5 = v5 - (v5 * y + 15) / 16;
            px[c] = ((n5 << 3) | (n5 >> 2)) as u8;
        }
    }
}
