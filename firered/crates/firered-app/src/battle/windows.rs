//! Windows for single battles and field menus.

use super::*;

pub(super) const BATTLE_YES_NO_CURSOR: &[u8; 128] = include_bytes!("../../../../assets/battle_yes_no_cursor.bin");

/// Cmd_yesnobox / Cmd_trygivecaughtmonnick: HandleBattleWindow(23,8,29,13), B_WIN_YESNO.
pub(crate) fn draw_battle_yes_no_choice(target: &mut FrameBuffer, cursor: usize, mix: impl Fn(Rgba) -> Rgba) {
    let mut window = FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(56, 48), Rgba::new(0, 0, 0, 0));
    let fb = &mut window;
    draw_user_window(fb, 8, 8, 40, 32);
    draw_text_shadow_ls(fb, 16, 10, "Yes", MENU_INK, MENU_INK_SHADOW, 1);
    draw_text_shadow_ls(fb, 16, 26, "No", MENU_INK, MENU_INK_SHADOW, 1);
    let palette = &firered_data::text_window_gen::USER_FRAME_PALETTES[user_frame_type() as usize % 10];
    for y in 0..16usize {
        for x in 0..8usize {
            let index = BATTLE_YES_NO_CURSOR[y * 8 + x];
            if index != 0 {
                let colour = palette[index as usize];
                fb.set_pixel((8 + x) as u32, (8 + cursor * 16 + y) as u32, Rgba::rgb(colour[0], colour[1], colour[2]));
            }
        }
    }
    for y in 0..48u32 {
        for x in 0..56u32 {
            if let Some(c) = fb.get_pixel(x, y).filter(|c| c.a != 0) {
                target.set_pixel(184 + x, 64 + y, mix(c));
            }
        }
    }
}


pub(crate) fn draw_yes_no_at(
    fb: &mut FrameBuffer,
    x: i32,
    y: i32,
    labels: &[&str],
    cursor: usize,
) {
    let bg = Rgba::new(0xF8, 0xF8, 0xF8, 255);
    let border = Rgba::new(0x60, 0x60, 0x60, 255);
    let (ww, wh) = (48i32, 32i32);
    for py in y..y + wh {
        for px in x..x + ww {
            let edge = py == y || py == y + wh - 1 || px == x || px == x + ww - 1;
            fb.set_pixel(px as u32, py as u32, if edge { border } else { bg });
        }
    }
    for (i, label) in labels.iter().enumerate() {
        draw_text_shadow_ls(fb, x + 12, y + 2 + i as i32 * 14, label, MENU_INK, MENU_INK, 0);
    }
    let cy = y + 6 + cursor as i32 * 14;
    for row in 0..7i32 {
        let half = (3 - (row - 3).abs()).max(0);
        for dx in 0..half {
            fb.set_pixel((x + 5 + dx) as u32, (cy + row) as u32, Rgba::new(0x20, 0x20, 0x20, 255));
        }
    }
}

/// The battle action menu's window (FIGHT / BAG / POKéMON / RUN): a 2-px dark
/// outline, a 1-px lavender inner line and a white field, at the rect the ROM
/// frame shows it in.
pub(crate) const MENU_RECT: (i32, i32, i32, i32) = (120, 112, 120, 48);

/// Colours measured from the ROM frame's menu window.
/// The menu's text colours (measured off the ROM frame: dark grey ink on a
/// light grey drop shadow — the window's fg/bg/shadow palette slots 13/14/15).
pub(crate) const MENU_INK: Rgba = Rgba::new(74, 74, 74, 255);

/// The field menus' text ink: `gStandardMenuPalette`'s grey (std_menu.pal
/// entry 2, (98,98,98) -> the RGB555 screen colour (99,99,99)).
pub(crate) const ROOT_INK: Rgba = Rgba::new(99, 99, 99, 255);

pub(crate) const MENU_INK_SHADOW: Rgba = Rgba::new(214, 214, 206, 255);

