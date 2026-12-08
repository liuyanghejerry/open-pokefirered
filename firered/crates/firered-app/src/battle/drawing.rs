//! Drawing for single battles and field menus.

use super::*;

/// Blend one mon pixel out of the send-out's pink silhouette: `a` runs 0
/// (fully the silhouette colour) to 16 (the art's own colours).
pub(crate) fn mix_silhouette(px: &[u8], a: u32) -> Rgba {
    // M963: the ROM fades *palette entries* here (`Task_FadeMon_ToNormal` ->
    // `BlendPalette` -> `alphaBlendColor`, which works on the 5-bit
    // components), so the step has to be taken in the 5-bit domain and expanded
    // back the way the hardware does.  Blending the 8-bit pixels instead puts a
    // different 5-bit value on ~1000 of the mon's pixels every frame of the
    // ramp (measured f102..f116).
    let mix = |art: u8, pink: u8| {
        let n5 = ((art >> 3) as u32 * a + (pink >> 3) as u32 * (16 - a)) / 16;
        ((n5 << 3) | (n5 >> 2)) as u8
    };
    Rgba::new(
        mix(px[0], SEND_OUT_PINK.0),
        mix(px[1], SEND_OUT_PINK.1),
        mix(px[2], SEND_OUT_PINK.2),
        255,
    )
}

#[cfg(all(target_os = "none", target_arch = "arm"))]
#[instruction_set(arm::a32)]
#[link_section = ".iwram"]
#[inline(never)]
unsafe fn blit_rgba_span_iwram(mut src: *const u8, mut dst: *mut u32, mut count: usize) {
    if (src as usize & 3) == 0 {
        let mut s32 = src as *const u32;
        while count >= 4 {
            unsafe {
                let w0 = *s32;
                if (w0 >> 24) != 0 { *dst = w0 | 0xFF00_0000; }
                let w1 = *s32.add(1);
                if (w1 >> 24) != 0 { *dst.add(1) = w1 | 0xFF00_0000; }
                let w2 = *s32.add(2);
                if (w2 >> 24) != 0 { *dst.add(2) = w2 | 0xFF00_0000; }
                let w3 = *s32.add(3);
                if (w3 >> 24) != 0 { *dst.add(3) = w3 | 0xFF00_0000; }
                s32 = s32.add(4);
                dst = dst.add(4);
            }
            count -= 4;
        }
        while count > 0 {
            unsafe {
                let w0 = *s32;
                if (w0 >> 24) != 0 { *dst = w0 | 0xFF00_0000; }
                s32 = s32.add(1);
                dst = dst.add(1);
            }
            count -= 1;
        }
    } else {
        while count > 0 {
            unsafe {
                if *src.add(3) != 0 {
                    *dst = (*src as u32)
                        | ((*src.add(1) as u32) << 8)
                        | ((*src.add(2) as u32) << 16)
                        | 0xFF00_0000;
                }
                src = src.add(4);
                dst = dst.add(1);
            }
            count -= 1;
        }
    }
}

/// Fast zero-closure opaque RGBA blitter with vertical clip `y_limit` (`alpha != 0` writes `rgb | 0xFF00_0000`).
pub(crate) fn blit_rgba_opaque_clipped(
    fb: &mut FrameBuffer,
    pixels: &[u8],
    w: i32,
    h: i32,
    x: i32,
    y: i32,
    y_limit: i32,
) {
    let fb_w = fb.width as i32;
    let fb_h = (fb.height as i32).min(SCREEN_H).min(y_limit);
    let py_min = 0.max(-y);
    let py_max = h.min(fb_h - y);
    let px_min = 0.max(-x);
    let px_max = w.min(fb_w.min(SCREEN_W) - x);
    if py_min >= py_max || px_min >= px_max || w <= 0 || h <= 0 {
        return;
    }
    let need_src = ((py_max - 1) * w + px_max) as usize * 4;
    if pixels.len() < need_src {
        return;
    }
    let fb_wu = fb_w as usize;
    let wu = w as usize;
    let span = (px_max - px_min) as usize;
    if (fb.data.as_ptr() as usize & 3) == 0 && fb.data.len() >= (y + py_max) as usize * fb_wu * 4 {
        #[cfg(all(target_os = "none", target_arch = "arm"))]
        unsafe {
            let dst_u32 = fb.data.as_mut_ptr() as *mut u32;
            for py in py_min..py_max {
                let src_off = ((py as usize) * wu + (px_min as usize)) * 4;
                let dst_off = ((y + py) as usize) * fb_wu + ((x + px_min) as usize);
                blit_rgba_span_iwram(pixels.as_ptr().add(src_off), dst_u32.add(dst_off), span);
            }
            return;
        }
    }
    for py in py_min..py_max {
        let src_row = (py as usize) * wu;
        let dst_row = ((y + py) as usize) * fb_wu;
        for px in px_min..px_max {
            let i = (src_row + px as usize) * 4;
            if pixels[i + 3] == 0 {
                continue;
            }
            let d = (dst_row + (x + px) as usize) * 4;
            fb.data[d] = pixels[i];
            fb.data[d + 1] = pixels[i + 1];
            fb.data[d + 2] = pixels[i + 2];
            fb.data[d + 3] = 255;
        }
    }
}

