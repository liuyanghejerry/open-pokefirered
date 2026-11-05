//! Pokedex list for single battles and field menus.

use super::*;

/// `LIST_HEADER` / `LIST_CANCEL` (include/list_menu.h:8-9): the two item ids
/// the mode-select list uses for its non-selectable headings and its
/// CLOSE POKéDEX row.
pub(crate) const LIST_HEADER: i32 = -3;

pub(crate) const LIST_CANCEL: i32 = -2;

/// The mode-select list, in the ROM's order (`sListMenuItems_KantoDexModeSelect`,
/// src/pokedex_screen.c:320-340) with each row's *item id*: the id is what
/// picks the row's icon (`sTopMenuSelectionIconGfxPtrs` is indexed by it) and
/// what decides whether a habitat row is still greyed out — `DEX_CATEGORY_*`
/// are 0..8, the ordering modes are 9..13, and
/// `ItemPrintFunc_DexModeSelect` greys only the categories nobody has been
/// registered in yet.
pub(crate) const DEX_TOC_ROWS: [(&str, i32); 19] = [
    ("POKéMON LIST", LIST_HEADER),
    ("NUMERICAL MODE", 9),
    ("POKéMON HABITATS", LIST_HEADER),
    ("Grassland POKéMON", 0),
    ("Forest POKéMON", 1),
    ("Water's-edge POKéMON", 2),
    ("Sea POKéMON", 3),
    ("Cave POKéMON", 4),
    ("Mountain POKéMON", 5),
    ("Rough-terrain POKéMON", 6),
    ("Urban POKéMON", 7),
    ("Rare POKéMON", 8),
    ("SEARCH", LIST_HEADER),
    ("A TO Z MODE", 10),
    ("TYPE MODE", 11),
    ("LIGHTEST MODE", 12),
    ("SMALLEST MODE", 13),
    ("OTHER", LIST_HEADER),
    ("CLOSE POKéDEX", LIST_CANCEL),
];

/// How many rows the list window shows at once (`maxShowed = 9`,
/// `sWindowTemplate_ModeSelect` is 20x16 tiles and the font's line is 14 px).
pub(crate) const DEX_TOC_ROWS_SHOWN: usize = 9;

/// The icon `sTopMenuSelectionIconGfxPtrs[itemId]` shows, by name (the table's
/// own order: the nine habitats, then the ordering modes, then the cancel
/// row).
pub(super) fn dex_toc_icon(item_id: i32) -> Option<&'static str> {
    Some(match item_id {
        0 => "grassland",
        1 => "forest",
        2 => "waters_edge",
        3 => "sea",
        4 => "cave",
        5 => "mountain",
        6 => "rough_terrain",
        7 => "urban",
        8 => "rare",
        9 => "numerical",
        10 => "abc",
        11 => "type",
        12 => "lightest",
        13 => "smallest",
        LIST_CANCEL => "cancel",
        _ => return None,
    })
}

/// The selection window's picture (`sWindowTemplate_SelectionIcon` is at tile
/// (21, 11) — screen (168, 88), 64x48). Palette index 0 is not drawn: the
/// ROM's frame shows the page's own 4x4 background lattice through every one
/// of the art's 671 index-0 pixels (docs/regression-m659).
pub(super) fn draw_dex_selection_icon(fb: &mut FrameBuffer, name: &str, x: i32, y: i32) {
    let Some((bytes, pal)) = firered_data::pokedex::mode_icon(name) else {
        return;
    };
    for gy in 0..48usize {
        for gx in 0..64usize {
            let b = bytes[gy * 32 + gx / 2];
            let v = if gx % 2 == 0 { b >> 4 } else { b & 0xF };
            if v == 0 {
                continue;
            }
            let c = pal[v as usize];
            fb.set_pixel(
                (x + gx as i32) as u32,
                (y + gy as i32) as u32,
                Rgba::rgb(c[0], c[1], c[2]),
            );
        }
    }
}

