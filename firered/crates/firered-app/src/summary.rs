//! The summary screen (src/pokemon_summary_screen.c). The page's own BG
//! tilemap carries its panels and their printed labels; this module draws
//! that screen and, on top of it, the values the ROM prints at runtime.

use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::summary as sm;

const SCREEN_W: i32 = 240;
const SCREEN_H: i32 = 160;
const TILE: i32 = 8;

fn put(fb: &mut FrameBuffer, x: i32, y: i32, c: [u8; 3]) {
    if (0..SCREEN_W).contains(&x) && (0..SCREEN_H).contains(&y) {
        fb.set_pixel(x as u32, y as u32, Rgba::new(c[0], c[1], c[2], 255));
    }
}

/// The INFO page's tilemap screen: every cell of the 30x20 window, its
/// 4bpp tile from the sheet and the palette bank the map's entry names.
pub fn draw_background(fb: &mut FrameBuffer) {
    let map = sm::page_info_map();
    let tiles = sm::bg_tiles();
    let pal = sm::bg_pal();
    for ty in 0..sm::SCREEN_TILES_H {
        for tx in 0..sm::SCREEN_TILES_W {
            let (index, hflip, vflip, bank) = sm::entry(map, tx, ty);
            for y in 0..TILE {
                for x in 0..TILE {
                    let (sx, sy) = (
                        if hflip { TILE - 1 - x } else { x },
                        if vflip { TILE - 1 - y } else { y },
                    );
                    let off = index * 64 + (sy * TILE + sx) as usize;
                    let Some(&nib) = tiles.get(off) else { continue };
                    let c = (bank * 16 + nib as usize) * 4;
                    if c + 3 >= pal.len() {
                        continue;
                    }
                    let (r, g, b) = (pal[c], pal[c + 1], pal[c + 2]);
                    put(fb, tx as i32 * TILE + x, ty as i32 * TILE + y, [r, g, b]);
                }
            }
        }
    }
}

/// The mon's picture pane (`POKESUM_WIN_*`): the ROM frames it with the
/// header palette — two dark rows, two lilac ones and a white field, the
/// outer box measured off the ROM's own frame at (0, 16)..(120, 99)
/// (docs/regression-m453).
fn draw_left_pane(fb: &mut FrameBuffer) {
    const DARK: [u8; 3] = [99, 107, 123];
    const LILAC: [u8; 3] = [206, 173, 239];
    const FILL: [u8; 3] = [255, 255, 255];
    const SCANLINE: [u8; 3] = [239, 239, 239];
    let (x0, y0, x1, y1) = (0, 16, 120, 99);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let d = (x - x0).min(x1 - x).min(y - y0).min(y1 - y);
            let c = if d <= 1 {
                DARK
            } else if d == 2 {
                LILAC
            } else if d == 3 && (32..=95).contains(&y) {
                // The inner bevel runs along the mon's pane only: the
                // level/nickname window and the bottom frame stay lilac
                // (measured off the ROM's frame, docs/regression-m453).
                [181, 140, 214]
            } else if y <= 31 || y >= 96 {
                LILAC
            } else if y == 32 || y == 95 {
                // The pane's own field is fenced by the header palette's
                // bevel row top and bottom (measured off the ROM's frame).
                [181, 140, 214]
            } else if y >= 96 {
                // …and closes with two lilac rows and two dark ones.
                if y <= 97 { LILAC } else { DARK }
            } else if y % 4 == 0 {
                FILL
            } else {
                SCANLINE
            };
            put(fb, x, y, c);
        }
    }
}

/// The mon's front picture (`PokeSum_CreateMonPicSprite`: the 64x64 art
/// centred on the sprite's own (60, 65), drawn h-flipped unless the species
/// is one of the few that face the other way, `IsMonSpriteNotFlipped`).
fn draw_mon_pic(fb: &mut FrameBuffer, species: &str, personality: u32) {
    let icons = firered_data::IconDb::shared();
    let Some(art) = icons.front_for(species, personality) else { return };
    let (cx, cy) = (60, 65);
    for y in 0..64i32 {
        for x in 0..64i32 {
            let sx = 63 - x; // hFlip
            let i = ((y * 64 + sx) as usize) * 4;
            let px = &art[i..i + 4];
            if px[3] == 0 {
                continue;
            }
            put(fb, cx - 32 + x, cy - 32 + y, [px[0], px[1], px[2]]);
        }
    }
}

