//! FR slot machine's native four BGs and OBJ planes. All clocks, animation
//! images and palette commits belong to the original task controller.
use crate::slot_machine::{SlotMessage, SlotsVisual};
use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::{LatinFont, SmallFont, TextWindow};
#[path = "slot_machine_assets.rs"]
mod assets;
use assets as a;

fn black(color: u16, coefficient: u8) -> u16 {
    let k = u16::from(coefficient.min(16));
    [0, 5, 10]
        .into_iter()
        .map(|s| (((color >> s) & 31) * (16 - k) / 16) << s)
        .sum()
}
fn darken(color: u16, coefficient: u8) -> Rgba {
    // Match the RGB8 framebuffer contract of the independently captured
    // mGBA 0.10.5 32-bit software renderer (_darken, MPL-2.0). Normal palette
    // fades above still run on the original RGB555 values. This is not a
    // claim about physical LCD conversion or every GBA hardware rounding.
    let c = rgba(color);
    let k = u32::from(coefficient.min(16));
    let channel = |value: u8, shift: u32| {
        let a = u32::from(value) << shift;
        ((a - a * k / 16) >> shift) as u8
    };
    Rgba::rgb(channel(c.r, 0), channel(c.g, 8), channel(c.b, 16))
}
fn rgba(color: u16) -> Rgba {
    let channel = |shift: u32| {
        let n = ((color >> shift) & 31u16) as u8;
        n << 3 | n >> 2
    };
    Rgba::rgb(channel(0), channel(5), channel(10))
}
fn pixel(fb: &mut FrameBuffer, x: i32, y: i32, color: u16) {
    if (0..240).contains(&x) && (0..160).contains(&y) {
        fb.set_pixel(x as u32, y as u32, rgba(color));
    }
}
fn palette(view: &SlotsVisual) -> [u16; 256] {
    let mut pal = [0; 256];
    for (i, c) in pal[..80].iter_mut().enumerate() {
        *c = a::u16_at(a::BG_PAL, i);
    }
    for i in 0..16 {
        pal[80 + i] = a::u16_at(a::MATCH_PAL, i);
        pal[96 + i] = pal[80 + i];
    }
    for i in 0..48 {
        pal[112 + i] = a::u16_at(a::COMBOS_PAL, i);
    }
    if let Some(which) = view.payout_light_palette {
        for i in 0..16 {
            pal[16 + i] = a::u16_at(a::LIGHT_PAL, usize::from(which.min(2)) * 16 + i);
        }
    }
    pal[0] = 30 | 30 << 5 | 31 << 10;
    // BlendPalettes operates from unfaded data. The flash's palette6 writes
    // preserve its entries2/4; global fade does not preserve those entries.
    for (i, color) in pal.iter_mut().enumerate() {
        let coefficient = match i / 16 {
            1 => view.payout_light_coeff,
            6 if view.line_preserve_entries && (i % 16 == 2 || i % 16 == 4) => 0,
            6 => view.line_black_coeff,
            _ => view.fade_bg,
        };
        *color = black(*color, coefficient);
    }
    pal
}
fn map_pixel(bytes: &[u8], map: &[u16], x: usize, y: usize) -> (u8, usize) {
    let word = map[(y & 255) / 8 * 32 + (x & 255) / 8];
    let tx = if word & 0x400 != 0 {
        7 - (x & 7)
    } else {
        x & 7
    };
    let ty = if word & 0x800 != 0 {
        7 - (y & 7)
    } else {
        y & 7
    };
    (
        a::tile(bytes, usize::from(word & 1023), tx, ty),
        usize::from(word >> 12),
    )
}
fn map_words(bytes: &[u8]) -> Vec<u16> {
    (0..1024).map(|i| a::u16_at(bytes, i)).collect()
}
fn machine_map(view: &SlotsVisual) -> Vec<u16> {
    let mut map = map_words(a::BG_MAP);
    let t = a::tables();
    let lines = [
        &t.sLineTiles_TLBR,
        &t.sLineTiles_TopRow,
        &t.sLineTiles_MiddleRow,
        &t.sLineTiles_BottomRow,
        &t.sLineTiles_BLTR,
    ];
    for (which, indices) in lines.iter().enumerate() {
        for &idx in indices.iter() {
            map[idx] = (map[idx] & 0x0fff) | u16::from(view.line_palettes[which] & 15) << 12;
        }
    }
    for reel in 0..3 {
        if view.pressed[reel] {
            for j in 0..4 {
                map[t.sReelButtonMapTileIdxs[reel * 4 + j]] = 0xc0 + j as u16;
            }
        }
    }
    map
}
fn bg2_pixel(map: &[u16], x: usize, y: usize) -> (u8, usize) {
    let w = map[y / 8 * 32 + x / 8];
    if (w & 1023) >= 0xc0 && (w & 1023) < 0xc4 {
        let tx = if w & 0x400 != 0 { 7 - (x & 7) } else { x & 7 };
        let ty = if w & 0x800 != 0 { 7 - (y & 7) } else { y & 7 };
        (
            a::tile(a::PRESSED, usize::from((w & 1023) - 0xc0), tx, ty),
            usize::from(w >> 12),
        )
    } else {
        map_pixel(a::BG, map, x, y)
    }
}
/// HBlank runs after a visible scanline; the exact matrix/BLDY phase is
/// independently checked against the original ROM's VRAM/OAM screenshots.
fn scanline(view: &SlotsVisual, y: i32) -> (i32, u8) {
    let i = y - 1 - 43;
    if view.hblank_enabled && (0..84).contains(&i) {
        (
            i32::from(a::tables().sReelIconAffineParams[i as usize]),
            a::tables().sReelIconBldY[i as usize],
        )
    } else {
        (256, 0)
    }
}
fn obj_color(
    bytes: &[u8],
    frame: usize,
    width: usize,
    tx: i32,
    ty: i32,
    pal: &[u8],
    bank: usize,
    view: &SlotsVisual,
    bldy: u8,
) -> Option<Rgba> {
    if tx < 0 || ty < 0 {
        return None;
    }
    let q = a::sprite(bytes, frame, width, tx as usize, ty as usize);
    (q != 0).then(|| {
        darken(
            black(a::u16_at(pal, bank * 16 + usize::from(q)), view.fade_obj),
            bldy,
        )
    })
}
fn text(window: &mut TextWindow, x: i32, y: i32, value: &str, small: bool, colors: [u8; 3]) -> i32 {
    let mut pen = x;
    let mut row = y;
    for ch in value.chars() {
        if ch == '\n' {
            pen = x;
            row += 16;
            continue;
        }
        let Some(code) = LatinFont::code_char(ch) else {
            continue;
        };
        let w = if small {
            SmallFont::width(code)
        } else {
            LatinFont::width(code)
        };
        window.put_glyph(
            pen,
            row,
            w,
            if small { 13 } else { 14 },
            colors[0],
            colors[1],
            colors[2],
            |gx, gy| {
                if small {
                    SmallFont::shade(code, gx, gy)
                } else {
                    LatinFont::shade(code, gx, gy)
                }
            },
        );
        pen += w as i32;
    }
    pen
}
fn put_window(fb: &mut FrameBuffer, window: &TextWindow, x: i32, y: i32, pal: &[u8]) {
    for yy in 0..window.height() {
        for xx in 0..window.width() {
            pixel(
                fb,
                x + xx as i32,
                y + yy as i32,
                a::u16_at(pal, window.at(xx, yy) as usize),
            );
        }
    }
}
fn controls(fb: &mut FrameBuffer) {
    // GetStringWidth handles the four F8 keypad controls as eight pixels each.
    let chunks = ["COMBOS ", "WAGER ", "STOP ", "EXIT"];
    let width = 32 + chunks.iter().map(|s| SmallFont::text_width(s)).sum::<i32>();
    let mut pen = 236 - width;
    let mut w = TextWindow::new(240, 16, 15);
    for (chunk, tile) in chunks.into_iter().zip([0x21, 0x0d, 0, 1]) {
        // window.c BlitBitmapRectToWindow calls BlitBitmapRect4Bit with
        // colorKey0; the control window's existing fill15 survives there.
        for y in 0..12 {
            for x in 0..8 {
                let q = a::tile(a::KEYPAD, tile + (y / 8) * 16, x, y & 7);
                if q != 0 {
                    w.set(pen + x as i32, y as i32, q);
                }
            }
        }
        pen += 8;
        pen = text(&mut w, pen, 0, chunk, true, [1, 15, 2]);
    }
    put_window(fb, &w, 0, 0, a::CONTROL_PAL);
}
fn windows(fb: &mut FrameBuffer, view: &SlotsVisual) {
    controls(fb);
    if let Some(message) = view.message {
        crate::game::draw_std_tiles_window(fb, 40, 120, 160, 32);
        let mut w = TextWindow::new(160, 32, 1);
        text(
            &mut w,
            1,
            2,
            match message {
                SlotMessage::OutOfCoins => "You've run out of COINS.\nGame over!",
                SlotMessage::Quit => "Quit playing?",
            },
            false,
            [2, 1, 3],
        );
        put_window(fb, &w, 40, 120, a::TEXT_PAL);
    }
    if let Some(cursor) = view.yes_no {
        crate::battle::draw_user_window(fb, 152, 72, 48, 32);
        let mut w = TextWindow::new(48, 32, 1);
        text(&mut w, 8, 2, "YES", false, [2, 1, 3]);
        text(&mut w, 8, 16, "NO", false, [2, 1, 3]);
        w.put_glyph(
            0,
            2 + i32::from(cursor.min(1)) * 14,
            LatinFont::width(0xef),
            14,
            2,
            1,
            3,
            |x, y| LatinFont::shade(0xef, x, y),
        );
        put_window(fb, &w, 152, 72, a::TEXT_PAL);
    }
}