/// The Pokédex's table of contents chrome: four solid-tile backgrounds
/// (`FillBgTilemapBufferRect`, src/pokedex_screen.c:928-933 — BG3 all tile 1,
/// BG2/BG1 tile 0, BG0's rows 0-1 and 18-19 tile 3 with rows 2-17 tile 0). The
/// strip is `sKantoDexTiles`; which strip tile each index lands on was read
/// off the ROM's own frame — matching every cell of it against
/// (tile, palette, flips) reproduces the screen exactly (docs/regression-m658):
/// the bands are strip tile 3, the blank fill is strip tile 14.
pub(crate) fn draw_pokedex_toc_bg(fb: &mut FrameBuffer) {
    let tiles = firered_data::pokedex_gen::DEX_TILES;
    // `DEX_PALETTE` is the flat 16-palette table (256 colours); palette 0 is
    // what the backgrounds' tiles are drawn with (the frame's own cells match
    // it exactly).
    let pal = &firered_data::pokedex_gen::DEX_PALETTE[0..16];
    let tile = |index: usize, x: usize, y: usize| -> Rgba {
        let o = index * 32 + y * 4 + x / 2;
        let b = tiles[o];
        let v = if x % 2 == 0 { b >> 4 } else { b & 0xF };
        let c = pal[v as usize];
        Rgba::rgb(c[0], c[1], c[2])
    };
    for cell_y in 0..20usize {
        let band = cell_y < 2 || cell_y >= 18;
        let index = if band { 3 } else { 14 };
        for cell_x in 0..30usize {
            for y in 0..8 {
                for x in 0..8 {
                    fb.set_pixel(
                        (cell_x * 8 + x) as u32,
                        (cell_y * 8 + y) as u32,
                        tile(index, x, y),
                    );
                }
            }
        }
    }
}

/// The table of contents' own text, read off the ROM's frame glyph by glyph
/// (docs/regression-m659). Every string here prints with `letterSpacing` 0 —
/// matching each character against the ROM's own `latin_normal` sheet lands
/// on the frame's pixels exactly, and one pixel per glyph wider (the
/// `lettersSpacing = 1` the list template asks for) does not:
///
/// - the list window (`sWindowTemplate_ModeSelect`, tile (1,2)) puts row `i`'s
///   cell top at 18 + 14i (`upText_Y = 2`, `maxLetterHeight = 14`); headings
///   print at `header_X = 0` (screen x 8), items at `item_X = 12` (x 20) and
///   the ▶ cursor at `cursor_X = 4` (x 12);
/// - the headings are their own strings' colours — `{COLOR DYNAMIC_COLOR_6}` /
///   `{SHADOW DYNAMIC_COLOR_5}` are palette 0's 15/14, the orange/red pair —
///   and the items take `ItemPrintFunc_DexModeSelect`'s override: palette 1/3
///   (black on tan) once the habitat has a registered species, the dynamic
///   10/11 pair (both near-white) before that;
/// - the counts window (`sWindowTemplate_DexCounts`, tile (21,2)) prints
///   "Seen:"/"Owned:" at (168, 25)/(168, 53) and their three-character
///   right-aligned numbers at x 200, cell tops 37/65, ink 15 on shadow 14;
/// - the header band's `gText_PokedexTableOfContents` is centred (x 39) on
///   the band, and the bottom band's `gText_PickOK` — `{DPAD_UPDOWN}PICK
///   {A_BUTTON}OK` — is right-aligned at x 236. Both bands are window 0/1 with
///   palette 15: white on the dark-grey slot 2.
pub(crate) fn draw_pokedex_toc(
    fb: &mut FrameBuffer,
    cursor: usize,
    seen: &[String],
    caught: &[String],
    frame: u32,
) {
    draw_pokedex_toc_with_catalog(Pokedex::shared(),fb,cursor,seen,caught,frame);
}

