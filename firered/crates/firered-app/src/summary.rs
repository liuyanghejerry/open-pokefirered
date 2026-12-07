//! The summary screen (src/pokemon_summary_screen.c). The page's own BG
//! tilemap carries its panels and their printed labels; this module draws
//! that screen and, on top of it, the values the ROM prints at runtime.

#[path = "summary_sprites.rs"]
pub(crate) mod sprites;
#[path = "summary_memo.rs"]
pub(crate) mod memo;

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

fn put_ui(fb: &mut FrameBuffer,x:i32,y:i32,c:[u8;3]) {
    put(fb,x,y,crate::studio_ui::summary().map(|style|style.colour(c)).unwrap_or(c));
}

/// The page's tilemap screen: every cell of the 30x20 window, its 4bpp tile
/// from the sheet and the palette bank the map's entry names. Each page ships
/// its own map (`gSummaryScreen_Page{Info,Skills,Moves}_Tilemap`).
pub fn draw_background(fb: &mut FrameBuffer, page: Page) {
    draw_background_palette(fb,page,false);
}

fn draw_background_palette(fb: &mut FrameBuffer, page: Page, shiny: bool) {
    let map = match page {
        Page::Info => sm::page_info_map(),
        Page::Skills => sm::page_skills_map(),
        Page::Moves | Page::MovesInfo => sm::page_moves_map(),
    };
    blit_map_palette(fb, map, shiny);
}

/// One page's tilemap, cell by cell (colour 0 of a BG tile is transparent).
fn blit_map(fb: &mut FrameBuffer, map: &[u8]) {
    blit_map_palette(fb,map,false);
}

fn blit_map_palette(fb: &mut FrameBuffer, map: &[u8], shiny: bool) {
    let tiles = sm::bg_tiles();
    let pal = sm::bg_pal();
    let style = crate::studio_ui::summary();
    let pal_lut: [[u8; 4]; 256] = std::array::from_fn(|i| {
        let c = i * 4;
        if c + 3 < pal.len() {
            let rgb = [pal[c], pal[c + 1], pal[c + 2]];
            let mapped = style.map(|s| s.colour(rgb)).unwrap_or(rgb);
            [mapped[0], mapped[1], mapped[2], 255]
        } else {
            [0, 0, 0, 0]
        }
    });
    let fast = fb.width >= SCREEN_W as u32 && fb.height >= SCREEN_H as u32;
    let stride = fb.width as usize * 4;
    for ty in 0..sm::SCREEN_TILES_H {
        for tx in 0..sm::SCREEN_TILES_W {
            let (index, hflip, vflip, bank) = sm::entry(map, tx, ty);
            // Original palette uploads change only BG banks0/1; OBJ and the
            // other BG palettes keep their independent source colours.
            let bank = if shiny {
                match bank {
                    0 => 6,
                    1 => 5,
                    _ => bank,
                }
            } else {
                bank
            };
            let tile_base = index * 64;
            if tile_base + 64 > tiles.len() {
                continue;
            }
            let tile_slice = &tiles[tile_base..tile_base + 64];
            if tile_slice == [0u8; 64] {
                continue;
            }
            let bank_base = bank * 16;
            for y in 0..TILE {
                let sy = if vflip { TILE - 1 - y } else { y } as usize;
                let py = ty as i32 * TILE + y;
                if fast {
                    let row_base = py as usize * stride + (tx * TILE as usize) * 4;
                    let dst_span = &mut fb.data[row_base..row_base + 8 * 4];
                    for (x, dst) in dst_span.chunks_exact_mut(4).enumerate() {
                        let sx = if hflip { 7 - x } else { x };
                        let nib = tile_slice[sy * 8 + sx] as usize;
                        if nib == 0 {
                            continue;
                        }
                        let rgba = pal_lut[bank_base + nib];
                        if rgba[3] != 0 {
                            dst.copy_from_slice(&rgba);
                        }
                    }
                } else {
                    for x in 0..TILE {
                        let sx = if hflip { TILE - 1 - x } else { x } as usize;
                        let nib = tile_slice[sy * 8 + sx] as usize;
                        if nib == 0 {
                            continue;
                        }
                        let rgba = pal_lut[bank_base + nib];
                        if rgba[3] != 0 {
                            put(fb, tx as i32 * TILE + x, py, [rgba[0], rgba[1], rgba[2]]);
                        }
                    }
                }
            }
        }
    }
}