/// Blit an RGBA sheet (transparent pixels skipped) at (x, y), clipped to the
/// screen.
pub(crate) fn blit_rgba(fb: &mut FrameBuffer, pixels: &[u8], w: i32, h: i32, x: i32, y: i32) {
    blit_rgba_opaque_clipped(fb, pixels, w, h, x, y, SCREEN_H);
}

/// `blit_rgba` under a palette fade (M862): every pixel goes through `mix`,
/// which is that layer's own half of the fade — the healthboxes and the mon
/// pictures are objects in the ROM (`gHealthboxSpriteIds`) and carry the OBJ
/// coefficient, the backdrop and the windows the BG one.
pub(crate) fn blit_rgba_faded(
    fb: &mut FrameBuffer,
    pixels: &[u8],
    w: i32,
    h: i32,
    x: i32,
    y: i32,
    mix: impl Fn(Rgba) -> Rgba,
) {
    blit_rgba_tinted_clipped(fb, pixels, w, h, x, y, SCREEN_H, None, mix)
}

/// `blit_rgba` with the level-up flash's recolour: every pixel whose colour is
/// `LEVEL_FLASH_BASE` — the healthbox palette's entry 6, the one
/// `AnimTask_FlashHealthboxOnLevelUp` blends (`BlendPalette(… + 6, 1, coeff,
/// RGB(20,27,31))`, src/battle_anim_special.c:590-606) — is drawn blended
/// toward that target in the ROM's 5-bit space.
pub(crate) fn blit_rgba_tinted(
    fb: &mut FrameBuffer,
    pixels: &[u8],
    w: i32,
    h: i32,
    x: i32,
    y: i32,
    flash: Option<u8>,
    mix: impl Fn(Rgba) -> Rgba,
) {
    blit_rgba_tinted_clipped(fb, pixels, w, h, x, y, SCREEN_H, flash, mix);
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn blit_rgba_tinted_clipped(
    fb: &mut FrameBuffer,
    pixels: &[u8],
    w: i32,
    h: i32,
    x: i32,
    y: i32,
    y_limit: i32,
    flash: Option<u8>,
    mix: impl Fn(Rgba) -> Rgba,
) {
    let fb_w = fb.width as i32;
    let fb_h = (fb.height as i32).min(SCREEN_H).min(y_limit);
    let py_min = 0.max(-y);
    let py_max = h.min(fb_h - y);
    let px_min = 0.max(-x);
    let px_max = w.min(fb_w.min(SCREEN_W) - x);
    if py_min >= py_max || px_min >= px_max || w <= 0 || h <= 0 {
        return;
    }
    let fb_wu = fb_w as usize;
    let wu = w as usize;
    let flash_color = flash.map(|coeff| [
        blend5(LEVEL_FLASH_BASE[0], LevelFlash::TARGET[0], coeff),
        blend5(LEVEL_FLASH_BASE[1], LevelFlash::TARGET[1], coeff),
        blend5(LEVEL_FLASH_BASE[2], LevelFlash::TARGET[2], coeff),
    ]);
    let aligned_fb = (fb.data.as_ptr() as usize & 3) == 0
        && fb.data.len() >= (y + py_max) as usize * fb_wu * 4;
    let aligned_src = (pixels.as_ptr() as usize & 3) == 0
        && pixels.len() >= py_max as usize * wu * 4;
    if aligned_fb && aligned_src {
        let dst_base = fb.data.as_mut_ptr() as *mut u32;
        let src_base = pixels.as_ptr() as *const u32;
        let px_min_u = px_min as usize;
        let px_max_u = px_max as usize;
        for py in py_min..py_max {
            let src_row = unsafe { src_base.add((py as usize) * wu) };
            let dst_row = unsafe { dst_base.add(((y + py) as usize) * fb_wu) };
            for px in px_min_u..px_max_u {
                let raw = unsafe { *src_row.add(px) };
                if (raw & 0xFF00_0000) == 0 {
                    continue;
                }
                let sb = raw.to_le_bytes();
                let mut c = [sb[0], sb[1], sb[2]];
                if let Some(fc) = flash_color {
                    if c == LEVEL_FLASH_BASE {
                        c = fc;
                    }
                }
                let out = mix(Rgba::new(c[0], c[1], c[2], 255));
                unsafe {
                    *dst_row.add((x as usize).wrapping_add(px)) =
                        u32::from_le_bytes([out.r, out.g, out.b, out.a]);
                }
            }
        }
        return;
    }
    for py in py_min..py_max {
        let src_row = (py as usize) * wu;
        let dst_row = ((y + py) as usize) * fb_wu;
        for px in px_min..px_max {
            let i = (src_row + px as usize) * 4;
            if pixels[i + 3] == 0 {
                continue;
            }
            let mut c = [pixels[i], pixels[i + 1], pixels[i + 2]];
            if let Some(fc) = flash_color {
                if c == LEVEL_FLASH_BASE {
                    c = fc;
                }
            }
            let out = mix(Rgba::new(c[0], c[1], c[2], 255));
            let d = (dst_row + (x + px) as usize) * 4;
            fb.data[d] = out.r;
            fb.data[d + 1] = out.g;
            fb.data[d + 2] = out.b;
            fb.data[d + 3] = out.a;
        }
    }
}

/// One tray pixel with the fade's weight — the ROM's own OBJ blend: the hide
/// puts the tray's sprites in `ST_OAM_OBJ_BLEND` under
/// `BLDALPHA_BLEND(weight, 16 - weight)` (src/battle_interface.c:1266-1274,
/// :1306-1314) and steps `weight` 16 -> 0 over the hide's 32 frames, so each
/// pixel is `weight` sixteenths of the sprite over the pixel behind it, with
/// the *truncating* 8-bit arithmetic on the 5-bit re-expansion of both
/// operands that the sprite blits use ([`expand5`], [`blend_alpha`]) — M972
/// solved it out of the ROM's own tray pixels, frame by frame, and the port's
/// float mix (and its raw `v * 255 / 31` operands) landed one 5-bit step off
/// wherever the divide fell on a bucket edge.
///
/// `under` is the frame's background (see [`draw_party_tray`]): the ROM's
/// `BLDCNT` names every layer as the 2nd target, and the 2nd target of a
/// semi-transparent OBJ pixel is the topmost **BG** below it, so a tray pixel
/// over another sprite mixes with the field behind both.
pub(super) fn blend_pixel(fb: &mut FrameBuffer, x: i32, y: i32, c: Rgba, weight: u32, under: Option<&[u8]>) {
    if !(0..SCREEN_W).contains(&x) || !(0..SCREEN_H).contains(&y) {
        return;
    }
    if weight >= 16 {
        fb.set_pixel(x as u32, y as u32, c);
        return;
    }
    let dst = match under {
        Some(buf) => {
            let o = ((y * SCREEN_W + x) * 4) as usize;
            match buf.get(o..o + 4) {
                Some(p) => Rgba::new(p[0], p[1], p[2], 255),
                None => return,
            }
        }
        None => match fb.get_pixel(x as u32, y as u32) {
            Some(p) => p,
            None => return,
        },
    };
    let (src, dst) = (expand5(c), expand5(dst));
    let evb = 16 - weight;
    fb.set_pixel(
        x as u32,
        y as u32,
        Rgba::rgb(
            blend_alpha(src.r, dst.r, weight, evb),
            blend_alpha(src.g, dst.g, weight, evb),
            blend_alpha(src.b, dst.b, weight, evb),
        ),
    );
}

pub(crate) fn draw_cursor(fb: &mut FrameBuffer, x: i32, y: i32) {
    draw_cursor_colored(fb, x, y, MENU_INK);
}

/// The same ▶ in another colour (the item PC's move mode keeps a light-gray
/// one on the row an item was lifted from, `ItemPc_PrintOrRemoveCursorAt`).
pub(crate) fn draw_cursor_colored(fb: &mut FrameBuffer, x: i32, y: i32, ink: Rgba) {
    for dy in 0..7 {
        for dx in 0..(7 - dy) {
            fb.set_pixel((x + dx) as u32, (y + dy) as u32, ink);
        }
    }
}

/// The ListMenu's own ▶ cursor (M883): the ROM prints it as a *glyph* — ten
/// rows, the triangle five wide at its middle — with the dark grey fg and the
/// light grey shadow of `sTextColors[2]` (`cursorPal` 2 / `cursorShadowPal` 3
/// in `item_pc.c`'s template; the shadow trails each row's end).  The item PC's
/// screen is what pinned the shape: its frame's ▶ at (58, 12) carries
/// 1,2,3,4,5,4,3,2,1,0 dark pixels per row over the `item_pc` art's striped
/// paper.
pub(crate) fn draw_list_cursor(fb: &mut FrameBuffer, x: i32, y: i32) {
    const GLYPH: [&str; 10] = [
        "DL....",
        "DDL...",
        "DDDL..",
        "DDDDL.",
        "DDDDDL",
        "DDDDLL",
        "DDDLL.",
        "DDLL..",
        "DLL...",
        "LL....",
    ];
    let ink = Rgba::rgb(99, 99, 99);
    let shadow = Rgba::rgb(214, 214, 206);
    for (dy, row) in GLYPH.iter().enumerate() {
        for (dx, ch) in row.bytes().enumerate() {
            let c = match ch {
                b'D' => ink,
                b'L' => shadow,
                _ => continue,
            };
            fb.set_pixel((x + dx as i32) as u32, (y + dy as i32) as u32, c);
        }
    }
}

pub(crate) fn draw_panel(fb: &mut FrameBuffer, x: i32, y: i32, w: i32, h: i32, fill: Rgba, border: Rgba) {
    for py in y..y + h {
        for px in x..x + w {
            if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                let edge = py == y || py == y + h - 1 || px == x || px == x + w - 1;
                fb.set_pixel(px as u32, py as u32, if edge { border } else { fill });
            }
        }
    }
}