pub(crate) fn draw_pokedex_toc_with_catalog(
    dex:&Pokedex,
    fb: &mut FrameBuffer,
    cursor: usize,
    seen: &[String],
    caught: &[String],
    frame: u32,
) {
    draw_pokedex_toc_bg(fb);
    let pal = &firered_data::pokedex_gen::DEX_PALETTE;
    let c = |slot: usize| {
        let p = pal[slot];
        Rgba::rgb(p[0], p[1], p[2])
    };
    // Window 0/1 carry palette 15: slot 1 is white, slot 2 the dark grey.
    let band_ink = c(15 * 16 + 1);
    let band_shadow = c(15 * 16 + 2);

    let first = if cursor >= DEX_TOC_ROWS_SHOWN {
        cursor + 1 - DEX_TOC_ROWS_SHOWN
    } else {
        0
    };
    for (i, (label, item_id)) in DEX_TOC_ROWS
        .iter()
        .enumerate()
        .skip(first)
        .take(DEX_TOC_ROWS_SHOWN)
    {
        let y = 18 + 14 * (i - first) as i32;
        let (ink, shadow, x) = if *item_id == LIST_HEADER {
            // header_X = 0: the headings sit 12 px left of the items.
            (c(15), c(14), 8)
        } else {
            // `ItemPrintFunc_DexModeSelect`: everything that is not one of the
            // nine habitats (`itemId >= DEX_CATEGORY_COUNT`) prints in the
            // list's own colours — only a habitat with no registered species
            // is greyed.
            let unlocked = *item_id >= 9
                || (*item_id >= 0
                    && dex.habitats().is_unlocked(
                        *item_id as usize,
                        |sp| seen.iter().any(|s| s == sp),
                    ));
            if unlocked {
                (c(1), c(3), 20)
            } else {
                (c(10), c(11), 20)
            }
        };
        if i == cursor {
            // `cursorKind 0` prints `gText_SelectorArrow2` ("▶") in the
            // cursor's own palette (cursorPal 1, cursorShadowPal 3).
            draw_text_shadow_ls(fb, 12, y, "▶", c(1), c(3), 0);
        }
        draw_text_shadow_ls(fb, x, y, label, ink, shadow, 0);
    }

    // The counts window: the *Kanto* seen/owned counts (this is the Kanto
    // dex's own table of contents).
    draw_text_shadow_ls(fb, 168, 25, "Seen:", c(1), c(3), 0);
    draw_text_shadow_ls(fb, 200, 37, &format!("{:>3}", seen.len()), c(15), c(14), 0);
    draw_text_shadow_ls(fb, 168, 53, "Owned:", c(1), c(3), 0);
    draw_text_shadow_ls(fb, 200, 65, &format!("{:>3}", caught.len()), c(15), c(14), 0);

    // The header band's centred line.
    let title = "POKéDEX   TABLE OF CONTENTS";
    let tw: i32 = title
        .chars()
        .map(|ch| {
            firered_data::LatinFont::code_char(ch)
                .map(|code| firered_data::LatinFont::width(code) as i32)
                .unwrap_or(6)
        })
        .sum();
    draw_text_shadow_ls(fb, (SCREEN_W as i32 - tw) / 2, 2, title, band_ink, band_shadow, 0);

    // The bottom band's control line, right-aligned at x 236 (`gText_PickOK`
    // is `{DPAD_UPDOWN}PICK {A_BUTTON}OK`): each piece advances by the small
    // font's own width table, icons included.
    let small_width = |s: &str| -> i32 {
        s.chars()
            .map(|ch| {
                firered_data::SmallFont::code_char(ch)
                    .map(|code| firered_data::SmallFont::width(code) as i32)
                    .unwrap_or(5)
            })
            .sum()
    };
    let band_pal = &firered_data::pokedex_gen::DEX_PALETTE[15 * 16..16 * 16];
    let (pick, gap, ok) = ("PICK", " ", "OK");
    let controls_w = 8 + small_width(pick) + small_width(gap) + 8 + small_width(ok);
    let mut pen = 236 - controls_w;
    draw_keypad_icon(fb, 10, pen, 146, band_pal);
    pen += 8;
    draw_text_small(fb, pen, 146, pick, band_ink, band_shadow);
    pen += small_width(pick) + small_width(gap);
    draw_keypad_icon(fb, 0, pen, 146, band_pal);
    pen += 8;
    draw_text_small(fb, pen, 146, ok, band_ink, band_shadow);

    // The list's scroll arrows (`AddScrollIndicatorArrowPair` with
    // `sScrollArrowsTemplate_KantoDex`: the up arrow at (200,19) and the down
    // one at (200,141), both 16x16 sprites whose centre those coordinates are
    // — and both hidden at their end of the list, thresholds 0 and 10).
    if first > 0 {
        draw_scroll_arrow(fb, 192, 11, 2, frame, 1);
    }
    if first < 10 {
        draw_scroll_arrow(fb, 192, 133, 3, frame, -1);
    }

    // The selection window's picture for the row the cursor is on
    // (`MoveCursorFunc_DexModeSelect`).
    if let Some((_, item_id)) = DEX_TOC_ROWS.get(cursor) {
        if let Some(name) = dex_toc_icon(*item_id) {
            draw_dex_selection_icon(fb, name, 168, 88);
        }
    }
}