/// The mon's front picture (`PokeSum_CreateMonPicSprite`: the 64x64 art
/// centred on the sprite's own (60, 65), drawn h-flipped unless the species
/// is one of the few that face the other way, `IsMonSpriteNotFlipped`).
fn draw_mon_pic(fb: &mut FrameBuffer, species: &str, personality: u32, shiny: bool, pose: sprites::PortraitPose) {
    draw_mon_pic_with_icons(firered_data::IconDb::shared(),fb,species,personality,shiny,pose);
}
fn draw_mon_pic_with_icons(icons:&firered_data::IconDb,fb: &mut FrameBuffer, species: &str, personality: u32, shiny: bool, pose: sprites::PortraitPose) {
    let Some(art) = icons.front_for(species, personality) else { return };
    let shiny_art = if shiny { firered_data::battle_bg::tint_shiny(species,&art) } else { None };
    let art = shiny_art.as_deref().unwrap_or(&art);
    let (cx, cy) = crate::studio_ui::summary().map(|s|(s.portrait.x+32,s.portrait.y+32)).unwrap_or((60,65));
    let (cx,cy)=(cx+i32::from(pose.x),cy+i32::from(pose.y));
    for y in 0..64i32 {
        for x in 0..64i32 {
            let sx = if sprites::no_flip(species) { x } else { 63 - x };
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
#[derive(Clone, Debug)]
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
fn draw_mon_icon(fb:&mut FrameBuffer,species:&str,personality:u32) {
    draw_mon_icon_with_icons(firered_data::IconDb::shared(),fb,species,personality);
}
fn draw_mon_icon_with_icons(icons: &firered_data::IconDb, fb: &mut FrameBuffer, species: &str, personality: u32) {
    let Some(art) = icons.icon_for(species, personality) else { return };
    for y in 0..32i32 {
        for x in 0..32i32 {
            let sx = if sprites::no_flip(species) { x } else { 31 - x };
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
#[derive(Clone, Debug)]
pub struct PageText<'a> {
    pub in_battle: bool,
    pub mode: crate::summary_move_details::Mode,
    pub name: &'a str,
    /// BufferMonInfo speciesNameStrBuf; distinct from the header nickname.
    pub species_name: String,
    pub level: u8,
    /// Some(true) = female, Some(false) = male, None = genderless.
    pub female: Option<bool>,
    /// Native IsMonShiny: portrait palette and star (icons stay ordinary).
    pub shiny: bool,
    /// Original MON_DATA_POKEBALL item ID; eggs always display the default.
    pub pokeball: u8,
    /// Current sprite callback offset, independent of cached BG/window text.
    pub portrait_pose: sprites::PortraitPose,
    /// Normal-Mon memo; eggs have their separate source origin flow.
    pub trainer_memo: Option<memo::Memo>,
    /// Original Summary AILMENT_* result; NONE=0 through FNT=7.
    pub status_ailment: u8,
    /// Raw marking byte; the four visible flags use its low nibble.
    pub markings: u8,
    /// Raw MON_DATA_POKERUS, preserving strain and remaining days.
    pub pokerus: u8,
    /// The six right-pane values (`PrintMonInfo`'s rows): the dex number as
    /// the ROM prints it, the name, the types, the OT id and the held item
    /// (or "NONE"). `ot_name` is empty when the engine has none for the mon.
    pub dex_no: String,
    pub types: String,
    /// The mon's type ids (TYPE_* order) for the right pane's chips.
    pub type_ids: Vec<u8>,
    pub ot_name: String,
    pub ot_female: Option<bool>,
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
    /// its hatch-time line and the egg's own memo, the level line is blank
    /// and the page cannot be flipped.
    pub is_egg: bool,
    /// Cycles left before it hatches — the ROM keeps them in the egg's
    /// friendship field; the hatch-time line's thresholds are 5/10/40.
    pub egg_cycles_left: u8,
    pub egg_origin: firered_data::summary_egg::EggOrigin,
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
    pub move_swap_row: Option<usize>,
    pub hm_warning:bool,
    pub move_detail_row:Option<usize>,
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
fn draw_ball_mark(fb: &mut FrameBuffer, text: &PageText) {
    let art = firered_data::battle_balls::frame(sprites::ball_art(text.pokeball, text.is_egg), 0);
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
    // BG palette0 indices2/6. Preserve the original indexed PNG's RGB8
    // values instead of replacing them with differently rounded hand colors.
    let pal=sm::bg_pal();
    let khaki=[pal[8],pal[9],pal[10]];
    let edge=[pal[24],pal[25],pal[26]];
    // The plate runs ten pixels past its 13-tile window (the ROM's frame
    // reads khaki out to x=113, measured, docs/regression-m453).
    for y in 0..16 {
        for x in 0..114 {
            let _ = y.min(15 - y);
            let c = if y == 15 { edge } else { khaki };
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
        // sLevelNickTextColors[1]={0,1,2}, using text_header.pal:
        // white foreground and grey98 shadow in the original RGB8 palette.
        Rgba::new(255, 255, 255, 255),
        Rgba::new(98, 98, 98, 255),
        0,
        None, // the cell fill is not our art's shade 3 (see the notes)
    );
}

/// The page controls strip (`POKESUM_WIN_CONTROLS`: (152, 0), 11x2 tiles):
/// a blue field carrying the page-flip hint and the way out, printed in white
/// with the menu's grey shadow (measured off the ROM's frame,
/// docs/regression-m453).
fn draw_controls(fb: &mut FrameBuffer, page: Page, is_egg: bool, in_battle:bool) {
    let pal=sm::bg_pal();
    let blue=[pal[4],pal[5],pal[6]]; // BG palette0 index1.
    // The ROM's own frame carries the blue two pixels left of the window's
    // content (measured), so the strip starts at 150.
    for y in 0..16 {
        for x in 150..240 {
            put(fb, x, y, blue);
        }
    }
    let white = Rgba::new(255, 255, 255, 255);
    let shadow = Rgba::new(98, 98, 98, 255); // text_header.pal index2.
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
            crate::battle::draw_text_small(fb, 206, 0, "CANCEL", white, shadow);
        }
        Page::Info => {
            draw_keypad(fb, firered_data::summary::KEYPAD_RIGHT, 165, 0);
            crate::battle::draw_text_small(fb, 173, 0, "PAGE", white, shadow);
            draw_keypad(fb, firered_data::summary::KEYPAD_A, 198, 0);
            crate::battle::draw_text_small(fb, 206, 0, "CANCEL", white, shadow);
        }
        // "{DPAD_LEFTRIGHT}PAGE" = 8+20 = 28 px -> starts at 152 + 84 - 28 = 208.
        Page::Skills => {
            draw_keypad(fb, firered_data::summary::KEYPAD_LEFTRIGHT, 208, 0);
            crate::battle::draw_text_small(fb, 216, 0, "PAGE", white, shadow);
        }
        // "{DPAD_LEFT}PAGE {A_BUTTON}DETAIL": 8 + 20 + 5 + 8 + 28 = 69 px
        // ("DETAIL" is a letter narrower than "CANCEL" — T and I are 4-pixel
        // glyphs), so the string starts at 152 + 84 - 69 = 167.
        Page::Moves => {
            draw_keypad(fb, firered_data::summary::KEYPAD_LEFT, 167, 0);
            crate::battle::draw_text_small(fb, 175, 0, "PAGE", white, shadow);
            draw_keypad(fb, firered_data::summary::KEYPAD_A, 200, 0);
            crate::battle::draw_text_small(fb, 208, 0, "DETAIL", white, shadow);
        }
        // "{DPAD_UPDOWN}PICK {A_BUTTON}SWITCH" on the picked-move page
        // (`gText_PokeSum_Controls_PickSwitch`): 8 + PICK(19) + space(5) +
        // 8 + SWITCH(28) = 68 pixels, so the string starts at 152 + 84 - 68 = 168.
        Page::MovesInfo if in_battle => {
            draw_keypad(fb, firered_data::summary::KEYPAD_UPDOWN, 209, 0);
            crate::battle::draw_text_small(fb,217,0,"PICK",white,shadow);
        }
        Page::MovesInfo => {
            draw_keypad(fb, firered_data::summary::KEYPAD_UPDOWN, 168, 0);
            crate::battle::draw_text_small(fb, 176, 0, "PICK", white, shadow);
            draw_keypad(fb, firered_data::summary::KEYPAD_A, 200, 0);
            crate::battle::draw_text_small(fb, 208, 0, "SWITCH", white, shadow);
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
fn draw_page_tabs(fb: &mut FrameBuffer, page: Page, is_egg: bool) {
    let art = match page {
        Page::Info if is_egg => firered_data::summary::page_progress_egg(),
        Page::Info => firered_data::summary::page_progress(),
        Page::Skills => firered_data::summary::page_progress_skills(),
        Page::Moves => firered_data::summary::page_progress_moves(),
        Page::MovesInfo => firered_data::summary::page_progress_moves_info(),
    };
    draw_progress_art(fb, art);
}

fn draw_progress_art(fb: &mut FrameBuffer, art: &[u8]) {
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
    draw_lvl_nick_named(fb, text, text.name, show_level);
}

fn draw_lvl_nick_named(fb: &mut FrameBuffer, text: &PageText, name: &str, show_level: bool) {
    // PrintMonLevelNickOnWindow2 clears the window for an egg. Its `str`
    // argument (gText_PokeSum_NoData) is unused; no text is rendered.
    if text.is_egg {
        return;
    }
    // The ROM prints `levelStrBuf` = gText_Lv ("{LV_2}", one 10-pixel
    // ligature glyph) followed by the level's digits (BufferMonInfo,
    // PrintMonLevelNickOnWindow2) — except on the picked-move page, which
    // leaves the level off and keeps the nickname.
    if show_level {
        let mut codes = [0u16; 6];
        codes[0] = firered_data::font::LV_GLYPH;
        let mut len = 1usize;
        let mut lv_buf = [0u8; 4];
        let lv_len = {
            let mut cursor = std::io::Cursor::new(&mut lv_buf[..]);
            let _ = std::io::Write::write_fmt(&mut cursor, format_args!("{}", text.level));
            cursor.position() as usize
        };
        let lv_str = std::str::from_utf8(&lv_buf[..lv_len]).unwrap_or("");
        firered_data::font::LatinFont::for_each_code(lv_str, |c| {
            if len < codes.len() {
                codes[len] = c;
                len += 1;
            }
        });
        crate::battle::draw_glyph_run(
            fb,
            4,
            18,
            &codes[..len],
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
        name,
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
    draw_memo_with_override(fb, text, None);
}

fn draw_memo_with_override(fb: &mut FrameBuffer, text: &PageText, memo_override: Option<&memo::Memo>) {
    if let Some(memo) = memo_override.or(text.trainer_memo.as_ref()) {
        for (row,codes) in memo.lines(&text.nature).iter().enumerate() {
            crate::battle::draw_glyph_run(fb,8,115+row as i32*14,codes,INK,SHADOW,0,None);
        }
        return;
    }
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
    let right63 = |s: &str| 63 - s.len() as i32 * 6;
    let right27 = |s: &str| 27 - s.len() as i32 * 6;
    let mut buf = [0u8; 24];
    let hp_len = {
        let mut c = std::io::Cursor::new(&mut buf[..]);
        let _ = std::io::Write::write_fmt(&mut c, format_args!("{}/{}", text.hp, text.max_hp));
        c.position() as usize
    };
    let hp = std::str::from_utf8(&buf[..hp_len]).unwrap_or("");
    crate::battle::draw_text_filled(fb, 160 + 14 + right63(hp), 20, hp, INK, SHADOW, 0, None);
    let rows = [22, 35, 48, 61, 74];
    for (i, y) in rows.iter().enumerate() {
        let len = {
            let mut c = std::io::Cursor::new(&mut buf[..]);
            let _ = std::io::Write::write_fmt(&mut c, format_args!("{}", text.stats[i]));
            c.position() as usize
        };
        let s = std::str::from_utf8(&buf[..len]).unwrap_or("");
        crate::battle::draw_text_filled(
            fb,
            160 + 50 + right27(s),
            16 + y,
            s,
            INK,
            SHADOW,
            0,
            None,
        );
    }
    let exp_len = {
        let mut c = std::io::Cursor::new(&mut buf[..]);
        let _ = std::io::Write::write_fmt(&mut c, format_args!("{}", text.exp));
        c.position() as usize
    };
    let exp = std::str::from_utf8(&buf[..exp_len]).unwrap_or("");
    crate::battle::draw_text_filled(fb, 160 + 15 + right63(exp), 103, exp, INK, SHADOW, 0, None);
    let next_len = {
        let mut c = std::io::Cursor::new(&mut buf[..]);
        let _ = std::io::Write::write_fmt(&mut c, format_args!("{}", text.exp_to_next));
        c.position() as usize
    };
    let next = std::str::from_utf8(&buf[..next_len]).unwrap_or("");
    crate::battle::draw_text_filled(
        fb,
        160 + 15 + right63(next),
        116,
        next,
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
/// else red. All nine are native OBJs. INFO→SKILLS keeps them at their final
/// x behind the outgoing page; MOVES→SKILLS moves every x left60 per VBlank.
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
            Rgba::new(GREY.0[0], GREY.0[1], GREY.0[2], 255),
            Rgba::new(GREY.1[0], GREY.1[1], GREY.1[2], 255),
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
fn draw_move_cursor(fb:&mut FrameBuffer,text:&PageText) {
    // The cursor marks the picked row (`CreateMoveSelectionCursorObjs`: the
    // two 64x32 halves centred at (152, pos*28+34) and (216, ...)); while a
    // move is held for a swap it blinks.
    draw_move_selection_cursors(fb, text.move_cursor_row, text.move_cursor_visible, None);
}

/// The four native cursor OBJs. Blue halves have subpriorities 2/3 and stay
/// behind red halves 0/1, including the four-row overlap between neighbours.
pub(crate) fn draw_move_selection_cursors(
    fb: &mut FrameBuffer,
    red_row: usize,
    red_visible: bool,
    blue: Option<(usize, bool)>,
) {
    if let Some((row, true)) = blue {
        draw_move_cursor_pair(fb, row, true);
    }
    if red_visible {
        draw_move_cursor_pair(fb, red_row, false);
    }
}

fn draw_move_cursor_pair(fb: &mut FrameBuffer, row: usize, blue: bool) {
    let y = 18 + row as i32 * 28;
    for (left, x) in [(true, 120), (false, 184)] {
        let art = firered_data::summary::move_cursor_frame(left, blue);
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
}

fn draw_moves_info_page(fb: &mut FrameBuffer, text: &PageText) {
    draw_move_rows(fb, text);
    draw_move_cursor(fb,text);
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
    draw_move_detail_values(
        fb,
        move_row(text, text.move_detail_row.unwrap_or(text.move_cursor_row)),
        text.hm_warning,
    );
}

fn draw_move_detail_values(fb: &mut FrameBuffer, row: Option<&MoveRow>, hm_warning: bool) {
    // The box's own values (`PrintSelectedMoveStats`): the window sits at
    // (0, 56), so its (57, 1) / (57, 15) / (7, 42) land on screen rows 57,
    // 71 and 98 — the power and accuracy as three-character fields, the
    // description with the game's own line breaks (14 pixels apart).
    if hm_warning {
        crate::battle::draw_text_lines(fb,7,98,"HM moves can't be\nforgotten now.",INK,SHADOW,14);
        return;
    }
    match row {
        Some(row) if row.max_pp > 0 => {
            crate::battle::draw_text_filled(
                fb,
                57,
                57,
                &if row.power <= 1 { "---".to_string() } else { format!("{:>3}", row.power) },
                INK,
                SHADOW,
                0,
                None,
            );
            crate::battle::draw_text_filled(
                fb,
                57,
                71,
                &if row.accuracy == 0 { "---".to_string() } else { format!("{:>3}", row.accuracy) },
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

#[derive(Clone, Debug)]
struct DetailsRows {
    moves: Vec<MoveRow>,
    extra_move: Option<MoveRow>,
    details: bool,
}

impl DetailsRows {
    fn from_text(text: &PageText, details: bool) -> Self {
        Self { moves: text.moves.clone(), extra_move: if details { text.extra_move.clone() } else { None }, details }
    }

    fn draw(&self, fb: &mut FrameBuffer, live: &PageText) {
        let mut text = live.clone();
        text.moves = self.moves.clone();
        text.extra_move = self.extra_move.clone();
        draw_move_rows(fb, &text);
        if self.details && self.extra_move.is_none() {
            crate::battle::draw_text_filled(fb, 163, 133, "CANCEL", Rgba::new(32,32,32,255), Rgba::new(222,222,222,255), 0, None);
        }
    }
}

#[derive(Clone, Debug, Default)]
struct DetailsBottom {
    row: Option<MoveRow>,
    hm_warning: bool,
}

impl DetailsBottom {
    fn from_text(text: &PageText) -> Self {
        // The printer uses logical sMoveSelectionCursorPos. The old
        // controller's move_detail_row is only a committed-page workaround.
        Self { row: move_row(text, text.move_cursor_row).cloned(), hm_warning: text.hm_warning }
    }
}

#[derive(Clone, Debug)]
struct DetailsNickname {
    name: String,
    level: u8,
    female: Option<bool>,
    show_level: bool,
}

impl DetailsNickname {
    fn from_text(text: &PageText, show_level: bool) -> Self {
        Self { name: text.name.to_string(), level: text.level, female: text.female, show_level }
    }

    fn draw<'a>(&'a self, fb: &mut FrameBuffer, live: &'a PageText<'_>) {
        let mut text: PageText<'a> = live.clone();
        text.name = &self.name;
        text.level = self.level;
        text.female = self.female;
        draw_lvl_nick(fb, &text, self.show_level);
    }
}

#[derive(Clone, Copy, Debug)]
enum DetailsControls { PageDetail, PickSwitch, Pick }

/// The three retained OBJ resources have different show/hide paths. In
/// particular normal details never re-show status, while direct selection
/// setup does; cured Pokerus returns before the source's page-coordinate code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct IndicatorSpriteSnapshot {
    pub exists: bool,
    pub invisible: bool,
    pub x: i32,
    pub y: i32,
    pub animation: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct IndicatorSnapshot {
    pub status: IndicatorSpriteSnapshot,
    pub markings: IndicatorSpriteSnapshot,
    pub cured: IndicatorSpriteSnapshot,
}

#[derive(Clone, Debug)]
pub(crate) struct IndicatorView {
    ailment: u8,
    raw_markings: u8,
    raw_pokerus: u8,
    is_egg: bool,
    status: IndicatorSpriteSnapshot,
    markings: IndicatorSpriteSnapshot,
    cured: IndicatorSpriteSnapshot,
}

impl IndicatorView {
    pub(crate) fn empty() -> Self {
        let absent=IndicatorSpriteSnapshot{exists:false,invisible:true,x:0,y:0,animation:0};
        Self{ailment:0,raw_markings:0,raw_pokerus:0,is_egg:false,status:absent,markings:absent,cured:absent}
    }

    pub(crate) fn set_mon_data(&mut self,text:&PageText) {
        self.ailment=text.status_ailment;self.raw_markings=text.markings;
        self.raw_pokerus=text.pokerus;self.is_egg=text.is_egg;
    }

    fn has_cured_pokerus(&self) -> bool {self.raw_pokerus!=0 && self.raw_pokerus&15==0}

    pub(crate) fn new(page:Page,text:&PageText) -> Self {
        let mut state=Self::empty();
        let normal_details=page==Page::MovesInfo && text.mode==crate::summary_move_details::Mode::Normal;
        let created_page=if normal_details{Page::Moves}else{page};
        state.create_cured(created_page,text);state.create_markings(text);state.create_status(created_page,text);
        if created_page!=Page::MovesInfo {state.show_or_hide_markings(false);}
        state.show_or_hide_status(false,created_page);state.show_or_hide_cured(false,created_page);
        if normal_details {state.enter_hide();state.enter_show();}
        state
    }

    pub(crate) fn create_status(&mut self,page:Page,text:&PageText) {
        self.set_mon_data(text);
        self.status=IndicatorSpriteSnapshot{exists:true,invisible:true,x:0,y:0,animation:0};
        self.show_or_hide_status(true,page);self.update_status(page,text);
    }

    pub(crate) fn update_status(&mut self,page:Page,text:&PageText) {
        self.set_mon_data(text);
        if sm::status_icon(self.ailment).is_none() {self.show_or_hide_status(true,page);return;}
        self.status.animation=self.ailment-1;self.show_or_hide_status(false,page);
    }

    pub(crate) fn show_or_hide_status(&mut self,invisible:bool,page:Page) {
        self.status.invisible=invisible || self.is_egg || sm::status_icon(self.ailment).is_none();
        self.status.x=16;self.status.y=if page==Page::MovesInfo{45}else{38};
    }

    pub(crate) fn create_markings(&mut self,text:&PageText) {
        self.set_mon_data(text);
        self.markings=IndicatorSpriteSnapshot{exists:true,invisible:true,x:20,y:91,animation:self.raw_markings};
        self.show_or_hide_markings(true);
    }

    pub(crate) fn update_markings(&mut self,text:&PageText) {
        self.set_mon_data(text);self.markings.animation=self.raw_markings;self.show_or_hide_markings(false);
    }

    pub(crate) fn show_or_hide_markings(&mut self,invisible:bool) {
        // Original gate uses the complete raw byte. Legal combo0..15 has exact
        // pixel parity; higher bytes retain metadata and draw a safe low nibble.
        self.markings.invisible=invisible || self.raw_markings==0;
    }

    pub(crate) fn create_cured(&mut self,page:Page,text:&PageText) {
        self.set_mon_data(text);
        self.cured=IndicatorSpriteSnapshot{exists:true,invisible:true,x:114,y:92,animation:0};
        self.show_or_hide_cured(true,page);self.update_cured(page,text);
    }

    pub(crate) fn update_cured(&mut self,page:Page,text:&PageText) {
        self.set_mon_data(text);self.show_or_hide_cured(!self.has_cured_pokerus(),page);
    }

    pub(crate) fn show_or_hide_cured(&mut self,invisible:bool,page:Page) {
        if self.has_cured_pokerus() {self.cured.invisible=invisible;return;}
        self.cured.invisible=true;
        (self.cured.x,self.cured.y)=if page==Page::MovesInfo{(16,44)}else{(114,92)};
    }

    pub(crate) fn destroy_status(&mut self) {self.status.exists=false;}
    pub(crate) fn destroy_markings(&mut self) {self.markings.exists=false;}
    pub(crate) fn destroy_cured(&mut self) {self.cured.exists=false;}

    pub(crate) fn snapshot(&self) -> IndicatorSnapshot {
        IndicatorSnapshot{status:self.status,markings:self.markings,cured:self.cured}
    }

    fn enter_hide(&mut self) {
        self.show_or_hide_status(true,Page::MovesInfo);self.show_or_hide_markings(true);
        self.show_or_hide_cured(true,Page::MovesInfo);
    }

    fn enter_show(&mut self) {self.show_or_hide_cured(false,Page::MovesInfo);}

    fn back_hide(&mut self) {
        self.show_or_hide_status(true,Page::Moves);self.show_or_hide_cured(true,Page::Moves);
    }

    fn back_show(&mut self) {
        self.show_or_hide_status(false,Page::Moves);self.show_or_hide_markings(false);
        self.show_or_hide_cured(false,Page::Moves);
    }

    fn draw(&self,fb:&mut FrameBuffer,win1:bool) {
        let blit=|fb:&mut FrameBuffer,art:&[u8],width:usize,x0:i32,y0:i32| {
            for (i,pixel) in art.chunks_exact(4).enumerate() {
                let x=x0+(i%width)as i32;let y=y0+(i/width)as i32;
                if pixel[3]!=0 && (!win1 || (x>=2 && x<240 && (32..135).contains(&y))) {
                    put(fb,x,y,[pixel[0],pixel[1],pixel[2]]);
                }
            }
        };
        if self.status.exists && !self.status.invisible {
            if let Some(art)=sm::status_icon(self.status.animation+1) {blit(fb,art,32,self.status.x-16,self.status.y-4);}
        }
        if self.markings.exists && !self.markings.invisible {
            blit(fb,sm::marking_combo(self.markings.animation),32,self.markings.x-16,self.markings.y-4);
        }
        if self.cured.exists && !self.cured.invisible {
            blit(fb,sm::pokerus_cured_icon(),8,self.cured.x-4,self.cured.y-4);
        }
    }
}

#[derive(Clone, Debug, Default)]
struct DetailsUpload {
    rows: Option<DetailsRows>,
    bottom: Option<DetailsBottom>,
    types: Option<Vec<u8>>,
    nickname: Option<DetailsNickname>,
    controls: Option<DetailsControls>,
    backdrop: Option<bool>,
    progress: Option<bool>,
    overlay: Option<bool>,
    nickname_map: Option<bool>,
    types_map: Option<bool>,
}

/// The original two detail tasks keep WRAM printer buffers, VRAM tile uploads
/// and map membership separate. `commit_vblank` applies COPYWIN_GFX/MAP
/// requests after the original VBlank scroll update. Text uses these latched
/// panes even when the live Mon's moves/PP have already changed during a swap.
#[derive(Clone, Debug)]
pub struct DetailsView {
    mode: crate::summary_move_details::Mode,
    indicators: IndicatorView,
    rows: DetailsRows,
    bottom: DetailsBottom,
    types: Vec<u8>,
    nickname: DetailsNickname,
    buffered_rows: DetailsRows,
    buffered_bottom: DetailsBottom,
    buffered_types: Vec<u8>,
    buffered_nickname: DetailsNickname,
    pending: DetailsUpload,
    controls: DetailsControls,
    details_backdrop: bool,
    details_progress: bool,
    overlay: bool,
    nickname_map: bool,
    types_map: bool,
    win1: bool,
    big_picture: bool,
    small_icon: bool,
    ball: bool,
    shiny_star: bool,
    hofs: u16,
    slide_started: bool,
    red_row: usize,
    red_visible: bool,
    blue_row: usize,
    blue_visible: bool,
}

struct SummaryScratch {
    strip: FrameBuffer,
    shifted: FrameBuffer,
    objects: FrameBuffer,
    map: FrameBuffer,
    portrait: FrameBuffer,
    indicator_pixels: FrameBuffer,
}

impl SummaryScratch {
    fn new_boxed() -> Box<Self> {
        let new_fb = || FrameBuffer {
            data: vec![0u8; 240 * 160 * 4],
            width: 240,
            height: 160,
            dirty_region: dotzuki_engine::render::DirtyRegion::full(240, 160),
        };
        Box::new(Self {
            strip: new_fb(),
            shifted: new_fb(),
            objects: new_fb(),
            map: new_fb(),
            portrait: new_fb(),
            indicator_pixels: new_fb(),
        })
    }
}

thread_local! {
    static SUMMARY_SCRATCH: std::cell::RefCell<Option<Box<SummaryScratch>>> =
        const { std::cell::RefCell::new(None) };
}

fn with_summary_scratch<R>(f: impl FnOnce(&mut SummaryScratch) -> R) -> R {
    let mut s = SUMMARY_SCRATCH
        .with(|c| c.borrow_mut().take())
        .unwrap_or_else(SummaryScratch::new_boxed);
    let out = f(&mut s);
    SUMMARY_SCRATCH.with(|c| *c.borrow_mut() = Some(s));
    out
}

#[derive(Clone, Debug)]
struct FrozenPageText {
    name: String,
    data: PageText<'static>,
}

impl FrozenPageText {
    fn new(text: &PageText) -> Self {
        Self { name: text.name.to_string(), data: PageText {
            name: "", species_name: text.species_name.clone(), in_battle: text.in_battle, mode: text.mode,
            level: text.level, female: text.female, shiny: text.shiny,
            pokeball: text.pokeball, portrait_pose: text.portrait_pose, trainer_memo: text.trainer_memo.clone(),
            status_ailment: text.status_ailment, markings: text.markings, pokerus: text.pokerus,
            dex_no: text.dex_no.clone(), types: text.types.clone(), type_ids: text.type_ids.clone(),
            ot_name: text.ot_name.clone(), ot_female: text.ot_female, nature: text.nature.clone(), met_place: text.met_place.clone(),
            met_level: text.met_level, capture_ball: text.capture_ball, ot_id: text.ot_id, item: text.item.clone(),
            hp: text.hp, max_hp: text.max_hp, stats: text.stats, exp: text.exp,
            exp_to_next: text.exp_to_next, exp_in_level: text.exp_in_level, exp_band: text.exp_band,
            ability: text.ability.clone(), ability_desc: text.ability_desc.clone(),
            is_egg: text.is_egg, egg_cycles_left: text.egg_cycles_left, egg_origin: text.egg_origin,
            moves: text.moves.clone(), extra_move: text.extra_move.clone(),
            move_cursor_row: text.move_cursor_row, move_swap_row: text.move_swap_row,
            hm_warning: text.hm_warning, move_detail_row: text.move_detail_row,
            move_cursor_visible: text.move_cursor_visible,
        } }
    }

    fn text(&self) -> PageText<'_> {
        let mut text = self.data.clone();
        text.name = &self.name;
        text
    }
}

/// Normal INFO/SKILLS/MOVES flips use their own child task, not either move
/// detail task. BG0 hides on the input callback; its new printer buffers,
/// graphics and map become visible at separate child-task cases7,8,9.
#[derive(Clone, Debug)]
pub struct GenericPageView {
    from: Page,
    to: Page,
    back: bool,
    header_page: Page,
    controls_page: Page,
    progress_page: Page,
    buffered: FrozenPageText,
    graphics: FrozenPageText,
    pending_header: bool,
    pending_maps: bool,
    pending_body_graphics: bool,
    pending_body_map: bool,
    body_visible: bool,
    sliding: bool,
    hofs: u16,
    bars_before_child: bool,
    indicators: IndicatorView,
}

impl GenericPageView {
    pub(crate) fn indicator_snapshot(&self) -> IndicatorSnapshot {self.indicators.snapshot()}

    pub fn new_generic(from: Page, to: Page, back: bool, text: &PageText) -> Self {
        Self {
            from, to, back, header_page: from, controls_page: from, progress_page: from,
            buffered: FrozenPageText::new(text), graphics: FrozenPageText::new(text),
            pending_header: false, pending_maps: false,
            pending_body_graphics: false, pending_body_map: false,
            body_visible: false, sliding: false,
            hofs: if back { 240 } else { 0 },
            bars_before_child: from == Page::Skills,
            indicators: IndicatorView::new(from,text),
        }
    }

    pub fn apply_generic_step(&mut self, step: u8, text: &PageText) {
        if step == 7 {
            self.buffered = FrozenPageText::new(text);
        } else {
            self.apply_generic_step_non_text(step);
        }
    }

    pub(crate) fn apply_generic_step_non_text(&mut self, step: u8) {
        match step {
            0 => { self.bars_before_child = false; }
            3 => { self.pending_header = true; }
            4 => { self.pending_maps = true; }
            5 => { self.sliding = true; }
            8 => { self.pending_body_graphics = true; }
            9 => { self.pending_body_map = true; }
            _ => {}
        }
    }

    pub fn set_generic_slide(&mut self, hofs: u16, _layer: u8) { self.hofs = hofs.min(240); }

    pub(crate) fn set_vblank_header_only(&mut self) { self.header_page = self.to; }

    pub fn commit_vblank(&mut self) {
        if std::mem::take(&mut self.pending_header) {
            self.header_page = self.to;
            self.controls_page = self.to;
        }
        if std::mem::take(&mut self.pending_maps) { self.progress_page = self.to; }
        if std::mem::take(&mut self.pending_body_graphics) { self.graphics = self.buffered.clone(); }
        if std::mem::take(&mut self.pending_body_map) { self.body_visible = true; }
    }

    pub(crate) fn needs_live_memo(&self) -> bool {
        self.body_visible && self.to == Page::Info && !self.graphics.data.is_egg
    }

    fn bars_into(strip: &mut FrameBuffer, shifted: &mut FrameBuffer, text: &PageText, dx: i32) {
        strip.data.fill(0);
        draw_skills_hp_bar(strip, text);
        draw_skills_exp_bar(strip, text);
        shifted.data.fill(0);
        blit_rect(shifted, strip, 0, 0, 240, 135, dx, None);
    }

    #[allow(clippy::too_many_arguments)]
    fn render_live(
        &self,
        icons: &firered_data::IconDb,
        fb: &mut FrameBuffer,
        species: &str,
        personality: u32,
        portrait_pose: sprites::PortraitPose,
        memo_override: Option<&memo::Memo>,
        fade: Option<&crate::fade::PaletteFade>,
        force_objects: bool,
    ) {
        #[cfg(target_os = "none")]
        {
            let _ = force_objects;
            let text = &self.graphics.data;
            let name = self.graphics.name.as_str();
            fb.clear(Rgba::new(255, 0, 255, 255));
            let shiny = text.shiny && !text.is_egg;
            blit_map_palette(fb, sm::moves_backdrop_map(false), shiny);
            let page = if self.sliding && !self.back { self.to } else { self.from };
            draw_background_palette(fb, page, shiny);
            draw_page_name(fb, self.header_page);
            draw_page_tabs(fb, self.progress_page, text.is_egg);
            draw_controls(fb, self.controls_page, text.is_egg, text.in_battle);
            draw_lvl_nick_named(fb, text, name, true);
            if self.body_visible {
                match self.to {
                    Page::Skills => {
                        draw_skills_values(fb, text);
                        draw_skills_exp_labels(fb);
                        draw_ability_line(fb, text);
                        draw_skills_hp_bar(fb, text);
                        draw_skills_exp_bar(fb, text);
                    }
                    _ => draw_values_with_override(fb, text, name, self.to, memo_override),
                }
            }
            draw_mon_pic_with_icons(icons, fb, species, personality, text.shiny, portrait_pose);
            draw_ball_mark(fb, text);
            draw_shiny_star(fb, text, Page::Info);
            self.indicators.draw(fb, true);
            if let Some(fade) = fade {
                let coeff = fade.bg_coeff();
                if coeff != 0 {
                    for pixel in fb.data.chunks_exact_mut(4) {
                        let color = crate::fade::blend_rgb(
                            Rgba::new(pixel[0], pixel[1], pixel[2], pixel[3]),
                            fade.color(),
                            coeff,
                        );
                        pixel[0] = color.r;
                        pixel[1] = color.g;
                        pixel[2] = color.b;
                    }
                }
            }
            return;
        }
        #[cfg(not(target_os = "none"))]
        {
        let text = &self.graphics.data;
        let name = self.graphics.name.as_str();
        let need_objects = fade.is_some() || force_objects;
        with_summary_scratch(|scratch| {
            if need_objects {
                scratch.objects.data.fill(0);
            }
            fb.clear(Rgba::new(255, 0, 255, 255));
            let shiny = text.shiny && !text.is_egg;
            blit_map_palette(fb, sm::moves_backdrop_map(false), shiny);
            if self.sliding {
                let (base, moving) = if self.back {
                    (self.from, self.to)
                } else {
                    (self.to, self.from)
                };
                draw_background_palette(fb, base, shiny);
                if self.to == Page::Skills && !self.back {
                    Self::bars_into(&mut scratch.strip, &mut scratch.shifted, text, 0);
                    blit_rect(fb, &scratch.shifted, 0, 0, 240, 160, 0, None);
                    if need_objects {
                        blit_rect(&mut scratch.objects, &scratch.shifted, 0, 0, 240, 160, 0, None);
                    }
                }
                scratch.map.data.fill(0);
                draw_background_palette(&mut scratch.map, moving, shiny);
                let skip = if self.back { None } else { Some((0, 16, 120, 32)) };
                blit_rect(fb, &scratch.map, 0, 16, 240, 144, self.hofs as i32, skip);
                if need_objects && !self.back {
                    for y in 16..160i32 {
                        for x in 0..240i32 {
                            if skip.is_some_and(|(x0, y0, x1, y1)| {
                                (x0..x1).contains(&x) && (y0..y1).contains(&y)
                            }) {
                                continue;
                            }
                            let dst_x = x + self.hofs as i32;
                            if dst_x >= 240 {
                                continue;
                            }
                            let src = ((y * 240 + x) * 4) as usize;
                            if scratch.map.data[src + 3] != 0 {
                                let dst = ((y * 240 + dst_x) * 4) as usize;
                                scratch.objects.data[dst..dst + 4].fill(0);
                            }
                        }
                    }
                }
            } else {
                draw_background_palette(fb, self.from, shiny);
            }
            draw_page_name(fb, self.header_page);
            draw_page_tabs(fb, self.progress_page, text.is_egg);
            draw_controls(fb, self.controls_page, text.is_egg, text.in_battle);
            draw_lvl_nick_named(fb, text, name, true);
            if self.body_visible {
                match self.to {
                    Page::Skills => {
                        draw_skills_values(fb, text);
                        draw_skills_exp_labels(fb);
                        draw_ability_line(fb, text);
                    }
                    _ => draw_values_with_override(fb, text, name, self.to, memo_override),
                }
            }
            if self.body_visible && self.to == Page::Skills && !self.back {
                Self::bars_into(&mut scratch.strip, &mut scratch.shifted, text, 0);
                blit_rect(fb, &scratch.shifted, 0, 0, 240, 160, 0, None);
                if need_objects {
                    blit_rect(&mut scratch.objects, &scratch.shifted, 0, 0, 240, 160, 0, None);
                }
            }
            if self.bars_before_child || (self.sliding && self.to == Page::Skills && self.back) {
                Self::bars_into(
                    &mut scratch.strip,
                    &mut scratch.shifted,
                    text,
                    if self.back && self.sliding {
                        self.hofs as i32
                    } else {
                        0
                    },
                );
                blit_rect(fb, &scratch.shifted, 0, 0, 240, 160, 0, None);
                if need_objects {
                    blit_rect(&mut scratch.objects, &scratch.shifted, 0, 0, 240, 160, 0, None);
                }
            }
            scratch.portrait.data.fill(0);
            draw_mon_pic_with_icons(
                icons,
                &mut scratch.portrait,
                species,
                personality,
                text.shiny,
                portrait_pose,
            );
            draw_ball_mark(&mut scratch.portrait, text);
            draw_shiny_star(&mut scratch.portrait, text, Page::Info);
            for y in 32..135usize {
                for x in 2..240usize {
                    let i = (y * 240 + x) * 4;
                    if scratch.portrait.data[i + 3] != 0 {
                        if need_objects {
                            scratch.objects.data[i..i + 4]
                                .copy_from_slice(&scratch.portrait.data[i..i + 4]);
                        }
                        fb.data[i..i + 4].copy_from_slice(&scratch.portrait.data[i..i + 4]);
                    }
                }
            }
            scratch.indicator_pixels.data.fill(0);
            self.indicators.draw(&mut scratch.indicator_pixels, true);
            blit_rect(fb, &scratch.indicator_pixels, 0, 0, 240, 160, 0, None);
            if need_objects {
                blit_rect(
                    &mut scratch.objects,
                    &scratch.indicator_pixels,
                    0,
                    0,
                    240,
                    160,
                    0,
                    None,
                );
            }
            if let Some(fade) = fade {
                for (pixel, obj) in fb
                    .data
                    .chunks_exact_mut(4)
                    .zip(scratch.objects.data.chunks_exact(4))
                {
                    let coeff = if obj[3] != 0 {
                        fade.obj_coeff()
                    } else {
                        fade.bg_coeff()
                    };
                    let color = crate::fade::blend_rgb(
                        Rgba::new(pixel[0], pixel[1], pixel[2], pixel[3]),
                        fade.color(),
                        coeff,
                    );
                    pixel[0] = color.r;
                    pixel[1] = color.g;
                    pixel[2] = color.b;
                }
            }
        });
        }
    }

    pub(crate) fn draw_live_with_icons(
        &self,
        icons: &firered_data::IconDb,
        fb: &mut FrameBuffer,
        species: &str,
        personality: u32,
        portrait_pose: sprites::PortraitPose,
        memo_override: Option<&memo::Memo>,
        fade: Option<&crate::fade::PaletteFade>,
    ) {
        self.render_live(icons, fb, species, personality, portrait_pose, memo_override, fade, false);
    }

    #[cfg(test)]
    fn render(
        &self,
        icons: &firered_data::IconDb,
        fb: &mut FrameBuffer,
        species: &str,
        personality: u32,
        text: &PageText,
    ) -> FrameBuffer {
        self.render_live(
            icons,
            fb,
            species,
            personality,
            text.portrait_pose,
            text.trainer_memo.as_ref(),
            None,
            true,
        );
        with_summary_scratch(|scratch| scratch.objects.clone())
    }

    pub fn draw(&self, fb: &mut FrameBuffer, species: &str, personality: u32, text: &PageText) {
        self.draw_with_icons(firered_data::IconDb::shared(), fb, species, personality, text);
    }
    pub fn draw_with_icons(&self,icons:&firered_data::IconDb,fb:&mut FrameBuffer,species:&str,personality:u32,text:&PageText) {
        self.render_live(icons, fb, species, personality, text.portrait_pose, text.trainer_memo.as_ref(), None, false);
    }

    pub fn draw_faded(&self, fb: &mut FrameBuffer, species: &str, personality: u32, text: &PageText, fade: &crate::fade::PaletteFade) {
        self.draw_faded_with_icons(firered_data::IconDb::shared(),fb,species,personality,text,fade);
    }
    pub fn draw_faded_with_icons(&self,icons:&firered_data::IconDb,fb:&mut FrameBuffer,species:&str,personality:u32,text:&PageText,fade:&crate::fade::PaletteFade) {
        self.render_live(icons, fb, species, personality, text.portrait_pose, text.trainer_memo.as_ref(), Some(fade), false);
    }
}

impl DetailsView {
    pub(crate) fn indicator_snapshot(&self) -> IndicatorSnapshot {self.indicators.snapshot()}

    pub fn new(entering: bool, text: &PageText) -> Self {
        let details = !entering;
        let rows = DetailsRows::from_text(text, details);
        let bottom = if details { DetailsBottom::from_text(text) } else { DetailsBottom::default() };
        let nickname = DetailsNickname::from_text(text, !details);
        let types = if details { text.type_ids.clone() } else { Vec::new() };
        Self {
            mode: text.mode,
            indicators: IndicatorView::new(if entering {Page::Moves}else{Page::MovesInfo},text),
            buffered_rows: rows.clone(), buffered_bottom: bottom.clone(),
            buffered_types: types.clone(), buffered_nickname: nickname.clone(),
            rows, bottom, types, nickname, pending: DetailsUpload::default(),
            controls: if entering { DetailsControls::PageDetail } else if text.in_battle { DetailsControls::Pick } else { DetailsControls::PickSwitch },
            details_backdrop: details, details_progress: details, overlay: details,
            nickname_map: true, types_map: details, win1: entering,
            big_picture: entering, small_icon: details, ball: entering, shiny_star: true,
            hofs: if entering { 240 } else { 0 },
            slide_started: false,
            red_row: text.move_cursor_row, red_visible: details && text.move_cursor_visible,
            blue_row: text.move_swap_row.unwrap_or(text.move_cursor_row),
            blue_visible: details,
        }
    }

    pub fn apply_transition_step(&mut self, entering: bool, step: u8, text: &PageText) {
        if entering {
            match step {
                2 => { self.win1 = false; self.big_picture = false; self.ball = false; self.shiny_star = false; self.indicators.enter_hide(); }
                4 => { self.pending.controls = Some(if text.in_battle { DetailsControls::Pick } else { DetailsControls::PickSwitch }); }
                5 => {
                    self.pending.backdrop = Some(true); self.pending.progress = Some(true);
                    self.pending.overlay = Some(true); self.pending.nickname_map = Some(false);
                }
                6 => { self.buffered_rows = DetailsRows::from_text(text, true); self.pending.rows = Some(self.buffered_rows.clone()); }
                8 => { self.buffered_bottom = DetailsBottom::from_text(text); self.pending.bottom = Some(self.buffered_bottom.clone()); }
                9 => {
                    self.buffered_types = text.type_ids.clone();
                    self.buffered_nickname = DetailsNickname::from_text(text, false);
                }
                10 => {
                    self.small_icon = true; self.shiny_star = true;
                    self.indicators.enter_show();
                    self.pending.types = Some(self.buffered_types.clone());
                    self.pending.nickname = Some(self.buffered_nickname.clone());
                }
                11 => { self.pending.types_map = Some(true); self.pending.nickname_map = Some(true); }
                _ => {}
            }
        } else {
            match step {
                3 => {
                    self.buffered_rows = DetailsRows::from_text(text, false);
                    self.buffered_bottom = DetailsBottom::default();
                    self.pending.rows = Some(self.buffered_rows.clone());
                    self.pending.bottom = Some(self.buffered_bottom.clone());
                }
                5 => { self.pending.controls = Some(DetailsControls::PageDetail); self.pending.nickname_map = Some(false); }
                6 => { self.win1 = true; self.small_icon = false; self.shiny_star = false; self.indicators.back_hide(); }
                8 => { self.buffered_nickname = DetailsNickname::from_text(text, true); }
                9 => {
                    self.pending.nickname = Some(self.buffered_nickname.clone());
                    self.pending.nickname_map = Some(true); self.pending.types_map = Some(false);
                }
                10 => {
                    self.pending.backdrop = Some(false); self.pending.progress = Some(false);
                    self.pending.overlay = Some(false);
                    self.big_picture = true; self.ball = true; self.shiny_star = true;
                    self.indicators.back_show();
                }
                _ => {}
            }
        }
    }

    pub fn buffer_refresh(&mut self, text: &PageText) {
        self.buffered_rows = DetailsRows::from_text(text, true);
        self.buffered_bottom = DetailsBottom::from_text(text);
        self.buffered_types = text.type_ids.clone();
    }

    pub fn commit_refresh(&mut self) {
        self.pending.rows = Some(self.buffered_rows.clone());
        self.pending.bottom = Some(self.buffered_bottom.clone());
        self.pending.types = Some(self.buffered_types.clone());
    }

    pub fn buffer_hm_warning(&mut self) { self.buffered_bottom = DetailsBottom { row: None, hm_warning: true }; }
    pub fn commit_hm_warning(&mut self) { self.pending.bottom = Some(self.buffered_bottom.clone()); }

    pub fn commit_vblank(&mut self) {
        let upload = std::mem::take(&mut self.pending);
        if let Some(x) = upload.rows { self.rows = x; }
        if let Some(x) = upload.bottom { self.bottom = x; }
        if let Some(x) = upload.types { self.types = x; }
        if let Some(x) = upload.nickname { self.nickname = x; }
        if let Some(x) = upload.controls { self.controls = x; }
        if let Some(x) = upload.backdrop { self.details_backdrop = x; }
        if let Some(x) = upload.progress { self.details_progress = x; }
        if let Some(x) = upload.overlay { self.overlay = x; }
        if let Some(x) = upload.nickname_map { self.nickname_map = x; }
        if let Some(x) = upload.types_map { self.types_map = x; }
    }

    pub fn set_slide(&mut self, _entering: bool, hofs: u16, flipping: bool) {
        // Before case7 the logical global can be0 while inactive BG1 still
        // has -240 from the previous generic flip. Copying its map does not
        // reset that register; the first VBlank scroll is the first new HOFS.
        if flipping { self.slide_started = true; }
        if self.slide_started { self.hofs = hofs.min(240); }
    }

    pub fn set_cursors(&mut self, red_row: usize, red_visible: bool, blue_row: usize, blue_visible: bool) {
        self.red_row = red_row; self.red_visible = red_visible;
        self.blue_row = blue_row; self.blue_visible = blue_visible;
    }

    pub fn draw(&self, fb: &mut FrameBuffer, species: &str, personality: u32, text: &PageText) {
        self.draw_with_icons(firered_data::IconDb::shared(),fb,species,personality,text);
    }
    pub fn draw_with_icons(&self,icons:&firered_data::IconDb,fb:&mut FrameBuffer,species:&str,personality:u32,text:&PageText) {
        fb.clear(Rgba::new(255, 0, 255, 255));
        let shiny=text.shiny && !text.is_egg;
        blit_map_palette(fb, sm::moves_backdrop_map(self.details_backdrop),shiny);
        blit_map_palette(fb, sm::page_moves_map(),shiny);
        if self.overlay {
            let cfg = dotzuki_engine::render_config::RenderConfig::new(240, 160);
            let mut overlay = FrameBuffer::new(cfg, Rgba::new(0, 0, 0, 0));
            blit_map_palette(&mut overlay, sm::page_moves_info_map(),shiny);
            blit_rect(fb, &overlay, 0, 0, 240, 160, self.hofs as i32, None);
        }
        draw_page_name(fb, Page::Moves);
        if self.details_progress && self.mode == crate::summary_move_details::Mode::SelectMove {
            draw_progress_art(fb, sm::page_progress_select_move());
        } else {
            draw_page_tabs(fb, if self.details_progress { Page::MovesInfo } else { Page::Moves }, false);
        }
        draw_controls(fb, if matches!(self.controls, DetailsControls::PageDetail) { Page::Moves } else { Page::MovesInfo }, false, matches!(self.controls, DetailsControls::Pick));
        if self.nickname_map { self.nickname.draw(fb, text); }
        self.rows.draw(fb, text);
        draw_move_detail_values(fb, self.bottom.row.as_ref(), self.bottom.hm_warning);
        if self.types_map {
            for (i, &id) in self.types.iter().take(2).enumerate() {
                if i == 1 && self.types[0] == id { continue; }
                draw_type_chip(fb, id, 48 + i as i32 * 36, 35);
            }
        }
        let objs = self.draw_objects_with_icons(icons,species, personality, text);
        for y in 0..160i32 { for x in 0..240i32 {
            let i = ((y * 240 + x) * 4) as usize;
            if objs.data[i + 3] != 0 { put(fb, x, y, [objs.data[i], objs.data[i + 1], objs.data[i + 2]]); }
        } }
    }

    fn draw_objects(&self, species: &str, personality: u32, text: &PageText) -> FrameBuffer {
        self.draw_objects_with_icons(firered_data::IconDb::shared(),species,personality,text)
    }
    fn draw_objects_with_icons(&self,icons:&firered_data::IconDb,species:&str,personality:u32,text:&PageText)->FrameBuffer {
        let cfg = dotzuki_engine::render_config::RenderConfig::new(240, 160);
        let mut objs = FrameBuffer::new(cfg, Rgba::new(0, 0, 0, 0));
        if self.big_picture { draw_mon_pic_with_icons(icons,&mut objs, species, personality, text.shiny, text.portrait_pose); }
        if self.small_icon { draw_mon_icon_with_icons(icons,&mut objs, species, personality); }
        if self.ball { draw_ball_mark(&mut objs,text); }
        if self.shiny_star { draw_shiny_star(&mut objs, text, if self.small_icon { Page::MovesInfo } else { Page::Moves }); }
        draw_move_selection_cursors(&mut objs, self.red_row, self.red_visible, Some((self.blue_row, self.blue_visible)));
        self.indicators.draw(&mut objs,self.win1);
        for y in 0..160i32 { for x in 0..240i32 {
            // WINOUT omits OBJ; WIN1's inclusive start/exclusive end uses
            // the original (2,32)..(240,135) rectangle.
            let i = ((y * 240 + x) * 4) as usize;
            if self.win1 && !(x >= 2 && (32..135).contains(&y)) { objs.data[i..i+4].fill(0); }
        } }
        objs
    }

    pub fn draw_faded(&self, fb: &mut FrameBuffer, species: &str, personality: u32, text: &PageText, fade: &crate::fade::PaletteFade) {
        self.draw_faded_with_icons(firered_data::IconDb::shared(),fb,species,personality,text,fade);
    }
    pub fn draw_faded_with_icons(&self,icons:&firered_data::IconDb,fb:&mut FrameBuffer,species:&str,personality:u32,text:&PageText,fade:&crate::fade::PaletteFade) {
        self.draw_with_icons(icons,fb, species, personality, text);
        let objects = self.draw_objects_with_icons(icons,species, personality, text);
        for (pixel, obj) in fb.data.chunks_exact_mut(4).zip(objects.data.chunks_exact(4)) {
            let coeff = if obj[3] != 0 { fade.obj_coeff() } else { fade.bg_coeff() };
            let color = crate::fade::blend_rgb(Rgba::new(pixel[0],pixel[1],pixel[2],pixel[3]), fade.color(), coeff);
            pixel[0] = color.r; pixel[1] = color.g; pixel[2] = color.b;
        }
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
    draw_art_with_icons(icons,fb, species, personality, page, text);
    draw_head(fb, page, text.is_egg,text.in_battle);
    draw_lvl_nick(fb, text, page != Page::MovesInfo);
    draw_values(fb, text, page);
    draw_shiny_star(fb,text,page);
    IndicatorView::new(page,text).draw(fb,page!=Page::MovesInfo);
}

/// PALETTES_ALL keeps the alternating BG/OBJ palette passes distinct.
pub fn draw_palette_faded(fb:&mut FrameBuffer,species:&str,personality:u32,text:&PageText,
    page:Page,fade:&crate::fade::PaletteFade) {
    draw_palette_faded_with_icons(firered_data::IconDb::shared(),fb,species,personality,text,page,fade);
}
pub fn draw_palette_faded_with_icons(icons:&firered_data::IconDb,fb:&mut FrameBuffer,species:&str,personality:u32,text:&PageText,page:Page,fade:&crate::fade::PaletteFade) {
    draw_with_icons(icons,fb,species,personality,text,page);
    if cfg!(target_os = "none") || fade.bg_coeff()==fade.obj_coeff() {
        if fade.bg_coeff()!=0 {
            for pixel in fb.data.chunks_exact_mut(4) {
                let color=crate::fade::blend_rgb(Rgba::new(pixel[0],pixel[1],pixel[2],pixel[3]),fade.color(),fade.bg_coeff());
                pixel[0]=color.r;pixel[1]=color.g;pixel[2]=color.b;
            }
        }
        return;
    }
    let config=dotzuki_engine::render_config::RenderConfig::new(fb.width,fb.height);
    let mut objs=FrameBuffer::new(config,Rgba::new(0,0,0,0));
    draw_art_sprites_with_icons(icons,&mut objs,species,personality,page,text);
    draw_shiny_star(&mut objs,text,page);
    IndicatorView::new(page,text).draw(&mut objs,page!=Page::MovesInfo);
    if page==Page::MovesInfo {draw_move_cursor(&mut objs,text);}
    for (pixel,obj) in fb.data.chunks_exact_mut(4).zip(objs.data.chunks_exact(4)) {
        let coeff=if obj[3]!=0 {fade.obj_coeff()} else {fade.bg_coeff()};
        let color=crate::fade::blend_rgb(Rgba::new(pixel[0],pixel[1],pixel[2],pixel[3]),fade.color(),coeff);
        pixel[0]=color.r;pixel[1]=color.g;pixel[2]=color.b;
    }
}

const SHINY_STAR: &[u8; 256] = include_bytes!("../../../assets/summary_shiny_star.bin");

/// HideShowShinyStar: 8x8 tile 1, centred at (106,40) or (8,24).
fn draw_shiny_star(fb: &mut FrameBuffer, text: &PageText, page: Page) {
    if !text.shiny || text.is_egg { return; }
    let (x,y) = if page == Page::MovesInfo {(4,20)} else {(102,36)};
    for py in 0..8usize { for px in 0..8usize {
        let i=(py*8+px)*4;
        if SHINY_STAR[i+3] != 0 {
            put(fb,x+px as i32,y+py as i32,[SHINY_STAR[i],SHINY_STAR[i+1],SHINY_STAR[i+2]]);
        }
    } }
}

/// The page's own art: its background layers and its sprites — everything a
/// page flip slides around (`PokeSum_FlipPages` moves the BG layers, not the
/// windows' text). The four pages share it, and each replaces its own parts
/// by `page`.
fn draw_art(fb: &mut FrameBuffer, species: &str, personality: u32, page: Page, text: &PageText) {
    draw_art_with_icons(firered_data::IconDb::shared(),fb,species,personality,page,text);
}
fn draw_art_with_icons(icons:&firered_data::IconDb,fb: &mut FrameBuffer, species: &str, personality: u32, page: Page, text: &PageText) {
    draw_art_bg_for_mon_palette(fb, page, text.is_egg, text.shiny && !text.is_egg);
    draw_art_sprites_with_icons(icons,fb,species,personality,page,text);
}

fn draw_art_bg_for_mon(fb: &mut FrameBuffer, page: Page, is_egg: bool) {
    draw_art_bg_for_mon_palette(fb,page,is_egg,false);
}

fn draw_art_bg_for_mon_palette(fb: &mut FrameBuffer, page: Page, is_egg: bool, shiny: bool) {
    blit_map_palette(fb, sm::moves_backdrop_map(page == Page::MovesInfo),shiny);
    if page == Page::Info && is_egg {
        blit_map_palette(fb, sm::page_egg_map(),shiny);
    } else {
        draw_background_palette(fb, page,shiny);
    }
    if page == Page::MovesInfo {
        // The picked-move page's own box (its tilemap) sits over the pane.
        blit_map_palette(fb, firered_data::summary::page_moves_info_map(),shiny);
    }
}

/// The page's sprites: the mon's picture (or, on the picked-move page, the
/// smaller icon `PokeSum_ShowOrHideMonIconSprite` swaps in) and the ball mark.
/// They are OBJs, so a page flip leaves them where they are.
fn draw_art_sprites(fb: &mut FrameBuffer, species: &str, personality: u32, page: Page, text: &PageText) {
    draw_art_sprites_with_icons(firered_data::IconDb::shared(),fb,species,personality,page,text);
}
fn draw_art_sprites_with_icons(icons:&firered_data::IconDb,fb: &mut FrameBuffer, species: &str, personality: u32, page: Page, text: &PageText) {
    match page {
        Page::MovesInfo => {
            draw_mon_icon_with_icons(icons, fb, species, personality);
        }
        _ => {
            draw_mon_pic_with_icons(icons,fb, species, personality, text.shiny, text.portrait_pose);
        }
    }
    if page != Page::MovesInfo {
        draw_ball_mark(fb,text);
    }
}

/// The page's header strip: the plate with the page's name, the progress bar
/// (whose art is the page's own band and dots: `sPageFlipProgressBars` per
/// page) and the controls line. A flip switches these over before the body
/// moves (`PokeSum_PrintPageHeaderText` runs in the flip's task case 2, the
/// progress tiles with it, the body only from `flipPagesBgHofs`).
fn draw_head(fb: &mut FrameBuffer, page: Page, is_egg: bool, in_battle:bool) {
    draw_page_name(fb, page);
    draw_page_tabs(fb, page, is_egg);
    draw_controls(fb, page, is_egg,in_battle);
}

/// The page's printed values (the right pane's fields, the bottom pane's own
/// text): the ROM clears these windows as the flip starts and prints them
/// again once it ends, so a flip's frames show the pages' art only.
fn draw_values(fb: &mut FrameBuffer, text: &PageText, page: Page) {
    draw_values_with_override(fb, text, text.name, page, None);
}

fn draw_values_with_override(
    fb: &mut FrameBuffer,
    text: &PageText,
    name: &str,
    page: Page,
    memo_override: Option<&memo::Memo>,
) {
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
            crate::battle::draw_text_shadow_ls(fb, 167, 35, name, INK, SHADOW, 0);
            // RenderText only adds template letterSpacing for Japanese;
            // Latin uses each glyph's own advance width.
            for (row, line) in hatch.split('\n').enumerate() {
                crate::battle::draw_text_shadow_ls(fb, 127, 61 + row as i32 * 14, line, INK, SHADOW, 0);
            }
            crate::battle::draw_text_lines(
                fb,
                8,
                115,
                text.egg_origin.text(),
                INK,
                SHADOW,
                14,
            );
        }
        Page::Info => {
            draw_value(fb, 0, &text.dex_no);
            draw_value(fb, 1, &text.species_name);
            draw_type_chips(fb, &text.type_ids);
            if let Some(female) = text.ot_female {
                let color = if female { Rgba::rgb(0xD8, 0x40, 0x50) } else { Rgba::rgb(0x30, 0x60, 0xB0) };
                crate::battle::draw_text_filled(fb, 167, 65, &text.ot_name, color, SHADOW, 0, None);
            } else {
                draw_value(fb, 3, &text.ot_name);
            }
            let mut id_buf = [0u8; 8];
            let id_len = {
                let mut c = std::io::Cursor::new(&mut id_buf[..]);
                let _ = std::io::Write::write_fmt(&mut c, format_args!("{:05}", text.ot_id));
                c.position() as usize
            };
            draw_value(fb, 4, std::str::from_utf8(&id_buf[..id_len]).unwrap_or("00000"));
            draw_value(fb, 5, &text.item);
            draw_memo_with_override(fb, text, memo_override);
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
            for (i, &id) in text.type_ids.iter().take(2).enumerate() {
                if i == 1 && text.type_ids[0] == id { continue; }
                draw_type_chip(fb, id, 48 + 36 * i as i32, 35);
            }
            draw_moves_info_page(fb, text);
        }
    }
}

/// Compatibility labels for the original generic child's visible phases.
/// The runtime view separately preserves RAM, GFX and MAP submission: a
/// settled slide still has hidden BG0 until case9's map/show request commits.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FlipPhase {
    /// Input frame0 through child case2/frame3: old header, hidden BG0.
    HoldOld,
    /// Child case3/frame4 uploads header GFX; old progress/map remain.
    NewPlate,
    /// Child case4/frame5 uploads BG1/2/3 maps and page progress.
    NewHead,
    /// Child case5 starts the first60px VBlank step at frame6. Four steps
    /// finish at frame9; body windows appear at case9/frame13.
    Slide(u8),
}

/// No-busy original generic input+child cycle: press0, child case0 at1,
/// default destruction/unlock at14. Details use distinct18/16-callback tasks.
pub const FLIP_FRAMES: u8 = 15;

pub fn flip_phase(frame: u8) -> FlipPhase {
    match frame {
        0..=3 => FlipPhase::HoldOld,
        4 => FlipPhase::NewPlate,
        5 => FlipPhase::NewHead,
        n => FlipPhase::Slide((n - 5).min(4)),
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
    if from == Page::MovesInfo || to == Page::MovesInfo {
        let entering = to == Page::MovesInfo;
        let mut view = DetailsView::new(entering, text);
        let mut hofs: u16 = if entering { 240 } else { 0 };
        let mut step = 0u8;
        let mut flipping = false;
        let mut blue = !entering;
        // Compatibility capture helper: normal input/task handoff takes two
        // callbacks. Runtime uses the shared controller and explicit busy gates.
        for callback in 0..=frame {
            if callback >= 2 {
                let waiting = step == 8 && if entering { hofs > 0 } else { hofs < 240 };
                if !waiting {
                    view.apply_transition_step(entering, step, text);
                    if step == if entering { 7 } else { 6 } { flipping = true; }
                    if step == 8 { flipping = false; }
                    if entering && step == 10 { blue = true; }
                    step = step.saturating_add(1);
                }
            }
            if flipping { hofs = if entering { hofs.saturating_sub(60) } else { (hofs + 60).min(240) }; }
            view.set_slide(entering, hofs, flipping);
            view.set_cursors(text.move_cursor_row, entering && text.move_cursor_visible,
                text.move_swap_row.unwrap_or(text.move_cursor_row), entering && blue);
            view.commit_vblank();
        }
        view.draw_with_icons(icons,fb, species, personality, text);
        return;
    }
    let mut view = GenericPageView::new_generic(from, to, back, text);
    let mut step = 0u8;
    let mut hofs: u16 = if back { 240 } else { 0 };
    let mut flipping = false;
    for _callback in 1..=frame {
        let waiting = step == 6 && if back { hofs > 0 } else { hofs < 240 };
        if !waiting {
            view.apply_generic_step(step, text);
            if step == 5 { flipping = true; hofs = if back { 240 } else { 0 }; }
            if step == 6 { flipping = false; }
            step = step.saturating_add(1);
        }
        if flipping { hofs = if back { hofs.saturating_sub(60) } else { (hofs + 60).min(240) }; }
        view.set_generic_slide(hofs, 0);
        view.commit_vblank();
    }
    view.draw_with_icons(icons,fb, species, personality, text);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_moves_backgrounds_match_independent_original_map_decode() {
        use dotzuki_engine::render_config::RenderConfig;
        let original = include_bytes!("../tests/fixtures/summary_moves_background_original_rgba.bin");
        let bytes = 240 * 160 * 4;
        for (i,page) in [Page::Moves,Page::MovesInfo].into_iter().enumerate() {
            let mut fb = FrameBuffer::new(RenderConfig::new(240,160),Rgba::new(255,0,255,255));
            draw_art_bg_for_mon(&mut fb,page,false);
            assert_eq!(fb.data.as_slice(),&original[i*bytes..(i+1)*bytes],"{page:?}");
        }
    }

    #[test]
    fn detail_types_match_both_original_chips_and_deduplicate_same_type() {
        use dotzuki_engine::render_config::RenderConfig;
        let original=include_bytes!("../tests/fixtures/summary_move_types_original_rgba.bin");
        let mut text=page_text();text.type_ids=vec![10,2];
        let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::new(0,0,0,0));
        draw_values(&mut fb,&text,Page::MovesInfo);
        for (slot,id) in [10,2].into_iter().enumerate() {
            for y in 0..12usize {for x in 0..32usize {
                let src=(id*32*12+y*32+x)*4;
                if original[src+3]!=0 {
                    let dst=((35+y)*240+48+36*slot+x)*4;
                    assert_eq!(&fb.data[dst..dst+4],&original[src..src+4],"type{id} at {x},{y}");
                }
            }}
        }
        text.type_ids=vec![10,10];fb.clear(Rgba::new(0,0,0,0));draw_values(&mut fb,&text,Page::MovesInfo);
        for y in 35..47usize {for x in 84..116usize {assert_eq!(fb.data[(y*240+x)*4+3],0);}}
    }

    #[test]
    fn move_number_fields_and_name_colours_follow_full_original_c() {
        use dotzuki_engine::render_config::RenderConfig;
        for line in include_str!("../tests/fixtures/summary_move_format_original.csv").lines().skip(1) {
            let cols:Vec<_>=line.split(',').collect();
            if cols[5]=="1" {continue;} // Empty rows are skipped by the input task.
            let mut text=page_text();text.moves.truncate(1);
            let row=&mut text.moves[0];row.power=cols[1].parse().unwrap();row.accuracy=cols[2].parse().unwrap();
            row.max_pp=cols[3].parse().unwrap();row.cur_pp=cols[4].parse().unwrap();row.desc.clear();
            let mut actual=FrameBuffer::new(RenderConfig::new(240,160),Rgba::new(0,0,0,0));
            draw_move_detail_values(&mut actual,text.moves.first(),false);
            let mut expected=FrameBuffer::new(RenderConfig::new(240,160),Rgba::new(0,0,0,0));
            crate::battle::draw_text_filled(&mut expected,57,57,cols[6],INK,SHADOW,0,None);
            crate::battle::draw_text_filled(&mut expected,57,71,cols[7],INK,SHADOW,0,None);
            assert_eq!(actual.data,expected.data,"original BufferMonMoveI case{}",cols[0]);
            assert_eq!(cols[8],"7","original name printer always selects grey");
            actual.clear(Rgba::new(0,0,0,0));draw_move_rows(&mut actual,&text);
            let mut grey=0;
            for y in 21..32usize {for x in 163..240usize {
                let i=(y*240+x)*4;let rgb=&actual.data[i..i+3];
                if rgb==[32,32,32] {grey+=1;}
                assert!(![[238,222,0],[255,148,0],[238,0,0]].iter().any(|c|rgb==c),"name follows PP colour in case{}",cols[0]);
            }}
            assert!(grey>0);
        }
    }

    #[test]
    fn four_cursor_objs_use_original_blue_source_and_red_priority() {
        use dotzuki_engine::render_config::RenderConfig;
        let source=include_bytes!("../../firered-data/tests/fixtures/summary_move_cursor_original_rgba.bin");
        let mut actual=FrameBuffer::new(RenderConfig::new(240,160),Rgba::new(0,0,0,0));
        draw_move_selection_cursors(&mut actual,1,true,Some((0,true)));
        let mut expected=vec![0u8;240*160*4];
        for (row,blue) in [(0,true),(1,false)] {
            for side in 0..2 {for y in 0..32usize {for x in 0..64usize {
                let src=((side*2+usize::from(blue))*64*32+y*64+x)*4;
                let dx=120+64*side+x;let dy=18+28*row+y;
                if dx<240&&source[src+3]!=0 {let dst=(dy*240+dx)*4;expected[dst..dst+4].copy_from_slice(&source[src..src+4]);}
            }}}
        }
        assert_eq!(actual.data,expected);
        let mut text=page_text();text.shiny=false;
        let mut view=DetailsView::new(true,&text);view.set_cursors(0,true,0,false);
        let clipped=view.draw_objects("NONE",0,&text);
        assert!((18..32usize).all(|y|(120..240usize).all(|x|clipped.data[(y*240+x)*4+3]==0)));
        view.apply_transition_step(true,2,&text);
        let shown=view.draw_objects("NONE",0,&text);
        assert!((18..32usize).any(|y|(120..240usize).any(|x|shown.data[(y*240+x)*4+3]!=0)));
    }

    #[test]
    fn details_keep_buffered_rows_until_original_gfx_vblank() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut text=page_text();let mut view=DetailsView::new(false,&text);view.set_cursors(0,false,0,false);
        let draw=|v:&DetailsView,t:&PageText|{let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);v.draw(&mut fb,"NONE",0,t);fb};
        let before=draw(&view,&text);
        text.moves.swap(0,1);text.moves[0].cur_pp=0;
        assert_eq!(draw(&view,&text).data,before.data,"live move mutation must not replace VRAM");
        view.buffer_refresh(&text);assert_eq!(draw(&view,&text).data,before.data,"TEXT_SKIP_DRAW remains WRAM");
        view.commit_refresh();assert_eq!(draw(&view,&text).data,before.data,"COPYWIN_GFX request awaits VBlank");
        view.commit_vblank();assert_ne!(draw(&view,&text).data,before.data,"actual GFX submission displays new move");
    }

    fn original_header_color(name:&str) -> [u8;3] {
        let line=include_str!("../tests/fixtures/summary_header_palette_original.csv").lines().skip(1)
            .find(|line|line.split(',').next()==Some(name)).expect("original header color");
        let cols:Vec<_>=line.split(',').collect();
        [cols[7].parse().unwrap(),cols[8].parse().unwrap(),cols[9].parse().unwrap()]
    }

    #[test]
    fn header_and_controls_use_original_bound_palette_colors() {
        use dotzuki_engine::render_config::RenderConfig;
        let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
        draw_page_name(&mut fb,Page::Moves);
        assert_eq!(px(&fb,0,0),original_header_color("khaki"));
        assert_eq!(px(&fb,0,15),original_header_color("edge"));
        let has_color=|fb:&FrameBuffer,range:std::ops::Range<usize>,color:[u8;3]|
            (1..15).any(|y|range.clone().any(|x|px(fb,x as i32,y)==color));
        assert!(has_color(&fb,4..104,original_header_color("shadow")),"text_header.pal index2");
        assert!(has_color(&fb,4..104,original_header_color("white")),"text_header.pal index1");
        draw_controls(&mut fb,Page::MovesInfo,false,true);
        assert_eq!(px(&fb,150,0),original_header_color("blue"));
        assert!(has_color(&fb,217..240,original_header_color("shadow")),"PICK shadow excludes keypad pixels");
    }

    #[test]
    fn external_selection_answer_retains_committed_select_progress() {
        use dotzuki_engine::render_config::RenderConfig;
        let original=include_bytes!("../tests/fixtures/summary_select_progress_original_rgba.bin");
        let mut text=page_text();text.mode=crate::summary_move_details::Mode::SelectMove;
        let mut view=DetailsView::new(false,&text);view.set_cursors(0,false,0,false);
        let draw=|t:&PageText|{let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);view.draw(&mut fb,"NONE",0,t);fb};
        let before=draw(&text);
        for y in 0..16usize {for x in 0..48usize {
            let i=(y*48+x)*4;
            if original[i+3]!=0 {assert_eq!(&before.data[(y*240+104+x)*4..(y*240+104+x)*4+4],&original[i..i+4]);}
        }}
        // finish_summary_selection clears move_select before the external
        // owner fades out. Its live PageText mode must not rewrite VRAM.
        text.mode=crate::summary_move_details::Mode::Normal;text.extra_move=None;
        assert_eq!(draw(&text).data,before.data);
    }

    #[test]
    fn reverse_skills_hp_sprites_slide_at_original_c_x_positions() {
        use dotzuki_engine::render_config::RenderConfig;
        let original=include_bytes!("../tests/fixtures/summary_full_hp_original_rgba.bin");
        let text=page_text();
        for line in include_str!("../tests/fixtures/summary_bar_slide_original.csv").lines().skip(1) {
            let cols:Vec<_>=line.split(',').collect();
            if cols[0]!="moves_to_skills"||cols[1]=="0" {continue;}
            let hofs:u16=cols[2].parse().unwrap();let first:i32=cols[6].parse().unwrap();
            let mut view=GenericPageView::new_generic(Page::Moves,Page::Skills,true,&text);
            for step in [0,3,4,5] {view.apply_generic_step(step,&text);view.commit_vblank();}
            view.set_generic_slide(hofs,0);
            let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
            let objects=view.render(firered_data::IconDb::shared(),&mut fb,"NONE",0,&text);
            for y in 0..8usize {for x in 168..240usize {
                let src_x=x as i32-(first-4);
                let expected=if(0..72).contains(&src_x) {&original[(y*72+src_x as usize)*4..(y*72+src_x as usize)*4+4]} else {&[0,0,0,0]};
                let dst=((32+y)*240+x)*4;
                assert_eq!(&objects.data[dst..dst+4],expected,"original VB{} HPfirst{} at {x},{y}",cols[1],cols[6]);
            }}
        }
    }

    #[test]
    fn summary_shiny_portraits_star_and_flips_follow_native_pages() {
        use dotzuki_engine::render_config::RenderConfig;
        let icons = firered_data::IconDb::shared();
        let mut text = page_text(); text.shiny = true;
        let mut fb = FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
        for (species,personality) in [("CHARMANDER",0),("UNOWN",1),("SPINDA",0x12345678)] {
            let normal = icons.front_for(species,personality).unwrap();
            let shiny = firered_data::battle_bg::tint_shiny(species,&normal).unwrap();
            for page in [Page::Info,Page::Skills,Page::Moves] {
                draw(&mut fb,species,personality,&text,page);
                let mut changed = 0;
                for y in 0..64usize { for x in 0..64usize {
                    let i=(y*64+x)*4;
                    if shiny[i+3] != 0 {
                        let o=((y+33)*240+28+if sprites::no_flip(species) {x} else {63-x})*4;
                        assert_eq!(&fb.data[o..o+4],&shiny[i..i+4],"{species} {page:?}");
                        if shiny[i..i+4] != normal[i..i+4] {changed += 1;}
                    }
                } }
                assert!(changed > 20);
                assert_eq!(fb.get_pixel(105,36),Some(Rgba::rgb(255,214,82)));
            }
        }
        // Original shiny_star.png frame 1: native 8x8 bit rows and gbapal.
        let rows = [8u8,8,127,62,28,54,34,0];
        for page in [Page::Info,Page::Skills,Page::Moves,Page::MovesInfo] {
            fb.clear(Rgba::BLACK); draw_shiny_star(&mut fb,&text,page);
            let (ox,oy) = if page == Page::MovesInfo {(4,20)} else {(102,36)};
            for (y,row) in rows.iter().enumerate() { for x in 0..8u32 {
                assert_eq!(fb.get_pixel(ox+x,oy+y as u32),Some(if row & (1 << x) != 0 {
                    Rgba::rgb(255,214,82)
                } else {Rgba::BLACK}));
            } }
        }
        for (from,to,back) in [(Page::Info,Page::Skills,false),(Page::Skills,Page::Moves,false),
            (Page::Moves,Page::Skills,true),(Page::Skills,Page::Info,true)] {
            for frame in 0..FLIP_FRAMES {
                draw_flip(&mut fb,"SPINDA",0x12345678,&text,from,to,back,frame);
                assert_eq!(fb.get_pixel(105,36),Some(Rgba::rgb(255,214,82)));
            }
        }
        text.is_egg = true; fb.clear(Rgba::BLACK); draw_shiny_star(&mut fb,&text,Page::Info);
        assert_eq!(fb.get_pixel(105,36),Some(Rgba::BLACK));
        text.is_egg = false; text.shiny = false; fb.clear(Rgba::BLACK); draw_shiny_star(&mut fb,&text,Page::Info);
        assert_eq!(fb.get_pixel(105,36),Some(Rgba::BLACK));
    }

    #[test]
    fn spinda_summary_front_draws_personality_spots_with_original_no_flip() {
        use dotzuki_engine::render_config::RenderConfig;
        let icons = firered_data::IconDb::shared();
        let base = icons.front("SPINDA").unwrap();
        for personality in [0,0x12345678,u32::MAX] {
            let mut fb = FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
            draw_mon_pic(&mut fb,"SPINDA",personality,false,sprites::PortraitPose::default());
            let art = icons.front_for("SPINDA",personality).unwrap();
            let mut changed = 0;
            for y in 0..64usize { for x in 0..64usize {
                let i=(y*64+x)*4;
                if art[i+3] != 0 {
                    let o=((y+33)*240+28+x)*4;
                    assert_eq!(&fb.data[o..o+4],&art[i..i+4]);
                    if art[i..i+4] != base[i..i+4] {changed += 1;}
                }
            } }
            assert!(changed > 20,"native spots reach the summary");
        }
    }

    #[test]
    fn select_move_summary_icon_respects_no_flip_vs_flipped_species() {
        use dotzuki_engine::render_config::RenderConfig;
        let icons = firered_data::IconDb::shared();
        for (species, expect_no_flip) in [("POLIWHIRL", true), ("CHARMELEON", false)] {
            assert_eq!(sprites::no_flip(species), expect_no_flip);
            let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
            draw_mon_icon_with_icons(icons, &mut fb, species, 0);
            let art = icons.icon_for(species, 0).unwrap();
            let mut checked = 0usize;
            for y in 0..32usize {
                for x in 0..32usize {
                    let sx = if expect_no_flip { x } else { 31 - x };
                    let i = (y * 32 + sx) * 4;
                    if art[i + 3] != 0 {
                        let got = fb.get_pixel(8 + x as u32, 16 + y as u32).unwrap();
                        assert_eq!([got.r, got.g, got.b], [art[i], art[i + 1], art[i + 2]]);
                        checked += 1;
                    }
                }
            }
            assert!(checked > 50, "{species} icon rendered on PSS_MODE_SELECT_MOVE header");
        }
    }

    use dotzuki_engine::render_config::RenderConfig;

    /// A minimal page: two real moves and two empty slots (the ROM's "-" name
    /// with no PP), like the oracle's own mon.
    pub(super) fn page_text() -> PageText<'static> {
        PageText {
            in_battle:false,
            species_name:"CHARMANDER".into(),
            pokeball:4, portrait_pose:sprites::PortraitPose::default(), trainer_memo:None,
            mode: crate::summary_move_details::Mode::Normal,
            name: "CHARMANDER",
            level: 12,
            female: Some(false),
            shiny: false,
            status_ailment: 0,
            markings: 0,
            pokerus: 0,
            dex_no: "004".into(),
            types: "FIRE".into(),
            type_ids: vec![9],
            ot_name: "RED".into(),
            ot_female: None,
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
            egg_origin: firered_data::summary_egg::EggOrigin::DayCare,
            extra_move: None,
            move_cursor_row: 0,
            move_swap_row: None,
            hm_warning:false,
            move_detail_row:None,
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

    #[test]
    fn member_switch_keeps_displayed_windows_until_their_vram_upload() {
        let old = page_text();
        for egg in [false, true] {
            let mut new = page_text();
            new.name = "PIDGEY";
            new.level = 6;
            new.dex_no = "016".into();
            new.nature = "ADAMANT".into();
            new.type_ids = vec![0, 2];
            new.is_egg = egg;
            let frame = |step| {
                let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
                draw_member_switch(&mut fb, "CHARMANDER", 0, &old, "PIDGEY", 0, &new, Page::Info, step);
                fb
            };
            let before = frame(2);
            for step in 3..=9 {
                assert_eq!(frame(step).data, before.data, "WRAM writes cannot blank displayed windows: step {step}, egg {egg}");
            }
            let header = frame(10);
            let committed = frame(11);
            let created = frame(12);
            let region = |fb: &FrameBuffer, x0: usize, y0: usize, x1: usize, y1: usize| -> Vec<u8> {
                (y0..y1).flat_map(|y| (x0..x1).flat_map(move |x| {
                    let offset = (y * 240 + x) * 4;
                    fb.data[offset..offset + 4].iter().copied()
                })).collect()
            };
            assert_eq!(region(&header, 120, 16, 240, 160), region(&before, 120, 16, 240, 160), "right pane still old after header upload");
            assert_eq!(region(&header, 0, 104, 120, 160), region(&before, 0, 104, 120, 160), "memo still old after header upload");
            assert_ne!(region(&committed, 120, 16, 240, 160), region(&before, 120, 16, 240, 160));
            assert_eq!(region(&committed, 120, 16, 240, 160), region(&created, 120, 16, 240, 160));
            let nickname = region(&header, 0, 16, 120, 32);
            assert_eq!(nickname, region(if egg { &before } else { &committed }, 0, 16, 120, 32), "non-egg gender printer uploads window2; egg waits for case10");
            assert!(region(&header, 0, 0, 240, 16).chunks_exact(4).all(|c| c != [255, 0, 255, 255]), "no blank magenta header");
            if let Ok(path) = std::env::var("FRLG_DOUBLE_PARTY_ACTION_SHOTS") {
                for (name, fb) in [("buffered", &before), ("header", &header), ("committed", &committed)] {
                    fb.save_png(&std::path::Path::new(&path).join(format!("member-vram-{}-{name}.png", if egg { "egg" } else { "normal" }))).unwrap();
                }
            }
        }
    }

    #[test]
    fn egg_page_uses_native_map_single_tab_and_full_width_hatch_text() {
        let mut text = page_text();
        text.is_egg = true;
        text.name = "EGG";
        text.egg_cycles_left = 5;
        let mut fb = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        draw(&mut fb, "EGG", 0, &text, Page::Info);
        let mut expected = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        draw_art_bg_for_mon(&mut expected, Page::Info, true);
        crate::battle::draw_text_shadow_ls(&mut expected, 167, 35, "EGG", INK, SHADOW, 0);
        for (row, line) in ["It's making sounds.", "It's almost ready", "to hatch!"].iter().enumerate() {
            crate::battle::draw_text_shadow_ls(&mut expected, 127, 61 + row as i32 * 14, line, INK, SHADOW, 0);
        }
        for y in 32..103 {
            for x in 120..240 {
                assert_eq!(px(&fb, x, y), px(&expected, x, y), "egg right pane {x},{y}");
            }
        }
        // The source has a single rounded endpoint followed by four blank
        // tile columns (tile347), not the ordinary remaining-page pills.
        let art = sm::page_progress_egg();
        for y in 0..16usize {
            // The controls field is painted over screen columns150..151.
            for x in 0..46usize {
                let k = (y * 48 + x) * 4;
                if art[k + 3] != 0 {
                    assert_eq!(px(&fb, 104 + x as i32, y as i32), [art[k], art[k + 1], art[k + 2]]);
                }
            }
        }
        assert_ne!(sm::page_progress_egg(), sm::page_progress());
        if let Ok(path) = std::env::var("FRLG_DOUBLE_PARTY_ACTION_SHOTS") {
            for cycles in [5, 6, 10, 11, 40, 41] {
                text.egg_cycles_left = cycles;
                draw(&mut fb, "EGG", 0, &text, Page::Info);
                fb.save_png(&std::path::Path::new(&path).join(format!("egg-cycles-{cycles}.png"))).unwrap();
            }
        }
    }

    #[test]
    fn egg_memo_uses_selected_original_origin_text() {
        let mut text = page_text(); text.name="EGG"; text.is_egg=true;
        let mut baseline = Vec::new();
        for origin in [firered_data::summary_egg::EggOrigin::DayCare, firered_data::summary_egg::EggOrigin::Trade, firered_data::summary_egg::EggOrigin::TravelingMan, firered_data::summary_egg::EggOrigin::NicePlace, firered_data::summary_egg::EggOrigin::Spa] {
            text.egg_origin=origin;
            let mut fb=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);
            draw(&mut fb,"EGG",0,&text,Page::Info);
            let memo:Vec<_>=(112..144).flat_map(|y|(8..232).map(move|x|(x,y))).map(|(x,y)|px(&fb,x,y)).collect();
            assert!(!baseline.contains(&memo),"distinct origin {origin:?}");baseline.push(memo);
            if let Ok(path)=std::env::var("FRLG_DOUBLE_PARTY_ACTION_SHOTS") {fb.save_png(&std::path::Path::new(&path).join(format!("egg-origin-{origin:?}.png"))).unwrap();}
        }
    }

    #[test]
    fn studio_trade_ot_gender_colors_only_the_ot_row() {
        let mut frames = Vec::new();
        for female in [false, true] {
            let mut text = page_text(); text.ot_name = "ALICE".into(); text.ot_female = Some(female);
            let mut fb = FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::BLACK);
            draw(&mut fb, "CHARMANDER", 0, &text, Page::Info);
            if let Ok(dir) = std::env::var("STUDIO_OT_OUTPUT") {
                fb.save_png(&std::path::PathBuf::from(dir).join(if female {"female.png"} else {"male.png"})).unwrap();
            }
            frames.push(fb);
        }
        let mut changed = 0;
        for y in 0..SCREEN_H as usize { for x in 0..SCREEN_W as usize {
            let i = (y * SCREEN_W as usize + x) * 4;
            if frames[0].data[i..i+4] != frames[1].data[i..i+4] {
                assert!((167..240).contains(&x) && (65..80).contains(&y));
                changed += 1;
            }
        }}
        assert!(changed > 20);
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
        // Original indexed maps identify both the selected palette bank and
        // transparent foreground cells. Original gbagfx ReadGbaPalette uses
        // x*255/31; the old synthetic field used different RGB8 rounding.
        for line in include_str!("../tests/fixtures/summary_background_pixels_original.csv").lines().skip(1) {
            let c:Vec<_>=line.split(',').collect();
            let page=match c[0] {"Moves"=>Page::Moves,"Info"=>Page::Info,"Skills"=>Page::Skills,_=>panic!("original page")};
            let x=c[1].parse().unwrap();let y=c[2].parse().unwrap();
            let original: [u8; 3]=[c[10].parse().unwrap(),c[11].parse().unwrap(),c[12].parse().unwrap()];
            assert_eq!(px(&render(page),x,y),original,"{} original {} entry{} bank{} index{}",c[0],c[3],c[4],c[6],c[5]);
        }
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

    /// Original full Task_PokeSum_FlipPages plus linked-list RunTasks trace:
    /// input0, child0 at1, headerGFX4, maps5, VBlank slide6..9, unlock14.
    #[test]
    fn the_flip_phases_follow_the_roms_frame_count() {
        assert_eq!(flip_phase(0), FlipPhase::HoldOld);
        assert_eq!(flip_phase(3), FlipPhase::HoldOld);
        assert_eq!(flip_phase(4), FlipPhase::NewPlate);
        assert_eq!(flip_phase(5), FlipPhase::NewHead);
        assert_eq!(flip_phase(6), FlipPhase::Slide(1));
        assert_eq!(flip_phase(8), FlipPhase::Slide(3));
        assert_eq!(flip_phase(9), FlipPhase::Slide(4), "four original VBlank steps");
        assert_eq!(FLIP_FRAMES, 15, "original child destruction/unlock at callback14");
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
    fn summary_palette_fade_keeps_obj_cursor_on_its_own_pass() {
        let text=page_text();let config=RenderConfig::new(240,160);
        let mut plain=FrameBuffer::new(config,Rgba::BLACK);draw(&mut plain,"CHARMANDER",0,&text,Page::MovesInfo);
        let mut fade=crate::fade::PaletteFade::begin(0,0,16,crate::fade::FadeColor::Black,false);
        for _ in 0..10 {fade.tick();if fade.bg_coeff()==2 && fade.obj_coeff()==0 {break;}}
        assert_eq!((fade.bg_coeff(),fade.obj_coeff()),(2,0));
        let mut faded=FrameBuffer::new(config,Rgba::BLACK);draw_palette_faded(&mut faded,"CHARMANDER",0,&text,Page::MovesInfo,&fade);
        assert_eq!(px(&faded,123,18),px(&plain,123,18),"OBJ cursor waits for its pass");
        assert_ne!(px(&faded,0,0),px(&plain,0,0),"BG has already darkened");
        for _ in 0..100 {fade.tick();}
        draw_palette_faded(&mut faded,"CHARMANDER",0,&text,Page::MovesInfo,&fade);
        assert!(faded.data.chunks_exact(4).all(|p|p[..3]==[0,0,0]));
    }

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

    /// An unhatched EGG's INFO page leaves the level/nickname window blank, "{A_BUTTON}CANCEL" alone for the controls (there are no pages to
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
                .flat_map(|y| (127..240).map(move |x| (x, y)))
                .map(|(x, y)| px(fb, x, y))
                .collect()
        };
        assert_ne!(band(&almost), band(&long), "the hatch-time line follows the cycles");
        // No "No data" glyphs: the original egg branch never uses `str`.
        let mut blank = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        draw_art_bg_for_mon(&mut blank, Page::Info, true);
        for y in 16..32 {
            for x in 0..120 {
                assert_eq!(px(&almost, x, y), px(&blank, x, y), "blank egg nickname at {x},{y}");
            }
        }
        // The controls strip lost the PAGE hint: its left half is plain blue.
        assert_eq!(px(&almost, 165, 8), original_header_color("blue"), "no PAGE keypad");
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

/// Member-switch task removes portrait/icon/ball before committing new windows.
/// Case3 clears the WRAM tilemap, not the displayed VRAM map. Body printers
/// use TEXT_SKIP_DRAW; case9 uploads the header/controls and (unless egg) the
/// level/nickname window, then case10 commits all windows and background maps.
pub(crate) fn draw_member_switch(
    fb: &mut FrameBuffer,
    old_species: &str,
    old_personality: u32,
    old: &PageText,
    new_species: &str,
    new_personality: u32,
    new: &PageText,
    page: Page,
    next_step: u8,
) {
    draw_member_switch_with_icons(firered_data::IconDb::shared(),fb,old_species,old_personality,old,new_species,new_personality,new,page,next_step);
}
pub(crate) fn draw_member_switch_with_icons(icons:&firered_data::IconDb,fb:&mut FrameBuffer,old_species:&str,old_personality:u32,old:&PageText,new_species:&str,new_personality:u32,new:&PageText,page:Page,next_step:u8) {
    if next_step <= 1 {
        draw_with_icons(icons,fb, old_species, old_personality, old, page);
        return;
    }
    if next_step >= 12 {
        draw_with_icons(icons,fb, new_species, new_personality, new, page);
        return;
    }
    fb.clear(Rgba::new(255, 0, 255, 255));
    let body = if next_step >= 11 { new } else { old };
    // The case3 palette upload is visible before case10's body/map commit.
    let palette_owner=if next_step>=4 {new}else{old};
    draw_art_bg_for_mon_palette(fb,page,body.is_egg,palette_owner.shiny && !palette_owner.is_egg);
    let header = if next_step >= 10 { new } else { old };
    let nickname = if next_step >= 11 || (next_step >= 10 && !new.is_egg) {
        new
    } else {
        old
    };
    draw_page_name(fb, page);
    draw_page_tabs(fb, page, body.is_egg);
    draw_controls(fb, page, header.is_egg, header.in_battle);
    draw_lvl_nick(fb, nickname, page != Page::MovesInfo);
    draw_values(fb, body, page);
    // Page progress is a BG3 tilemap write, uploaded with the body in case10.
    // HP/EXP and shiny-star OBJs were not removed by task case1.
    if page == Page::Skills {
        draw_skills_hp_bar(fb, old);
        draw_skills_exp_bar(fb, old);
    }
    draw_shiny_star(fb, old, page);
    // Member state1 removed only picture/icon/ball; these persistent sprites
    // update to the new mon in state11, covered by next_step>=12 above.
    IndicatorView::new(page,old).draw(fb,page!=Page::MovesInfo);
}

#[cfg(test)]
#[path = "summary_indicators_render_tests.rs"]
mod indicator_render_tests;