/// The window's bevelled frame, from the outside in: two dark rows, one
/// lavender row, two shadowed-lavender rows and one light row (measured off
/// the ROM's battle frame, which shows the same bands on all four edges).
pub(super) const MENU_FRAME_TOPLEFT: [(i32, Rgba); 4] = [
    (2, Rgba::new(41, 49, 49, 255)),
    (1, Rgba::new(140, 140, 206, 255)),
    (2, Rgba::new(115, 107, 132, 255)),
    (1, Rgba::new(222, 214, 222, 255)),
];

/// The bottom-right edges are beveled the other way: no lavender highlight,
/// a darker blue band instead (ROM frame: x237 / y157).
pub(super) const MENU_FRAME_BOTTOMRIGHT: [(i32, Rgba); 4] = [
    (2, Rgba::new(41, 49, 49, 255)),
    (1, Rgba::new(74, 74, 107, 255)),
    (2, Rgba::new(115, 107, 132, 255)),
    (1, Rgba::new(222, 214, 222, 255)),
];

pub(crate) const MENU_FILL: Rgba = Rgba::new(255, 255, 255, 255);

/// The action menu window's own corner tiles — box (120, 112)..(239, 159),
/// measured pixel-by-pixel off the ROM frame (docs/regression-m390). The
/// rounded corners are what the distance-band pass below can't express; they
/// carry an extra dark ring because the screen's y 112 band and the message
/// box's x 120 border merge with the window's edge. The field menus use the
/// same bands with their own (thinner) corner tiles — see PROGRESS M391.
pub(super) const WINB_K: Rgba = Rgba::new(41, 49, 49, 255);

pub(super) const WINB_X: Rgba = Rgba::new(74, 74, 107, 255);

pub(super) const WINB_A: Rgba = Rgba::new(140, 140, 206, 255);

pub(super) const WINB_L: Rgba = Rgba::new(115, 107, 132, 255);

pub(super) const WINB_G: Rgba = Rgba::new(173, 189, 173, 255);

pub(super) const WINB_S: Rgba = Rgba::new(222, 214, 222, 255);

pub(super) const WINB_TL: [&str; 8] = [
    "KKKKKKKK",
    "KKKKKKKK",
    "KKXAAAAA",
    "KKALLLLL",
    "KKALLLLL",
    "KKALLLGs",
    "KKALLG..",
    "KKALLs..",
];

pub(super) const WINB_TR: [&str; 8] = [
    "KKKKKKKK",
    "KKKKKKKK",
    "AAAAAXKK",
    "LLLLLLKK",
    "LLLLLXKK",
    "sGLLLXKK",
    "..GLLXKK",
    "..sLLXKK",
];

pub(super) const WINB_BL: [&str; 8] = [
    "KKALLs..",
    "KKALLG..",
    "KKALLLGs",
    "KKALLLLL",
    "KKLLLLLL",
    "KKKXXXXX",
    "KKKKKKKK",
    "KKKKKKKK",
];

pub(super) const WINB_BR: [&str; 8] = [
    "..sLLXKK",
    "..GLLXKK",
    "sGLLLXKK",
    "LLLLLXKK",
    "LLLLLXKK",
    "XXXXXKKK",
    "KKKKKKKK",
    "KKKKKKKK",
];

/// Decode one corner-tile character; `?` leaves the pixel alone.
pub(super) fn winb_colour(c: u8) -> Option<Rgba> {
    match c {
        b'K' => Some(WINB_K),
        b'X' => Some(WINB_X),
        b'A' => Some(WINB_A),
        b'L' => Some(WINB_L),
        b'G' => Some(WINB_G),
        b's' => Some(WINB_S),
        b'.' => Some(Rgba::new(255, 255, 255, 255)),
        _ => None,
    }
}

