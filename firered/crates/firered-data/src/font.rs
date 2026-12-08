//! FireRed latin font (from `graphics/fonts/latin_normal`) and text layout.
//!
//! Glyph geometry follows gbagfx's latfont conversion: char codes index
//! 16x16 glyphs directly (verified against the width table in the decomp's
//! `src/text.c`). Glyph bytes are 2bpp: 0 = background, 1..3 = ink shades.

use crate::font_gen::{ascii_to_code, GLYPHS, WIDTHS};
use crate::text_codes::{self, Control, ParsedControl};

/// Glyph cell size in pixels (height includes ascender+descender space).
pub const GLYPH_W: usize = 16;
pub const GLYPH_H: usize = 16;
/// 2bpp: 16 px per row = 4 bytes.
const BYTES_PER_ROW: usize = 4;

/// The font's ink shades (palette of latin_normal.png): index 1 is the
/// glyph body (dark gray), 2 the drop shadow (light gray). Index 3 is the
/// white cell background — the game's renderer maps it to bg like index 0,
/// so it must never be painted.
pub const INK_SHADES: [u8; 4] = [0, 0x58, 0xD8, 0xF8];

/// `sKeypadIcons` (src/text.c:81-96): the button glyphs `{A_BUTTON}` and
/// friends print as — `(tile offset, width, height)`, blitted out of
/// [`KEYPAD_ICONS`] as a 128-px-wide bitmap (`DrawKeypadIcon`, :1334).
pub static KEYPAD_ICON_SIZES: &[(usize, u8, u8)] = &[
    (0x0, 8, 12),   // CHAR_A_BUTTON (id 0, charmap `F8 00`)
    (0x1, 8, 12),   // CHAR_B_BUTTON
    (0x2, 16, 12),  // CHAR_L_BUTTON
    (0x4, 16, 12),  // CHAR_R_BUTTON
    (0x6, 24, 12),  // CHAR_START_BUTTON
    (0x9, 24, 12),  // CHAR_SELECT_BUTTON
    (0xC, 8, 12),   // CHAR_DPAD_UP
    (0xD, 8, 12),   // CHAR_DPAD_DOWN
    (0xE, 8, 12),   // CHAR_DPAD_LEFT
    (0xF, 8, 12),   // CHAR_DPAD_RIGHT
    (0x20, 8, 12),  // CHAR_DPAD_UPDOWN
    (0x21, 8, 12),  // CHAR_DPAD_LEFTRIGHT
    (0x22, 8, 12),  // CHAR_DPAD_NONE
];

/// The raw sheet [`keypad_icon_pixel`] reads: `gKeypadIconTiles` as 4bpp, a
/// 128-px-wide bitmap (64 bytes a row).
pub use crate::font_gen::KEYPAD_ICONS;

/// One pixel of keypad icon `id` (palette index; the window's own palette
/// colours it). `None` outside the icon.
pub fn keypad_icon_pixel(id: usize, x: usize, y: usize) -> Option<u8> {
    let (tile, w, h) = *KEYPAD_ICON_SIZES.get(id)?;
    if x >= w as usize || y >= h as usize {
        return None;
    }
    // The sheet is 128 px (64 bytes) wide, so tile `tile` — a 16-tiles-wide
    // index — starts at byte `(tile / 16) * 512 + (tile % 16) * 4` and each
    // pixel row of an icon is 64 bytes on (`gKeypadIconTiles`, a 16x4 grid of
    // 8x8 tiles; `DrawKeypadIcon` blits it as a 128-px-wide bitmap).
    let byte = (tile / 16) * 512 + (tile % 16) * 4 + y * 64 + x / 2;
    let b = crate::font_gen::KEYPAD_ICONS[byte];
    Some(if x % 2 == 0 { b >> 4 } else { b & 0xF })
}

pub struct LatinFont;

/// The charmap's `{LV_2}` escape (`F9 05`): the font's compact "Lv" ligature
/// glyph, which the summary's level line prints before the number
/// (`gText_Lv` + the level digits, docs/regression-m453).
pub const LV_GLYPH: u16 = 0x105;

/// The charmap's `{PP}` escape (`F9 06`): the font's "PP" ligature, which the
/// moves page prints before each slot's PP count (`gText_PokeSum_PP`).
pub const PP_GLYPH: u16 = 0x106;

/// The charmap's `{NO}` escape (`F9 08`): the "No." ligature the berry pouch's
/// rows print before the berry's number (`gText_NumberClear01`, small font).
pub const NO_GLYPH: u16 = 0x108;

impl LatinFont {
    /// Advance width of `code` in pixels (from the game's own width table).
    #[inline]
    pub fn width(code: u16) -> usize {
        WIDTHS.get(code as usize).copied().unwrap_or(6) as usize
    }

    /// Map an ASCII byte to its font code.
    #[inline]
    pub fn code(b: u8) -> Option<u16> {
        ascii_to_code(b)
    }

    /// Char lookup that also covers the charmap's non-ASCII glyphs (é, …).
    #[inline]
    pub fn code_char(c: char) -> Option<u16> {
        if c.is_ascii() {
            if let Some(code) = ascii_to_code(c as u8) {
                return Some(code);
            }
        }
        crate::font_gen::CHAR_TO_CODE
            .iter()
            .find(|(ch, _)| *ch == c)
            .map(|(_, code)| *code)
    }

    /// Raw 64-byte (`16` rows × `4` 2bpp MSB-first bytes) glyph slice for `code`.
    #[inline]
    pub fn glyph_bytes(code: u16) -> Option<&'static [u8; 64]> {
        let start = (code as usize).checked_mul(GLYPH_H * BYTES_PER_ROW)?;
        let slice = GLYPHS.get(start..start + 64)?;
        slice.try_into().ok()
    }

    /// Stream glyph codes without allocating intermediate `Vec`s.
    #[inline]
    pub fn for_each_code(text: &str, mut f: impl FnMut(u16)) {
        let mut i = 0;
        let bytes = text.as_bytes();
        while i < bytes.len() {
            if bytes[i..].starts_with(b"PKMN") {
                f(0x53);
                f(0x54);
                i += 4;
                continue;
            }
            let b = bytes[i];
            if b < 0x80 {
                if let Some(code) = ascii_to_code(b) {
                    f(code);
                }
                i += 1;
            } else {
                let ch = text[i..].chars().next().unwrap();
                if let Some(code) = Self::code_char(ch) {
                    f(code);
                }
                i += ch.len_utf8();
            }
        }
    }

    /// The glyph codes a text draws, expanding the charmap's one multi-char
    /// token: `charmap.txt` gives {PKMN} its own two ligature glyphs
    /// (`PK = 53`, `MN = 54`, the pair `PKMN = 53 54`), and every {PKMN} the
    /// converter spelled out for this port draws them (docs/regression-m452).
    pub fn expand_codes(text: &str) -> Vec<u16> {
        let mut out = Vec::with_capacity(text.len());
        Self::for_each_code(text, |code| out.push(code));
        out
    }

    /// Shade (0..3) of glyph pixel `(gx, gy)` for `code`.
    #[inline]
    pub fn shade(code: u16, gx: usize, gy: usize) -> u8 {
        if gx >= GLYPH_W || gy >= GLYPH_H {
            return 0;
        }
        let off = code as usize * (GLYPH_H * BYTES_PER_ROW) + gy * BYTES_PER_ROW + gx / 4;
        let Some(&b) = GLYPHS.get(off) else { return 0 };
        (b >> ((3 - (gx % 4)) * 2)) & 3
    }
}