pub(crate) fn draw_text(fb: &mut FrameBuffer, x: i32, y: i32, s: &str, ink: Rgba) {
    draw_text_shadow(fb, x, y, s, ink, Rgba::rgb(0x58, 0x58, 0x58));
}

/// The move's own printed name for an engine identifier (`gMoveNames`, read
/// through the easy-chat MOVE groups — see `firered_data::easy_chat::
/// move_display_name`): every screen that shows a move goes through here, so
/// the ROM's spelling comes out (`POISON STING`, `DOUBLE-EDGE`, `SOLARBEAM`,
/// `X-SCISSOR`) instead of the identifier's underscores, which the font has no
/// glyph for at all.  M858 wired the rest of the screens up; the two battle
/// sites (the "used X!" box and the move list) came first in M857.
pub(crate) fn move_label(name: &str) -> &str {
    Pokedex::shared().move_(name).and_then(|data| data.display_name.as_deref().or(data.display.as_deref()))
        .unwrap_or_else(|| firered_data::easy_chat::move_display_name(name))
}

/// Draw one `FONT_SMALL` glyph by char code (the gender symbols are codes
/// 0xB5/0xB6 — CHAR_MALE / CHAR_FEMALE in include/characters.h).
pub(crate) fn draw_glyph_small(
    fb: &mut FrameBuffer,
    x: i32,
    y: i32,
    code: u16,
    ink: Rgba,
    shadow: Rgba,
) {
    use firered_data::{SmallFont, SMALL_GLYPH_H, SMALL_GLYPH_W};
    let Some(glyph) = SmallFont::glyph_bytes(code) else {
        return;
    };
    let fb_w = fb.width as usize;
    if x >= 0
        && x + SMALL_GLYPH_W as i32 <= SCREEN_W
        && y >= 0
        && y + SMALL_GLYPH_H as i32 <= SCREEN_H
        && (fb.data.as_ptr() as usize & 3) == 0
        && fb.data.len() >= SCREEN_H as usize * fb_w * 4
    {
        let ink_w = u32::from_le_bytes([ink.r, ink.g, ink.b, ink.a]);
        let sh_w = u32::from_le_bytes([shadow.r, shadow.g, shadow.b, shadow.a]);
        let dst_u32 = fb.data.as_mut_ptr() as *mut u32;
        for gy in 0..SMALL_GLYPH_H {
            let b0 = glyph[gy * 2];
            let b1 = glyph[gy * 2 + 1];
            if ((b0 | b1) == 0) || ((b0 & b1) == 0xFF) {
                continue;
            }
            let row_ptr = unsafe { dst_u32.add((y as usize + gy) * fb_w + x as usize) };
            for (bi, b) in [(0usize, b0), (4usize, b1)] {
                if b == 0 || b == 0xFF {
                    continue;
                }
                for sub in 0..4usize {
                    let s = (b >> ((3 - sub) * 2)) & 3;
                    if s == 1 {
                        unsafe { *row_ptr.add(bi + sub) = ink_w; }
                    } else if s == 2 {
                        unsafe { *row_ptr.add(bi + sub) = sh_w; }
                    }
                }
            }
        }
        return;
    }
    for gy in 0..SMALL_GLYPH_H {
        let b0 = glyph[gy * 2];
        let b1 = glyph[gy * 2 + 1];
        if ((b0 | b1) == 0) || ((b0 & b1) == 0xFF) {
            continue;
        }
        for gx in 0..SMALL_GLYPH_W {
            let b = if gx < 4 { b0 } else { b1 };
            let c = match (b >> ((3 - (gx & 3)) * 2)) & 3 {
                1 => ink,
                2 => shadow,
                _ => continue,
            };
            let px = x + gx as i32;
            let py = y + gy as i32;
            if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                fb.set_pixel(px as u32, py as u32, c);
            }
        }
    }
}