/// The field menus' blue window: the same bevel bands as the battle menu
/// (`K K A L L s` top/left, `s L L X K` right/bottom) with the *field* corner
/// tiles, measured pixel-by-pixel off the ROM's START-menu frame
/// (docs/regression-m391). The battle window's corners differ (they carry an
/// extra dark ring where the screen band and the message box's border merge),
/// which is why the two renderers keep their own tiles.
pub(super) const FIELD_TL: [&str; 8] = [
    "?KKKKKKK",
    "KXAAAAAA",
    "KALLLLLL",
    "KALLLLLL",
    "KALLLGss",
    "KALLG...",
    "KALLs...",
    "KALLs...",
];

pub(super) const FIELD_TR: [&str; 8] = [
    "KKKKKKK?",
    "AAAAAAXK",
    "LLLLLLLK",
    "LLLLLLXK",
    "ssGLLLXK",
    "...GLLXK",
    "...sLLXK",
    "...sLLXK",
];

pub(super) const FIELD_BL: [&str; 8] = [
    "KALLs...",
    "KALLs...",
    "KALLG...",
    "KALLLGss",
    "KALLLLLL",
    "KLLLLLLL",
    "KKXXXXXX",
    "?KKKKKKK",
];

pub(super) const FIELD_BR: [&str; 8] = [
    "...sLLXK",
    "...sLLXK",
    "...GLLXK",
    "ssGLLLXK",
    "LLLLLLXK",
    "LLLLLLXK",
    "XXXXXXKK",
    "KKKKKKK?",
];

/// Draw the field blue window `(x0, y0)..=(x1, y1)`: fill, the shared bevel
/// bands, then the measured corner tiles on top.
/// The FIGHT list's windows: the field window art plus one extra dark column
/// on the left edge — the list's windows abut the screen's left edge and the
/// PP window's border, and the ROM frame reads K,K,A,L,L,S at x 0..5 where the
/// field menus show K,A,L,L,S (docs/regression-m409).
pub(crate) fn draw_battle_list_window(fb: &mut FrameBuffer, x0: i32, y0: i32, x1: i32, y1: i32) {
    draw_field_window(fb, x0 + 1, y0, x1, y1);
    for y in y0..=y1 {
        if (0..SCREEN_W).contains(&x0) && (0..SCREEN_H).contains(&y) {
            fb.set_pixel(x0 as u32, y as u32, WINB_K);
        }
    }
}

