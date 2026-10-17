//! The summary screen (src/pokemon_summary_screen.c). The page's own BG
//! tilemap carries its panels and their printed labels; this module draws
//! that screen and, on top of it, the values the ROM prints at runtime.

use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::summary as sm;

const SCREEN_W: i32 = 240;
const SCREEN_H: i32 = 160;
const TILE: i32 = 8;
/// The header strip's height: the plate, the progress bar and the controls
/// all live inside these 16 rows, which is why a page flip can cover them
/// separately from the body below (docs/regression-m465).
const HEAD_H: i32 = 16;

fn put(fb: &mut FrameBuffer, x: i32, y: i32, c: [u8; 3]) {
    if (0..SCREEN_W).contains(&x) && (0..SCREEN_H).contains(&y) {
        fb.set_pixel(x as u32, y as u32, Rgba::new(c[0], c[1], c[2], 255));
    }
}

fn put_ui(fb: &mut FrameBuffer,x:i32,y:i32,c:[u8;3]) {
    put(fb,x,y,crate::studio_ui::summary().map(|style|style.colour(c)).unwrap_or(c));
}

/// The page's tilemap screen: every cell of the 30x20 window, its 4bpp tile
/// from the sheet and the palette bank the map's entry names. Each page ships
/// its own map (`gSummaryScreen_Page{Info,Skills,Moves}_Tilemap`).
pub fn draw_background(fb: &mut FrameBuffer, page: Page) {
    let map = match page {
        Page::Info => sm::page_info_map(),
        Page::Skills => sm::page_skills_map(),
        Page::Moves | Page::MovesInfo => sm::page_moves_map(),
    };
    blit_map(fb, map);
}

/// One page's tilemap, cell by cell (colour 0 of a BG tile is transparent).
fn blit_map(fb: &mut FrameBuffer, map: &[u8]) {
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
                    // Colour 0 of a BG tile is transparent (the layers below
                    // — here the screen's own backdrop — show through).
                    if nib == 0 {
                        continue;
                    }
                    let c = (bank * 16 + nib as usize) * 4;
                    if c + 3 >= pal.len() {
                        continue;
                    }
                    let (r, g, b) = (pal[c], pal[c + 1], pal[c + 2]);
                    put_ui(fb, tx as i32 * TILE + x, ty as i32 * TILE + y, [r, g, b]);
                }
            }
        }
    }
}