/// `FONT_SMALL` (graphics/fonts/latin_small): the battle screens' font. Each
/// code is an 8x16 glyph (32 bytes: 16 rows of two 4-px bytes, 2bpp MSB-first);
/// the ink sits in rows 4..11 for the plain letters, and the advance is 4..8 px
/// — which is why battle text is laid out tighter than `LatinFont`.
pub struct SmallFont;

/// The small font's glyph cell.
pub const SMALL_GLYPH_W: usize = 8;
pub const SMALL_GLYPH_H: usize = 16;
/// 4 px per byte at 2bpp.
const SMALL_BYTES_PER_ROW: usize = 2;

impl SmallFont {
    #[inline]
    pub fn width(code: u16) -> usize {
        crate::font_gen::SMALL_WIDTHS
            .get(code as usize)
            .copied()
            .unwrap_or(6) as usize
    }

    #[inline]
    pub fn code(b: u8) -> Option<u16> {
        crate::font_gen::ascii_to_code(b)
    }

    /// Char lookup that also covers the charmap's non-ASCII glyphs (é, ...).
    #[inline]
    pub fn code_char(c: char) -> Option<u16> {
        if c.is_ascii() {
            if let Some(code) = crate::font_gen::ascii_to_code(c as u8) {
                return Some(code);
            }
        }
        crate::font_gen::CHAR_TO_CODE
            .iter()
            .find(|(ch, _)| *ch == c)
            .map(|(_, code)| *code)
    }

    /// Raw 32-byte (`16` rows × `2` 2bpp MSB-first bytes) small glyph slice for `code`.
    #[inline]
    pub fn glyph_bytes(code: u16) -> Option<&'static [u8; 32]> {
        let start = (code as usize).checked_mul(SMALL_GLYPH_H * SMALL_BYTES_PER_ROW)?;
        let slice = crate::font_gen::SMALL_GLYPHS.get(start..start + 32)?;
        slice.try_into().ok()
    }

    #[inline]
    pub fn shade(code: u16, gx: usize, gy: usize) -> u8 {
        if gx >= SMALL_GLYPH_W || gy >= SMALL_GLYPH_H {
            return 0;
        }
        let off = code as usize * (SMALL_GLYPH_H * SMALL_BYTES_PER_ROW)
            + gy * SMALL_BYTES_PER_ROW
            + gx / 4;
        let Some(&b) = crate::font_gen::SMALL_GLYPHS.get(off) else { return 0 };
        (b >> ((3 - (gx % 4)) * 2)) & 3
    }

    /// Total advance of `s` in this font (sum of the glyph widths, matching
    /// the battle windows' letterSpacing 0).
    pub fn text_width(s: &str) -> i32 {
        s.chars()
            .map(|c| Self::code_char(c).map(|code| Self::width(code) as i32).unwrap_or(6))
            .sum()
    }

    /// The glyph's ink bounds (width, height).
    pub fn ink_bounds(code: u16) -> (usize, usize) {
        let (mut w, mut h) = (0, 0);
        for gy in 0..SMALL_GLYPH_H {
            for gx in 0..SMALL_GLYPH_W {
                if Self::shade(code, gx, gy) != 0 {
                    w = w.max(gx + 1);
                    h = h.max(gy + 1);
                }
            }
        }
        (w, h)
    }
}

/// A window's own pixel buffer — the layer the ROM's printer paints into and
/// only then copies to VRAM.
///
/// `CopyGlyphToWindow` (`src/text_printer.c:186-200`) writes each glyph cell's
/// four shades through `sFontHalfRowLookupTable` (`:156-173`, `colors[] =
/// {bg, fg, shadow}`), so a cell's 0- and 3-shade pixels come out as the
/// *background* colour (`sFontHalfRowOffsets`, `:16-30`, folds 3 onto 0) and
/// its body/shadow as fg/shadow. `ClearTextSpan` and `FillWindowPixelBuffer`
/// (`src/text.c:757-784`, `:748-750`) wipe spans of the same buffer. The
/// values stored are palette *indices* (`TEXT_COLOR_*`), which is what makes
/// `{COLOR}`/`{HIGHLIGHT}`/`{SHADOW}` and the window's own palette matter —
/// the port paints the dialogue box through one of these instead of straight
/// onto the framebuffer (M552).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextWindow {
    w: usize,
    h: usize,
    /// Packed 4bpp (`2` pixels per byte, low nibble = even pixel index, high nibble = odd).
    idx: Vec<u8>,
}

impl TextWindow {
    pub fn new(w: usize, h: usize, fill: u8) -> Self {
        let total = w * h;
        let nib = fill & 0x0F;
        let packed = nib | (nib << 4);
        let mut idx = vec![packed; (total + 1) / 2];
        if (total & 1) == 1 {
            if let Some(last) = idx.last_mut() {
                *last = nib;
            }
        }
        Self { w, h, idx }
    }

    pub fn width(&self) -> usize {
        self.w
    }

    pub fn height(&self) -> usize {
        self.h
    }

    /// Raw packed 4bpp pixel bytes (`w * h / 2`, low nibble = even `x`, high nibble = odd `x`).
    #[inline]
    pub fn packed_4bpp(&self) -> &[u8] {
        &self.idx
    }

    /// Copy pixels from `src` in-place when dimensions match, reallocating only if resized.
    pub fn copy_from(&mut self, src: &Self) {
        if self.w == src.w && self.h == src.h && self.idx.len() == src.idx.len() {
            self.idx.copy_from_slice(&src.idx);
        } else {
            *self = src.clone();
        }
    }

    /// `FillWindowPixelBuffer(window, PIXEL_FILL(color))` (src/window.c:369).
    pub fn fill(&mut self, value: u8) {
        let total = self.w * self.h;
        let nib = value & 0x0F;
        self.idx.fill(nib | (nib << 4));
        if (total & 1) == 1 {
            if let Some(last) = self.idx.last_mut() {
                *last = nib;
            }
        }
    }