pub(crate) fn draw_field_window(fb: &mut FrameBuffer, x0: i32, y0: i32, x1: i32, y1: i32) {
    let fb_w = fb.width as usize;
    let fast = x0 >= 0
        && y0 >= 0
        && x1 < SCREEN_W
        && y1 < SCREEN_H
        && x0 + 8 <= x1 - 8
        && y0 + 8 <= y1 - 8
        && fb_w >= SCREEN_W as usize
        && fb.data.len() >= SCREEN_H as usize * fb_w * 4;
    if fast {
        let ix0 = (x0 + 5) as usize;
        let ix1 = (x1 - 5) as usize;
        for y in (y0 + 5) as usize..=(y1 - 5) as usize {
            let row = y * fb_w;
            fb.data[(row + ix0) * 4..(row + ix1 + 1) * 4].fill(255);
        }
    } else {
        for y in y0 + 5..=y1 - 5 {
            for x in x0 + 5..=x1 - 5 {
                if (0..SCREEN_W).contains(&x) && (0..SCREEN_H).contains(&y) {
                    fb.set_pixel(x as u32, y as u32, MENU_FILL);
                }
            }
        }
    }
    let put = |fb: &mut FrameBuffer, x: i32, y: i32, c: Rgba| {
        if (0..SCREEN_W).contains(&x) && (0..SCREEN_H).contains(&y) {
            let d = (y as usize * fb_w + x as usize) * 4;
            fb.data[d..d + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
        }
    };
    const TOP_LEFT: [Rgba; 5] = [WINB_K, WINB_A, WINB_L, WINB_L, WINB_S];
    const BOTTOM_RIGHT: [Rgba; 5] = [WINB_K, WINB_X, WINB_L, WINB_L, WINB_S];
    for (i, c) in TOP_LEFT.iter().enumerate() {
        let i = i as i32;
        for x in x0 + 8..=x1 - 8 {
            put(fb, x, y0 + i, *c);
        }
        for y in y0 + 8..=y1 - 8 {
            put(fb, x0 + i, y, *c);
        }
    }
    for (i, c) in BOTTOM_RIGHT.iter().enumerate() {
        let i = i as i32;
        for x in x0 + 8..=x1 - 8 {
            put(fb, x, y1 - i, *c);
        }
        for y in y0 + 8..=y1 - 8 {
            put(fb, x1 - i, y, *c);
        }
    }
    for (cx, cy, tile) in [
        (x0, y0, &FIELD_TL),
        (x1 - 7, y0, &FIELD_TR),
        (x0, y1 - 7, &FIELD_BL),
        (x1 - 7, y1 - 7, &FIELD_BR),
    ] {
        for (dy, row) in tile.iter().enumerate() {
            for (dx, ch) in row.bytes().enumerate() {
                if let Some(colour) = winb_colour(ch) {
                    put(fb, cx + dx as i32, cy + dy as i32, colour);
                }
            }
        }
    }
}

pub(crate) fn draw_battle_actions(fb:&mut FrameBuffer,cursor:usize,labels:&[&str;4],safari:bool){
    let style=crate::studio_ui::battle_actions();
    let (x,y)=style.map(|s|(s.action_origin.x,s.action_origin.y)).unwrap_or((120,112));
    draw_battle_menu_window_at(fb,x,y,style);
    let tint=|c|style.map(|s|s.colour(c)).unwrap_or(c);
    let keys=if safari{["ball","bait","rock","run"]}else{["fight","bag","party","run"]};
    for (i,label) in labels.iter().enumerate(){
        let label=style.and_then(|s|s.labels.get(keys[i])).map(String::as_str).unwrap_or(label);
        draw_text_shadow_ls(fb,x+16+(i%2) as i32*56,y+10+(i/2) as i32*16,label,tint(MENU_INK),tint(MENU_INK_SHADOW),0);
    }
    draw_menu_cursor_coloured(fb,x+9+(cursor%2) as i32*56,y+12+(cursor/2) as i32*16,tint(WINB_K),tint(Rgba::rgb(214,206,214)));
}

pub(crate) fn draw_battle_menu_window(fb: &mut FrameBuffer) {
    draw_battle_menu_window_at(fb,MENU_RECT.0,MENU_RECT.1,None);
}

pub(super) fn draw_battle_menu_window_at(fb:&mut FrameBuffer,x0:i32,y0:i32,style:Option<&crate::studio_ui::ActionStyle>){
    let (_,_,w,h)=MENU_RECT;
    let tint=|c|style.map(|s|s.colour(c)).unwrap_or(c);
    let fb_w = fb.width as usize;
    if style.is_none()
        && x0 >= 0
        && y0 >= 0
        && x0 + w <= SCREEN_W
        && y0 + h <= SCREEN_H
        && fb_w >= SCREEN_W as usize
        && fb.data.len() >= SCREEN_H as usize * fb_w * 4
    {
        const TL_BANDS: [Rgba; 6] = [
            WINB_K, WINB_K, WINB_A, WINB_L, WINB_L, WINB_S,
        ];
        const BR_BANDS: [Rgba; 6] = [
            WINB_K, WINB_K, WINB_X, WINB_L, WINB_L, WINB_S,
        ];
        for dy in 0..h as usize {
            let y = y0 as usize + dy;
            let row = y * fb_w + x0 as usize;
            let d_top = dy;
            let d_bot = (h as usize - 1) - dy;
            let d_y = d_top.min(d_bot);
            if d_y >= 6 {
                fb.data[(row + 6) * 4..(row + w as usize - 6) * 4].fill(255);
                for d in 0..6usize {
                    let lc = TL_BANDS[d];
                    let rc = BR_BANDS[d];
                    let ld = (row + d) * 4;
                    let rd = (row + w as usize - 1 - d) * 4;
                    fb.data[ld..ld + 4].copy_from_slice(&[lc.r, lc.g, lc.b, 255]);
                    fb.data[rd..rd + 4].copy_from_slice(&[rc.r, rc.g, rc.b, 255]);
                }
            } else {
                for dx in 0..w as usize {
                    let d_left = dx;
                    let d_right = (w as usize - 1) - dx;
                    let c = if d_left.min(d_top) <= d_right.min(d_bot) {
                        TL_BANDS[d_left.min(d_top)]
                    } else {
                        BR_BANDS[d_right.min(d_bot)]
                    };
                    let off = (row + dx) * 4;
                    fb.data[off..off + 4].copy_from_slice(&[c.r, c.g, c.b, 255]);
                }
            }
        }
    } else {
        let frame: i32 = MENU_FRAME_TOPLEFT.iter().map(|(n, _)| *n).sum();
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                if !(0..SCREEN_W).contains(&x) || !(0..SCREEN_H).contains(&y) {
                    continue;
                }
                let d_left = x - x0;
                let d_top = y - y0;
                let d_right = w - 1 - (x - x0);
                let d_bottom = h - 1 - (y - y0);
                let (d, bands) = if d_left.min(d_top) <= d_right.min(d_bottom) {
                    (d_left.min(d_top), &MENU_FRAME_TOPLEFT)
                } else {
                    (d_right.min(d_bottom), &MENU_FRAME_BOTTOMRIGHT)
                };
                let c = if d >= frame {
                    MENU_FILL
                } else {
                    let mut acc = 0;
                    let mut colour = MENU_FILL;
                    for (n, band) in bands {
                        acc += n;
                        if d < acc {
                            colour = *band;
                            break;
                        }
                    }
                    colour
                };
                fb.set_pixel(x as u32, y as u32, tint(c));
            }
        }
    }
    let (x1, y1) = (x0 + w - 1, y0 + h - 1);
    for (cx, cy, tile) in [
        (x0, y0, &WINB_TL),
        (x1 - 7, y0, &WINB_TR),
        (x0, y1 - 7, &WINB_BL),
        (x1 - 7, y1 - 7, &WINB_BR),
    ] {
        for (dy, row) in tile.iter().enumerate() {
            for (dx, ch) in row.bytes().enumerate() {
                let (px, py) = (cx + dx as i32, cy + dy as i32);
                if !(0..SCREEN_W).contains(&px) || !(0..SCREEN_H).contains(&py) {
                    continue;
                }
                if let Some(colour) = winb_colour(ch) {
                    let c = tint(colour);
                    let d = (py as usize * fb_w + px as usize) * 4;
                    fb.data[d..d + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
                }
            }
        }
    }
}