fn draw_sprite(
    fb: &mut FrameBuffer,
    view: &SlotsVisual,
    bytes: &[u8],
    pal: &[u8],
    bank: usize,
    frame: usize,
    width: i32,
    height: i32,
    cx: i32,
    cy: i32,
    flip: bool,
    affine: bool,
) {
    for y in (cy - height / 2).max(0)..(cy + height / 2).min(160) {
        let (pa, bldy) = scanline(view, y);
        for x in (cx - width / 2).max(0)..(cx + width / 2).min(240) {
            let tx = if affine {
                ((x - cx) * pa + (width / 2) * 256) >> 8
            } else if flip {
                width - 1 - (x - cx + width / 2)
            } else {
                x - cx + width / 2
            };
            if (0..width).contains(&tx) {
                if let Some(c) = obj_color(
                    bytes,
                    frame,
                    width as usize,
                    tx,
                    y - cy + height / 2,
                    pal,
                    bank,
                    view,
                    bldy,
                ) {
                    fb.set_pixel(x as u32, y as u32, c);
                }
            }
        }
    }
}

pub(crate) fn draw(fb: &mut FrameBuffer, view: &SlotsVisual) {
    if !view.graphics_loaded {
        fb.clear(Rgba::rgb(0, 0, 0));
        return;
    }
    let pal = palette(view);
    let map = machine_map(view);
    let combos = map_words(a::COMBOS_MAP);
    for y in 0..160 {
        let (_, bldy) = scanline(view, y);
        let c = darken(pal[0], bldy);
        for x in 0..240 {
            fb.set_pixel(x, y as u32, c);
        }
    }
    // Equal-priority lower-screen OBJ precede higher-screen OBJ in OAM;
    // equal-Y sprites retain their original lower sprite-ID precedence.
    let mut icons: Vec<_> = (0..3).flat_map(|r| (0..5).map(move |j| (r, j))).collect();
    icons.sort_by_key(|&(r, j)| {
        (
            44 + j as i32 * 24 + i32::from(view.reel_icons[r][j].y2),
            std::cmp::Reverse(r * 5 + j),
        )
    });
    for (r, j) in icons {
        let icon = view.reel_icons[r][j];
        let bank = [2, 2, 0, 0, 2, 4, 3]
            .get(usize::from(icon.icon))
            .copied()
            .unwrap_or(2);
        draw_sprite(
            fb,
            view,
            a::REELS,
            a::REEL_PAL,
            bank,
            usize::from(icon.icon.min(6)) * 16,
            32,
            32,
            80 + r as i32 * 40,
            44 + j as i32 * 24 + i32::from(icon.y2),
            false,
            true,
        );
    }
    if view.bg_visible[2] {
        for y in 0..160 {
            for x in 0..240 {
                let (q, b) = bg2_pixel(&map, x, y);
                if q != 0 {
                    pixel(fb, x as i32, y as i32, pal[b * 16 + usize::from(q)]);
                }
            }
        }
    }
    for (cx, flip) in [(16, false), (224, true)] {
        draw_sprite(
            fb,
            view,
            a::CLEFAIRY,
            a::CLEFAIRY_PAL,
            0,
            usize::from(view.clefairy_frame.min(5)) * 16,
            32,
            32,
            cx,
            136,
            flip,
            false,
        );
    }
    for i in (0..4).rev() {
        for (cx, d) in [
            (85 + i as i32 * 7, view.digits_credit[i]),
            (133 + i as i32 * 7, view.digits_payout[i]),
        ] {
            draw_sprite(
                fb,
                view,
                a::DIGITS,
                a::DIGIT_PAL,
                0,
                usize::from(d.min(9)) * 2,
                8,
                16,
                cx,
                30,
                false,
                false,
            );
        }
    }
    if view.bg_visible[1] {
        for y in 0..160 {
            for x in 0..240 {
                let h = view.help_x as u16;
                let left = (h >> 8) & 255;
                let right = h & 255;
                let inside = if left <= right {
                    (left..right).contains(&(x as u16))
                } else {
                    x as u16 >= left || (x as u16) < right
                };
                if !view.win0_enabled || inside {
                    let (q, b) = map_pixel(
                        a::COMBOS,
                        &combos,
                        (x + 256 - view.help_x).rem_euclid(256) as usize,
                        y as usize,
                    );
                    if q != 0 {
                        pixel(fb, x, y, pal[b * 16 + usize::from(q)]);
                    }
                }
            }
        }
    }
    if view.bg_visible[0] {
        let mut overlay = fb.clone();
        overlay.data.fill(0);
        windows(&mut overlay, view);
        for i in (0..overlay.data.len()).step_by(4) {
            if overlay.data[i + 3] != 0 {
                let c = u16::from(overlay.data[i] >> 3)
                    | (u16::from(overlay.data[i + 1] >> 3) << 5)
                    | (u16::from(overlay.data[i + 2] >> 3) << 10);
                let p = rgba(black(c, view.fade_bg));
                fb.data[i..i + 4].copy_from_slice(&[p.r, p.g, p.b, p.a]);
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-slot-machine/tests/render_rom.rs"]
mod tests;