    /// One pixel, bounds-checked (glyphs run off the window's edge).
    #[inline]
    pub fn set(&mut self, x: i32, y: i32, value: u8) {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return;
        }
        let p = y as usize * self.w + x as usize;
        let b = &mut self.idx[p >> 1];
        let nib = value & 0x0F;
        if (p & 1) == 0 {
            *b = (*b & 0xF0) | nib;
        } else {
            *b = (*b & 0x0F) | (nib << 4);
        }
    }

    #[inline]
    pub fn at(&self, x: usize, y: usize) -> u8 {
        if x >= self.w || y >= self.h {
            return 0;
        }
        let p = y * self.w + x;
        let Some(&b) = self.idx.get(p >> 1) else {
            return 0;
        };
        if (p & 1) == 0 {
            b & 0x0F
        } else {
            (b >> 4) & 0x0F
        }
    }

    /// `FillWindowPixelRect` (src/window.c:349-367) — the wipe behind
    /// `ClearTextSpan` (`src/text.c:757-784`) and the letter-spacing padding
    /// (`:841-850`).
    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, value: u8) {
        if w <= 0 || h <= 0 || self.w == 0 || self.h == 0 {
            return;
        }
        let x0 = x.max(0) as usize;
        let y0 = y.max(0) as usize;
        let x1 = (x.saturating_add(w)).max(0) as usize;
        let y1 = (y.saturating_add(h)).max(0) as usize;
        let x1 = x1.min(self.w);
        let y1 = y1.min(self.h);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let nib = value & 0x0F;
        let packed = nib | (nib << 4);
        for yy in y0..y1 {
            let mut p0 = yy * self.w + x0;
            let p1 = yy * self.w + x1;
            if (p0 & 1) == 1 && p0 < p1 {
                let bi = p0 >> 1;
                self.idx[bi] = (self.idx[bi] & 0x0F) | (nib << 4);
                p0 += 1;
            }
            let full_end = p1 & !1;
            if p0 < full_end {
                self.idx[(p0 >> 1)..(full_end >> 1)].fill(packed);
                p0 = full_end;
            }
            if p0 < p1 {
                let bi = p0 >> 1;
                self.idx[bi] = (self.idx[bi] & 0xF0) | nib;
            }
        }
    }

    /// Direct 2bpp -> packed 4bpp `CopyGlyphToWindow` for `LatinFont` (`16×16` source cell,
    /// clipped to `(w, h)`), eliminating 256 per-pixel `LatinFont::shade` + `self.set` calls.
    #[cfg_attr(
        all(target_os = "none", target_arch = "arm"),
        instruction_set(arm::a32)
    )]
    #[inline]
    #[allow(clippy::too_many_arguments)]
    pub fn put_latin_glyph_clipped(
        &mut self,
        x: i32,
        y: i32,
        w: usize,
        h: usize,
        code: u16,
        fg: u8,
        bg: u8,
        shadow: u8,
    ) {
        let cw = w.min(GLYPH_W);
        let ch = h.min(GLYPH_H);
        if cw == 0 || ch == 0 {
            return;
        }
        let Some(glyph) = LatinFont::glyph_bytes(code) else {
            self.fill_rect(x, y, w as i32, h as i32, bg);
            return;
        };
        if w > GLYPH_W {
            self.fill_rect(x + GLYPH_W as i32, y, (w - GLYPH_W) as i32, h as i32, bg);
        }
        if h > GLYPH_H {
            self.fill_rect(x, y + GLYPH_H as i32, cw as i32, (h - GLYPH_H) as i32, bg);
        }
        let lut = [bg & 0x0F, fg & 0x0F, shadow & 0x0F, bg & 0x0F];
        let gy0 = (-y).max(0) as usize;
        let gy1 = ch.min((self.h as i32 - y).max(0) as usize);
        if gy0 >= gy1 {
            return;
        }
        if x >= 0 && (x as usize) + cw <= self.w && cw == 16 {
            let xu = x as usize;
            for gy in gy0..gy1 {
                let r = gy * 4;
                let b0 = glyph[r];
                let b1 = glyph[r + 1];
                let b2 = glyph[r + 2];
                let b3 = glyph[r + 3];
                let px = [
                    lut[((b0 >> 6) & 3) as usize],
                    lut[((b0 >> 4) & 3) as usize],
                    lut[((b0 >> 2) & 3) as usize],
                    lut[(b0 & 3) as usize],
                    lut[((b1 >> 6) & 3) as usize],
                    lut[((b1 >> 4) & 3) as usize],
                    lut[((b1 >> 2) & 3) as usize],
                    lut[(b1 & 3) as usize],
                    lut[((b2 >> 6) & 3) as usize],
                    lut[((b2 >> 4) & 3) as usize],
                    lut[((b2 >> 2) & 3) as usize],
                    lut[(b2 & 3) as usize],
                    lut[((b3 >> 6) & 3) as usize],
                    lut[((b3 >> 4) & 3) as usize],
                    lut[((b3 >> 2) & 3) as usize],
                    lut[(b3 & 3) as usize],
                ];
                let p0 = ((y + gy as i32) as usize) * self.w + xu;
                let bi = p0 >> 1;
                if (p0 & 1) == 0 {
                    for k in 0..8usize {
                        self.idx[bi + k] = px[k * 2] | (px[k * 2 + 1] << 4);
                    }
                } else {
                    self.idx[bi] = (self.idx[bi] & 0x0F) | (px[0] << 4);
                    for k in 0..7usize {
                        self.idx[bi + 1 + k] = px[k * 2 + 1] | (px[k * 2 + 2] << 4);
                    }
                    self.idx[bi + 8] = (self.idx[bi + 8] & 0xF0) | px[15];
                }
            }
            return;
        }
        let gx0 = (-x).max(0) as usize;
        let gx1 = cw.min((self.w as i32 - x).max(0) as usize);
        if gx0 >= gx1 {
            return;
        }
        for gy in gy0..gy1 {
            let r = gy * 4;
            let row_base = ((y + gy as i32) as usize) * self.w;
            for gx in gx0..gx1 {
                let b = glyph[r + (gx >> 2)];
                let nib = lut[((b >> ((3 - (gx & 3)) * 2)) & 3) as usize];
                let p = row_base + (x + gx as i32) as usize;
                let cell = &mut self.idx[p >> 1];
                if (p & 1) == 0 {
                    *cell = (*cell & 0xF0) | nib;
                } else {
                    *cell = (*cell & 0x0F) | (nib << 4);
                }
            }
        }
    }

    /// Direct 2bpp -> packed 4bpp `CopyGlyphToWindow` for `SmallFont` (`8×16` source cell,
    /// clipped to `(w, h)`).
    #[cfg_attr(
        all(target_os = "none", target_arch = "arm"),
        instruction_set(arm::a32)
    )]
    #[inline]
    #[allow(clippy::too_many_arguments)]
    pub fn put_small_glyph_clipped(
        &mut self,
        x: i32,
        y: i32,
        w: usize,
        h: usize,
        code: u16,
        fg: u8,
        bg: u8,
        shadow: u8,
    ) {
        let cw = w.min(SMALL_GLYPH_W);
        let ch = h.min(SMALL_GLYPH_H);
        if cw == 0 || ch == 0 {
            return;
        }
        let Some(glyph) = SmallFont::glyph_bytes(code) else {
            self.fill_rect(x, y, w as i32, h as i32, bg);
            return;
        };
        if w > SMALL_GLYPH_W {
            self.fill_rect(
                x + SMALL_GLYPH_W as i32,
                y,
                (w - SMALL_GLYPH_W) as i32,
                h as i32,
                bg,
            );
        }
        if h > SMALL_GLYPH_H {
            self.fill_rect(
                x,
                y + SMALL_GLYPH_H as i32,
                cw as i32,
                (h - SMALL_GLYPH_H) as i32,
                bg,
            );
        }
        let lut = [bg & 0x0F, fg & 0x0F, shadow & 0x0F, bg & 0x0F];
        let gy0 = (-y).max(0) as usize;
        let gy1 = ch.min((self.h as i32 - y).max(0) as usize);
        let gx0 = (-x).max(0) as usize;
        let gx1 = cw.min((self.w as i32 - x).max(0) as usize);
        if gy0 >= gy1 || gx0 >= gx1 {
            return;
        }
        for gy in gy0..gy1 {
            let r = gy * 2;
            let row_base = ((y + gy as i32) as usize) * self.w;
            for gx in gx0..gx1 {
                let b = glyph[r + (gx >> 2)];
                let nib = lut[((b >> ((3 - (gx & 3)) * 2)) & 3) as usize];
                let p = row_base + (x + gx as i32) as usize;
                let cell = &mut self.idx[p >> 1];
                if (p & 1) == 0 {
                    *cell = (*cell & 0xF0) | nib;
                } else {
                    *cell = (*cell & 0x0F) | (nib << 4);
                }
            }
        }
    }

    /// `CopyGlyphToWindow` for one code: the whole cell, every shade mapped
    /// through the lookup table (0/3 -> bg, 1 -> fg, 2 -> shadow).
    pub fn put_glyph(
        &mut self,
        x: i32,
        y: i32,
        w: usize,
        h: usize,
        fg: u8,
        bg: u8,
        shadow: u8,
        shade: impl Fn(usize, usize) -> u8,
    ) {
        for gy in 0..h {
            for gx in 0..w {
                let value = match shade(gx, gy) {
                    1 => fg,
                    2 => shadow,
                    _ => bg,
                };
                self.set(x + gx as i32, y + gy as i32, value);
            }
        }
    }
}