/// The ROM's move-select windows (positions and text layout measured off the
/// ROM frame, docs/regression-m400/m403): the move list on the left and the
/// PP/TYPE window on the right, both over the message box.
///
/// The list lays the moves out as a 2x2 grid — names at (17, 121) and
/// (89, 121) in FONT_SMALL, each with a four-pixel PP bar on the row below
/// (ROM frame: x 16..19, y 144). `moves` are the battler's (name, remaining
/// PP) pairs; `move_info` holds each move's max PP and type name (`Mon`
/// carries only the current PP), and `cursor` picks the row's ▶.
pub(crate) fn draw_move_list(
    fb: &mut FrameBuffer,
    moves: &[(String, u8)],
    move_info: &[(u8, String)],
    cursor: usize,
) {
    // Both windows end at y 158 (the ROM frame's bottom stack is
    // S/L L/X/K at 154/155-156/157/158); y 159 keeps the message
    // box's dark row showing below them. Their left edges carry the
    // battle style's extra dark column (draw_battle_list_window).
    draw_battle_list_window(fb, 0, 113, 158, 158);
    // The PP window keeps the field style's single dark column (the
    // ROM frame reads K,X,A,L,L,S at x 161..166) — only the list's
    // window, which abuts the screen's left edge, carries the extra
    // column.
    draw_field_window(fb, 161, 113, 238, 158);
    // The two window borders meet: the ROM frame shows a four-pixel
    // dark column at x 158..161 between them.
    for y in 113..=159 {
        for x in [158, 159, 160, 161, 239] {
            fb.set_pixel(x as u32, y as u32, Rgba::new(41, 49, 49, 255));
        }
    }
    for (i, (name, pp)) in moves.iter().take(4).enumerate() {
        let col = (i % 2) as i32;
        let row = (i / 2) as i32;
        // The ROM's second column starts 72 px right of the first
        // (names at x 16 and 88).
        let x = 17 + col * 72;
        let y = 122 + row * 16;
        // The move names use FONT_SMALL (sBattleWindowTemplates
        // [B_WIN_MOVE_NAME_1..4].fontId) — the ROM's "SCRATCH" spans
        // x 16..49, 5 px per glyph, ink rows 125..132.  The printed name is
        // `gMoveNames`' own ("POISON STING"), not the identifier the engine
        // carries.
        draw_text_small(fb, x - 1, y - 1, move_label(name), MENU_INK, MENU_INK_SHADOW);
        // A four-pixel PP bar under the name (full at full PP), one
        // ink row plus its shadow row (ROM frame: x 16..19, y 144) — with the
        // bar's own drop shadow running one pixel past its right end, so the
        // ink row's cap and the shadow row both reach `frac + 1`
        // (measured, docs/regression-m464).
        let max = move_info
            .get(i)
            .map(|(m, _)| *m as u32)
            .unwrap_or(0)
            .max(1);
        let frac = (*pp as u32 * 4).div_ceil(max).clamp(1, 4);
        for dx in 0..frac as i32 {
            fb.set_pixel((x - 1 + dx) as u32, (y + 22) as u32, MENU_INK);
            fb.set_pixel((x - 1 + dx) as u32, (y + 23) as u32, MENU_INK_SHADOW);
        }
        fb.set_pixel((x - 1 + frac as i32) as u32, (y + 22) as u32, MENU_INK_SHADOW);
        fb.set_pixel((x - 1 + frac as i32) as u32, (y + 23) as u32, MENU_INK_SHADOW);
        if i == cursor {
            // The list's ▶ is the battle-menu triangle (runs
            // 2,3,4,5,5,5,4,3,2 in the frame's dark colour), not the
            // field menus' — ROM frame: x 9..14, rows 124..133.
            draw_menu_cursor(fb, 9 + col * 72, 124 + row * 16);
        }
    }

    let (pp, max_pp, type_name) = match moves.get(cursor) {
        Some((_, pp)) => {
            let (max, ty) = move_info
                .get(cursor)
                .cloned()
                .unwrap_or((*pp, "TYPE_NORMAL".into()));
            (*pp, max, ty)
        }
        None => (0, 0, "TYPE_NORMAL".into()),
    };
    // The PP window's three pieces come from three of the battle's
    // own text windows (battle_message.c sBattleWindowTemplates):
    // B_WIN_PP prints "PP" in FONT_SMALL, B_WIN_PP_REMAINING the
    // digits in FONT_NORMAL_COPY_1, and B_WIN_MOVE_TYPE
    // "TYPE/{type}" in FONT_SMALL.
    // The PP window's text uses its own palette slots
    // (B_WIN_PP / B_WIN_PP_REMAINING: fgColor 12, shadowColor 11 —
    // the ROM frame's (33,33,33) on (222,222,222), one notch darker
    // than the names' 13/15).
    const PP_INK: Rgba = Rgba::new(33, 33, 33, 255);
    const PP_SHADOW: Rgba = Rgba::new(222, 222, 222, 255);
    draw_text_small(fb, 168, 122, "PP", PP_INK, PP_SHADOW);
    draw_text_shadow_ls(
        fb,
        202,
        122,
        &format!("{:>2}/{:<2}", pp, max_pp),
        PP_INK,
        PP_SHADOW,
        0,
    );
    // B_WIN_MOVE_TYPE is FONT_SMALL (the ROM's "TYPE/NORMAL" spans
    // x 168..226, ink rows 141..149).
    // The line is "TYPE/" in FONT_SMALL (x 168..190, the ROM's
    // advances: T4 Y4 P5 E5 /5) followed by the type name in the
    // normal font (6 px per glyph — the ROM's "NORMAL" spans 191..226).
    draw_text_small(fb, 168, 138, "TYPE/", MENU_INK, MENU_INK_SHADOW);
    draw_text_shadow_ls(
        fb,
        168 + 23,
        138,
        type_name.trim_start_matches("TYPE_"),
        MENU_INK,
        MENU_INK_SHADOW,
        0,
    );
}