/// One 16x16 scroll arrow at `(x, y)` — the pair the list menus show at their
/// edge. `anim` is the ROM's anim index (2 up / 3 down); `sign` is the
/// `frequency` its sine rides (±8 units a frame) and the sprite's `y2` is
/// `(sin * 2) / 256` (`SpriteCallback_ScrollIndicatorArrow`), i.e. a ±2 px bob.
pub(crate) fn draw_scroll_arrow(fb: &mut FrameBuffer, x: i32, y: i32, anim: usize, frame: u32, sign: i32) {
    let sine = frame.wrapping_mul(8) as u8;
    let sine = if sign < 0 { sine.wrapping_neg() } else { sine };
    // `(gSineTable[pos] * 2) / 256` in C truncates *toward zero*, where a
    // shift floors — the difference is one pixel on the sine's negative half.
    let bob = (firered_data::trig::sine_table()[sine as usize] as i32 * 2) / 256;
    // `sScrollIndicatorTemplates`: the left and right arrows bounce along x
    // (`bounceDir` 0), the up and down ones along y.
    let horizontal = anim < 2;
    let art = firered_data::battle_bg::scroll_arrow(anim);
    for gy in 0..16usize {
        for gx in 0..16usize {
            let o = (gy * 16 + gx) * 4;
            let (r, g, b, a) = (art[o], art[o + 1], art[o + 2], art[o + 3]);
            if a == 0 {
                continue;
            }
            let (px, py) = (
                x + gx as i32 + if horizontal { bob } else { 0 },
                y + gy as i32 + if horizontal { 0 } else { bob },
            );
            if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                fb.set_pixel(px as u32, py as u32, Rgba::new(r, g, b, a));
            }
        }
    }
}