/// A page of dialogue: raw text with the decomp's inline escapes
/// (`\n` line break, `\p` paragraph/page break, `\l` scroll, `$` end).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameText(pub String);

/// One printed page: the lines the box draws, plus where the decomp's `\l`
/// (`CHAR_PROMPT_SCROLL`, 0xFA — "waits for button press and scrolls dialog")
/// scrolls the window up by one line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// The page's lines in print order — `\n` and `\l` each start one.
    pub lines: Vec<String>,
    /// The control codes the printer ran into (`EXT_CTRL_CODE_*`), keyed by the
    /// number of glyphs already printed — the printer applies them in step with
    /// the typewriter reveal (src/text.c:638-800).
    pub events: Vec<(usize, Control)>,
    /// Indices of the lines whose trailing `\l` scrolls the window:
    /// `RENDER_STATE_SCROLL_START` (src/text.c:872-880) parks on the down
    /// arrow until a button press, then moves the window's contents up
    /// `maxLetterHeight + lineSpacing` while leaving `currentY` alone — so
    /// line `k` lands in the window's first row and printing continues in the
    /// second (`\l` is always the last thing on its line in the decomp).
    pub scrolls: Vec<usize>,
    /// The page was closed by a `\p` (`CHAR_PROMPT_CLEAR`) rather than by the
    /// string's end — the printer is parked at a page break even when this is
    /// the *last* page (`"…\p$"`), which is exactly when the waiting cursor is
    /// up. A plain final page (`"…$"`) ends with the printer inactive instead
    /// (measured: the Oak speech's paragraphs show the cursor, a finished
    /// sign does not — docs/regression-m594, m598).
    pub ends_with_prompt: bool,
}

impl Page {
    /// Glyphs printed on the page — the reveal counter's span (the printer
    /// counts characters, so a two-byte `é` is one frame, not two).
    pub fn char_len(&self) -> usize {
        self.lines.iter().map(|l| l.chars().count()).sum()
    }

    /// Glyphs printed on the lines before `line`.
    pub fn chars_before(&self, line: usize) -> usize {
        self.lines.iter().take(line).map(|l| l.chars().count()).sum()
    }

    /// The line sitting in the window's first row once `scrolls_done` scrolls
    /// have run (0 = the page's first line, nothing scrolled yet).
    pub fn top_line(&self, scrolls_done: usize) -> usize {
        scrolls_done
            .checked_sub(1)
            .and_then(|i| self.scrolls.get(i))
            .copied()
            .unwrap_or(0)
    }

    /// The `\l` the printer is parked on: scroll `scrolls_done` has not run
    /// yet and the reveal has reached the end of its line.
    pub fn scroll_pending(&self, scrolls_done: usize, revealed: usize) -> Option<usize> {
        let k = *self.scrolls.get(scrolls_done)?;
        (revealed >= self.chars_before(k + 1)).then_some(k)
    }

    /// How many `\n` breaks the printer crosses once `printed` glyphs are out —
    /// each one costs `per - 1` frames on `RenderText`'s counter
    /// (`CHAR_NEWLINE` returns `RENDER_REPEAT` after re-arming `delayCounter`,
    /// so `RenderFont`'s re-entry spends one of its turns: src/text.c:663-666,
    /// src/text_printer.c:145-153 — measured off the ROM frame by frame in
    /// docs/regression-m898 and m899).
    ///
    /// The two boundaries the page can carry are kept apart here: a line that
    /// a `\l` opened (its index sits in [`Page::scrolls`]) is **not** counted —
    /// that one parks the printer on the waiting cursor and scrolls the window
    /// (`RENDER_STATE_SCROLL_START` → `RENDER_STATE_SCROLL`, src/text.c:872-899,
    /// docs/regression-m897) instead of charging a frame. An empty next line is
    /// not counted either, the same rule `crate::game`'s `glyphs_revealed` /
    /// `glyphs_total_frames` use (a trailing empty line is this port's own
    /// placeholder, not a `\n` of the text).
    pub fn newline_breaks_after(&self, printed: usize) -> u32 {
        let mut at = 0usize;
        let mut breaks = 0;
        for (i, line) in self.lines.iter().enumerate() {
            if i > 0
                && at == printed
                && !line.is_empty()
                && !self.scrolls.contains(&(i - 1))
            {
                breaks += 1;
            }
            at += line.chars().count();
        }
        breaks
    }
}

/// A page is its line list for every reader that only wants the text (the
/// intro scene's sub-page walk, the tests, the debug dump).
impl std::ops::Deref for Page {
    type Target = Vec<String>;

    fn deref(&self) -> &Self::Target {
        &self.lines
    }
}

impl<'a> IntoIterator for &'a Page {
    type Item = &'a String;
    type IntoIter = std::slice::Iter<'a, String>;

    fn into_iter(self) -> Self::IntoIter {
        self.lines.iter()
    }
}

impl GameText {
    /// The text as the converter handed it over: `{TOKEN}` placeholders and
    /// control codes both, to be sorted out by [`Self::pages`].
    pub fn new(s: &str) -> Self {
        Self(s.to_string())
    }