/// The page's own texts (`POKESUM_WIN_*`, src/pokemon_summary_screen.c:715):
/// the header plate and the level/nickname line.
pub struct PageText<'a> {
    pub name: &'a str,
    pub level: u8,
    /// Some(true) = female, Some(false) = male, None = genderless.
    pub female: Option<bool>,
    /// The six right-pane values (`PrintMonInfo`'s rows): the dex number as
    /// the ROM prints it, the name, the types, the OT id and the held item
    /// (or "NONE"). `ot_name` is empty when the engine has none for the mon.
    pub dex_no: String,
    pub types: String,
    /// The mon's type ids (TYPE_* order) for the right pane's chips.
    pub type_ids: Vec<u8>,
    pub ot_name: String,
    /// The TRAINER MEMO's first line (`PrintTrainerMemo`): "<NATURE> nature."
    pub nature: String,
    /// Its second line ("Met in <place> at Lv <n>."): empty met data leaves
    /// the line blank, as a mon the engine handed out itself has none.
    pub met_place: String,
    pub met_level: u8,
    pub ot_id: u32,
    pub item: String,
}

/// One of the right pane's value rows (`POKESUM_WIN_INFO_3`'s field, whose
/// window sits at screen (120, 16)): the ROM prints them at the window's own
/// x 47 — screen 167 — and at y 5, 19, 49, 64 and 79 (`PrintInfoPage`), i.e.
/// screen rows 21, 35, 65, 80 and 95.
fn draw_value(fb: &mut FrameBuffer, row: usize, text: &str) {
    let y = match row {
        0 => 21,
        1 => 35,
        n => 35 + (n - 1) as i32 * 15,
    };
    crate::battle::draw_text_filled(
        fb,
        167,
        y,
        text,
        INK,
        SHADOW,
        0,
        None, // the cell fill is not our art's shade 3 (see the notes)
    );
}

/// The mon's type chips (`PokeSum_PrintMonTypeIcons`: `BlitMenuInfoIcon` at
/// the right pane's (47, 35) and, for a second type, (83, 35) — the screen's
/// (167, 51) and (203, 51), measured off the ROM's frame).
fn draw_type_chips(fb: &mut FrameBuffer, ids: &[u8]) {
    for (i, id) in ids.iter().take(2).enumerate() {
        if i == 1 && ids[0] == *id {
            continue; // a mon with two of the same type shows one chip
        }
        let art = firered_data::summary::type_icon(*id as usize);
        let ox = 167 + i as i32 * 36;
        for y in 0..firered_data::summary::TYPE_ICON_H as i32 {
            for x in 0..firered_data::summary::TYPE_ICON_W as i32 {
                let k = ((y as usize * firered_data::summary::TYPE_ICON_W) + x as usize) * 4;
                if art[k + 3] == 0 {
                    continue;
                }
                put(fb, ox + x, 51 + y, [art[k], art[k + 1], art[k + 2]]);
            }
        }
    }
}

/// The mon's ball mark at the pane's bottom-right (100, 82)..(111, 93): the
/// same 16x16 battle ball art, centred on (106, 88).
fn draw_ball_mark(fb: &mut FrameBuffer) {
    let art = firered_data::battle_balls::frame("poke", 0);
    for y in 0..16i32 {
        for x in 0..16i32 {
            let i = ((y * 16 + x) as usize) * 4;
            if art[i + 3] == 0 {
                continue;
            }
            put(fb, 106 - 8 + x, 88 - 8 + y, [art[i], art[i + 1], art[i + 2]]);
        }
    }
}

/// The "POKéMON INFO" plate (`POKESUM_WIN_PAGE_NAME`: (0, 0), 13x2 tiles, the
/// header palette): a khaki field with its darker bottom row, the label at
/// (4, 1) and the page's name.
fn draw_page_name(fb: &mut FrameBuffer) {
    // The ROM frames this window in the header palette — a khaki border
    // (its last row darker) around a white field — and prints the label into
    // the field at (4, 1) (docs/regression-m453).
    const KHAKI: [u8; 3] = [231, 222, 156];
    const EDGE: [u8; 3] = [198, 189, 115];
    // The plate runs ten pixels past its 13-tile window (the ROM's frame
    // reads khaki out to x=113, measured, docs/regression-m453).
    for y in 0..16 {
        for x in 0..114 {
            let _ = y.min(15 - y);
            let c = if y == 15 { EDGE } else { KHAKI };
            put(fb, x, y, c);
        }
    }
    crate::battle::draw_text_filled(
        fb,
        4,
        1,
        "POKéMON INFO",
        // The ROM's own arrangement for this plate: the letters' bodies are
        // the dark grey and their drop shadow the white (its frame reads
        // (99,99,99) 227 px against white 200, docs/regression-m453).
        Rgba::new(255, 255, 255, 255),
        Rgba::new(99, 99, 99, 255),
        0,
        None, // the cell fill is not our art's shade 3 (see the notes)
    );
}