/// FONT_NORMAL's own string width — the flavour text's centring measures the
/// longest of its lines with it (`GetStringWidth(FONT_NORMAL, …)`).
pub(crate) fn latin_width(s: &str) -> i32 {
    s.chars()
        .map(|ch| {
            firered_data::LatinFont::code_char(ch)
                .map(|code| firered_data::LatinFont::width(code) as i32)
                .unwrap_or(6)
        })
        .sum()
}

/// The small font's own string width for a run printed under
/// `MIN_LETTER_SPACING` (`{EXT_CTRL_CODE_MIN_LETTER_SPACING}`, src/text.c:841):
/// every glyph advances by at least `min` pixels.
pub(crate) fn small_width_min_ls(s: &str, min: i32) -> i32 {
    s.chars()
        .map(|ch| {
            let w = firered_data::SmallFont::code_char(ch)
                .map(|code| firered_data::SmallFont::width(code) as i32)
                .unwrap_or(5);
            w.max(min)
        })
        .sum()
}

/// The same pass as [`draw_text_small`], with the printer's minimum letter
/// spacing in force: the dex page's height and weight values are printed
/// under `MIN_LETTER_SPACING 5`, which widens the narrow glyphs (the
/// apostrophe, the period) to five pixels.
pub(crate) fn draw_text_small_min_ls(
    fb: &mut FrameBuffer,
    x: i32,
    y: i32,
    s: &str,
    ink: Rgba,
    shadow: Rgba,
    min: i32,
) {
    use firered_data::{SmallFont, SMALL_GLYPH_H, SMALL_GLYPH_W};
    let mut pen_x = x;
    for ch in s.chars() {
        let Some(code) = SmallFont::code_char(ch) else {
            pen_x += 6;
            continue;
        };
        for gy in 0..SMALL_GLYPH_H {
            for gx in 0..SMALL_GLYPH_W {
                let c = match SmallFont::shade(code, gx, gy) {
                    1 => ink,
                    2 => shadow,
                    _ => continue,
                };
                let px = pen_x + gx as i32;
                let py = y + gy as i32;
                if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                    fb.set_pixel(px as u32, py as u32, c);
                }
            }
        }
        pen_x += SmallFont::width(code).max(min as usize) as i32;
    }
}