    /// Split into pages: `\p` breaks pages, `\n` breaks lines within a page,
    /// `\l` ends a line *and* marks a window scroll after it, `$` (and the end
    /// of text) terminates.
    ///
    /// `{NAME}` tokens are expanded through the charmap's named table and read
    /// back the way the ROM reads its byte stream (`src/text.c:638-800`): a
    /// control code carries its own arguments, and a code that is still short
    /// of them takes the value the text spells as the *next* token
    /// (`{PLAY_BGM}{MUS_OBTAIN_BADGE}`). Everything else in braces is a value
    /// placeholder this port has no save data for (`{STR_VAR_1}`, `{PLAYER}`)
    /// and is dropped.
    pub fn pages(&self) -> Vec<Page> {
        let mut pages = Vec::new();
        let mut lines: Vec<String> = vec![String::new()];
        let mut scrolls: Vec<usize> = Vec::new();
        let mut events: Vec<(usize, Control)> = Vec::new();
        // A code waiting for an argument the text spells as its own token.
        let mut pending: Option<(usize, ParsedControl)> = None;
        let mut chars = self.0.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '\\' => match chars.next() {
                    Some('n') => lines.push(String::new()),
                    Some('p') => {
                        pages.push(Page {
                            lines: std::mem::take(&mut lines),
                            scrolls: std::mem::take(&mut scrolls),
                            events: std::mem::take(&mut events),
                            ends_with_prompt: true,
                        });
                        lines = vec![String::new()];
                    }
                    Some('l') => {
                        // The window scrolls *after* this line, so the line
                        // index is the one just closed.
                        scrolls.push(lines.len() - 1);
                        lines.push(String::new());
                    }
                    Some(other) => {
                        lines.last_mut().unwrap().push('\\');
                        lines.last_mut().unwrap().push(other);
                    }
                    None => lines.last_mut().unwrap().push('\\'),
                },
                '$' => break,
                '{' => {
                    let mut inner = String::new();
                    for c2 in chars.by_ref() {
                        if c2 == '}' {
                            break;
                        }
                        inner.push(c2);
                    }
                    let printed: usize = lines.iter().map(|l| l.chars().count()).sum();
                    match text_codes::parse_token(&inner) {
                        Some(parsed) => {
                            // A code the text left short of arguments is
                            // waiting for the next token; anything else closes
                            // the one before it.
                            if let Some((at, done)) = pending.take() {
                                if let Some(control) = done.control() {
                                    events.push((at, control));
                                }
                            }
                            if let Some(control) = parsed.control() {
                                events.push((printed, control));
                            } else {
                                pending = Some((printed, parsed));
                            }
                        }
                        // A bare value: the argument of the code before it, or
                        // a placeholder with nowhere to go.
                        None => {
                            let value = inner
                                .split_whitespace()
                                .next()
                                .and_then(text_codes::name_bytes);
                            if let (Some((at, mut wait)), Some(value)) = (pending.take(), value) {
                                wait.push_bytes(value);
                                if let Some(control) = wait.control() {
                                    events.push((at, control));
                                } else {
                                    pending = Some((at, wait));
                                }
                            }
                        }
                    }
                }
                _ => lines.last_mut().unwrap().push(c),
            }
        }
        if let Some((at, done)) = pending.take() {
            if let Some(control) = done.control() {
                events.push((at, control));
            }
        }
        pages.push(Page { lines, scrolls, events, ends_with_prompt: false });
        pages
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The keypad sheet's own tile indexing (M668): `sKeypadIcons`' tile
    /// offsets are 16-tiles-wide grid indices, so icon k starts at byte
    /// `(k / 16) * 512 + (k % 16) * 4` — `tile * 0x20` only lands right for
    /// the multiples of sixteen (A = 0, DPAD_UPDOWN = 0x20). The reference
    /// frame's own `{B_BUTTON}` (its 8x12 cell's ink mask, docs/regression-
    /// m668) is what the sheet must hand back at id 1.
    #[test]
    fn keypad_icons_are_addressed_on_the_tile_grid() {
        // B (id 1, tile 0x1) is the sheet's second icon: tile (1,0), i.e.
        // pixel (8,0). Its first ink row is row 4 (`sKeypadIcons` cells carry
        // four blank rows above the art).
        let art: Vec<Vec<u8>> = (0..12)
            .map(|y| (0..8).map(|x| keypad_icon_pixel(1, x, y).unwrap()).collect())
            .collect();
        assert_eq!(art[0..4].iter().flatten().filter(|v| **v != 0).count(), 0);
        assert!(art[4..].iter().flatten().any(|v| *v != 0), "B's own art");
        // A (id 0) starts at the sheet's very first tile and keeps its art in
        // the same rows.
        let a: Vec<Vec<u8>> = (0..12)
            .map(|y| (0..8).map(|x| keypad_icon_pixel(0, x, y).unwrap()).collect())
            .collect();
        assert_eq!(a[0..4].iter().flatten().filter(|v| **v != 0).count(), 0);
        assert!(a[4..].iter().flatten().any(|v| *v != 0));
        // START (id 4, tile 0x6) is 24 px wide and lives at the sheet's tile
        // (6,0) — the whole pill, not the three icons `tile * 0x20` used to
        // fetch: its ink fills the middle columns at row 4 and is solid.
        let start_row = (0..24)
            .map(|x| keypad_icon_pixel(4, x, 4).unwrap())
            .collect::<Vec<u8>>();
        assert!(start_row.iter().filter(|v| **v != 0).count() > 20, "the pill");
        // DPAD_UPDOWN (id 10, tile 0x20) is two tile rows down: the tile grid
        // and the old formula agree there, so it keeps its art too.
        let updown = (0..12)
            .map(|y| keypad_icon_pixel(10, 0, y).unwrap())
            .collect::<Vec<u8>>();
        assert!(updown.iter().any(|v| *v != 0), "UPDOWN's art");
    }

    #[test]
    fn ascii_mapping_matches_charmap() {
        assert_eq!(LatinFont::code(b'A'), Some(0xBB));
        assert_eq!(LatinFont::code(b'a'), Some(0xD5));
        assert_eq!(LatinFont::code(b' '), Some(0x00));
        assert_eq!(LatinFont::code(b'0'), Some(0xA1));
    }

    /// M549: the charmap's own ASCII punctuation — the apostrophe and the
    /// equals sign. `charmap.txt` spells the first one escaped (`'\'' = B4`)
    /// and the second one *as* the separator (`'=' = 35`), and the converter's
    /// reader used to lose both: `'` had no glyph at all, so the 645
    /// apostrophes in the map text drew as blank cells, and `=` fell back to
    /// the unmapped-char advance.
    #[test]
    fn apostrophe_and_equals_map_to_the_charmap_codes() {
        assert_eq!(LatinFont::code(b'\''), Some(0xB4));
        assert_eq!(LatinFont::code_char('\''), Some(0xB4));
        assert_eq!(SmallFont::code(b'\''), Some(0xB4));
        assert_eq!(SmallFont::code_char('\''), Some(0xB4));
        // 0xB4 is the charmap's right single quote: `’` and `'` are one glyph.
        assert_eq!(LatinFont::code_char('\u{2019}'), Some(0xB4));
        assert_eq!(LatinFont::code(b'='), Some(0x35));
        assert_eq!(SmallFont::code(b'='), Some(0x35));
    }

    /// The apostrophe's glyph is real art in both fonts, and its advance is
    /// the game's own (`sFontNormalLatinGlyphWidths[0xB4]` = 3,
    /// `sFontSmallLatinGlyphWidths[0xB4]` = 5 — the small font's is the wider
    /// of the two because battle text is set tighter but the mark is not).
    #[test]
    fn apostrophe_has_ink_and_the_games_widths() {
        assert_eq!(LatinFont::width(0xB4), 3);
        assert_eq!(SmallFont::width(0xB4), 5);
        assert_eq!(LatinFont::width(0x35), 8);
        assert_eq!(SmallFont::width(0x35), 8);

        // A glyph's ink is shade 1 (body) and 2 (drop shadow); shade 3 is the
        // white cell fill the renderer treats as background (see INK_SHADES).
        fn painted(shade: u8) -> bool {
            shade == 1 || shade == 2
        }
        let ink = |code: u16, w: usize, h: usize, f: fn(u16, usize, usize) -> u8| {
            (0..h)
                .flat_map(|y| (0..w).map(move |x| (x, y)))
                .filter(|(x, y)| painted(f(code, *x, *y)))
                .count()
        };
        assert!(ink(0xB4, GLYPH_W, GLYPH_H, LatinFont::shade) > 5, "normal `'` carries ink");
        assert!(ink(0xB4, SMALL_GLYPH_W, SMALL_GLYPH_H, SmallFont::shade) > 5, "small `'` carries ink");

        // The mark hangs at the top of the cell and leaves the rows below bare
        // — which is what tells it apart from the comma (its own code, 0xB8),
        // whose ink sits at the baseline.
        let bare = |code: u16, y: usize| (0..GLYPH_W).all(|x| !painted(LatinFont::shade(code, x, y)));
        assert!((0..5).any(|y| !bare(0xB4, y)), "`'` carries the mark at the top");
        for y in 5..GLYPH_H {
            assert!(bare(0xB4, y), "`'` row {y} should be outside the mark");
        }
        assert!((9..GLYPH_H).any(|y| !bare(0xB8, y)), "`,` keeps its ink at the baseline");
    }

    /// Every ASCII byte that stays unmapped is one the original charmap really
    /// has no glyph for (`charmap.txt` carries no line for `"`, `#`, `*`, `@`,
    /// the brackets, `_`, the braces, `|`, `~` or the grave accent) — the game
    /// spells quotes with the curly `“`/`”` and never prints the rest. Pinned
    /// as a set so a future reader that drops an entry is caught here.
    #[test]
    fn unmapped_ascii_is_exactly_the_charmaps_own_gap() {
        let unmapped: String = (0x20u8..0x7F)
            .filter(|b| LatinFont::code(*b).is_none())
            .map(|b| b as char)
            .collect();
        assert_eq!(unmapped, "\"#*@[\\]^_`{|}~");
        // and the ones the charmap does carry are all mapped
        for ch in "!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~".chars() {
            if !unmapped.contains(ch) {
                assert!(LatinFont::code(ch as u8).is_some(), "{ch:?} lost its glyph");
            }
        }
    }

    /// The dialogue corpus itself — every NPC line, sign and story branch the
    /// port can put on screen — must be printable: each character the printer
    /// looks up has a glyph code. This is the net the apostrophe slipped
    /// through (645 lines), and it catches the non-ASCII family too (`é` 474,
    /// `…` 288, `“ ”`), all of which the overworld box used to drop or draw as
    /// the wrong glyph.
    #[test]
    fn every_dialogue_character_has_a_glyph() {
        /// The characters that reach the font: `{TOKEN}` placeholders are
        /// stripped (GameText) and `\x` escapes are control codes, not glyphs.
        fn showable(text: &str) -> Vec<char> {
            let mut out = Vec::new();
            let mut chars = text.chars().peekable();
            while let Some(c) = chars.next() {
                match c {
                    '{' => {
                        for c2 in chars.by_ref() {
                            if c2 == '}' {
                                break;
                            }
                        }
                    }
                    '\\' => {
                        chars.next();
                    }
                    _ => out.push(c),
                }
            }
            out
        }

        let mut corpus: Vec<String> = Vec::new();
        let registry = crate::maps::MapRegistry::load_all();
        for name in registry.names() {
            let map = registry.get(name);
            let events = crate::events::MapEvents::parse(map.events_json())
                .expect("embedded events parse");
            for text in events
                .objects
                .iter()
                .filter_map(|o| o.text.as_ref())
                .chain(events.bg_events.iter().filter_map(|b| b.text.as_ref()))
            {
                corpus.push(text.clone());
            }
        }
        corpus.extend(crate::story_text::BRANCHES.iter().map(|b| b.line().to_string()));
        assert!(corpus.len() > 1000, "corpus went missing ({} texts)", corpus.len());

        let mut missing = std::collections::BTreeMap::new();
        for text in &corpus {
            for ch in showable(text) {
                if LatinFont::code_char(ch).is_none() {
                    *missing.entry(ch).or_insert(0usize) += 1;
                }
            }
        }
        assert!(missing.is_empty(), "no glyph for {missing:?}");
    }

    #[test]
    fn widths_match_ink() {
        // For a sample of ASCII, the glyph's ink extent must fit the declared
        // width (the table is the game's own).
        for b in b"AMWilm09!." {
            let code = LatinFont::code(*b).unwrap();
            let w = LatinFont::width(code);
            let mut min = usize::MAX;
            let mut max = 0usize;
            for y in 0..GLYPH_H {
                for x in 0..GLYPH_W {
                    if LatinFont::shade(code, x, y) != 0 {
                        min = min.min(x);
                        max = max.max(x);
                    }
                }
            }
            assert!(max < w + 2 && min < w, "{}: ink {}..{} vs width {}", *b as char, min, max, w);
        }
    }

    /// The {PKMN} token draws the charmap's PK+MN ligature pair.
    #[test]
    fn pkmn_expands_to_its_ligature() {
        let codes = LatinFont::expand_codes("this PKMN?");
        let question = LatinFont::code(b'?').unwrap();
        assert_eq!(&codes[codes.len() - 3..], &[0x53, 0x54, question]);
        assert_eq!(codes.len(), "this ".len() + 3, "PKMN is two glyphs, not four");
        assert_eq!(LatinFont::expand_codes("POKéMON").len(), 7, "real words are letters");
    }

    #[test]
    fn glyph_pixels_decode() {
        // '0' (0xA1) is a closed ring: it must have ink in both the upper and
        // lower halves and in the left and right columns.
        let code = 0xA1;
        let ink = |x, y| LatinFont::shade(code, x, y) != 0;
        assert!(ink(3, 3) && ink(3, 11), "0 must have top+bottom ink");
        assert!(ink(1, 6) && ink(5, 6), "0 must have left+right ink");
    }

    #[test]
    fn game_text_pages() {
        let t = GameText::new("Hello\\nWorld\\pBye$ignored");
        let pages = t.pages();
        assert_eq!(pages.len(), 2);
        assert_eq!(pages[0].lines, vec!["Hello", "World"]);
        assert_eq!(pages[1].lines, vec!["Bye"]);
        assert!(pages.iter().all(|p| p.scrolls.is_empty()), "no `\\l`, no scroll");
    }

    /// M550: `\l` (`CHAR_PROMPT_SCROLL`) ends its line and marks a window
    /// scroll — the text after it prints in the window's *second* row with
    /// that line lifted into the first (src/text.c:872-880). The port's whole
    /// corpus uses it in exactly two shapes: `…\n…\l…` (74 pages) and a
    /// two-scroll league sign (2 pages).
    #[test]
    fn game_text_l_scrolls_instead_of_printing() {
        // The Celadon Gym sign, decoder-exact.
        let t = GameText::new("CELADON CITY POKéMON GYM\\nLEADER: ERIKA\\lThe Nature-Loving Princess!$");
        let pages = t.pages();
        assert_eq!(pages.len(), 1);
        assert_eq!(
            pages[0].lines,
            vec!["CELADON CITY POKéMON GYM", "LEADER: ERIKA", "The Nature-Loving Princess!"]
        );
        assert_eq!(pages[0].scrolls, vec![1], "the scroll follows line 1");
        assert!(
            !pages[0].lines.iter().any(|l| l.contains('\\')),
            "no stray backslash reaches the box"
        );

        let page = &pages[0];
        assert_eq!(page.char_len(), 24 + 13 + 27);
        assert_eq!(page.chars_before(0), 0);
        assert_eq!(page.chars_before(1), 24);
        assert_eq!(page.chars_before(2), 37);

        // The window's first row before any scroll is line 0 …
        assert_eq!(page.top_line(0), 0);
        // … and line 1 after ERIKA's line has scrolled up.
        assert_eq!(page.top_line(1), 1);

        // The printer parks once line 1 is fully printed: that is when the
        // down arrow shows and the next press scrolls.
        assert_eq!(page.scroll_pending(0, 36), None, "line 1 not finished yet");
        assert_eq!(page.scroll_pending(0, 37), Some(1), "parked on the `\\l`");
        assert_eq!(page.scroll_pending(1, 37), None, "the scroll already ran");

        // The two-scroll league sign (the only other shape in the data):
        // three lines and two scrolls, one line apart.
        let t = GameText::new(
            "Finally!\\nThe ultimate TRAINERS of the\\lPOKéMON LEAGUE are ready to\\ltake on all comers!$",
        );
        let page = &t.pages()[0];
        assert_eq!(page.scrolls, vec![1, 2]);
        assert_eq!(page.top_line(1), 1);
        assert_eq!(page.top_line(2), 2);
        assert_eq!(page.scroll_pending(1, page.chars_before(3)), Some(2));
    }

    #[test]
    fn game_text_strips_placeholders() {
        // The `{TOKEN}`s this port has no save data for are dropped while the
        // page is built; the text itself carries them through (M551).
        let t = GameText::new("Hi, {PLAYER}!\\nBye, {RIVAL}.");
        assert_eq!(t.0, "Hi, {PLAYER}!\\nBye, {RIVAL}.");
        assert_eq!(t.pages()[0].lines, vec!["Hi, !", "Bye, ."]);
        assert!(t.pages()[0].events.is_empty(), "placeholders are not codes");
    }

    /// M551: a `{NAME}` token is read the way the ROM reads its byte stream
    /// (`src/text.c:638-800`) — the charmap's named entry carries the code and
    /// often its argument (`FONT_MALE` = `FC 06 04`), the words in the braces
    /// are further arguments, and a value can ride its own token.
    #[test]
    fn game_text_decodes_the_control_codes() {
        use crate::text_codes::Control;
        let t = GameText::new(
            "A{COLOR RED}B{HIGHLIGHT WHITE}{SHADOW LIGHT_GRAY}C{COLOR_HIGHLIGHT_SHADOW BLUE WHITE LIGHT_BLUE}\
{FONT_MALE}D{RESET_FONT}E{FILL_WINDOW}{PAUSE 0xFE}F{PAUSE_UNTIL_PRESS}{WAIT_SE}{PLAY_SE}{SE_SELECT}\
{SHIFT_RIGHT 0x10}{SHIFT_DOWN 8}{CLEAR 4}{SKIP 0x20}{CLEAR_TO 0x45}{MIN_LETTER_SPACING 1}\
{PLAY_BGM}{MUS_OBTAIN_BADGE}{PAUSE_MUSIC}{RESUME_MUSIC}{JPN}{ENG}{PALETTE 3}{ESCAPE 0x0C}",
        );
        let page = &t.pages()[0];
        let codes: Vec<Control> = page.events.iter().map(|(_, c)| *c).collect();
        assert_eq!(
            codes,
            vec![
                Control::Color(4),
                Control::Highlight(1),
                Control::Shadow(3),
                Control::ColorHighlightShadow(8, 1, 9),
                Control::Font(4),
                Control::ResetFont,
                Control::FillWindow,
                Control::Pause(0xFE),
                Control::PauseUntilPress,
                Control::WaitSe,
                Control::PlaySe(crate::sfx::SE_SELECT),
                Control::ShiftRight(0x10),
                Control::ShiftDown(8),
                Control::Clear(4),
                Control::Skip(0x20),
                Control::ClearTo(0x45),
                Control::MinLetterSpacing(1),
                Control::PlayBgm(crate::sfx::id_of("MUS_OBTAIN_BADGE").unwrap()),
                Control::PauseMusic,
                Control::ResumeMusic,
                Control::Jpn,
                Control::Eng,
                Control::Palette(3),
                Control::Escape(0x0C),
            ],
            "every code in the text, once, in print order"
        );
        // The event's key is the glyph count printed before it, which is what
        // the typewriter reveal steps through.
        let at = |c: Control| page.events.iter().find(|(_, e)| *e == c).map(|(i, _)| *i);
        assert_eq!(at(Control::Color(4)), Some(1), "after `A`");
        assert_eq!(at(Control::Shadow(3)), Some(2), "no glyph between the two");
        assert_eq!(at(Control::ColorHighlightShadow(8, 1, 9)), Some(3), "after `C`");
        assert_eq!(at(Control::Font(4)), Some(3), "FONT_MALE is code + argument");
        assert_eq!(at(Control::FillWindow), Some(5), "after `E`");
        assert_eq!(
            at(Control::PlaySe(crate::sfx::SE_SELECT)),
            Some(6),
            "the `{{PLAY_SE}}{{SE_SELECT}}` pair lands after `F`"
        );
        assert!(page.lines[0].starts_with("ABCDEF"), "the glyphs survive: {:?}", page.lines);
        assert!(!page.lines.iter().any(|l| l.contains('{')), "no token is printed");
    }

    /// The Pewter Gym badge text is the port's densest real user of the codes —
    /// `{FONT_NORMAL}{PLAYER} received the BOULDERBADGE\nfrom BROCK!`
    /// `{PAUSE_MUSIC}{PLAY_BGM}{MUS_OBTAIN_BADGE}{PAUSE 0xFE}{PAUSE 0x56}{RESUME_MUSIC}`
    /// then `{FONT_MALE}` (`data/maps/PewterCity_Gym/text.inc:21-33`).
    #[test]
    fn the_badge_text_decodes_into_its_fanfare() {
        use crate::text_codes::Control;
        let text = "I took you for granted, and so\\nI lost.\\pAs proof of your victory, I confer\\n                    on you this…the official POKéMON\\lLEAGUE BOULDERBADGE.\\p{FONT_NORMAL}{PLAYER} received                     the BOULDERBADGE\\nfrom BROCK!{PAUSE_MUSIC}{PLAY_BGM}{MUS_OBTAIN_BADGE}{PAUSE 0xFE}\
                    {PAUSE 0x56}{RESUME_MUSIC}\\p{FONT_MALE}Just having the BOULDERBADGE makes\\nyour POKéMON                     more powerful.";
        let pages = GameText::new(text).pages();
        assert_eq!(pages.len(), 4, "the text's three \\p breaks");
        assert!(pages[0].events.is_empty(), "the story page is plain text");
        let codes: Vec<Control> = pages[2].events.iter().map(|(_, c)| *c).collect();
        assert_eq!(
            codes,
            vec![
                Control::Font(2),
                Control::PauseMusic,
                Control::PlayBgm(crate::sfx::id_of("MUS_OBTAIN_BADGE").unwrap()),
                Control::Pause(0xFE),
                Control::Pause(0x56),
                Control::ResumeMusic,
            ],
            "the badge fanfare, in order"
        );
        assert_eq!(pages[3].events, vec![(0, Control::Font(4))], "FONT_MALE leads");
        assert_eq!(pages[2].lines[1], "from BROCK!", "the placeholder is gone");
    }

    /// The survey the notes print: every `EXT_CTRL_CODE_*` the decomp defines,
    /// in code order, each with the arguments it consumes.
    #[test]
    fn the_control_code_table_covers_the_decomp() {
        use crate::text_codes::{arg_count, Status, CODE_TABLE};
        let bytes: Vec<u8> = CODE_TABLE.iter().map(|c| c.byte).collect();
        assert_eq!(bytes, (0x01..=0x18).collect::<Vec<u8>>(), "0x01..0x18, no gaps");
        assert_eq!(CODE_TABLE.len(), 24);
        for info in CODE_TABLE {
            assert!(
                !info.rom.is_empty() && !info.args.is_empty(),
                "{} documents its arguments and its ROM behaviour",
                info.name
            );
            assert_eq!(
                crate::text_codes::name_bytes(info.name).is_some(),
                true,
                "{} is a charmap name",
                info.name
            );
        }
        assert_eq!(arg_count(0x04), 3, "COLOR_HIGHLIGHT_SHADOW");
        assert_eq!(arg_count(0x0B), 2, "PLAY_BGM's song id");
        assert_eq!(arg_count(0x0F), 0, "FILL_WINDOW takes none");
        let count = |want: Status| CODE_TABLE.iter().filter(|c| c.status == want).count();
        assert_eq!(count(Status::Done), 21, "the codes the box runs end to end");
        assert_eq!(count(Status::Partial), 0, "none is merely carried any more");
        assert_eq!(count(Status::Noop), 1, "PALETTE: the ROM throws it away");
        assert_eq!(count(Status::Na), 2, "JPN/ENG: the port has one width set");
    }
}

