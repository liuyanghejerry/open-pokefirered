//! The move-relearner / learn-move screen (src/learn_move.c): the tiered
//! plate background, the relearnable-move list on the right, the selected
//! move's info chips and description on the left, and the script's message
//! box at the bottom.
//!
//! Geometry comes from the decomp's own tables: `sWindowTemplates` places
//! the list at (19,1) 10x12 tiles — (152, 8) 80x96 — with `ListMenu`'s
//! 14-px rows, the description window at (2,6) 15x8 — (16, 48), its text at
//! the window's (1,0) — and the message window at (2,15) 26x4 — (16, 120)
//! with the text at (0,2). The info chips are `sMenuInfoIcons`'s slices of
//! menu_info.png, blitted at the same coordinates `LoadMoveInfoUI` and
//! `PrintMoveInfo` use.

use crate::battle;
use dotzuki_engine::render::{FrameBuffer, Rgba};

const TILE: i32 = 8;

/// One chip of the sheet: `sMenuInfoIcons` gives the tile offset and the
/// pixel size.
fn blit_chip(fb: &mut FrameBuffer, tiles: &[u8], pal: &[u8], offset: usize, w: i32, h: i32, x: i32, y: i32) {
    for py in 0..h {
        for px in 0..w {
            // The sheet is 128 px wide (16 tiles a row) and the asset is one
            // byte per pixel (64 a tile), like every other extracted sheet.
            const SHEET_TILES_PER_ROW: i32 = 16;
            let tile = (offset as i32
                + (py / TILE) * SHEET_TILES_PER_ROW
                + px / TILE) as usize;
            let at = tile * 64 + ((py % TILE) * TILE + (px % TILE)) as usize;
            let Some(&nibble) = tiles.get(at) else { continue };
            let nibble = nibble as usize;
            if nibble == 0 {
                continue;
            }
            let o = nibble * 4;
            if o + 3 >= pal.len() {
                continue;
            }
            let (dx, dy) = (x + px, y + py);
            if (0..240).contains(&dx) && (0..160).contains(&dy) {
                fb.set_pixel(
                    dx as u32,
                    dy as u32,
                    Rgba::new(pal[o], pal[o + 1], pal[o + 2], 255),
                );
            }
        }
    }
}

/// What the screen prints: the list rows, the cursor and the selected move's
/// own figures.
pub struct LearnMoveScreen<'a> {
    /// The selectable rows (the relearnable moves plus CANCEL).
    pub rows: &'a [String],
    pub cursor: usize,
    /// The selected move's name (None on the CANCEL row).
    pub move_name: Option<&'a str>,
    /// Its type id (255 = none), power, accuracy and PP.
    pub type_id: u8,
    pub power: u16,
    pub accuracy: u16,
    pub pp: u16,
    /// Its description (`gMoveDescriptionPointers`), with the game's `\n`s.
    pub description: &'a str,
    /// The script's message line.
    pub message: &'a str,
}