/// The action menu's ▶ cursor: the ROM frame's shape is a 5x9 arrow whose row
/// runs are 2,3,4,5,5,5,4,3,2 pixels.
pub(crate) fn draw_menu_cursor(fb: &mut FrameBuffer, x: i32, y: i32) {
    // The battle menu's ▶: the window frame's dark colour, not the text ink
    // (ROM frame: (41,49,49) at x 129..133, rows 124..132), with its own drop
    // shadow — the same triangle shifted (+1, +1) in (214,206,214), one pixel
    // darker-purple than the labels' (214,214,206).
    draw_menu_cursor_coloured(
        fb,
        x,
        y,
        Rgba::new(41, 49, 49, 255),
        Rgba::new(214, 206, 214, 255),
    );
}

/// The ▶ glyph with explicit colours: the field menus draw the same arrow in
/// the menu palette's grey (99,99,99) with the usual (214,214,206) shadow.
pub(crate) fn draw_menu_cursor_coloured(
    fb: &mut FrameBuffer,
    x: i32,
    y: i32,
    arrow: Rgba,
    shadow: Rgba,
) {
    const RUNS: [i32; 9] = [2, 3, 4, 5, 5, 5, 4, 3, 2];
    draw_cursor_runs(fb, x, y, arrow, shadow, &RUNS);
}