#[cfg(test)]
mod small_font_tests {
    use super::*;

    /// M382: FONT_SMALL (graphics/fonts/latin_small) — the battle screens'
    /// font. Each code is an 8x16 glyph whose ink sits in rows 4..11 for the
    /// plain capitals, and the advance is 4..8 px (versus FONT_NORMAL's 16 px
    /// cells), which is why battle text is laid out tighter.
    #[test]
    fn small_font_matches_the_rom_metrics() {
        assert_eq!(SmallFont::code(b'A'), Some(187));
        assert_eq!(SmallFont::code_char('A'), Some(187));
        assert_eq!(SmallFont::code_char('é'), Some(27), "charmap non-ASCII");
        assert_eq!(SmallFont::width(187), 5, "A advance");
        assert_eq!(SmallFont::width(27), 5, "é advance");
        for ch in ['F', 'I', 'G', 'H', 'T'] {
            let code = SmallFont::code_char(ch).unwrap();
            let (w, h) = SmallFont::ink_bounds(code);
            // widths come from the game's own table (5 for most letters, 4
            // for the narrow ones like I)
            let declared = SmallFont::width(code);
            assert!((4..=8).contains(&declared), "{ch} declared width {declared}");
            assert!(w <= declared + 1, "{ch} ink width {w} vs advance {declared}");
            // 13 rows including the drop shadow = FONT_SMALL's maxLetterHeight
            assert_eq!(h, 13, "{ch} ink height");
            // The body (shade 1) sits in rows 4..11; the shadow starts a row
            // earlier, which is why the first non-zero row is 3.
            let first_body_row = (0..SMALL_GLYPH_H)
                .find(|gy| (0..SMALL_GLYPH_W).any(|gx| SmallFont::shade(code, gx, *gy) == 1))
                .unwrap();
            assert_eq!(first_body_row, 4, "{ch} body row");
            // (F stops one row earlier than the round letters)
            let last_ink_row = (0..SMALL_GLYPH_H)
                .filter(|gy| (0..SMALL_GLYPH_W).any(|gx| SmallFont::shade(code, gx, *gy) != 0))
                .max()
                .unwrap();
            assert!(last_ink_row <= 12, "{ch} stays inside the 13-row metric");
        }
        // é (code 27) carries ink and 'A' is real art, not a blank cell.
        for code in [27u16, 187] {
            let ink = (0..SMALL_GLYPH_H)
                .flat_map(|gy| (0..SMALL_GLYPH_W).map(move |gx| (gx, gy)))
                .filter(|(gx, gy)| SmallFont::shade(code, *gx, *gy) != 0)
                .count();
            assert!(ink > 10, "code {code} ink {ink}");
        }
        // The battle font is narrower than the overworld font for the same
        // letter (that is the whole point of the switch).
        assert!(
            SmallFont::width(187) < LatinFont::width(187),
            "small {} < normal {}",
            SmallFont::width(187),
            LatinFont::width(187)
        );
    }
}