/// One small-font glyph by raw code — the `{NO}`/`{LV}`/`{PP}` ligatures have
/// no character of their own, so the string-drawing helpers cannot reach them.
pub(crate) fn draw_small_glyph(fb: &mut FrameBuffer, x: i32, y: i32, code: u16, ink: Rgba, shadow: Rgba) {
    draw_glyph_small(fb, x, y, code, ink, shadow);
}

/// One 32x12 type chip by `TYPE_*` id (`BlitMenuInfoIcon(type + 1, ...)`).
pub(crate) fn draw_type_chip_id(fb: &mut FrameBuffer, id: usize, x: i32, y: i32) {
    let art = firered_data::summary::type_icon(id);
    let w = firered_data::summary::TYPE_ICON_W;
    let h = firered_data::summary::TYPE_ICON_H;
    for gy in 0..h {
        for gx in 0..w {
            let o = (gy * w + gx) * 4;
            if art[o + 3] == 0 {
                continue;
            }
            let (px, py) = (x + gx as i32, y + gy as i32);
            if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                fb.set_pixel(
                    px as u32,
                    py as u32,
                    Rgba::new(art[o], art[o + 1], art[o + 2], 255),
                );
            }
        }
    }
}

/// The healthbox nickname's gender symbol: `CHAR_MALE` 0xB5 / `CHAR_FEMALE`
/// 0xB6 appended to the name (UpdateNickInHealthbox, battle_interface.c:1510+).
/// Nidoran-F/M carry no symbol (the name itself is gendered).
pub(crate) const CHAR_MALE: u16 = 0xB5;

pub(crate) const CHAR_FEMALE: u16 = 0xB6;

/// The gender symbol's ink: the healthbox palette's gender slots — ♂ is the
/// cyan-blue slot 11, ♀ the pink slot 10 (the nickname's `TEXT_DYNAMIC_COLOR_1`
/// / `_2` in UpdateNickInHealthbox).
pub(crate) fn gender_ink(code: u16) -> Rgba {
    let slot = if code == CHAR_MALE {
        firered_data::battle_bg::GENDER_MALE_SLOT
    } else {
        firered_data::battle_bg::GENDER_FEMALE_SLOT
    };
    let c = firered_data::battle_bg::healthbox_color(slot);
    Rgba::new(c[0], c[1], c[2], 255)
}

/// `{LV_2}` (charmap.txt `F9 05`) — the small font's one-glyph "Lv" ligature.
pub(crate) const CHAR_LV_2: u16 = 0x105;

/// AI Cmd_get_gender reads the current BattlePokemon species/personality;
/// actual Attract and Cute Charm read original party members instead.
pub(super) fn battle_gender(mon: &Mon) -> Option<bool> {
    match firered_data::pokedex::gender_of(&mon.species, mon.personality) {
        firered_data::Gender::Male => Some(false),
        firered_data::Gender::Female => Some(true),
        firered_data::Gender::Genderless => None,
    }
}

pub(crate) fn gender_symbol(mon: &firered_data::Mon) -> Option<u16> {
    // The ROM suppresses the symbol for a Nidoran-F/M whose nickname is the
    // species name (their names are already gendered).
    if (mon.species == "NIDORAN_F" || mon.species == "NIDORAN_M")
        && mon.display_name() == firered_data::pokedex::species_display_name(&mon.species) {
        return None;
    }
    match mon.gender() {
        firered_data::Gender::Male => Some(CHAR_MALE),
        firered_data::Gender::Female => Some(CHAR_FEMALE),
        firered_data::Gender::Genderless => None,
    }
}

/// Battle text uses `FONT_SMALL` (8x16 cells, 4..8 px advance) — the same
/// glyph pass as [`draw_text_shadow`] but through `firered_data::SmallFont`.
pub(crate) fn draw_text_small(
    fb: &mut FrameBuffer,
    x: i32,
    y: i32,
    s: &str,
    ink: Rgba,
    shadow: Rgba,
) {
    use firered_data::SmallFont;
    let mut pen_x = x;
    for ch in s.chars() {
        let Some(code) = SmallFont::code_char(ch) else {
            pen_x += 6;
            continue;
        };
        draw_glyph_small(fb, pen_x, y, code, ink, shadow);
        // The battle windows print with letterSpacing 0 (text_window.c
        // AddTextPrinterParameterized4's letterSpacing argument), so the
        // advance is the glyph's own width.
        pen_x += SmallFont::width(code) as i32;
    }
}