/// The page controls strip (`POKESUM_WIN_CONTROLS`: (152, 0), 11x2 tiles):
/// a blue field carrying the page-flip hint and the way out, printed in white
/// with the menu's grey shadow (measured off the ROM's frame,
/// docs/regression-m453).
fn draw_controls(fb: &mut FrameBuffer) {
    const BLUE: [u8; 3] = [0, 123, 198];
    // The ROM's own frame carries the blue two pixels left of the window's
    // content (measured), so the strip starts at 150.
    for y in 0..16 {
        for x in 150..240 {
            put(fb, x, y, BLUE);
        }
    }
    let white = Rgba::new(255, 255, 255, 255);
    // The INFO page prints `gText_PokeSum_Controls_PageCancel`
    // ("{DPAD_RIGHT}PAGE {A_BUTTON}CANCEL", PokeSum_PrintPageHeaderText's
    // PSS_PAGE_INFO arm), right-aligned to window x 0x54 with FONT_SMALL
    // advances (`PokeSum_PrintControlsString`): the 71-pixel string starts at
    // screen 152 + 84 - 71 = 165, and each token advances by its icon's own
    // 8 pixels. The keypad icons are 8x12 button glyphs whose ink lands on
    // rows 4..11 of the cell (src/text.c:81, measured).
    draw_keypad(fb, firered_data::summary::KEYPAD_RIGHT, 165, 0);
    crate::battle::draw_text_small(fb, 173, 0, "PAGE", white, crate::battle::ROOT_INK);
    draw_keypad(fb, firered_data::summary::KEYPAD_A, 198, 0);
    crate::battle::draw_text_small(fb, 206, 0, "CANCEL", white, crate::battle::ROOT_INK);
}

/// One keypad icon at (x, y).
fn draw_keypad(fb: &mut FrameBuffer, index: usize, x: i32, y: i32) {
    let art = firered_data::summary::keypad_icon(index);
    for dy in 0..firered_data::summary::KEYPAD_ICON_H as i32 {
        for dx in 0..firered_data::summary::KEYPAD_ICON_W as i32 {
            let k = ((dy as usize * firered_data::summary::KEYPAD_ICON_W) + dx as usize) * 4;
            if art[k + 3] == 0 {
                continue;
            }
            put(fb, x + dx, y + dy, [art[k], art[k + 1], art[k + 2]]);
        }
    }
}

/// The page-progress bar (`PokeSum_DrawPageProgressTiles`, BG3 tile columns
/// 13..18 for the INFO page): the plate's right end, the white marker for the
/// current page and the track with the two remaining pages' pills, all in the
/// sheet's own 48x16 block (docs/regression-m453).
fn draw_page_tabs(fb: &mut FrameBuffer) {
    let art = firered_data::summary::page_progress();
    for dy in 0..firered_data::summary::PAGE_PROGRESS_H as i32 {
        for dx in 0..firered_data::summary::PAGE_PROGRESS_W as i32 {
            let k = ((dy as usize * firered_data::summary::PAGE_PROGRESS_W) + dx as usize) * 4;
            if art[k + 3] == 0 {
                continue;
            }
            put(fb, 104 + dx, dy, [art[k], art[k + 1], art[k + 2]]);
        }
    }
}