/// The mon's picture pane (`POKESUM_WIN_*`): the ROM frames it with the
/// header palette — two dark rows, two lilac ones and a white field, the
/// outer box measured off the ROM's own frame at (0, 16)..(120, 99)
/// (docs/regression-m453).
fn draw_left_pane(fb: &mut FrameBuffer, lilac_field: bool) {
    const DARK: [u8; 3] = [99, 107, 123];
    const LILAC: [u8; 3] = [206, 173, 239];
    const FILL: [u8; 3] = [255, 255, 255];
    const SCANLINE: [u8; 3] = [239, 239, 239];
    let (x0, y0, x1, y1) = (0, 16, 120, 99);
    for y in y0..=y1 {
        for x in x0..=x1 {
            // The art cuts the pane's bottom-left corner: that pixel is
            // transparent, so the lilac field under it shows through
            // (measured, docs/regression-m464).
            if x == x0 && y == y1 {
                continue;
            }
            let d = (x - x0).min(x1 - x).min(y - y0).min(y1 - y);
            let c = if d <= 1 {
                DARK
            } else if d == 2 {
                LILAC
            } else if d == 3 && !lilac_field && (32..=95).contains(&y) {
                // The inner bevel runs along the mon's pane only: the
                // level/nickname window and the bottom frame stay lilac
                // (measured off the ROM's frame, docs/regression-m453).
                [181, 140, 214]
            } else if y <= 31 || y >= 96 {
                LILAC
            } else if lilac_field {
                // The picked-move page hides the big picture, so the pane's
                // own field is flat lilac (measured, docs/regression-m456).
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
            put_ui(fb, x, y, c);
        }
    }
}

/// The mon's front picture (`PokeSum_CreateMonPicSprite`: the 64x64 art
/// centred on the sprite's own (60, 65), drawn h-flipped unless the species
/// is one of the few that face the other way, `IsMonSpriteNotFlipped`).
fn draw_mon_pic(icons: &firered_data::IconDb, fb: &mut FrameBuffer, species: &str, personality: u32) {
    let Some(art) = icons.front_for(species, personality) else { return };
    let (cx, cy) = crate::studio_ui::summary().map(|s|(s.portrait.x+32,s.portrait.y+32)).unwrap_or((60,65));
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

/// One row of the KNOWN MOVES page.
pub struct MoveRow {
    pub name: String,
    pub cur_pp: u8,
    pub max_pp: u8,
    pub type_id: u8,
    /// The move's power and accuracy (`movePowerStrBufs` /
    /// `moveAccuracyStrBufs`: three-character fields).
    pub power: u16,
    pub accuracy: u16,
    /// Its description (`gMoveDescriptionPointers`), with the game's own line
    /// breaks.
    pub desc: String,
}

/// Which of the summary's pages is up (`curPageIndex`, PSS_PAGE_*): the
/// tilemap, the plate's name, the controls string and the progress bar's block
/// all follow it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Info,
    Skills,
    Moves,
    /// The KNOWN MOVES page with one move picked (PSS_PAGE_MOVES_INFO): the
    /// page's own tilemap, the move-selection cursor and the bottom-left box
    /// with the move's power, accuracy and description.
    MovesInfo,
}

/// The mon's small icon (`PokeSum_CreateMonIconSprite`: `CreateMonIcon` with
/// its centre at (24, 32) — so the 32x32 art covers (8, 16) — h-flipped for
/// the species that face the other way, like the big picture).
fn draw_mon_icon(icons: &firered_data::IconDb, fb: &mut FrameBuffer, species: &str, personality: u32) {
    let Some(art) = icons.icon_for(species, personality) else { return };
    for y in 0..32i32 {
        for x in 0..32i32 {
            let sx = 31 - x; // hFlip
            let i = ((y * 32 + sx) as usize) * 4;
            let px = &art[i..i + 4];
            if px[3] == 0 {
                continue;
            }
            put(fb, 8 + x, 16 + y, [px[0], px[1], px[2]]);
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
    pub capture_ball: crate::ball_anim::BallKind,
    pub ot_id: u32,
    pub item: String,
    /// The SKILLS page's numbers (`PrintSkillsPage` over `BufferMonSkills`):
    /// the HP pair, the five stats, the two EXP figures and the ability line.
    pub hp: u16,
    pub max_hp: u16,
    /// ATK, DEF, SP. ATK, SP. DEF, SPEED (PSS_STAT_* order).
    pub stats: [u16; 5],
    pub exp: u32,
    pub exp_to_next: u32,
    /// The level's own experience band (`UpdateExpBarObjs`'s
    /// `curExpToNextLevel` / `totalExpToNextLevel`): the bar fills over these,
    /// not over the raw totals.
    pub exp_in_level: u32,
    pub exp_band: u32,
    pub ability: String,
    pub ability_desc: String,
    /// The mon is an unhatched EGG (`MON_DATA_IS_EGG`): the INFO page prints
    /// its hatch-time line and the egg's own memo, the level line reads
    /// "No data" and the page cannot be flipped.
    pub is_egg: bool,
    /// Cycles left before it hatches — the ROM keeps them in the egg's
    /// friendship field; the hatch-time line's thresholds are 5/10/40.
    pub egg_cycles_left: u8,
    /// The KNOWN MOVES page's four slots (`BufferMonMoves`): name, remaining
    /// and maximum PP, and the move's type id (255 for an empty slot, whose
    /// name is the ROM's "-" and whose PP is not printed).
    pub moves: Vec<MoveRow>,
    /// The fifth slot of `PSS_MODE_SELECT_MOVE` (`moveIds[4]`, the move being
    /// learned): the picked-move page prints it in place of the CANCEL row
    /// and the cursor can reach it (`PokeSum_PrintMoveName(4)` prints the
    /// move's own base PP).
    pub extra_move: Option<MoveRow>,
    /// Which row the picked-move page's cursor sits on (`sMoveSelectionCursorPos`).
    pub move_cursor_row: usize,
    /// Whether the cursor is drawn this frame: it blinks while a move is held
    /// for a swap (`SpriteCB_MoveSelectionCursor`).
    pub move_cursor_visible: bool,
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
        draw_type_chip(fb, *id, 167 + i as i32 * 36, 51);
    }
}

/// One 32x12 type chip (`BlitMenuInfoIcon`) at (x, y).
fn draw_type_chip(fb: &mut FrameBuffer, id: u8, ox: i32, oy: i32) {
    let art = firered_data::summary::type_icon(id as usize);
    for y in 0..firered_data::summary::TYPE_ICON_H as i32 {
        for x in 0..firered_data::summary::TYPE_ICON_W as i32 {
            let k = ((y as usize * firered_data::summary::TYPE_ICON_W) + x as usize) * 4;
            if art[k + 3] == 0 {
                continue;
            }
            put(fb, ox + x, oy + y, [art[k], art[k + 1], art[k + 2]]);
        }
    }
}

/// The mon's ball mark at the pane's bottom-right (100, 82)..(111, 93): the
/// same 16x16 battle ball art, centred on (106, 88).
fn draw_ball_mark(fb: &mut FrameBuffer, ball: crate::ball_anim::BallKind) {
    let art = firered_data::battle_balls::frame(ball.art_name(), 0);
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

/// The plate (`POKESUM_WIN_PAGE_NAME`: (0, 0), 13x2 tiles, the header
/// palette): a khaki field with its darker bottom row, the label at (4, 1)
/// and the page's own name (`PokeSum_PrintPageName`).
fn draw_page_name(fb: &mut FrameBuffer, page: Page) {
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
            put_ui(fb, x, y, c);
        }
    }
    let name = match page {
        Page::Info => "POKéMON INFO",
        Page::Skills => "POKéMON SKILLS",
        Page::Moves | Page::MovesInfo => "KNOWN MOVES",
    };
    let key=match page {Page::Info=>"info",Page::Skills=>"skills",_=>"moves"};
    let name=crate::studio_ui::summary().and_then(|s|s.page_titles.get(key)).map(String::as_str).unwrap_or(name);
    crate::battle::draw_text_filled(
        fb,
        4,
        1,
        name,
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
fn draw_controls(fb: &mut FrameBuffer, page: Page, is_egg: bool) {
    const BLUE: [u8; 3] = [0, 123, 198];
    // The ROM's own frame carries the blue two pixels left of the window's
    // content (measured), so the strip starts at 150.
    for y in 0..16 {
        for x in 150..240 {
            put(fb, x, y, BLUE);
        }
    }
    let white = Rgba::new(255, 255, 255, 255);
    // Each page prints its own `gText_PokeSum_Controls_*` string, right-aligned
    // to window x 0x54 with FONT_SMALL advances (`PokeSum_PrintControlsString`).
    // The keypad icons are 8x12 button glyphs whose ink lands on rows 4..11 of
    // the cell (src/text.c:81, measured).
    match page {
        // "{DPAD_RIGHT}PAGE {A_BUTTON}CANCEL" = 8+20+5+8+30 = 71 px, so the
        // string starts at screen 152 + 84 - 71 = 165. An EGG has no pages to
        // walk, so it prints "{A_BUTTON}CANCEL" alone (`gText_PokeSum_
        // Controls_Cancel`) — 8 + 30 = 38 px, starting at 152 + 84 - 38 = 198.
        Page::Info if is_egg => {
            draw_keypad(fb, firered_data::summary::KEYPAD_A, 198, 0);
            crate::battle::draw_text_small(fb, 206, 0, "CANCEL", white, crate::battle::ROOT_INK);
        }
        Page::Info => {
            draw_keypad(fb, firered_data::summary::KEYPAD_RIGHT, 165, 0);
            crate::battle::draw_text_small(fb, 173, 0, "PAGE", white, crate::battle::ROOT_INK);
            draw_keypad(fb, firered_data::summary::KEYPAD_A, 198, 0);
            crate::battle::draw_text_small(fb, 206, 0, "CANCEL", white, crate::battle::ROOT_INK);
        }
        // "{DPAD_LEFTRIGHT}PAGE" = 8+20 = 28 px -> starts at 152 + 84 - 28 = 208.
        Page::Skills => {
            draw_keypad(fb, firered_data::summary::KEYPAD_LEFTRIGHT, 208, 0);
            crate::battle::draw_text_small(fb, 216, 0, "PAGE", white, crate::battle::ROOT_INK);
        }
        // "{DPAD_LEFT}PAGE {A_BUTTON}DETAIL": 8 + 20 + 5 + 8 + 28 = 69 px
        // ("DETAIL" is a letter narrower than "CANCEL" — T and I are 4-pixel
        // glyphs), so the string starts at 152 + 84 - 69 = 167.
        Page::Moves => {
            draw_keypad(fb, firered_data::summary::KEYPAD_LEFT, 167, 0);
            crate::battle::draw_text_small(fb, 175, 0, "PAGE", white, crate::battle::ROOT_INK);
            draw_keypad(fb, firered_data::summary::KEYPAD_A, 200, 0);
            crate::battle::draw_text_small(fb, 208, 0, "DETAIL", white, crate::battle::ROOT_INK);
        }
        // "{DPAD_UPDOWN}PICK {A_BUTTON}SWITCH" on the picked-move page
        // (`gText_PokeSum_Controls_PickSwitch`): 8 + PICK(19) + space(5) +
        // 8 + SWITCH(28) = 68 pixels, so the string starts at 152 + 84 - 68 = 168.
        Page::MovesInfo => {
            draw_keypad(fb, firered_data::summary::KEYPAD_UPDOWN, 168, 0);
            crate::battle::draw_text_small(fb, 176, 0, "PICK", white, crate::battle::ROOT_INK);
            draw_keypad(fb, firered_data::summary::KEYPAD_A, 200, 0);
            crate::battle::draw_text_small(fb, 208, 0, "SWITCH", white, crate::battle::ROOT_INK);
        }
    }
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
/// 13..18): the plate's right end, the white marker for the current page and
/// the track with the two remaining pages' pills. Each page ships its own
/// 48x16 block (docs/regression-m453).
fn draw_page_tabs(fb: &mut FrameBuffer, page: Page) {
    let art = match page {
        Page::Info => firered_data::summary::page_progress(),
        Page::Skills => firered_data::summary::page_progress_skills(),
        Page::Moves => firered_data::summary::page_progress_moves(),
        Page::MovesInfo => firered_data::summary::page_progress_moves_info(),
    };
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
fn draw_lvl_nick(fb: &mut FrameBuffer, text: &PageText, show_level: bool) {
    // An EGG prints the ROM's "No data" placeholder instead of a level line
    // (`PrintMonLevelNickOnWindow2(gText_PokeSum_NoData)`).
    if text.is_egg {
        crate::battle::draw_text_filled(
            fb,
            40,
            18,
            "No data",
            Rgba::new(255, 255, 255, 255),
            Rgba::new(99, 99, 99, 255),
            0,
            None,
        );
        return;
    }
    // The ROM prints `levelStrBuf` = gText_Lv ("{LV_2}", one 10-pixel
    // ligature glyph) followed by the level's digits (BufferMonInfo,
    // PrintMonLevelNickOnWindow2) — except on the picked-move page, which
    // leaves the level off and keeps the nickname.
    if show_level {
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
    }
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

/// The SKILLS page's field (`PrintSkillsPage`, the right pane's own window at
/// (160, 16)): HP as "<cur>/<max>", the five stats, the EXP total and the
/// points to the next level, each right-aligned the way
/// `GetNumberRightAlign63`/`27` put them (63 or 27 minus six pixels a
/// character).
fn draw_skills_values(fb: &mut FrameBuffer, text: &PageText) {
    let right63 = |s: &str| 63 - s.chars().count() as i32 * 6;
    let right27 = |s: &str| 27 - s.chars().count() as i32 * 6;
    let hp = format!("{}/{}", text.hp, text.max_hp);
    crate::battle::draw_text_filled(fb, 160 + 14 + right63(&hp), 20, &hp, INK, SHADOW, 0, None);
    let rows = [22, 35, 48, 61, 74];
    for (i, y) in rows.iter().enumerate() {
        let s = text.stats[i].to_string();
        crate::battle::draw_text_filled(
            fb,
            160 + 50 + right27(&s),
            16 + y,
            &s,
            INK,
            SHADOW,
            0,
            None,
        );
    }
    let exp = text.exp.to_string();
    crate::battle::draw_text_filled(fb, 160 + 15 + right63(&exp), 103, &exp, INK, SHADOW, 0, None);
    let next = text.exp_to_next.to_string();
    crate::battle::draw_text_filled(
        fb,
        160 + 15 + right63(&next),
        116,
        &next,
        INK,
        SHADOW,
        0,
        None,
    );
}

/// The "EXP. POINTS" box (`POKESUM_WIN_TRAINER_MEMO` on this page: (48, 96),
/// 14x4 tiles): its two labels at the window's (26, 7) and (26, 20)
/// (`PokeSum_PrintExpPoints_NextLv`).
fn draw_skills_exp_labels(fb: &mut FrameBuffer) {
    crate::battle::draw_text_filled(fb, 74, 103, "EXP. POINTS", INK, SHADOW, 0, None);
    crate::battle::draw_text_filled(fb, 74, 116, "NEXT LV.", INK, SHADOW, 0, None);
}

/// The ability line (`POKESUM_WIN_SKILLS_5`: (8, 128), 29x4 tiles,
/// `PokeSum_PrintAbilityNameAndDesc`): the name at the window's (66, 1) and
/// the description at (2, 15).
fn draw_ability_line(fb: &mut FrameBuffer, text: &PageText) {
    // The name prints in a highlighted colour, the description in the plain
    // one (`sLevelNickTextColors[0]` vs the ability's own pair) — measured off
    // the ROM's frame (docs/regression-m454).
    crate::battle::draw_text_filled(fb, 74, 129, &text.ability, INK, SHADOW, 0, None);
    if !text.ability_desc.is_empty() {
        crate::battle::draw_text_filled(fb, 10, 143, &text.ability_desc, INK, SHADOW, 0, None);
    }
}

/// The HP bar (`CreateHpBarObjs`): nine 8x8 pieces whose sprite centres run
/// 172, 180, ... 236 at y 36 — i.e. the art covers (168, 32)..(239, 39). The
/// first two pieces are the left cap and its shoulder, the last the right cap;
/// the six in between are fill levels, all full at full HP and otherwise six
/// points per tile with the remainder as a partial frame (`UpdateHpBarObjs`).
/// `GetHPBarLevel` picks the palette: over half green, over a fifth yellow,
/// else red. All nine go down: the bar never arrives piece by piece — a page
/// flip shows all of it at once and lets the page above cover it
/// (docs/regression-m1003).
fn draw_skills_hp_bar(fb: &mut FrameBuffer, text: &PageText) {
    let shade = if text.max_hp == 0 {
        0
    } else if text.hp * 5 <= text.max_hp {
        2
    } else if text.hp * 2 <= text.max_hp {
        1
    } else {
        0
    };
    let mut tiles = [8usize; 9];
    if text.hp < text.max_hp && text.max_hp > 0 {
        let points_per_tile = (text.max_hp as u32 * 4) / 6;
        let mut total = text.hp as u32 * 4;
        let mut whole = 0usize;
        while total > points_per_tile {
            total -= points_per_tile;
            whole += 1;
        }
        whole += 2;
        for tile in tiles.iter_mut().take(8).skip(whole) {
            *tile = 0;
        }
        if whole < 8 && points_per_tile > 0 {
            tiles[whole] = ((total * 6) / points_per_tile) as usize;
        }
    }
    tiles[0] = 9;
    tiles[1] = 10;
    tiles[8] = 11;
    for (i, tile) in tiles.iter().enumerate() {
        blit_bar_tile(fb, firered_data::summary::hp_bar(), shade, *tile, 168 + i as i32 * 8, 32);
    }
}

/// The EXP bar (`CreateExpBarObjs`): eleven pieces whose sprite centres run
/// 156, 164, ... 236 at y 132 — the art covers (152, 128)..(239, 135). Two
/// caps, then the fill: `UpdateExpBarObjs` spreads the level's own experience
/// band over eight tiles (`(toNextLevel << 2) / 8` points each) with a
/// partial frame for the remainder.
fn draw_skills_exp_bar(fb: &mut FrameBuffer, text: &PageText) {
    let mut tiles = [0usize; 11];
    if text.exp_band > 0 {
        let points_per_tile = (text.exp_band * 4) / 8;
        let mut total = text.exp_in_level * 4;
        let mut whole = 0usize;
        while total > points_per_tile && whole < 8 {
            total -= points_per_tile;
            whole += 1;
        }
        whole += 2;
        for tile in tiles.iter_mut().take(10).skip(2).take(whole.saturating_sub(2)) {
            *tile = 8;
        }
        if whole < 10 && points_per_tile > 0 {
            tiles[whole] = ((total * 8) / points_per_tile) as usize;
        }
    }
    tiles[0] = 9;
    tiles[1] = 10;
    tiles[10] = 11;
    for (i, tile) in tiles.iter().enumerate() {
        blit_bar_tile(fb, firered_data::summary::exp_bar(), 0, *tile, 152 + i as i32 * 8, 128);
    }
}

/// One 8x8 piece of a bar strip: tile `index` of the 96x8 index strip, painted
/// through the `shade`-th palette of `bar_shades` (index 0 is transparent).
fn blit_bar_tile(fb: &mut FrameBuffer, art: &[u8], shade: usize, index: usize, x: i32, y: i32) {
    let pal = firered_data::summary::bar_shades();
    for py in 0..8i32 {
        for px in 0..8i32 {
            let Some(&nib) = art.get(index * 64 + (py * 8 + px) as usize) else {
                continue;
            };
            if nib == 0 {
                continue;
            }
            let o = (shade * 16 + nib as usize) * 4;
            if o + 3 >= pal.len() {
                continue;
            }
            put(fb, x + px, y + py, [pal[o], pal[o + 1], pal[o + 2]]);
        }
    }
}

/// The moves page's field: the four slots' type chips, names and PP counts
/// (`PokeSum_PrintMoveName`).
fn draw_moves_page(fb: &mut FrameBuffer, text: &PageText) {
    draw_move_rows(fb, text);
}

/// The screen's own lilac field, which sits *under* the page's tilemap: the
/// map's colour-0 cells are transparent, so the field shows through them —
/// the whole lower-left quadrant on the moves page (whose map carries only
/// the right half), the pane's cut corner at (0, 99) and the pages' own
/// bottom-left pixel (0, 159). Two-tone, one shade per row (measured off the
/// ROM's frames, docs/regression-m455/464).
fn draw_field(fb: &mut FrameBuffer) {
    for y in 99..160i32 {
        let c = if y % 2 == 0 { [231, 206, 255] } else { [206, 173, 239] };
        for x in 0..120 {
            put_ui(fb, x, y, c);
        }
    }
}

/// One row per slot (`GetMoveNamePrinterYpos(i) = i*28 + 5`,
/// `GetMovePpPrinterYpos(i) = i*28 + 16`, right-pane window at (160, 16)):
/// the type chip at (123, 21+28i) from `POKESUM_WIN_MOVES_5`, the name at
/// (163, 21+28i), then "PP" at 196, the current PP right-aligned to 206, the
/// slash at 218 and the maximum right-aligned to 224 — all on the row's own
/// 28-pixel band. `sPrintMoveTextColors` picks the pair off the mon's PP:
/// grey normally, yellow at half, orange at a quarter, red at zero.
fn move_row<'a>(text: &'a PageText<'_>, i: usize) -> Option<&'a MoveRow> {
    if i < 4 {
        text.moves.get(i)
    } else {
        text.extra_move.as_ref()
    }
}

fn draw_move_rows(fb: &mut FrameBuffer, text: &PageText) {
    // Palette 8 (`text_moves.pal`): 7/8 grey, 1/2 yellow, 3/4 orange, 5/6 red.
    const GREY: ([u8; 3], [u8; 3]) = ([32, 32, 32], [222, 222, 222]);
    const YELLOW: ([u8; 3], [u8; 3]) = ([238, 222, 0], [255, 246, 139]);
    const ORANGE: ([u8; 3], [u8; 3]) = ([255, 148, 0], [255, 238, 115]);
    const RED: ([u8; 3], [u8; 3]) = ([238, 0, 0], [246, 222, 156]);
    for i in 0..5usize {
        let Some(row) = move_row(text, i) else { continue };
        let y = 21 + 28 * i as i32;
        let (ink, shadow) = if row.max_pp == 0 || row.cur_pp == row.max_pp {
            GREY
        } else if row.cur_pp == 0 {
            RED
        } else if row.max_pp == 3 {
            match row.cur_pp {
                2 => ORANGE,
                _ => YELLOW,
            }
        } else if row.max_pp == 2 {
            YELLOW
        } else if row.cur_pp <= row.max_pp / 4 {
            ORANGE
        } else if row.cur_pp <= row.max_pp / 2 {
            YELLOW
        } else {
            GREY
        };
        let ink = Rgba::new(ink[0], ink[1], ink[2], 255);
        let shadow = Rgba::new(shadow[0], shadow[1], shadow[2], 255);
        if row.type_id != 255 {
            draw_type_chip(fb, row.type_id, 123, y);
        }
        // The row's own name is an engine identifier; the page prints the
        // ROM's `gMoveNames` spelling (`TAIL WHIP`, not `TAILWHIP`).
        crate::battle::draw_text_filled(
            fb,
            163,
            y,
            crate::battle::move_label(&row.name),
            ink,
            shadow,
            0,
            None,
        );
        if row.max_pp == 0 {
            // An empty slot still prints "PP--", but one pixel left of the
            // two-digit column: `BufferMonMoveI` gives an empty slot the
            // right-align offset 0xff, and `46 + 0xff` truncates to 45 in the
            // printer's u8 `x` (docs/regression-m464). The ROM's own frame
            // carries the pair at (196, 205).
            crate::battle::draw_glyph_run(
                fb,
                196,
                y + 11,
                &[firered_data::font::PP_GLYPH],
                ink,
                shadow,
                0,
                None,
            );
            crate::battle::draw_text_filled(fb, 205, y + 11, "--", ink, shadow, 0, None);
            continue;
        }
        // "PP" is the font's own ligature (`gText_PokeSum_PP` = "{PP}").
        crate::battle::draw_glyph_run(
            fb,
            196,
            y + 11,
            &[firered_data::font::PP_GLYPH],
            ink,
            shadow,
            0,
            None,
        );
        let cur = row.cur_pp.to_string();
        crate::battle::draw_text_filled(
            fb,
            206 + (2 - cur.chars().count() as i32) * 6,
            y + 11,
            &cur,
            ink,
            shadow,
            0,
            None,
        );
        crate::battle::draw_text_filled(fb, 218, y + 11, "/", ink, shadow, 0, None);
        let max = row.max_pp.to_string();
        crate::battle::draw_text_filled(
            fb,
            224 + (2 - max.chars().count() as i32) * 6,
            y + 11,
            &max,
            ink,
            shadow,
            0,
            None,
        );
    }
}

/// The picked-move page's own field (`PokeSum_PrintSelectedMoveStats` over
/// the page's tilemap): the cursor on the picked row, the fifth row's label
/// and the bottom-left box (power, accuracy, effect, description).
fn draw_moves_info_page(fb: &mut FrameBuffer, text: &PageText) {
    draw_move_rows(fb, text);
    // The cursor marks the picked row (`CreateMoveSelectionCursorObjs`: the
    // two 64x32 halves centred at (152, pos*28+34) and (216, ...)); while a
    // move is held for a swap it blinks.
    let y = 18 + text.move_cursor_row as i32 * 28;
    for (left, x) in [(true, 120), (false, 184)] {
        if !text.move_cursor_visible {
            break;
        }
        let art = firered_data::summary::move_cursor(left);
        for py in 0..32i32 {
            for px in 0..64i32 {
                let k = ((py as usize * 64) + px as usize) * 4;
                if art[k + 3] == 0 {
                    continue;
                }
                put(fb, x + px, y + py, [art[k], art[k + 1], art[k + 2]]);
            }
        }
    }
    // `PrintMovesPage`'s fifth row prints the way out when no move is being
    // picked (`gFameCheckerText_Cancel`); in `PSS_MODE_SELECT_MOVE` it is the
    // move being learned instead (`PokeSum_PrintMoveName(4)`, already drawn
    // with the four slots above).
    if text.extra_move.is_none() {
        crate::battle::draw_text_filled(
            fb,
            163,
            133,
            "CANCEL",
            Rgba::new(32, 32, 32, 255),
            Rgba::new(222, 222, 222, 255),
            0,
            None,
        );
    }
    // The box's own values (`PrintSelectedMoveStats`): the window sits at
    // (0, 56), so its (57, 1) / (57, 15) / (7, 42) land on screen rows 57,
    // 71 and 98 — the power and accuracy as three-character fields, the
    // description with the game's own line breaks (14 pixels apart).
    match move_row(text, text.move_cursor_row) {
        Some(row) if row.max_pp > 0 => {
            crate::battle::draw_text_filled(
                fb,
                57,
                57,
                &format!("{:>3}", row.power),
                INK,
                SHADOW,
                0,
                None,
            );
            crate::battle::draw_text_filled(
                fb,
                57,
                71,
                &format!("{:>3}", row.accuracy),
                INK,
                SHADOW,
                0,
                None,
            );
            crate::battle::draw_text_lines(fb, 7, 98, &row.desc, INK, SHADOW, 14);
        }
        _ => {}
    }
}

/// The whole page: the screen's own field, the tilemap screen, the mon's
/// picture pane with its art, the header plate and the level/nickname line,
/// then the page's printed values (docs/regression-m453/454/455).
pub fn draw(fb:&mut FrameBuffer,species:&str,personality:u32,text:&PageText,page:Page){
    draw_with_icons(firered_data::IconDb::shared(),fb,species,personality,text,page);
}

pub fn draw_with_icons(
    icons: &firered_data::IconDb,
    fb: &mut FrameBuffer,
    species: &str,
    personality: u32,
    text: &PageText,
    page: Page,
) {
    // The screen is composed from scratch: the GBA shows its backdrop
    // wherever no layer draws, and the summary's own backdrop is palette 0's
    // colour 0 — the magenta the sheet marks transparent.
    fb.clear(Rgba::new(255, 0, 255, 255));
    draw_art(icons, fb, species, personality, page, text.capture_ball, text.is_egg);
    draw_head(fb, page, text.is_egg);
    draw_lvl_nick(fb, text, page != Page::MovesInfo);
    draw_values(fb, text, page);
}

/// The page's own art: its background layers and its sprites — everything a
/// page flip slides around (`PokeSum_FlipPages` moves the BG layers, not the
/// windows' text). The four pages share it, and each replaces its own parts
/// by `page`.
fn draw_art(icons: &firered_data::IconDb, fb: &mut FrameBuffer, species: &str, personality: u32, page: Page, ball: crate::ball_anim::BallKind, is_egg: bool) {
    draw_art_bg(fb, page, is_egg);
    draw_art_sprites(icons, fb, species, personality, page, ball);
}

/// The page's background layers: the screen's own field, the mon's picture
/// pane (under it) and the tilemap screen (over it).
fn draw_art_bg(fb: &mut FrameBuffer, page: Page, is_egg: bool) {
    // The field is a layer *below* the page's tilemap, so it goes down first
    // and the map's opaque cells cover it. The pane's hand-drawn art goes
    // under the map too: the info/skills maps carry a handful of the pane's
    // own pixels — including a stray one at (25, 98) on the skills page — and
    // the map wins wherever it is opaque (docs/regression-m464).
    draw_field(fb);
    draw_left_pane(fb, page == Page::MovesInfo);
    if is_egg && page == Page::Info { blit_map(fb, sm::page_egg_map()); } else { draw_background(fb, page); }
    if page == Page::MovesInfo {
        // The picked-move page's own box (its tilemap) sits over the pane.
        blit_map(fb, firered_data::summary::page_moves_info_map());
    }
}

/// The page's tilemap screen alone (the picked-move page's own box over it):
/// what slides during a page flip is this layer, while the mon's pane stays put
/// (the ROM keeps the pane on the layer under all of them, and the moving map
/// is empty over it: its columns 0..13 are `0000` — its one ring cell, the
/// `2010` line at x 119, is not part of the pane but of the page's own map,
/// and does slide with it, docs/regression-m1003).
///
/// The lilac field is *not* part of it: the ROM's flip scrolls the BG layers
/// (`PokeSum_FlipPages_SlideLayerLeft`/`SlideLayeRight`, src/pokemon_summary_
/// screen.c:3058-3089) and the field is the layer under all of them, so its own
/// pixels never move — the page's bottom-left pixel (0, 159) reads at x=0 in
/// every one of the flip's forty ROM frames, while ours carried the field along
/// and put it at 60/120/180 as the page slid. A map cell that paints nothing
/// shows the *base* layer, which is where the field and the other page's map
/// already are.
fn draw_art_map(fb: &mut FrameBuffer, page: Page) {
    draw_background(fb, page);
    if page == Page::MovesInfo {
        // The picked-move page's own box (its tilemap) sits over the pane.
        blit_map(fb, firered_data::summary::page_moves_info_map());
    }
}

/// The page's sprites: the mon's picture (or, on the picked-move page, the
/// smaller icon `PokeSum_ShowOrHideMonIconSprite` swaps in) and the ball mark.
/// They are OBJs, so a page flip leaves them where they are.
fn draw_art_sprites(icons: &firered_data::IconDb, fb: &mut FrameBuffer, species: &str, personality: u32, page: Page, ball: crate::ball_anim::BallKind) {
    match page {
        Page::MovesInfo => {
            draw_mon_icon(icons, fb, species, personality);
        }
        _ => {
            draw_mon_pic(icons, fb, species, personality);
        }
    }
    if page != Page::MovesInfo {
        draw_ball_mark(fb, ball);
    }
}

/// The page's header strip: the plate with the page's name, the progress bar
/// (whose art is the page's own band and dots: `sPageFlipProgressBars` per
/// page) and the controls line. A flip switches these over before the body
/// moves (`PokeSum_PrintPageHeaderText` runs in the flip's task case 2, the
/// progress tiles with it, the body only from `flipPagesBgHofs`).
fn draw_head(fb: &mut FrameBuffer, page: Page, is_egg: bool) {
    draw_page_name(fb, page);
    draw_page_tabs(fb, page);
    draw_controls(fb, page, is_egg);
}

/// The page's printed values (the right pane's fields, the bottom pane's own
/// text): the ROM clears these windows as the flip starts and prints them
/// again once it ends, so a flip's frames show the pages' art only.
fn draw_values(fb: &mut FrameBuffer, text: &PageText, page: Page) {
    match page {
        Page::Info if text.is_egg => {
            // `PrintInfoPage`'s egg branch: the hatch-time line in the right
            // pane at its (7, 45) — screen (127, 61) — and the egg's own memo
            // (`PokeSum_PrintTrainerMemo_Egg`).
            draw_value(fb, 1, "EGG");
            let hatch = if text.egg_cycles_left <= 5 {
                "It's making sounds.\nIt's almost ready\nto hatch!"
            } else if text.egg_cycles_left <= 10 {
                "It occasionally\nmoves. It should\nhatch soon."
            } else if text.egg_cycles_left <= 40 {
                "What will hatch\nfrom this? It will\ntake some time."
            } else {
                "It looks like this\nEGG will take a\nlong time to hatch."
            };
            crate::battle::draw_text_lines(fb, 127, 61, hatch, INK, SHADOW, 14);
            crate::battle::draw_text_lines(
                fb,
                8,
                115,
                "An odd POKéMON EGG found by the\nDAY-CARE couple.",
                INK,
                SHADOW,
                14,
            );
        }
        Page::Info => {
            draw_value(fb, 0, &text.dex_no);
            draw_value(fb, 1, text.name);
            draw_type_chips(fb, &text.type_ids);
            draw_value(fb, 3, &text.ot_name);
            draw_value(fb, 4, &format!("{:05}", text.ot_id));
            draw_value(fb, 5, &text.item);
            draw_memo(fb, text);
        }
        Page::Skills => {
            draw_skills_values(fb, text);
            draw_skills_exp_labels(fb);
            draw_ability_line(fb, text);
            draw_skills_hp_bar(fb, text);
            draw_skills_exp_bar(fb, text);
        }
        Page::Moves => draw_moves_page(fb, text),
        Page::MovesInfo => {
            // The picked-move page prints its type chip under the nickname
            // (`PokeSum_PrintMonTypeIcons`, which the flip runs with the rest
            // of the printed text).
            if let Some(&id) = text.type_ids.first() {
                draw_type_chip(fb, id, 48, 35);
            }
            draw_moves_info_page(fb, text);
        }
    }
}

/// One frame of the page flip (`PokeSum_FlipPages`'s task cases): the frame
/// count since the key press picks what the screen shows. Measured off the
/// ROM's own frames (docs/regression-m465): the plate and the controls swap
/// three frames before the progress bar does, and the body starts moving on
/// the very frame the bar follows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FlipPhase {
    /// Counts 0..=5 (the ROM's task cases 0..3): the outgoing page with its
    /// own header strip, its window texts already cleared.
    HoldOld,
    /// Counts 6..=8: the incoming page's name and controls printed over the
    /// outgoing page, whose progress bar still shows its own dots.
    NewPlate,
    /// Count 9: the incoming page's whole header strip (the progress bar
    /// follows the plate), the outgoing body still in place.
    NewHead,
    /// Counts 10..=20: the outgoing body slides right 60 px per frame over
    /// the incoming one (1..=3 = 60/120/180 pixels); at 4 (240) it is off
    /// screen and the incoming page shows alone, its windows still unprinted
    /// — the ROM's task prints them a few cases after the slide
    /// (`FLIP_FRAMES` ends the flip).
    Slide(u8),
}

/// How many frames a flip runs before the incoming page is settled (the ROM's
/// task reaches its print-and-finish cases at its frame 20, which is this
/// count's frame 21 — the press frame itself is count 0 and the capture
/// harness reads a frame behind — its windows are printed four cases after
/// the slide and only reach VRAM a few frames on).
pub const FLIP_FRAMES: u8 = 21;

/// The phase a flip's own frame count names. `frame` counts from 0, the frame
/// the key press lands on: the ROM's task runs its first case on the next
/// frame, so its frame 1 is this count's frame 0 (docs/regression-m465).
pub fn flip_phase(frame: u8) -> FlipPhase {
    match frame {
        0..=5 => FlipPhase::HoldOld,
        6..=8 => FlipPhase::NewPlate,
        9 => FlipPhase::NewHead,
        // 10..=13: the slide's four steps (60/120/180/240); from 240 on the
        // outgoing page is off screen and the incoming one shows alone — the
        // page is in place, its windows still waiting (`FLIP_FRAMES`).
        n => FlipPhase::Slide((n - 9).min(4)),
    }
}

/// Blit a rectangle of a scratch frame onto the screen, shifted `dx` pixels
/// right: the flip's two page layers are composed off-screen and then stacked
/// (the scratch's key colour — the magenta a page's own draw leaves where no
/// layer paints — is skipped). Pixels inside `skip` (x0, y0, x1, y1) are left
/// alone: the *outgoing* page's layer has its text rows blanked before the
/// flip (`Task_PokeSum_FlipPages` case 1), so the map that slides must not
/// carry them (docs/regression-m1003).
#[allow(clippy::too_many_arguments)]
fn blit_rect(
    fb: &mut FrameBuffer,
    src: &FrameBuffer,
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
    dx: i32,
    skip: Option<(i32, i32, i32, i32)>,
) {
    for y in y0..y0 + h {
        for x in x0..x0 + w {
            if let Some((sx0, sy0, sx1, sy1)) = skip {
                if (sx0..sx1).contains(&x) && (sy0..sy1).contains(&y) {
                    continue;
                }
            }
            let o = ((y * SCREEN_W + x) as usize) * 4;
            let c = [src.data[o], src.data[o + 1], src.data[o + 2], src.data[o + 3]];
            if c[3] == 0 || (c[0], c[1], c[2]) == (255, 0, 255) {
                continue;
            }
            put(fb, x + dx, y, [c[0], c[1], c[2]]);
        }
    }
}

/// The screen in the middle of a page flip: the outgoing page's art under the
/// incoming page's, with the incoming page's header strip and the level line
/// on top — the ROM's two page layers plus BG0's windows. `from`/`to` are the
/// pages the flip walks between, `back` the backward (LEFT) direction and
/// `phase` its own frame.
#[allow(clippy::too_many_arguments)]
pub fn draw_flip(fb:&mut FrameBuffer,species:&str,personality:u32,text:&PageText,from:Page,to:Page,back:bool,frame:u8){
    draw_flip_with_icons(firered_data::IconDb::shared(),fb,species,personality,text,from,to,back,frame);
}

pub fn draw_flip_with_icons(
    icons: &firered_data::IconDb,
    fb: &mut FrameBuffer,
    species: &str,
    personality: u32,
    text: &PageText,
    from: Page,
    to: Page,
    back: bool,
    frame: u8,
) {
    let phase = flip_phase(frame);
    fb.clear(Rgba::new(255, 0, 255, 255));
    match phase {
        FlipPhase::HoldOld | FlipPhase::NewPlate | FlipPhase::NewHead => {
            draw_art(icons, fb, species, personality, from, text.capture_ball, text.is_egg);
        }
        FlipPhase::Slide(k) => {
            // One page's body moves, the other's stays: a forward flip (RIGHT)
            // slides the outgoing page off to the right over the incoming one,
            // a backward flip (LEFT) slides the incoming page in from the right
            // over the outgoing one — both 60 pixels per frame, both leaving
            // the mon's pane where it is (its ring's two columns at x 119..120
            // read at the same place in every slide frame; what does travel
            // with a map is the page's own `2010` line beside it,
            // docs/regression-m1003) and drawing the pictures and the ball as
            // sprites over the composed background.
            let cfg = dotzuki_engine::render_config::RenderConfig::new(
                SCREEN_W as u32,
                SCREEN_H as u32,
            );
            let key = Rgba::new(255, 0, 255, 255);
            let (base, moving, dx) = if back {
                (from, to, 240 - 60 * k as i32)
            } else {
                (to, from, 60 * k as i32)
            };
            draw_art_bg(fb, base, text.is_egg);
            // The HP/EXP bars sit *under* the moving layer (M1003). They are
            // the incoming SKILLS page's own sprites, and the ROM keeps every
            // piece of both bars at its final x for the whole flip: what a
            // flip frame shows of them is whatever the page above leaves
            // uncovered — `PokeSum_ShowSpritesBeforePageFlip` shows them at
            // the flip's first case and `PokeSum_FlipPages_HandleHpExpBarSprites`
            // only runs for `curPageIndex == SKILLS && pageFlipDirection == 0`
            // (docs/regression-m1003).
            if to == Page::Skills && !back {
                draw_skills_hp_bar(fb, text);
                draw_skills_exp_bar(fb, text);
            }
            let mut sliding = FrameBuffer::new(cfg, key);
            draw_art_map(&mut sliding, moving);
            // The *outgoing* page's own layer has its text rows blanked before
            // the flip (`FillBgTilemapBufferRect_Palette0(bg, 0, 0, 0, 30, 2)`
            // and `…(bg, 0, 0, 2, 15, 2)`, `Task_PokeSum_FlipPages` case 1:
            // the page-name/controls rows and the level/nick window's 15
            // columns) — that area stays the incoming page's, so the moving map
            // shows nothing there and the base shows through. The *incoming*
            // page's layer gets its whole map copied in `case 2` instead
            // (`PokeSum_CopyNewBgTilemapBeforePageFlip*`), blanks and all
            // restored, so a backward flip slides that copy whole — its one
            // opaque column at x 112..119 (the pane ring's `2010` cell) rides
            // along and is what the ROM's own frames read at 179/239
            // (docs/regression-m1003).
            let skip = if back { None } else { Some((0, 16, 120, 32)) };
            blit_rect(fb, &sliding, 0, HEAD_H, SCREEN_W, SCREEN_H - HEAD_H, dx, skip);
            // The pane needs no repaint of its own: the moving page's map is
            // empty over it (its columns 0..13 are `0000`), and the one ring
            // cell it does carry — the `2010` line at x 112..119 — is the
            // page's own, not the pane's. Repainting the box from the
            // *incoming* page instead (what the pre-M1003 port did) paints
            // that page's pane pixel over the base's — the one-pixel
            // difference at (25, 98) the ROM's f29..f31 frames showed
            // (docs/regression-m1003).
            draw_art_sprites(icons, fb, species, personality, to, text.capture_ball);
        }
    }
    // A backward flip into the INFO page still shows the outgoing SKILLS
    // page's bars for the press frame and the two after it
    // (`PokeSum_HideSpritesBeforePageFlip` hides them in the flip's first
    // case; the screen keeps them for another frame or two) — they are
    // sprites, so they sit over the outgoing page's art.
    if back && from == Page::Skills && frame <= 2 {
        draw_skills_hp_bar(fb, text);
        draw_skills_exp_bar(fb, text);
    }
    let show_level = to != Page::MovesInfo;
    match phase {
        // The outgoing header strip stays up until the incoming name takes
        // the plate over; the incoming controls come with it (the ROM prints
        // the name and controls strings together, and the progress tiles —
        // whose block carries the plate's own rounded end — swap a group of
        // frames later, so the old page's marker still shows over the new
        // plate). A backward flip prints the name a frame before the controls
        // follow it (docs/regression-m468).
        FlipPhase::HoldOld => {
            draw_head(fb, from, text.is_egg);
            if back && frame == 5 {
                // …and the outgoing progress block (its left ten columns carry
                // the plate's rounded end) stays over the new name.
                draw_page_name(fb, to);
                draw_page_tabs(fb, from);
            }
        }
        FlipPhase::NewPlate => {
            draw_page_name(fb, to);
            draw_page_tabs(fb, from);
            draw_controls(fb, to, text.is_egg);
        }
        _ => draw_head(fb, to, text.is_egg),
    }
    draw_lvl_nick(fb, text, show_level);
}

#[cfg(test)]
mod tests {
    use super::*;
    use dotzuki_engine::render_config::RenderConfig;

    /// A minimal page: two real moves and two empty slots (the ROM's "-" name
    /// with no PP), like the oracle's own mon.
    fn page_text() -> PageText<'static> {
        PageText {
            name: "CHARMANDER",
            level: 12,
            female: Some(false),
            dex_no: "004".into(),
            types: "FIRE".into(),
            type_ids: vec![9],
            ot_name: "RED".into(),
            nature: "HARDY".into(),
            met_place: "PALLET TOWN".into(),
            met_level: 5,
            capture_ball: crate::ball_anim::BallKind::Poke,
            ot_id: 12345,
            item: "NONE".into(),
            hp: 20,
            max_hp: 20,
            stats: [10; 5],
            exp: 100,
            exp_to_next: 50,
            exp_in_level: 10,
            exp_band: 60,
            ability: "BLAZE".into(),
            ability_desc: "Ups FIRE moves in a pinch.".into(),
            moves: vec![
                MoveRow {
                    name: "SCRATCH".into(),
                    cur_pp: 35,
                    max_pp: 35,
                    type_id: 0,
                    power: 40,
                    accuracy: 100,
                    desc: "Hard, pointed, and sharp claws rake the foe.".into(),
                },
                MoveRow {
                    name: "GROWL".into(),
                    cur_pp: 40,
                    max_pp: 40,
                    type_id: 0,
                    power: 0,
                    accuracy: 100,
                    desc: "Growls cutely to reduce the foe's ATTACK.".into(),
                },
                MoveRow {
                    name: "-".into(),
                    cur_pp: 0,
                    max_pp: 0,
                    type_id: 255,
                    power: 0,
                    accuracy: 0,
                    desc: String::new(),
                },
                MoveRow {
                    name: "-".into(),
                    cur_pp: 0,
                    max_pp: 0,
                    type_id: 255,
                    power: 0,
                    accuracy: 0,
                    desc: String::new(),
                },
            ],
            is_egg: false,
            egg_cycles_left: 0,
            extra_move: None,
            move_cursor_row: 0,
            move_cursor_visible: true,
        }
    }

    #[test]
    fn owned_species_art_survives_all_summary_pages_and_flip_frames() {
        let mut palette=vec!["#000000";16];palette[1]="#112233";
        let sprite=|id:&str,kind:&str,size:usize|{let mut pixels=vec![0u8;size*size];for y in size/2-4..size/2+4{for x in size/2-4..size/2+4{pixels[y*size+x]=1;}}serde_json::json!({"id":id,"width":size,"height":size,"resource":{"kind":kind,"target":"STUDIO_SUMMARY_ART"},"frames":[pixels]})};
        let assets=serde_json::json!({"tilesets":[{"id":"summary-draft","palette":palette,"sprites":[sprite("front","battle_front",64),sprite("icon","species_icon",32)]}]}).to_string();
        let images=std::sync::Arc::new(firered_data::studio_graphics::PreviewSprites::from_json(&assets).unwrap());
        let weak=std::sync::Arc::downgrade(&images);
        let icons=firered_data::IconDb::with_preview(&firered_data::Pokedex::load(),Default::default(),images);
        let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);let text=page_text();
        let count=|fb:&FrameBuffer|fb.data.chunks_exact(4).filter(|p|p[..3]==[17,34,51]).count();
        for page in [Page::Info,Page::Skills,Page::Moves,Page::MovesInfo]{
            draw_with_icons(&icons,&mut fb,"STUDIO_SUMMARY_ART",0,&text,page);assert_eq!(count(&fb),64,"summary page {page:?}");
        }
        for (from,to,back) in [(Page::Info,Page::Skills,false),(Page::Skills,Page::Moves,false),(Page::Moves,Page::Skills,true),(Page::Skills,Page::Info,true)]{
            for frame in 0..16{draw_flip_with_icons(&icons,&mut fb,"STUDIO_SUMMARY_ART",0,&text,from,to,back,frame);assert_eq!(count(&fb),64,"flip {from:?} {to:?} frame {frame}");}
        }
        draw(&mut fb,"STUDIO_SUMMARY_ART",0,&text,Page::Info);assert_eq!(count(&fb),0);
        drop(icons);assert!(weak.upgrade().is_none());
    }

    #[test]
    fn all_egg_hatch_messages_fit_the_original_right_pane() {
        for cycles in [0,5,6,10,11,40,41,255] {
            let mut text=page_text();text.is_egg=true;text.egg_cycles_left=cycles;
            let mut fb=FrameBuffer::new(RenderConfig::new(320,160),Rgba::BLACK);
            draw_values(&mut fb,&text,Page::Info);
            for y in 61..105 {for x in 240..320 {
                let o=(y*320+x)*4;assert_eq!(&fb.data[o..o+3],&[0,0,0],"hatch message clipped for cycles {cycles}");
            }}
            assert!((61..75).any(|y|(127..160).any(|x|{let o=(y*320+x)*4;fb.data[o..o+3]!=[0,0,0]})),"hatch text starts in the egg window, not the normal value column");
        }
        assert_eq!(sm::page_egg_map().len(),sm::page_info_map().len());
        assert_ne!(sm::page_egg_map(),sm::page_info_map());
    }

    fn render(page: Page) -> FrameBuffer {
        let text = page_text();
        let mut fb = FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::BLACK);
        draw(&mut fb, "CHARMANDER", 0, &text, page);
        fb
    }

    /// M858: the KNOWN MOVES page prints the ROM's own move names
    /// (`gMoveNames`) — the identifier the engine carries at that slot would
    /// come out without its separators, since the font has no `_` glyph.  Each
    /// row's own band is the test: the identifier and the printed name must
    /// render to the same pixels, and two different names must not.
    #[test]
    fn the_moves_page_prints_the_roms_move_names() {
        fn render_row(name: &str) -> FrameBuffer {
            let mut text = page_text();
            text.moves[0].name = name.to_string();
            let mut fb = FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::BLACK,
            );
            draw(&mut fb, "CHARMANDER", 0, &text, Page::Moves);
            fb
        }
        fn row_diff(a: &FrameBuffer, b: &FrameBuffer) -> usize {
            // The first row sits at (163, 21) and is 14 px tall; the PP figures
            // are on the row band's second half and do not move.
            let mut n = 0;
            for y in 21..31usize {
                for x in 163..SCREEN_W as usize {
                    let o = (y * SCREEN_W as usize + x) * 4;
                    if a.data[o..o + 4] != b.data[o..o + 4] {
                        n += 1;
                    }
                }
            }
            n
        }
        for (identifier, printed) in [
            ("TAIL_WHIP", "TAIL WHIP"),
            ("CONVERSION_2", "CONVERSION 2"),
            ("DOUBLE_EDGE", "DOUBLE-EDGE"),
            ("SAND_ATTACK", "SAND-ATTACK"),
        ] {
            assert_eq!(
                row_diff(&render_row(identifier), &render_row(printed)),
                0,
                "{identifier} prints as {printed}"
            );
        }
        assert!(
            row_diff(&render_row("TAIL_WHIP"), &render_row("TAILXWHIP")) > 0,
            "different names still differ"
        );
    }

    fn px(fb: &FrameBuffer, x: i32, y: i32) -> [u8; 3] {
        let o = (y * SCREEN_W as i32 + x) as usize * 4;
        [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
    }

    /// M464: the lilac field is a layer *under* the page's tilemap, so it
    /// shows through the map's transparent cells — the pane's cut bottom-left
    /// corner, the right window's stepped one on the moves page, the info and
    /// skills pages' own bottom-left pixel, and the skills map's stray pixel
    /// in the pane's bottom border (which the map itself carries).
    #[test]
    fn the_field_shows_through_the_maps_transparent_cells() {
        let moves = render(Page::Moves);
        assert_eq!(px(&moves, 0, 99), [206, 173, 239], "pane corner");
        assert_eq!(px(&moves, 119, 159), [206, 173, 239], "right window's corner");
        // The two-tone band: even rows are the light shade.
        assert_eq!(px(&moves, 5, 120), [231, 206, 255]);
        assert_eq!(px(&moves, 5, 121), [206, 173, 239]);
        assert_eq!(px(&render(Page::Info), 0, 159), [206, 173, 239], "info page corner");
        let skills = render(Page::Skills);
        assert_eq!(px(&skills, 0, 159), [206, 173, 239], "skills page corner");
        assert_eq!(px(&skills, 25, 98), [123, 131, 148], "the skills map's own stray pixel");
    }

    /// M464: an empty slot prints "PP--" at the u8-wrapped offset 45 of the
    /// right pane — screen 205, one pixel left of the two-digit column: the
    /// dashes' ink runs 205..209 and 211..215 with their shadows at 210/216.
    #[test]
    fn the_empty_slot_prints_its_dashes_one_pixel_left() {
        let fb = render(Page::Moves);
        // The second empty slot's row (i = 3): PP at y 116, ink row 122.
        for x in [205, 206, 207, 208, 209, 211, 212, 213, 214, 215] {
            assert_eq!(px(&fb, x, 122), [32, 32, 32], "dash ink at {x}");
        }
        assert_eq!(px(&fb, 204, 122), [32, 32, 32], "the PP ligature's own stem");
        for x in [210, 216] {
            assert_eq!(px(&fb, x, 122), [222, 222, 222], "dash shadow at {x}");
        }
        assert_eq!(px(&fb, 217, 122), [246, 255, 255], "nothing past the pair");
        // The shadow row runs under the whole pair, one pixel past its end.
        for x in 205..=216 {
            assert_eq!(px(&fb, x, 123), [222, 222, 222], "dash shadow row at {x}");
        }
    }

    /// A flip frame count that names `phase` (the tests work in phases).
    fn flip_frame_of(phase: FlipPhase) -> u8 {
        (0..FLIP_FRAMES)
            .find(|f| flip_phase(*f) == phase)
            .unwrap_or(FLIP_FRAMES - 1)
    }

    fn flip_frame(from: Page, to: Page, back: bool, phase: FlipPhase) -> FrameBuffer {
        let text = page_text();
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        draw_flip(&mut fb, "CHARMANDER", 0, &text, from, to, back, flip_frame_of(phase));
        fb
    }

    /// M465: the flip's own frame count maps onto the ROM's task cases (its
    /// frame 1 is this count's 0).
    #[test]
    fn the_flip_phases_follow_the_roms_frame_count() {
        assert_eq!(flip_phase(0), FlipPhase::HoldOld);
        assert_eq!(flip_phase(5), FlipPhase::HoldOld);
        assert_eq!(flip_phase(6), FlipPhase::NewPlate);
        assert_eq!(flip_phase(8), FlipPhase::NewPlate);
        assert_eq!(flip_phase(9), FlipPhase::NewHead);
        assert_eq!(flip_phase(10), FlipPhase::Slide(1));
        assert_eq!(flip_phase(12), FlipPhase::Slide(3));
        assert_eq!(flip_phase(13), FlipPhase::Slide(4), "the outgoing page is off");
        assert_eq!(flip_phase(20), FlipPhase::Slide(4));
        assert_eq!(FLIP_FRAMES, 21, "the windows print on the 22nd frame");
    }

    /// M858: the picked-move page's fifth row ("the move being learned") goes
    /// through the same name printer as the four slots — the ROM's own
    /// spelling, so a two-word move keeps its space.  The row at (163, 133) is
    /// the test; the CANCEL row's place is taken by the move here.
    #[test]
    fn the_select_move_page_prints_the_roms_move_names() {
        fn row_frame(name: &str) -> FrameBuffer {
            let mut text = page_text();
            text.extra_move = Some(MoveRow {
                name: name.to_string(),
                cur_pp: 30,
                max_pp: 30,
                type_id: 0,
                power: 0,
                accuracy: 100,
                desc: String::new(),
            });
            text.move_cursor_row = 4;
            text.move_cursor_visible = false;
            let mut fb = FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::BLACK,
            );
            draw(&mut fb, "CHARMANDER", 0, &text, Page::MovesInfo);
            fb
        }
        fn row_diff(a: &FrameBuffer, b: &FrameBuffer) -> usize {
            let mut n = 0;
            for y in 133..143usize {
                for x in 163..SCREEN_W as usize {
                    let o = (y * SCREEN_W as usize + x) * 4;
                    if a.data[o..o + 4] != b.data[o..o + 4] {
                        n += 1;
                    }
                }
            }
            n
        }
        for (identifier, printed) in [
            ("TAIL_WHIP", "TAIL WHIP"),
            ("CONVERSION_2", "CONVERSION 2"),
            ("DOUBLE_EDGE", "DOUBLE-EDGE"),
        ] {
            assert_eq!(
                row_diff(&row_frame(identifier), &row_frame(printed)),
                0,
                "{identifier} prints as {printed}"
            );
        }
        assert!(
            row_diff(&row_frame("TAIL_WHIP"), &row_frame("TAILXWHIP")) > 0,
            "different names still differ"
        );
    }

    /// M470: `PSS_MODE_SELECT_MOVE` prints the move being learned in the
    /// fifth slot (the CANCEL row's place, `PokeSum_PrintMoveName(4)`) and
    /// the picked-move cursor can reach it.
    #[test]
    fn the_select_move_page_carries_its_fifth_slot() {
        let render = |extra: bool, row: usize| {
            let mut text = page_text();
            if extra {
                text.extra_move = Some(MoveRow {
                    name: "CUT".into(),
                    cur_pp: 30,
                    max_pp: 30,
                    type_id: 0,
                    power: 50,
                    accuracy: 95,
                    desc: "Cuts the foe.".into(),
                });
            }
            text.move_cursor_row = row;
            let mut fb = FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::BLACK,
            );
            draw(&mut fb, "CHARMANDER", 0, &text, Page::MovesInfo);
            fb
        };
        let plain = render(false, 0);
        let fifth = render(true, 4);
        // The fifth row's own type chip sits at (123, 133) — the CANCEL row
        // carries none.
        assert_ne!(px(&fifth, 124, 134), px(&plain, 124, 134), "the fifth chip");
        // …and the cursor's frame follows onto that row (its halves are the
        // 64x32 pieces at y 18 + 28*row).
        let on_third = render(true, 3);
        // (the cursor's halves are hollow 64x32 frames: the third row's top
        // edge sits at y 102, the fifth's at 130, so this pixel is on the
        // fifth's own border.)
        let framed = |fb: &FrameBuffer| px(fb, 132, 131);
        assert_ne!(framed(&on_third), framed(&fifth), "the cursor moved");
    }

    /// M475: an unhatched EGG's INFO page prints "No data" for the level
    /// line, "{A_BUTTON}CANCEL" alone for the controls (there are no pages to
    /// walk), the hatch-time line in the right pane and the egg's own memo —
    /// the genre-unique bits of `PrintInfoPage`'s egg branch.
    #[test]
    fn the_egg_page_prints_its_own_lines() {
        let render = |cent| {
            let mut text = page_text();
            text.is_egg = true;
            text.egg_cycles_left = cent;
            let mut fb = FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::BLACK,
            );
            draw(&mut fb, "EGG", 0, &text, Page::Info);
            fb
        };
        let almost = render(5);
        let long = render(60);
        // The hatch line differs between the two ends of the table (compare
        // the whole band: the two strings share their first glyph's shape).
        let band = |fb: &FrameBuffer| -> Vec<[u8; 3]> {
            (61..103)
                .flat_map(|y| (167..240).map(move |x| (x, y)))
                .map(|(x, y)| px(fb, x, y))
                .collect()
        };
        assert_ne!(band(&almost), band(&long), "the hatch-time line follows the cycles");
        // "No data" sits where the level line would be.
        assert_ne!(px(&almost, 45, 22), [0, 0, 0], "the No data line");
        // The controls strip lost the PAGE hint: its left half is plain blue.
        assert_eq!(px(&almost, 165, 8), [0, 123, 198], "no PAGE keypad");
    }

    /// M465: a page flip slides one page's background over the other's — the
    /// outgoing one rightwards on a forward flip, the incoming one in from the
    /// right on a backward flip, 60 pixels a step — and both keep the mon's
    /// pane where it is (the pane's own box is rows 16..99 up to x 120, so the
    /// two background layers only show outside it).
    #[test]
    fn the_flip_slides_one_page_over_the_other() {
        let info = render(Page::Info);
        let skills = render(Page::Skills);
        // Forward: INFO slides right over SKILLS — the info page's own pixels
        // land 60 to the right, with the skills field still filling the left.
        let fwd = flip_frame(Page::Info, Page::Skills, false, FlipPhase::Slide(1));
        assert_eq!(px(&fwd, 60, 120), px(&info, 0, 120), "the memo box, slid");
        assert_eq!(px(&fwd, 59, 120), px(&skills, 59, 120), "the incoming field");
        // Backward: INFO slides in from the right over SKILLS at +180 first.
        let back = flip_frame(Page::Skills, Page::Info, true, FlipPhase::Slide(1));
        assert_eq!(px(&back, 180, 120), px(&info, 0, 120), "the memo box, 180 out");
        assert_eq!(px(&back, 179, 120), px(&skills, 179, 120), "the outgoing field");
        // The pane does not slide: a mid-pane pixel comes from the pane's own
        // layer in both directions (the map's copy of the ring is a shade
        // under the hand-drawn one, and wins where it is opaque).
        for fb in [&fwd, &back] {
            assert_eq!(px(fb, 119, 60), px(&info, 119, 60), "pane's right ring");
            assert_eq!(px(fb, 1, 60), px(&info, 1, 60), "pane's left ring");
        }
    }

    /// M1003: the HP/EXP bars are the incoming SKILLS page's own sprites and
    /// sit *under* whichever page is moving over them. The ROM never slides a
    /// bar's pieces into place — `PokeSum_ShowSpritesBeforePageFlip` shows
    /// them all at the flip's first case (each already at its final x, which
    /// `PokeSum_SetHpExpBarCoordsFullLeft`/`FullRight` set before the flip) and
    /// `PokeSum_FlipPages_HandleHpExpBarSprites` only runs for
    /// `curPageIndex == SKILLS && pageFlipDirection == 0` — so a flip frame
    /// shows exactly what the page above leaves uncovered. The pre-M1003 port
    /// drew the pieces on top instead (two of them on the slide's first
    /// frame), which cost 25 px of the HP row at the outgoing page's edge and
    /// the EXP bar's whole tail on the third.
    #[test]
    fn the_page_flip_leaves_the_bars_under_the_moving_page() {
        let info = render(Page::Info);
        let skills = render(Page::Skills);
        // Forward, one step in: INFO sits 60 to the right, so its own x 120
        // lands at 180 and owns the HP row from there on — the bar's pieces
        // are underneath, not over them.
        let fwd1 = flip_frame(Page::Info, Page::Skills, false, FlipPhase::Slide(1));
        assert_eq!(px(&fwd1, 180, 33), px(&info, 120, 33), "the outgoing page's edge");
        assert_eq!(px(&fwd1, 190, 36), px(&info, 130, 36), "…and further in");
        // Its third step (INFO at 180) covers the EXP bar from x 180 on: the
        // old port drew the bar's whole tail over it (379 px, the band the
        // oracle used to report without gating). Left of that edge the bar
        // itself is up, exactly as the settled page draws it.
        let fwd3 = flip_frame(Page::Info, Page::Skills, false, FlipPhase::Slide(3));
        assert_eq!(px(&fwd3, 190, 131), px(&info, 10, 131), "the EXP row's covered half");
        assert_eq!(px(&fwd3, 170, 131), px(&skills, 170, 131), "…and its own half");
        // Backward, on the other hand, the incoming page's layer is the one
        // its map was just copied into — blanks restored — so the moving map
        // slides *whole*, window rows and pane ring included: its own x 119
        // (the ring's single opaque column) rides along and is what shows at
        // 179 (step 3) and 239 (step 2). Blanking those rows here would put
        // the outgoing page's plate back (M1003's f30/f31).
        let back2 = flip_frame(Page::Skills, Page::Info, true, FlipPhase::Slide(2));
        assert_eq!(px(&back2, 239, 20), px(&info, 119, 20), "the ring at 239");
        let back3 = flip_frame(Page::Skills, Page::Info, true, FlipPhase::Slide(3));
        assert_eq!(px(&back3, 179, 20), px(&info, 119, 20), "the ring at 179");
    }
}