pub fn draw(fb: &mut FrameBuffer, screen: &LearnMoveScreen) {
    let bg = firered_data::learn_move::tiles();
    let pal = firered_data::learn_move::palette();
    let map = firered_data::learn_move::map();
    for row in 0..20 {
        for col in 0..30 {
            let e = ((row * 32 + col) * 2) as usize;
            let entry = u16::from_le_bytes([map[e], map[e + 1]]);
            let idx = (entry & 0x3FF) as usize;
            let (hflip, vflip) = (entry & 0x400 != 0, entry & 0x800 != 0);
            for y in 0..TILE {
                for x in 0..TILE {
                    let gx = if hflip { TILE - 1 - x } else { x };
                    let gy = if vflip { TILE - 1 - y } else { y };
                    let nibble = bg[idx * 64 + (gy * TILE + gx) as usize] as usize;
                    let o = nibble * 4;
                    let (px, py) = (col * TILE + x, row * TILE + y);
                    fb.set_pixel(
                        px as u32,
                        py as u32,
                        Rgba::new(pal[o], pal[o + 1], pal[o + 2], 255),
                    );
                }
            }
        }
    }
    // The info chips (`sMenuInfoIcons`): the type chip and the four labels
    // with the values beside them (`LoadMoveInfoUI` / `PrintMoveInfo`).
    let chips = firered_data::learn_move::menu_info::tiles();
    // `MoveRelearnerLoadBgGfx` loads `ListMenuLoadStdPalAt(BG_PLT_ID(13), 1)`
    // — palId 1 is `gMenuInfoElements2_Pal`, the one every chip in this
    // screen's windows 0-2 draws with (white on the chips' dark plates).
    let chip_pal = firered_data::learn_move::menu_info::pal2();
    // The move's own type chip (`BlitMenuInfoIcon(0, type + 1, 1, 4)`).
    if screen.move_name.is_some() && screen.type_id < 32 {
        let art = firered_data::summary::type_icon(screen.type_id as usize);
        for y in 0..firered_data::summary::TYPE_ICON_H as usize {
            for x in 0..firered_data::summary::TYPE_ICON_W as usize {
                let k = (y * firered_data::summary::TYPE_ICON_W as usize + x) * 4;
                if art[k + 3] == 0 {
                    continue;
                }
                fb.set_pixel(
                    (1 + x) as u32,
                    (4 + y) as u32,
                    Rgba::new(art[k], art[k + 1], art[k + 2], 255),
                );
            }
        }
    }
    blit_chip(fb, chips, chip_pal, 0xE0, 40, 12, 1, 19); // PP
    blit_chip(fb, chips, chip_pal, 0xE8, 40, 12, 1, 34); // EFFECT
    blit_chip(fb, chips, chip_pal, 0xC0, 40, 12, 80, 4); // POWER
    blit_chip(fb, chips, chip_pal, 0xC8, 40, 12, 80, 19); // ACCURACY
    let ink = Rgba::new(0x58, 0x58, 0x58, 255);
    let shadow = Rgba::new(0xD6, 0xD6, 0xCE, 255);
    let value = |fb: &mut FrameBuffer, x: i32, y: i32, text: &str| {
        battle::draw_text_shadow_ls(fb, x, y, text, ink, shadow, 0);
    };
    if screen.move_name.is_some() {
        if screen.power < 2 {
            value(fb, 121, 4, "---");
        } else {
            value(fb, 121, 4, &format!("{:>3}", screen.power));
        }
        if screen.accuracy == 0 {
            value(fb, 121, 18, "---");
        } else {
            value(fb, 121, 18, &format!("{:>3}", screen.accuracy));
        }
        value(fb, 42, 18, &format!("{}", screen.pp));
        // The description (window 5 at (16, 48), its text at (1, 0)).
        for (i, line) in screen.description.split('\n').take(4).enumerate() {
            value(fb, 17, 48 + i as i32 * 14, line);
        }
    }
    // The list (window 6 at (152, 8)): 14-px rows, the ▶ at the window's x 0
    // and the labels at its x 8 (`sMoveRelearnerListMenuTemplate`).
    const VISIBLE: usize = 6;
    let start = screen.cursor.saturating_sub(VISIBLE - 1);
    for (i, row) in screen.rows.iter().enumerate().skip(start).take(VISIBLE) {
        let y = 8 + (i - start) as i32 * 14;
        if i == screen.cursor {
            battle::draw_cursor(fb, 152, y + 2);
        }
        battle::draw_text(fb, 160, y, row, ink);
    }
    // The script's message box (window 7 at (16, 120), its text at (0, 2)).
    battle::draw_panel(fb, 16, 120, 208, 32, Rgba::new(0xF8, 0xF8, 0xF8, 255), Rgba::new(0x40, 0x40, 0x40, 255));
    for (i, line) in screen.message.split('\n').take(2).enumerate() {
        battle::draw_text(fb, 16, 122 + i as i32 * 14, line, ink);
    }
}