/// The level/nickname line (`POKESUM_WIN_LVL_NICK`: (0, 16), 15x2 tiles):
/// "Lv.N" at the window's (4, 2) and the nickname at (40, 2), the gender
/// symbol after it (measured off the ROM's frame, docs/regression-m453).
fn draw_lvl_nick(fb: &mut FrameBuffer, text: &PageText) {
    // The ROM prints `levelStrBuf` = gText_Lv ("{LV_2}", one 10-pixel
    // ligature glyph) followed by the level's digits (BufferMonInfo,
    // PrintMonLevelNickOnWindow2), so the number starts at 4 + 10.
    let mut codes = vec![firered_data::font::LV_GLYPH];
    codes.extend(firered_data::font::LatinFont::expand_codes(
        &text.level.to_string(),
    ));
    crate::battle::draw_glyph_run(
        fb,
        4,
        18,
        &codes,
        Rgba::new(255, 255, 255, 255),
        Rgba::new(99, 99, 99, 255),
        0,
        None, // the cell fill is not our art's shade 3 (see the notes)
    );
    crate::battle::draw_text_filled(
        fb,
        40,
        18,
        text.name,
        Rgba::new(255, 255, 255, 255),
        Rgba::new(99, 99, 99, 255),
        0,
        None, // the cell fill is not our art's shade 3 (see the notes)
    );
    if let Some(female) = text.female {
        // The gender symbol prints at the window's own x 105 (not after the
        // nickname) in its own colour array: male is `sLevelNickTextColors[2]`
        // = palette 7's light blue on blue, female `[3]` = its tan on red
        // (PrintMonLevelNickOnWindow2, docs/regression-m453).
        let (mark, ink, shadow) = if female {
            ("♀", [255, 189, 115], [230, 8, 8])
        } else {
            ("♂", [164, 197, 246], [49, 82, 205])
        };
        crate::battle::draw_text_filled(
            fb,
            105,
            18,
            mark,
            Rgba::new(ink[0], ink[1], ink[2], 255),
            Rgba::new(shadow[0], shadow[1], shadow[2], 255),
            0,
            None, // the cell fill is not our art's shade 3 (see the notes)
        );
    }
}

/// The summary's own text colours (the ROM's `TEXT_COLOR_DARK_GRAY` and
/// `TEXT_COLOR_LIGHT_GRAY`): the pane's values, the memo and the level line
/// print with these, two shades apart from the party screen's menu ink
/// (docs/regression-m453).
const INK: Rgba = Rgba::new(66, 66, 66, 255);
const SHADOW: Rgba = Rgba::new(222, 222, 198, 255);

/// The TRAINER MEMO box's own line (`POKESUM_WIN_INFO_4`: (8, 112), 28x6
/// tiles): the nature at the window's (0, 3) — the ink rows 118..126 measured
/// off the ROM's frame, thirteen pixels between the two lines.
fn draw_memo(fb: &mut FrameBuffer, text: &PageText) {
    crate::battle::draw_text_shadow_ls(fb, 8, 115, &format!("{} nature.", text.nature), INK, SHADOW, 0);
    if !text.met_place.is_empty() {
        // `gText_PokeSum_Met`: "{…} nature.\nMet in {…} at {LV_2} {…}." — the
        // token is the font's own ligature glyph, not the letters (one
        // 10-pixel glyph, so the level's number starts a glyph earlier than
        // spelling "Lv" out would put it), and the line does carry the full
        // stop (measured, docs/regression-m453).
        let mut codes = firered_data::font::LatinFont::expand_codes(&format!(
            "Met in {} at ",
            text.met_place
        ));
        codes.push(firered_data::font::LV_GLYPH);
        codes.extend(firered_data::font::LatinFont::expand_codes(&format!(
            " {}.",
            text.met_level
        )));
        crate::battle::draw_glyph_run(fb, 8, 129, &codes, INK, SHADOW, 0, None);
    }
}

/// The whole INFO page as it stands: the tilemap screen, the mon's picture
/// pane with its art, the header plate and the level/nickname line — the
/// right pane's values, the trainer memo, the controls and the bars are the
/// next slice (docs/regression-m453).
pub fn draw(fb: &mut FrameBuffer, species: &str, personality: u32, text: &PageText) {
    draw_background(fb);
    draw_left_pane(fb);
    draw_mon_pic(fb, species, personality);
    draw_page_name(fb);
    draw_page_tabs(fb);
    draw_controls(fb);
    draw_lvl_nick(fb, text);
    draw_ball_mark(fb);
    draw_value(fb, 0, &text.dex_no);
    draw_value(fb, 1, text.name);
    draw_type_chips(fb, &text.type_ids);
    draw_value(fb, 3, &text.ot_name);
    draw_value(fb, 4, &format!("{:05}", text.ot_id));
    draw_value(fb, 5, &text.item);
    draw_memo(fb, text);
}