/// Same glyph pass, with the drop-shadow colour spelled out: the battle
/// screens take both colours from the window palettes (message box: white on
/// grey-purple; healthbox: dark grey on tan).
pub(crate) fn draw_text_shadow(
    fb: &mut FrameBuffer,
    x: i32,
    y: i32,
    s: &str,
    ink: Rgba,
    shadow: Rgba,
) {
    // The field message boxes print with letterSpacing 1.
    draw_text_shadow_ls(fb, x, y, s, ink, shadow, 1);
}

/// The same glyph pass with an explicit letterSpacing: the battle windows
/// print with 0 (`sBattleTextColors` `.letterSpacing`), which is why their
/// text is tighter than the overworld's.
pub(crate) fn draw_text_shadow_ls(
    fb: &mut FrameBuffer,
    x: i32,
    y: i32,
    s: &str,
    ink: Rgba,
    shadow: Rgba,
    letter_spacing: i32,
) {
    draw_text_filled(fb, x, y, s, ink, shadow, letter_spacing, None);
}

/// The same printer with the glyph cells' own field painted: the source art
/// carries a white cell fill (shade 3) which the ROM's text renderer maps to
/// the colour array's *background* entry — the summary screen's windows print
/// over their frames, so their letters sit on white boxes
/// (docs/regression-m453). `fill` is that background colour; `None` leaves
/// the cells alone like `draw_text_shadow_ls` does.
pub(crate) fn draw_text_filled(
    fb: &mut FrameBuffer,
    x: i32,
    y: i32,
    s: &str,
    ink: Rgba,
    shadow: Rgba,
    letter_spacing: i32,
    fill: Option<Rgba>,
) {
    // {PKMN} draws the charmap's own ligature glyphs (the ROM prints them for
    // the token, docs/regression-m452).
    const GH: usize = firered_data::font::GLYPH_H;
    const GW: usize = firered_data::font::GLYPH_W;
    let mut pen_x = x;
    firered_data::font::LatinFont::for_each_code(s, |code| {
        draw_single_latin_glyph(fb, pen_x, y, code, ink, shadow, fill);
        pen_x += LatinFont::width(code) as i32 + letter_spacing;
    });
    let _ = (GH, GW);
}

#[cfg(all(target_os = "none", target_arch = "arm"))]
#[instruction_set(arm::a32)]
#[link_section = ".iwram"]
#[optimize(size)]
#[inline(never)]
unsafe fn draw_latin_glyph_no_fill_iwram(
    mut glyph: *const u8,
    mut row_ptr: *mut u32,
    fb_w: usize,
    ink_w: u32,
    sh_w: u32,
) {
    const GH: usize = firered_data::font::GLYPH_H;
    let mut gy = 0usize;
    while gy < GH {
        unsafe {
            let b0 = *glyph;
            let b1 = *glyph.add(1);
            let b2 = *glyph.add(2);
            let b3 = *glyph.add(3);
            if ((b0 | b1 | b2 | b3) != 0) && ((b0 & b1 & b2 & b3) != 0xFF) {
                let mut bi = 0usize;
                while bi < 4 {
                    let b = *glyph.add(bi);
                    if b != 0 && b != 0xFF {
                        let p = row_ptr.add(bi << 2);
                        let s0 = b >> 6;
                        if s0 == 1 {
                            *p = ink_w;
                        } else if s0 == 2 {
                            *p = sh_w;
                        }
                        let s1 = (b >> 4) & 3;
                        if s1 == 1 {
                            *p.add(1) = ink_w;
                        } else if s1 == 2 {
                            *p.add(1) = sh_w;
                        }
                        let s2 = (b >> 2) & 3;
                        if s2 == 1 {
                            *p.add(2) = ink_w;
                        } else if s2 == 2 {
                            *p.add(2) = sh_w;
                        }
                        let s3 = b & 3;
                        if s3 == 1 {
                            *p.add(3) = ink_w;
                        } else if s3 == 2 {
                            *p.add(3) = sh_w;
                        }
                    }
                    bi += 1;
                }
            }
            glyph = glyph.add(4);
            row_ptr = row_ptr.add(fb_w);
        }
        gy += 1;
    }
}