/// The field menus' ▶: a smaller symmetric triangle than the battle menu's,
/// with the shadow running along its hypotenuse rather than a plain (+1, +1)
/// copy — measured pixel-by-pixel off the ROM's START-menu frame
/// (docs/regression-m394). `#` ink, `s` shadow, `.` background.
/// A standard message window's frame (`DrawStdFrameWithCustomTileAndPalette`
/// over the std tiles, `src/text_window/std.png`): two dark rings, one light
/// ring, then the white field — the port's measured colours. `(x0, y0)` ..
/// `(x1, y1)` are the frame's own outer bounds, whose four corner pixels are
/// cut (`docs/regression-m461`). The caller draws the window's text itself.
pub(crate) fn draw_std_window(fb: &mut FrameBuffer, x0: i32, y0: i32, x1: i32, y1: i32) {
    const DARK: [u8; 3] = [99, 115, 123];
    const LIGHT: [u8; 3] = [206, 214, 214];
    const FILL: [u8; 3] = [255, 255, 255];
    for y in y0..=y1 {
        for x in x0..=x1 {
            if (x == x0 || x == x1) && (y == y0 || y == y1) {
                continue; // the frame's four rounded corners
            }
            let d = (x - x0).min(x1 - x).min(y - y0).min(y1 - y);
            let c = if d <= 1 {
                DARK
            } else if d == 2 {
                LIGHT
            } else {
                FILL
            };
            if (0..SCREEN_W).contains(&x) && (0..SCREEN_H).contains(&y) {
                fb.set_pixel(x as u32, y as u32, Rgba::new(c[0], c[1], c[2], 255));
            }
        }
    }
}