/// The Pokédex's NUMERICAL MODE list (`DexScreen_InitGfxForNumericalOrderList`,
/// src/pokedex_screen.c:1266): the same window furniture as the table of
/// contents — BG2's blank fill and the two bands — with the list window at
/// tile (2,2) (23x16, palette 0) on top. A row is the ListMenu's own 14-px
/// line: `No001` (FONT_SMALL, window x 12) at screen 28, then, only once the
/// species is *caught*, the ball mark at window x 0x28 and the two type chips
/// at 0x78/0x98 (`ItemPrintFunc_OrderedListMenu`, :1548), with the name at
/// `item_X 56` = screen 72. A species nobody has seen prints `-----`
/// (`gText_5Dashes`, :1396) and keeps the number.
pub(crate) fn draw_dex_numerical_list(
    fb: &mut FrameBuffer,
    cursor: usize,
    rows: &[String],
    seen: &[String],
    caught: &[String],
    header: &str,
    frame: u32,
) {
    draw_dex_list_with_catalog(Pokedex::shared(),fb,cursor,rows,seen,caught,header,frame);
}

pub(crate) fn draw_dex_list_with_catalog(
    dex: &Pokedex,
    fb: &mut FrameBuffer,
    cursor: usize,
    rows: &[String],
    seen: &[String],
    caught: &[String],
    header: &str,
    frame: u32,
) {
    use firered_data::summary::{CAUGHT_ICON_H, CAUGHT_ICON_W};
    draw_pokedex_toc_bg(fb);
    let pal = &firered_data::pokedex_gen::DEX_PALETTE;
    let c = |slot: usize| {
        let p = pal[slot];
        Rgba::rgb(p[0], p[1], p[2])
    };
    let total = rows.len();

    // The header band's own line and the bottom band's control hint, both on
    // window 0/1 with palette 15 (white ink, the dark-grey shadow slot).
    let band_ink = c(15 * 16 + 1);
    let band_shadow = c(15 * 16 + 2);
    let first = if cursor >= DEX_TOC_ROWS_SHOWN {
        cursor + 1 - DEX_TOC_ROWS_SHOWN
    } else {
        0
    };
    for (i, row) in (first..total).take(DEX_TOC_ROWS_SHOWN).enumerate() {
        let y = 18 + 14 * i as i32;
        let Some(species) = rows.get(row) else {
            continue;
        };
        let is_seen = seen.iter().any(|s| s == species);
        let is_caught = caught.iter().any(|s| s == species);
        // `DexScreen_PrintMonDexNo` prints "No" then a three-digit
        // leading-zero number at x + 9, in FONT_SMALL.
        // `gText_PokedexNo` is the `{NO}` ligature (charmap `NO` = 0x08,
        // `include/characters.h:208` → the small font's 0x108 glyph), not the
        // letters "No".
        draw_small_glyph(fb, 28, y, firered_data::NO_GLYPH, c(1), c(3));
        // `DexScreen_PrintMonDexNo` prints the *national* number
        // (`SpeciesToNationalPokedexNum`), which for Kanto is the dex order.
        let no = dex
            .national_no(species)
            .unwrap_or(row as u16 + 1);
        draw_text_small(fb, 28 + 9, y, &format!("{:03}", no), c(1), c(3));
        if is_caught {
            let art = firered_data::summary::caught_icon();
            for gy in 0..CAUGHT_ICON_H {
                for gx in 0..CAUGHT_ICON_W {
                    let o = (gy * CAUGHT_ICON_W + gx) * 4;
                    if art[o + 3] == 0 {
                        continue;
                    }
                    fb.set_pixel(
                        (56 + gx as i32) as u32,
                        (y + gy as i32) as u32,
                        Rgba::new(art[o], art[o + 1], art[o + 2], 255),
                    );
                }
            }
            if let Some(sd) = dex.species(species) {
                for (i, t) in sd.types.iter().take(2).enumerate() {
                    if i == 1 && sd.types[0] == *t {
                        break; // one chip when both types match
                    }
                    if let Some(id) = dex.type_id(t) {
                        draw_type_chip_id(fb, id as usize, 136 + i as i32 * 32, y);
                    }
                }
            }
        }
        // `gSpeciesNames` carries the Nidoran's gender glyphs, which the
        // port's own keys spell `NIDORAN_F`/`NIDORAN_M` — the same mapping the
        // message boxes use.
        let label = if is_seen {
            dex.species_label(species)
        } else {
            "-----"
        };
        draw_text_shadow_ls(fb, 72, y, label, c(1), c(3), 0);
        if row == cursor {
            draw_text_shadow_ls(fb, 20, y, "▶", c(1), c(3), 0);
        }
    }
    // The bottom band's `gText_PickOKExit`: {DPAD_UPDOWN}PICK {A_BUTTON}OK
    // {B_BUTTON}CANCEL, right-aligned at x 236.
    let small_width = |s: &str| -> i32 {
        s.chars()
            .map(|ch| {
                firered_data::SmallFont::code_char(ch)
                    .map(|code| firered_data::SmallFont::width(code) as i32)
                    .unwrap_or(5)
            })
            .sum()
    };
    let band_pal = &firered_data::pokedex_gen::DEX_PALETTE[15 * 16..16 * 16];
    let (pick, ok, cancel) = ("PICK", "OK", "CANCEL");
    let w = 8 + small_width(pick) + small_width(" ") + 8 + small_width(ok)
        + small_width(" ") + 8 + small_width(cancel);
    let mut pen = 236 - w;
    draw_keypad_icon(fb, 10, pen, 146, band_pal);
    pen += 8;
    draw_text_small(fb, pen, 146, pick, band_ink, band_shadow);
    pen += small_width(pick) + small_width(" ");
    draw_keypad_icon(fb, 0, pen, 146, band_pal);
    pen += 8;
    draw_text_small(fb, pen, 146, ok, band_ink, band_shadow);
    pen += small_width(ok) + small_width(" ");
    draw_keypad_icon(fb, 1, pen, 146, band_pal);
    pen += 8;
    draw_text_small(fb, pen, 146, cancel, band_ink, band_shadow);

    // The title band's line: `gText_PokemonListNoColor` for NUMERICAL MODE,
    // `gText_SearchNoColor` for the four characteristic lists.
    let title = header;
    let tw: i32 = title
        .chars()
        .map(|ch| {
            firered_data::LatinFont::code_char(ch)
                .map(|code| firered_data::LatinFont::width(code) as i32)
                .unwrap_or(6)
        })
        .sum();
    draw_text_shadow_ls(
        fb,
        (SCREEN_W as i32 - tw) / 2,
        2,
        title,
        band_ink,
        band_shadow,
        0,
    );

    // The list's scroll arrows (`sDexOrderScrollArrowsTemplate`): up once the
    // list has scrolled, down while more rows remain (threshold
    // `orderedDexCount - maxShowed`, src/pokedex_screen.c:1533).
    if first > 0 {
        draw_scroll_arrow(fb, 192, 11, 2, frame, 1);
    }
    if first + DEX_TOC_ROWS_SHOWN < total {
        draw_scroll_arrow(fb, 192, 133, 3, frame, -1);
    }
}