#[inline]
fn draw_single_latin_glyph(
    fb: &mut FrameBuffer,
    pen_x: i32,
    y: i32,
    code: u16,
    ink: Rgba,
    shadow: Rgba,
    fill: Option<Rgba>,
) {
    const GH: usize = firered_data::font::GLYPH_H;
    const GW: usize = firered_data::font::GLYPH_W;
    let Some(glyph) = LatinFont::glyph_bytes(code) else {
        return;
    };
    let fb_w = fb.width() as usize;
    if pen_x >= 0
        && pen_x + GW as i32 <= SCREEN_W
        && y >= 0
        && y + GH as i32 <= SCREEN_H
        && (fb.data.as_ptr() as usize & 3) == 0
        && fb.data.len() >= SCREEN_H as usize * fb_w * 4
    {
        let ink_w = u32::from_le_bytes([ink.r, ink.g, ink.b, ink.a]);
        let sh_w = u32::from_le_bytes([shadow.r, shadow.g, shadow.b, shadow.a]);
        let dst_u32 = fb.data.as_mut_ptr() as *mut u32;
        if let Some(fc) = fill {
            let fill_w = u32::from_le_bytes([fc.r, fc.g, fc.b, fc.a]);
            for gy in 0..GH {
                let row_ptr = unsafe { dst_u32.add((y as usize + gy) * fb_w + pen_x as usize) };
                let row_bytes = &glyph[gy * 4..gy * 4 + 4];
                for (bi, &b) in row_bytes.iter().enumerate() {
                    if b == 0 {
                        continue;
                    }
                    let base = bi * 4;
                    for sub in 0..4usize {
                        match (b >> ((3 - sub) * 2)) & 3 {
                            1 => unsafe { *row_ptr.add(base + sub) = ink_w; },
                            2 => unsafe { *row_ptr.add(base + sub) = sh_w; },
                            3 => unsafe { *row_ptr.add(base + sub) = fill_w; },
                            _ => {}
                        }
                    }
                }
            }
        } else {
            #[cfg(all(target_os = "none", target_arch = "arm"))]
            unsafe {
                draw_latin_glyph_no_fill_iwram(
                    glyph.as_ptr(),
                    dst_u32.add(y as usize * fb_w + pen_x as usize),
                    fb_w,
                    ink_w,
                    sh_w,
                );
                return;
            }
            #[cfg(not(all(target_os = "none", target_arch = "arm")))]
            for gy in 0..GH {
                let r = gy * 4;
                let b0 = glyph[r];
                let b1 = glyph[r + 1];
                let b2 = glyph[r + 2];
                let b3 = glyph[r + 3];
                if ((b0 | b1 | b2 | b3) == 0) || ((b0 & b1 & b2 & b3) == 0xFF) {
                    continue;
                }
                let row_ptr = unsafe { dst_u32.add((y as usize + gy) * fb_w + pen_x as usize) };
                for (base, b) in [(0usize, b0), (4, b1), (8, b2), (12, b3)] {
                    if b == 0 || b == 0xFF {
                        continue;
                    }
                    for sub in 0..4usize {
                        let s = (b >> ((3 - sub) * 2)) & 3;
                        if s == 1 {
                            unsafe { *row_ptr.add(base + sub) = ink_w; }
                        } else if s == 2 {
                            unsafe { *row_ptr.add(base + sub) = sh_w; }
                        }
                    }
                }
            }
        }
        return;
    }
    for gy in 0..GH {
        let r = gy * 4;
        for gx in 0..GW {
            let b = glyph[r + (gx >> 2)];
            let shade = (b >> ((3 - (gx & 3)) * 2)) & 3;
            let c = match shade {
                1 => ink,
                2 => shadow,
                3 => match fill {
                    Some(c) => c,
                    None => continue,
                },
                _ => continue,
            };
            let px = pen_x + gx as i32;
            let py = y + gy as i32;
            if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                fb.set_pixel(px as u32, py as u32, c);
            }
        }
    }
}

/// The same pass over several lines: the game's own line breaks (`\n`, the
/// printer's CHAR_NEWLINE) return the pen to the starting x and drop it
/// `line_height` pixels (FONT_NORMAL's own line spacing, 14).
pub(crate) fn draw_text_lines(
    fb: &mut FrameBuffer,
    x: i32,
    y: i32,
    s: &str,
    ink: Rgba,
    shadow: Rgba,
    line_height: i32,
) {
    for (i, line) in s.split('\n').enumerate() {
        draw_text_filled(fb, x, y + i as i32 * line_height, line, ink, shadow, 0, None);
    }
}

/// The same pass over an explicit glyph-code list: the charmap's two-byte
/// escapes (`{LV_2}` = F9 05 → glyph 0x105) name glyphs no plain string can
/// spell (docs/regression-m453).
pub(crate) fn draw_glyph_run(
    fb: &mut FrameBuffer,
    x: i32,
    y: i32,
    codes: &[u16],
    ink: Rgba,
    shadow: Rgba,
    letter_spacing: i32,
    fill: Option<Rgba>,
) {
    let mut pen_x = x;
    for &code in codes {
        draw_single_latin_glyph(fb, pen_x, y, code, ink, shadow, fill);
        pen_x += LatinFont::width(code) as i32 + letter_spacing;
    }
}