/// Original FONT_BRAILLE: 64 dot patterns, each a fixed 16px advance.
/// Codes follow include/characters.h and tools/preproc/asm_file.cpp.
pub struct BrailleFont;

impl BrailleFont {
    pub fn code(ch: char) -> Option<u16> {
        const LETTERS: [u16; 26] = [1, 5, 3, 11, 9, 7, 15, 13, 6, 14,
            17, 21, 19, 27, 25, 23, 31, 29, 22, 30, 49, 53, 46, 51, 59, 57];
        let ch = ch.to_ascii_uppercase();
        if ch.is_ascii_uppercase() {
            return Some(LETTERS[ch as usize - 'A' as usize]);
        }
        if ch.is_ascii_digit() {
            return Some(LETTERS[if ch == '0' { 9 } else { ch as usize - '1' as usize }]);
        }
        Some(match ch {
            ' ' => 0, ',' => 4, '.' => 44, '?' => 52, '!' => 28,
            ':' => 12, ';' => 20, '-' => 48, '/' => 18, '(' | ')' => 60,
            '\'' => 16, '#' => 58, _ => return None,
        })
    }

    /// The .braille directive inserts a number indicator before each number.
    pub fn expand(text: &str) -> String {
        let mut result = String::new();
        let mut number = false;
        for ch in text.chars() {
            if ch.is_ascii_digit() && !number {
                result.push('#');
                number = true;
            } else if ch == ' ' {
                number = false;
            }
            result.push(ch);
        }
        result
    }

    pub fn width(text: &str) -> usize {
        Self::expand(text).replace("\\n", "\n").lines()
            .map(|line| line.chars().count() * 16).max().unwrap_or(0)
    }

    pub fn shade(code: u16, x: usize, y: usize) -> u8 {
        const GLYPHS: &[u8] = include_bytes!("../../../assets/font/braille.bin");
        if code >= 64 || x >= 16 || y >= 16 { return 0; }
        let byte = GLYPHS[code as usize * 64 + y * 4 + x / 4];
        (byte >> (6 - (x % 4) * 2)) & 3
    }
}