/// One `sKantoDexTiles` tile with palette 0 at a cell, H-flipped for the
/// panel's right column (`BG_TILE_H_FLIP`).
pub(super) fn blit_dex_tile(fb: &mut FrameBuffer, index: usize, cell_x: usize, cell_y: usize, flip: bool) {
    let tiles = firered_data::pokedex_gen::DEX_TILES;
    let pal = &firered_data::pokedex_gen::DEX_PALETTE[0..16];
    for y in 0..8usize {
        for x in 0..8usize {
            let sx = if flip { 7 - x } else { x };
            let b = tiles[index * 32 + y * 4 + sx / 2];
            let v = if sx % 2 == 0 { b >> 4 } else { b & 0xF };
            let c = pal[v as usize];
            fb.set_pixel(
                (cell_x * 8 + x) as u32,
                (cell_y * 8 + y) as u32,
                Rgba::rgb(c[0], c[1], c[2]),
            );
        }
    }
}

/// One `sKantoDexTiles` tile at a cell with an explicit H/V flip (the panel's
/// and the SIZE box's own corners are flipped copies).
pub(super) fn blit_dex_tile_flip(
    fb: &mut FrameBuffer,
    index: usize,
    cell_x: usize,
    cell_y: usize,
    flip_h: bool,
    flip_v: bool,
) {
    let tiles = firered_data::pokedex_gen::DEX_TILES;
    let pal = &firered_data::pokedex_gen::DEX_PALETTE[0..16];
    for y in 0..8usize {
        for x in 0..8usize {
            let sx = if flip_h { 7 - x } else { x };
            let sy = if flip_v { 7 - y } else { y };
            let b = tiles[index * 32 + sy * 4 + sx / 2];
            let v = if sx % 2 == 0 { b >> 4 } else { b & 0xF };
            if v == 0 {
                // Palette index 0 is transparent on a background layer: the
                // SIZE box's own interior and corners let the panel through.
                continue;
            }
            let c = pal[v as usize];
            fb.set_pixel(
                (cell_x * 8 + x) as u32,
                (cell_y * 8 + y) as u32,
                Rgba::rgb(c[0], c[1], c[2]),
            );
        }
    }
}