/// One 8x8 tile of a user frame — see [`draw_user_window`] for the layout;
/// index 0 (the key colour) is never drawn.
pub(super) fn blit_user_frame_tile(
    fb: &mut FrameBuffer,
    sheet: &[u8],
    pal: &[[u8; 3]; 16],
    tile: usize,
    x: i32,
    y: i32,
) {
    // The sheet is one 24-px-wide 4bpp image (12 bytes a row), so a tile's
    // rows are 12 bytes apart — not the 4 a tightly packed 8x8 would use.
    let (tx, ty) = (tile % 3, tile / 3);
    for dy in 0..8usize {
        for dx in 0..8usize {
            let b = sheet[(ty * 8 + dy) * 12 + tx * 4 + dx / 2];
            let v = if dx % 2 == 0 { b >> 4 } else { b & 0xF };
            if v == 0 {
                continue;
            }
            let c = pal[v as usize];
            let (px, py) = (x + dx as i32, y + dy as i32);
            if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                fb.set_pixel(px as u32, py as u32, Rgba::rgb(c[0], c[1], c[2]));
            }
        }
    }
}

/// A "user window" — the frame the player picks in the OPTION screen — drawn
/// as `DrawTextBorderOuter` (src/text_window.c:107) lays it out: the chosen
/// design's 3x3 tile set (0-2 across the top, 3/5 the sides, 6-8 the bottom,
/// the middle 4 never used) placed one tile around the window's own field,
/// with the field itself filled white (`FillWindowPixelBuffer`'s
/// PIXEL_FILL(1)). `(cx, cy, cw, ch)` is that field's rect.
pub(crate) fn draw_user_window(fb: &mut FrameBuffer, cx: i32, cy: i32, cw: i32, ch: i32) {
    let frame = USER_FRAME_TYPE.with(|v| v.get()) as usize % 10;
    let sheet = &firered_data::text_window_gen::USER_FRAME_TILES[frame * 288..][..288];
    let pal = &firered_data::text_window_gen::USER_FRAME_PALETTES[frame];
    let (fx, fy) = (cx - 8, cy - 8);
    // The two edge rows and columns tile their own tile across the span; the
    // corners sit at its ends.
    let mut x = cx;
    while x < cx + cw {
        blit_user_frame_tile(fb, sheet, pal, 1, x, fy);
        blit_user_frame_tile(fb, sheet, pal, 7, x, cy + ch);
        x += 8;
    }
    let mut y = cy;
    while y < cy + ch {
        blit_user_frame_tile(fb, sheet, pal, 3, fx, y);
        blit_user_frame_tile(fb, sheet, pal, 5, cx + cw, y);
        y += 8;
    }
    for (tile, x, y) in [
        (0usize, fx, fy),
        (2, cx + cw, fy),
        (6, fx, cy + ch),
        (8, cx + cw, cy + ch),
    ] {
        blit_user_frame_tile(fb, sheet, pal, tile, x, y);
    }
    // The window's own field, white like every text window's
    // (`FillWindowPixelBuffer` PIXEL_FILL(1) — the same 255 the frame art's
    // inner rows carry).
    for py in cy..cy + ch {
        for px in cx..cx + cw {
            if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                fb.set_pixel(px as u32, py as u32, Rgba::rgb(255, 255, 255));
            }
        }
    }
}

/// Set the save block's frame type (0 = TYPE 1 … 9 = TYPE 10).
pub(crate) fn set_user_frame_type(f: u8) {
    USER_FRAME_TYPE.with(|v| v.set(f % 10));
}

/// The frame type as the OPTION screen's own row shows it.
pub(crate) fn user_frame_type() -> u8 {
    USER_FRAME_TYPE.with(|v| v.get())
}

pub(crate) fn draw_field_menu_cursor(
    fb: &mut FrameBuffer,
    x: i32,
    y: i32,
    arrow: Rgba,
    shadow: Rgba,
) {
    const GLYPH: [&str; 10] = [
        "#s....",
        "##s...",
        "###s..",
        "####s.",
        "#####s",
        "####ss",
        "###ss.",
        "##ss..",
        "#ss...",
        "ss....",
    ];
    for (dy, row) in GLYPH.iter().enumerate() {
        for (dx, ch) in row.bytes().enumerate() {
            let c = match ch {
                b'#' => arrow,
                b's' => shadow,
                _ => continue,
            };
            let (px, py) = (x + dx as i32, y + dy as i32);
            if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                fb.set_pixel(px as u32, py as u32, c);
            }
        }
    }
}
