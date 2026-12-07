//! Pokedex pages for single battles and field menus.

use super::*;

/// The habitat page's page flip (`DexScreen_FlipCategoryPageInDirection`,
/// src/pokedex_screen.c:2506, M672), whose two directions are *not* symmetric:
///
/// - to the previous page (left, `direction` 0): a sixteen-frame palette fade
///   toward the sheet's slot 7, then the new page drawn and the fade reset to
///   zero at once, then the ten column steps of `sDexScreenPageTurnColumns`
///   reveal it — so the fade is over *before* the columns move;
/// - to the next page (right, `direction` 1): the ten steps run first, on the
///   page being left, and `case 7` then *jumps* the fade to 16 (the reference
///   trace shows the whole field turning the fade colour in a single frame),
///   draws the new page under it and fades 16 -> 0 over sixteen frames.
///
/// The fade's mask is `0x7FFF`: palette bank 15, the two bands, never fades.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct DexFlip {
    /// true = to the previous page (the ROM's `direction` 0).
    pub left: bool,
    /// 0 = the columns (right) or the fade-out (left), 1 = the left's own
    /// reveal, 2 = the right flip's fade-in over its new page.
    pub phase: u8,
    /// The `sDexScreenPageTurnColumns` row the columns show this frame;
    /// None once they are through (the right flip's own fade-in).
    pub mask: Option<u8>,
    /// The palette fade toward the sheet's slot 7, 0..=16.
    pub fade: u8,
    /// The page the flip is leaving.
    pub old: usize,
    /// How many frames the right flip's fade sits at its target before it
    /// starts back (the reference trace's own twelve-frame plateau), and the
    /// parity of the two-frame steps the ramp then takes (`gPaletteFade`'s
    /// own alternation).
    pub hold: u8,
    pub tick: u8,
}

/// The Pokédex's habitat pages (`DexScreen_CreateCategoryListGfx`,
/// src/pokedex_screen.c:2241): the nine habitat rows' own screen — a cream
/// field with up to four rounded plates, each carrying the species' picture
/// and a name plate, the category's name and the page counter in the header
/// band, and the flip/check/cancel controls in the bottom one.
///
/// Every plate is `sCategoryPageIconWindowBg` (an 8x8 tilemap of
/// `sKantoDexTiles`) drawn with the palette bank `slot + 5`, whose entries 2
/// and 8 the page overwrites every frame from `sDexScreen_CategoryCursorPals`
/// — entry 2 is the fill that pulses through four tones while the slot is
/// selected (`categoryPageSelectionCursorTimer`, :2400-2437) and a fixed tan
/// otherwise. The name plate is `sCategoryMonInfoBgTiles` with the `{NO}` and
/// number at (12, 0), the name at (2, 13) and the caught ball at (2, 3).
pub(crate) struct DexCategoryPage<'a> {
    /// The category's own name (`sDexCategoryNamePtrs`), " POKéMON" appended
    /// by the caller.
    pub label: &'a str,
    /// 0-based page index and how many the category has.
    pub page: usize,
    pub page_count: usize,
    /// The page's own species and whether each has been caught.
    pub slots: &'a [(String, bool)],
    pub cursor: usize,
    /// Whether the selected plate carries the cursor's own colour
    /// (`DexScreen_CreateCategoryPageSelectionCursor`): the flip takes it down
    /// (`0xFF`), which leaves every plate on its unselected tone.
    pub show_cursor: bool,
    /// Whether the red outline object is drawn around the selected plate's
    /// name plate (`ListMenuAddCursorObjectInternal`). It is up for as long as
    /// the page's `show_cursor` on every page but the registration one, whose
    /// `case 6` takes the object down while the plate keeps its colour.
    pub outline: bool,
    /// The selection cursor's own 16-frame pulse (`categoryPageSelectionCursorTimer`).
    pub tick: u32,
    /// The category's first and last *unlocked* page indices, for the flip
    /// arrows' thresholds (`sScrollArrowsTemplate_CategoryMenu`'s
    /// `fullyUpThreshold`/`fullyDownThreshold`).
    pub first_page: Option<usize>,
    pub last_page: usize,
    /// `DexScreen_CreateCategoryListGfx(TRUE)` — the registration page's own
    /// variant: the header band carries only the category's name, *centred*
    /// (`DexScreen_PrintStringWithAlignment(…, TEXT_CENTER)`), with no page
    /// counter, and the control band is left empty.
    pub just_registered: bool,
}

pub(crate) fn draw_dex_category_page(
    fb: &mut FrameBuffer,
    page: &DexCategoryPage,
    icons: &firered_data::IconDb,
    dex_personalities: firered_data::save::DexPersonalities,
) {
    draw_dex_category_with_catalog(Pokedex::shared(),fb,page,icons,dex_personalities);
}

pub(crate) fn draw_dex_category_with_catalog(
    dex:&Pokedex,
    fb: &mut FrameBuffer,
    page: &DexCategoryPage,
    icons: &firered_data::IconDb,
    dex_personalities: firered_data::save::DexPersonalities,
) {
    let pal = &firered_data::pokedex_gen::DEX_PALETTE;
    let c = |slot: usize| {
        let p = pal[slot];
        Rgba::rgb(p[0], p[1], p[2])
    };
    let band_ink = c(15 * 16 + 1);
    let band_shadow = c(15 * 16 + 2);
    let band_pal = &firered_data::pokedex_gen::DEX_PALETTE[15 * 16..16 * 16];
    let small_width = |s: &str| -> i32 {
        s.chars()
            .map(|ch| {
                firered_data::SmallFont::code_char(ch)
                    .map(|code| firered_data::SmallFont::width(code) as i32)
                    .unwrap_or(5)
            })
            .sum()
    };

    // BG3 is one flat fill of the sheet's cream tile (`FillBgTilemapBufferRect
    // _Palette0(3, 2, 0, 0, 30, 20)`) for the field, with BG0's own two bands
    // over its top and bottom rows — the page draws the bands first, then the
    // cream over everything between them.
    draw_pokedex_toc_bg(fb);
    {
        let tiles = firered_data::pokedex_gen::DEX_TILES;
        // Tile 2 is a solid fill of palette slot 3 (the high nibble of its
        // first byte).
        let body = pal[(tiles[2 * 32] >> 4) as usize];
        let fill = Rgba::rgb(body[0], body[1], body[2]);
        for y in 16..SCREEN_H as i32 - 16 {
            for x in 0..SCREEN_W {
                fb.set_pixel(x as u32, y as u32, fill);
            }
        }
    }

    let num = page.slots.len().max(1);
    for (i, (species, caught)) in page.slots.iter().enumerate() {
        let (px, py, ix, iy) = page_icon_coords(num, i);
        // The plate: `sCategoryPageIconWindowBg`'s tilemap with the palette
        // bank `i + 5`, its entries 2/8 from the cursor pals — the selected
        // slot's fill pulses through the four pairs every four frames.
        let cursors = firered_data::pokedex_gen::CURSOR_PALS;
        let pair = if page.show_cursor && i == page.cursor {
            2 * ((page.tick / 4) % 4) as usize + 2
        } else {
            0
        };
        let bank = (5 + i).min(15) * 16;
        let tilemap = firered_data::pokedex_gen::PAGE_ICON_TILEMAP;
        for ty in 0..8usize {
            for tx in 0..8usize {
                let e = u16::from_le_bytes([
                    tilemap[(ty * 8 + tx) * 2],
                    tilemap[(ty * 8 + tx) * 2 + 1],
                ]);
                let tile = (e & 0x3FF) as usize;
                let flip_h = e & 0x400 != 0;
                let flip_v = e & 0x800 != 0;
                for y in 0..8usize {
                    for x in 0..8usize {
                        let sx = if flip_h { 7 - x } else { x };
                        let sy = if flip_v { 7 - y } else { y };
                        let b = firered_data::pokedex_gen::DEX_TILES[tile * 32 + sy * 4 + sx / 2];
                        let v = if sx % 2 == 0 { b >> 4 } else { b & 0xF } as usize;
                        // Entries 2 and 8 of the plate's own bank are the
                        // cursor's colours; everything else is the sheet's
                        // own bank 0 (banks 5..8 load identical).
                        let colour = if v == 2 || v == 8 {
                            let o = if v == 2 { pair } else { pair + 1 } * 3;
                            Rgba::rgb(cursors[o], cursors[o + 1], cursors[o + 2])
                        } else {
                            let p = pal[bank + v];
                            Rgba::rgb(p[0], p[1], p[2])
                        };
                        let (dx, dy) = (px * 8 + tx * 8 + x, py * 8 + ty * 8 + y);
                        if dx < SCREEN_W as usize && dy < SCREEN_H as usize {
                            fb.set_pixel(dx as u32, dy as u32, colour);
                        }
                    }
                }
            }
        }
        // The species' own picture over it.
        let Some(art) = icons.front_for(species,dex_personalities.get(species)) else { continue };
        for y in 0..64usize {
            for x in 0..64usize {
                let o = (y * 64 + x) * 4;
                if art[o + 3] == 0 {
                    continue;
                }
                let (dx, dy) = (px * 8 + x, py * 8 + y);
                if dx < SCREEN_W as usize && dy < SCREEN_H as usize {
                    fb.set_pixel(
                        dx as u32,
                        dy as u32,
                        Rgba::new(art[o], art[o + 1], art[o + 2], 255),
                    );
                }
            }
        }
        // The name plate: `sCategoryMonInfoBgTiles` (8x5 tiles) under the
        // `{NO}`+number, the name and the caught ball.
        let mini = firered_data::pokedex_gen::MINI_PAGE;
        for ty in 0..5usize {
            for tx in 0..8usize {
                for y in 0..8usize {
                    for x in 0..8usize {
                        // The sheet is 64 px (32 bytes) a row, row-major —
                        // not per-tile contiguous.
                        let b = mini[(ty * 8 + y) * 32 + (tx * 8 + x) / 2];
                        let v = if x % 2 == 0 { b >> 4 } else { b & 0xF };
                        if v == 0 {
                            continue;
                        }
                        let p = pal[v as usize];
                        let (dx, dy) = (ix * 8 + tx * 8 + x, iy * 8 + ty * 8 + y);
                        if dx < SCREEN_W as usize && dy < SCREEN_H as usize {
                            fb.set_pixel(dx as u32, dy as u32, Rgba::rgb(p[0], p[1], p[2]));
                        }
                    }
                }
            }
        }
        let ink = c(1);
        let shadow = c(3);
        draw_small_glyph(fb, ix as i32 * 8 + 12, iy as i32 * 8, firered_data::NO_GLYPH, ink, shadow);
        let no = dex
            .national_no(species)
            .unwrap_or(0);
        draw_text_small(fb, ix as i32 * 8 + 21, iy as i32 * 8, &format!("{:03}", no), ink, shadow);
        draw_text_shadow_ls(
            fb,
            ix as i32 * 8 + 2,
            iy as i32 * 8 + 13,
            dex.species_label(species),
            ink,
            shadow,
            0,
        );
        if *caught {
            // `BlitBitmapRectToWindow(..., sDexScreen_CaughtIcon, 0, 0, 8, 8,
            // 2, 3, 8, 8)` — the marker sheet's *top-left 8x8*, in the dex
            // palette's own indices (`sDexScreen_CaughtIcon`, not the list
            // rows' `BlitMenuInfoIcon` copy of the same art).
            // The sheet is 8x8 (4 bytes a row).
            let art = firered_data::pokedex_gen::CAUGHT_MARKER;
            for y in 0..8usize {
                for x in 0..8usize {
                    let b = art[y * 4 + x / 2];
                    let v = if x % 2 == 0 { b >> 4 } else { b & 0xF };
                    if v == 0 {
                        continue;
                    }
                    let p = pal[v as usize];
                    let (dx, dy) = (ix * 8 + 2 + x, iy * 8 + 3 + y);
                    if dx < SCREEN_W as usize && dy < SCREEN_H as usize {
                        fb.set_pixel(dx as u32, dy as u32, Rgba::rgb(p[0], p[1], p[2]));
                    }
                }
            }
        }
    }

    // The red outline cursor around the selected slot's name plate
    // (`ListMenuAddRedOutlineCursorObject`, cursorKind 0 — an OBJ outline of
    // `sCursorStruct_CategoryPage`'s own 64x40, its eight pieces out of
    // `sSelectorOutlineGfx`).
    if page.outline && page.slots.get(page.cursor).is_some() {
        let (_, _, ix, iy) = page_icon_coords(num, page.cursor);
        let (ox, oy) = (ix as i32 * 8, iy as i32 * 8);
        let art = firered_data::pokedex_gen::SELECTOR_OUTLINE;
        // The outline is an OBJ whose palette slot 1 the page overwrites with
        // the *same* pulsing colour the plate's own bank uses
        // (`LoadPalette(&sDexScreen_CategoryCursorPals[2 * palIdx + 2],
        // OBJ_PLTT_ID(4) + 1, …)`), so the two read as one cursor.
        let cursors = firered_data::pokedex_gen::CURSOR_PALS;
        let pair = 2 * ((page.tick / 4) % 4) as usize + 2;
        let o = pair * 3;
        let outline_colour = Rgba::rgb(cursors[o], cursors[o + 1], cursors[o + 2]);
        let mut tile = |t: usize, dx: i32, dy: i32| {
            // The sheet is a 24x24 image (3x3 tiles, 12 bytes a row) — the
            // tile's bytes are not contiguous.
            let (cx, cy) = ((t % 3) * 8, (t / 3) * 8);
            for y in 0..8usize {
                for x in 0..8usize {
                    let b = art[(cy + y) * 12 + (cx + x) / 2];
                    let v = if x % 2 == 0 { b >> 4 } else { b & 0xF };
                    if v == 0 {
                        continue;
                    }
                    let (px, py) = (ox + dx + x as i32, oy + dy + y as i32);
                    if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                        fb.set_pixel(px as u32, py as u32, outline_colour);
                    }
                }
            }
        };
        const OW: i32 = 64;
        const OH: i32 = 40;
        tile(0, 0, 0);
        tile(1, OW - 8, 0);
        tile(6, 0, OH - 8);
        tile(7, OW - 8, OH - 8);
        for x in (8..OW - 8).step_by(8) {
            tile(2, x, 0);
            tile(5, x, OH - 8);
        }
        for y in (8..OH - 8).step_by(8) {
            tile(3, 0, y);
            tile(4, OW - 8, y);
        }
    }

    // The header band: the category's own name at the left, then `gText_Page`
    // and the right-aligned "n/ m" at x 160.
    // `PrintStringWithAlignment(sDexCategoryNamePtrs[category], TEXT_LEFT)`
    // leaves the band's own left margin in place (x 8).
    let title = format!("{} POKéMON", page.label);
    if page.just_registered {
        // The registration page centres the name and prints no page counter
        // (`DexScreen_CreateCategoryListGfx(TRUE)` takes the `TEXT_CENTER`
        // arm and skips `DexScreen_PrintCategoryPageNumbers`).
        let tw: i32 = title
            .chars()
            .map(|ch| {
                firered_data::LatinFont::code_char(ch)
                    .map(|code| firered_data::LatinFont::width(code) as i32)
                    .unwrap_or(6)
            })
            .sum();
        draw_text_shadow_ls(fb, (SCREEN_W as i32 - tw) / 2, 2, &title, band_ink, band_shadow, 0);
        // `FillWindowPixelBuffer(1, PIXEL_FILL(15))` and nothing printed: the
        // control band is the bare window fill, which the bands' own draw
        // already lays down.
        return;
    }
    draw_text_shadow_ls(fb, 8, 2, &title, band_ink, band_shadow, 0);
    // `DexScreen_PrintCategoryPageNumbers`: `gText_Page` then the two numbers
    // right-aligned in two characters each, the whole string right-aligned in
    // the band.
    // `DexScreen_PrintCategoryPageNumbers` prints through the same helper with
    // TEXT_RIGHT — FONT_NORMAL, right-aligned at 232.
    let counter = format!("PAGE{:>2}/{:>2}", page.page + 1, page.page_count);
    let latin_width = |s: &str| -> i32 {
        s.chars()
            .map(|ch| {
                firered_data::LatinFont::code_char(ch)
                    .map(|code| firered_data::LatinFont::width(code) as i32)
                    .unwrap_or(6)
            })
            .sum()
    };
    draw_text_shadow_ls(
        fb,
        232 - latin_width(&counter),
        2,
        &counter,
        band_ink,
        band_shadow,
        0,
    );

    // The page-flip arrows (`sScrollArrowsTemplate_CategoryMenu`: the left
    // one at (16,80), the right at (224,80), hidden at their own end of the
    // category's page run).
    if let Some(first) = page.first_page {
        // The helper takes the arrow's own top-left; the template's
        // coordinates are the sprite's centre.
        if page.page > first {
            draw_scroll_arrow(fb, 8, 72, 0, page.tick, -1);
        }
        if page.page < page.last_page {
            draw_scroll_arrow(fb, 216, 72, 1, page.tick, 1);
        }
    }

    // The control band (`gText_PickFlipPageCheckCancel`).
    let (pick, flip, check, cancel) = ("PICK+", "FLIP PAGE ", "CHECK ", "CANCEL");
    let total = 8 + small_width(pick) + small_width(flip) + 8 + small_width(check) + 8 + small_width(cancel);
    let mut pen = 236 - total;
    draw_keypad_icon(fb, 11, pen, 146, band_pal);
    pen += 8;
    draw_text_small(fb, pen, 146, pick, band_ink, band_shadow);
    pen += small_width(pick);
    draw_text_small(fb, pen, 146, flip, band_ink, band_shadow);
    pen += small_width(flip);
    draw_keypad_icon(fb, 0, pen, 146, band_pal);
    pen += 8;
    draw_text_small(fb, pen, 146, check, band_ink, band_shadow);
    pen += small_width(check);
    draw_keypad_icon(fb, 1, pen, 146, band_pal);
    pen += 8;
    draw_text_small(fb, pen, 146, cancel, band_ink, band_shadow);
}

/// The Pokédex's habitat page (`DexScreen_DrawMonAreaPage`, src/pokedex_screen.c:2983)
/// — what the mon page's A opens.
///
/// The Kanto map is `sTilemap_AreaMap_Kanto` (12x9 tiles) in the window the
/// page puts at tile (17,4), shifted four tiles down while the Sevii islands
/// are locked (`kantoMapVoff`) — so at (17,8), i.e. (136,64). The markers are
/// one sprite whose subsprite offsets are relative to its own top-left at
/// (104, `kantoMapVoff * 8 + 32` = 64), drawn as an *object window*: inside
/// each shape BG1 (filled with the dex palette's own red, slot 14) is alpha
/// blended 12/8 over the map and everything behind it — that is what the
/// reference frame's "red markers" are.
///
/// The size comparison is two affine sprites in `sPalette_Silhouette` (every
/// non-transparent pixel flat grey): the mon's own front pic centred on
/// (40, 104 + `pokemonOffset`) and the player's front trainer pic on
/// (80, 104 + `trainerOffset`), each scaled by its dex entry's
/// `pokemonScale`/`trainerScale` in 256ths.
pub(crate) struct DexAreaPage<'a> {
    pub species: &'a str,
    pub dex_no: u16,
    pub caught: bool,
    pub types: &'a [String],
    pub entry: Option<&'a firered_data::pokedex_entries::DexEntryText>,
    pub icon: Option<&'a [u8]>,
    pub front: Option<&'a [u8]>,
    pub trainer: Option<&'a [u8]>,
    pub markers: &'a [firered_data::dex_area::AreaMarker],
}

pub(crate) fn draw_dex_area_page(fb: &mut FrameBuffer, page: &DexAreaPage) {
    draw_dex_area_with_catalog(Pokedex::shared(),fb,page);
}

pub(crate) fn draw_dex_area_with_catalog(dex: &Pokedex,fb: &mut FrameBuffer, page: &DexAreaPage) {
    draw_pokedex_toc_bg(fb);
    let pal = &firered_data::pokedex_gen::DEX_PALETTE;
    let c = |slot: usize| {
        let p = pal[slot];
        Rgba::rgb(p[0], p[1], p[2])
    };
    let ink = c(1);
    let shadow = c(3);
    let band_ink = c(15 * 16 + 1);
    let band_shadow = c(15 * 16 + 2);
    let band_pal = &firered_data::pokedex_gen::DEX_PALETTE[15 * 16..16 * 16];
    let small_width = |s: &str| -> i32 {
        s.chars()
            .map(|ch| {
                firered_data::SmallFont::code_char(ch)
                    .map(|code| firered_data::SmallFont::width(code) as i32)
                    .unwrap_or(5)
            })
            .sum()
    };
    // `kantoMapVoff`: 4 while the Sevii islands are locked — the port's own
    // state (the postgame islands are not reachable yet).
    const KANTO_MAP_VOFF: usize = 4;

    // The header band still carries the list's own line (the page clears BG0
    // only from row 2 down, `DexScreen_DrawMonAreaPage`).
    let title = "POKéMON LIST";
    let tw: i32 = title
        .chars()
        .map(|ch| {
            firered_data::LatinFont::code_char(ch)
                .map(|code| firered_data::LatinFont::width(code) as i32)
                .unwrap_or(6)
        })
        .sum();
    draw_text_shadow_ls(fb, (SCREEN_W as i32 - tw) / 2, 2, title, band_ink, band_shadow, 0);

    // The panel: rows 2..17, 28 tiles wide, no divider — its four corners are
    // the sheet's tile 4 with the flips `BG_TILE_H_FLIP` / `BG_TILE_V_FLIP`
    // name, its edges tiles 5 (top/bottom) and 6 (left/right), its body 1.
    blit_dex_tile_flip(fb, 4, 0, 2, false, false);
    blit_dex_tile_flip(fb, 4, 29, 2, true, false);
    for x in 1..29 {
        blit_dex_tile_flip(fb, 5, x, 2, false, false);
        blit_dex_tile_flip(fb, 5, x, 17, false, true);
    }
    for y in 3..17 {
        blit_dex_tile_flip(fb, 6, 0, y, false, false);
        blit_dex_tile_flip(fb, 6, 29, y, true, false);
    }
    for y in 3..17 {
        for x in 1..29 {
            blit_dex_tile_flip(fb, 1, x, y, false, false);
        }
    }
    blit_dex_tile_flip(fb, 4, 0, 17, false, true);
    blit_dex_tile_flip(fb, 4, 29, 17, true, true);

    // The SIZE box: BG0's own frame at left 1, top 9, width 10, height 6
    // (tiles 29/30/31).
    const SIZE_LEFT: usize = 1;
    const SIZE_TOP: usize = 9;
    const SIZE_W: usize = 10;
    const SIZE_H: usize = 6;
    blit_dex_tile_flip(fb, 29, SIZE_LEFT, SIZE_TOP, false, false);
    blit_dex_tile_flip(fb, 29, SIZE_LEFT + 1 + SIZE_W, SIZE_TOP, true, false);
    blit_dex_tile_flip(fb, 29, SIZE_LEFT, SIZE_TOP + 1 + SIZE_H, false, true);
    blit_dex_tile_flip(
        fb,
        29,
        SIZE_LEFT + 1 + SIZE_W,
        SIZE_TOP + 1 + SIZE_H,
        true,
        true,
    );
    for x in SIZE_LEFT + 1..SIZE_LEFT + 1 + SIZE_W {
        blit_dex_tile_flip(fb, 30, x, SIZE_TOP, false, false);
        blit_dex_tile_flip(fb, 30, x, SIZE_TOP + 1 + SIZE_H, false, true);
    }
    for y in SIZE_TOP + 1..SIZE_TOP + 1 + SIZE_H {
        blit_dex_tile_flip(fb, 31, SIZE_LEFT, y, false, false);
        blit_dex_tile_flip(fb, 31, SIZE_LEFT + 1 + SIZE_W, y, true, false);
    }

    // The map window: 12x9 tiles at (17, 4 + KANTO_MAP_VOFF).
    let map_x = 17i32 * 8;
    let map_y = (4 + KANTO_MAP_VOFF) as i32 * 8;
    let map = firered_data::pokedex_gen::AREA_MAP_KANTO;
    for ty in 0..9usize {
        for tx in 0..12usize {
            for y in 0..8usize {
                for x in 0..8usize {
                    let b = map[(ty * 8 + y) * 48 + (tx * 8 + x) / 2];
                    let v = if x % 2 == 0 { b >> 4 } else { b & 0xF };
                    let col = pal[v as usize];
                    fb.set_pixel(
                        (map_x + (tx * 8 + x) as i32) as u32,
                        (map_y + (ty * 8 + y) as i32) as u32,
                        Rgba::rgb(col[0], col[1], col[2]),
                    );
                }
            }
        }
    }

    // The markers: one sprite at (104, KANTO_MAP_VOFF * 8 + 32), its
    // subsprites' offsets relative to that. Inside a shape BG1's own red is
    // blended 12/8 over what is already there.
    let marker_pal = pal[14];
    let marker_red = (marker_pal[0] as u32, marker_pal[1] as u32, marker_pal[2] as u32);
    let sprite_x = 104i32;
    let sprite_y = (KANTO_MAP_VOFF * 8 + 32) as i32;
    let sheet = firered_data::pokedex_gen::AREA_MARKERS;
    // The markers are *one* object window: overlapping shapes do not blend
    // twice, so the union of their masks is collected first and the blend
    // runs once per covered pixel.
    let mut covered: Vec<(i32, i32)> = Vec::new();
    for m in page.markers {
        let Some((off, w, h)) = marker_shape(m.shape) else { continue };
        for y in 0..h {
            for x in 0..w {
                let byte = sheet[off + (y * w + x) as usize / 2];
                let v = if x % 2 == 0 { byte >> 4 } else { byte & 0xF };
                if v == 0 {
                    continue;
                }
                let (px, py) = (sprite_x + m.x + x, sprite_y + m.y + y);
                if !(0..SCREEN_W as i32).contains(&px) || !(0..SCREEN_H as i32).contains(&py) {
                    continue;
                }
                covered.push((px, py));
            }
        }
    }
    covered.sort_unstable();
    covered.dedup();
    for (px, py) in covered {
        let under = fb
            .get_pixel(px as u32, py as u32)
            .map(|c| (c.r as u32, c.g as u32, c.b as u32))
            .unwrap_or((0, 0, 0));
        // The GBA's alpha blend saturates at the channel's top (the hardware
        // works in 5-bit and clamps), so 12/8 over a white map lands on white
        // rather than wrapping.
        let blend = |s: u32, u: u32| ((12 * s + 8 * u) / 16).min(255) as u8;
        fb.set_pixel(
            px as u32,
            py as u32,
            Rgba::rgb(
                blend(marker_red.0, under.0),
                blend(marker_red.1, under.1),
                blend(marker_red.2, under.2),
            ),
        );
    }

    // No markers at all: the wide ellipse and its centred line
    // (`gText_AreaUnknown` at (96 - width) / 2, y 29 inside the window).
    if page.markers.is_empty() {
        let (ew, eh) = (88usize, 16usize);
        let ellipse = firered_data::pokedex_gen::WIDE_ELLIPSE;
        for y in 0..eh {
            for x in 0..ew {
                let b = ellipse[y * (ew / 2) + x / 2];
                let v = if x % 2 == 0 { b >> 4 } else { b & 0xF };
                if v == 0 {
                    continue;
                }
                let col = pal[v as usize];
                fb.set_pixel(
                    (map_x + 4 + x as i32) as u32,
                    (map_y + 28 + y as i32) as u32,
                    Rgba::rgb(col[0], col[1], col[2]),
                );
            }
        }
        let text = "AREA UNKNOWN";
        // The line is its own printer call at window ((96 - width) / 2, 29) —
        // not inside the ellipse's own (4, 28) rect.
        draw_text_small(
            fb,
            map_x + (96 - small_width(text)) / 2,
            map_y + 29,
            text,
            ink,
            shadow,
        );
    }

    // The mini icon (a 32x32 mon icon in its own 4x4 window at tile (1,2)).
    if let Some(icon) = page.icon {
        for y in 0..32usize {
            for x in 0..32usize {
                let o = (y * 32 + x) * 4;
                if icon[o + 3] == 0 {
                    continue;
                }
                fb.set_pixel(
                    (8 + x as i32) as u32,
                    (16 + y as i32) as u32,
                    Rgba::new(icon[o], icon[o + 1], icon[o + 2], 255),
                );
            }
        }
    }

    // Species name window at (5,2): `{NO}` and the number at its own (0,0),
    // the name 3 px in and 12 down.
    draw_small_glyph(fb, 40, 16, firered_data::NO_GLYPH, ink, shadow);
    draw_text_small(fb, 49, 16, &format!("{:03}", page.dex_no), ink, shadow);
    draw_text_shadow_ls(fb, 43, 28, dex.species_label(page.species), ink, shadow, 0);

    // Type chips: the MonTypes window at (5,5), its two 32x12 slots at
    // window (0,1) and (32,1) — one chip when both types match.
    if page.caught {
        if let Some(sd) = dex.species(page.species) {
            for (i, t) in sd.types.iter().take(2).enumerate() {
                if i == 1 && sd.types[0] == *t {
                    break;
                }
                if let Some(id) = dex.type_id(t) {
                    draw_type_chip_id(fb, id as usize, 40 + i as i32 * 32, 41);
                }
            }
        }
    }

    // The two labels, centred in their own windows: SIZE at (2,7) with its
    // text at window y 4, AREA at (18,6) likewise.
    let size = "SIZE";
    draw_text_small(
        fb,
        16 + (80 - small_width(size)) / 2,
        56 + 4,
        size,
        ink,
        shadow,
    );
    let area = "AREA";
    draw_text_small(
        fb,
        144 + (80 - small_width(area)) / 2,
        48 + 4,
        area,
        ink,
        shadow,
    );

    // The two silhouettes (only once the species is caught): every
    // non-transparent pixel of the pic, flat grey, scaled about the sprite's
    // own centre.
    if page.caught {
        if let Some(e) = page.entry {
            let silhouette = Rgba::rgb(82, 82, 82);
            let mut blit = |art: Option<&[u8]>, cx: i32, cy: i32, scale: i32| {
                let Some(art) = art else { return };
                if scale == 0 || art.len() < 64 * 64 * 4 {
                    return;
                }
                let s = 256.0 / scale as f32;
                let half = 32.0 * s;
                let x0 = cx as f32 - half;
                let y0 = cy as f32 - half;
                let span = firered_data::platform::ceil_f32_i32(half * 2.0);
                for dy in 0..span {
                    for dx in 0..span {
                        let (px, py) = (x0 as i32 + dx, y0 as i32 + dy);
                        if !(0..SCREEN_W as i32).contains(&px)
                            || !(0..SCREEN_H as i32).contains(&py)
                        {
                            continue;
                        }
                        let sx = ((px as f32 - x0) / s) as usize;
                        let sy = ((py as f32 - y0) / s) as usize;
                        if sx >= 64 || sy >= 64 {
                            continue;
                        }
                        let o = (sy * 64 + sx) * 4;
                        if art[o + 3] != 0 {
                            fb.set_pixel(px as u32, py as u32, silhouette);
                        }
                    }
                }
            };
            blit(
                page.front,
                40,
                104 + e.pokemon_offset as i32,
                e.pokemon_scale as i32,
            );
            blit(
                page.trainer,
                80,
                104 + e.trainer_offset as i32,
                e.trainer_scale as i32,
            );
        }
    }

    // The control band: `{START_BUTTON}CRY` at (8,2) and
    // `gText_CancelPreviousData` — `{A_BUTTON}CANCEL {B_BUTTON}PREVIOUS
    // DATA` — right-aligned at 236.
    draw_keypad_icon(fb, 4, 8, 146, band_pal);
    draw_text_small(fb, 8 + 24, 146, "CRY", band_ink, band_shadow);
    let (cancel, prev) = ("CANCEL ", "PREVIOUS DATA");
    let w = 8 + small_width(cancel) + 8 + small_width(prev);
    let mut pen = 236 - w;
    draw_keypad_icon(fb, 0, pen, 146, band_pal);
    pen += 8;
    draw_text_small(fb, pen, 146, cancel, band_ink, band_shadow);
    pen += small_width(cancel);
    draw_keypad_icon(fb, 1, pen, 146, band_pal);
    pen += 8;
    draw_text_small(fb, pen, 146, prev, band_ink, band_shadow);
}

/// The marker sheet's seven shapes: (byte offset, width, height), in
/// `sSubsprites` order.
pub(crate) fn marker_shape(name: &str) -> Option<(usize, i32, i32)> {
    // `sSubsprites`' tile offsets (0, 1, 3, 5, 13, 21, 29) are cumulative
    // *tiles*, so the bytes are those times 32: the shapes are 1, 2, 2, 8, 8,
    // 8 and 8 tiles.
    let table: [(&str, usize, i32, i32); 7] = [
        ("MARKER_CIRCULAR", 0, 8, 8),
        ("MARKER_SMALL_H", 32, 16, 8),
        ("MARKER_SMALL_V", 96, 8, 16),
        ("MARKER_MED_H", 160, 32, 16),
        ("MARKER_MED_V", 416, 16, 32),
        ("MARKER_LARGE_H", 672, 32, 16),
        ("MARKER_LARGE_V", 928, 16, 32),
    ];
    table
        .iter()
        .find(|(n, ..)| *n == name)
        .map(|(_, off, w, h)| (*off, *w, *h))
}

/// The mon page's control band (window 1) — `DexScreen_PrintControlInfo`'s
/// own line: `{START_BUTTON}CRY` at (8,2) in colorIdx 4 (white ink, grey
/// shadow) and `gText_NextDataCancel` right-aligned at 236, or `gText_Next`
/// (`{A_BUTTON}NEXT`) alone on the registration page, whose window starts
/// from its bare fill. Window 1 is the *same* window both pages use, so the
/// registration screen can change it while the habitat page is still up —
/// exactly what the ROM's `case 8` does (docs/regression-m846).
pub(crate) fn draw_dex_mon_page_band(fb: &mut FrameBuffer, just_registered: bool) {
    let pal = &firered_data::pokedex_gen::DEX_PALETTE;
    let c = |slot: usize| {
        let p = pal[slot];
        Rgba::rgb(p[0], p[1], p[2])
    };
    let band_ink = c(15 * 16 + 1);
    let band_shadow = c(15 * 16 + 2);
    let band_pal = &firered_data::pokedex_gen::DEX_PALETTE[15 * 16..16 * 16];
    let small_width = |s: &str| -> i32 {
        s.chars()
            .map(|ch| {
                firered_data::SmallFont::code_char(ch)
                    .map(|code| firered_data::SmallFont::width(code) as i32)
                    .unwrap_or(5)
            })
            .sum()
    };
    if just_registered {
        let next = "NEXT";
        let mut pen = 236 - (8 + small_width(next));
        draw_keypad_icon(fb, 0, pen, 146, band_pal);
        pen += 8;
        draw_text_small(fb, pen, 146, next, band_ink, band_shadow);
    } else {
        draw_keypad_icon(fb, 4, 8, 146, band_pal);
        draw_text_small(fb, 8 + 24, 146, "CRY", band_ink, band_shadow);
        let (next, cancel) = ("NEXT DATA ", "CANCEL");
        let w = 8 + small_width(next) + 8 + small_width(cancel);
        let mut pen = 236 - w;
        draw_keypad_icon(fb, 0, pen, 146, band_pal);
        pen += 8;
        draw_text_small(fb, pen, 146, next, band_ink, band_shadow);
        pen += small_width(next);
        draw_keypad_icon(fb, 1, pen, 146, band_pal);
        pen += 8;
        draw_text_small(fb, pen, 146, cancel, band_ink, band_shadow);
    }
}

/// The Pokédex's mon page (`DexScreen_DrawMonDexPage`, src/pokedex_screen.c:2924)
/// — what the NUMERICAL MODE list's A opens.
///
/// The screen is four background layers deep, and only two of them draw
/// anything: BG0 carries the top band (`POKéMON LIST`, which this page does
/// not clear) and the bottom band, BG3 carries the panel
/// `DexScreen_DexPageZoomEffectFrame(3, 6)` lays down — 28 tiles wide, 14 tall
/// with its divider in row 11, i.e. rows 2..17, from `sKantoDexTiles` 4/5/6/
/// 1/7/8/9/2/10/11 — and BG1's three windows are *invisible* as windows: each
/// is filled with palette index 0, which is transparent on a GBA background,
/// so the stats and flavor text only show once a printer has written into
/// their tile data and the pic window carries the mon's own palette 9.
///
/// Positions are the window templates' own (`sWindowTemplate_DexEntry_*`,
/// :598-626) plus each printer's offset inside its window:
///
/// | field | window | inside → screen |
/// |---|---|---|
/// | `{NO}` + three digits | SpeciesStats (2,3) | (0,8)/(9,8) → (16,32)/(25,32) |
/// | species name | … | (28,8) → (44,32) |
/// | category + `" POKéMON"` | … | (0,24) → (16,48) |
/// | `HT` + value | … | (0,36)/(30,36) → (16,60)/(46,60) |
/// | `WT` + value + `lbs.` | … | (0,48)/(30,48) → (16,72)/(46,72) |
/// | footprint | … | (88,40) → (104,64) |
/// | dex text | FlavorText (0,11) | (0,8) → (0,96), centred on its longest line |
/// | front pic | MonPic (19,3) | 64x64 at (152,24) |
///
/// The header band is *not* this page's: `DexScreen_DrawMonDexPage` clears
/// BG0 only from row 2 down, so window 0 keeps whatever put it there — the
/// mon list's own `gText_PokedexList` when the page was opened from the list
/// (the port's `POKéMON LIST`), and the newly registered habitat's name when
/// `DexScreen_RegisterMonToPokedex` walked in from the category page —
/// `header` is that line either way. `just_registered` is the rest of
/// `DexScreen_DrawMonDexPage(TRUE)`'s difference: window 1 prints only
/// `gText_Next` and skips the `{START_BUTTON}CRY` label.
pub(crate) fn draw_dex_mon_page(
    fb: &mut FrameBuffer,
    species: &str,
    dex_no: u16,
    caught: bool,
    entry: Option<&firered_data::pokedex_entries::DexEntryText>,
    footprint: Option<&[u8]>,
    front: Option<&[u8]>,
    header: &str,
    just_registered: bool,
) {
    draw_dex_mon_page_with_catalog(Pokedex::shared(),fb,species,dex_no,caught,entry,footprint,front,header,just_registered);
}

pub(crate) fn draw_dex_mon_page_with_catalog(
    dex: &Pokedex,
    fb: &mut FrameBuffer,
    species: &str,
    dex_no: u16,
    caught: bool,
    entry: Option<&firered_data::pokedex_entries::DexEntryText>,
    footprint: Option<&[u8]>,
    front: Option<&[u8]>,
    header: &str,
    just_registered: bool,
) {
    draw_pokedex_toc_bg(fb);
    let pal = &firered_data::pokedex_gen::DEX_PALETTE;
    let c = |slot: usize| {
        let p = pal[slot];
        Rgba::rgb(p[0], p[1], p[2])
    };
    let ink = c(1);
    let shadow = c(3);
    // Window 0/1 carry palette 15: slot 1 is white, slot 2 the dark grey.
    let band_ink = c(15 * 16 + 1);
    let band_shadow = c(15 * 16 + 2);
    // The stat lines below advance by the small font's own width table, icons
    // included (`DexScreen_PrintMonCategory`'s `" POKéMON"` and the height and
    // weight values).
    let small_width = |s: &str| -> i32 {
        s.chars()
            .map(|ch| {
                firered_data::SmallFont::code_char(ch)
                    .map(|code| firered_data::SmallFont::width(code) as i32)
                    .unwrap_or(5)
            })
            .sum()
    };

    // BG3's panel: `DexScreen_DexPageZoomEffectFrame(3, 6)` with the mon
    // page's own tile (row 0 of the mode list), which sizes to width 28
    // (capped), height 14 (capped) at left 0, top 2 — its divider then lands
    // in row 11 and its bottom edge in row 17.
    for row in 2..=17usize {
        let (left, body, right) = match row {
            2 => (4, 5, 4),
            11 => (7, 8, 7),
            17 => (10, 11, 10),
            r if r < 11 => (6, 1, 6),
            _ => (9, 2, 9),
        };
        blit_dex_tile(fb, left, 0, row, false);
        for x in 1..29 {
            blit_dex_tile(fb, body, x, row, false);
        }
        blit_dex_tile(fb, right, 29, row, true);
    }

    // The header band's line, from whoever put it there (`DexScreen_DrawMon
    // DexPage` clears BG0 only from row 2 down, so window 0 keeps what it
    // had): the list's own title normally, the habitat's name when the
    // registration screen walked in from a category page.
    let title = header;
    let tw: i32 = title
        .chars()
        .map(|ch| {
            firered_data::LatinFont::code_char(ch)
                .map(|code| firered_data::LatinFont::width(code) as i32)
                .unwrap_or(6)
        })
        .sum();
    draw_text_shadow_ls(fb, (SCREEN_W as i32 - tw) / 2, 2, title, band_ink, band_shadow, 0);

    draw_dex_mon_page_band(fb, just_registered);

    // The stats window: `DexScreen_PrintMonDexNo` prints the `{NO}` ligature
    // and the three-digit number 9 px later, then the name at x 28.
    draw_small_glyph(fb, 16, 32, firered_data::NO_GLYPH, ink, shadow);
    draw_text_small(fb, 25, 32, &format!("{:03}", dex_no), ink, shadow);
    draw_text_shadow_ls(
        fb,
        44,
        32,
        dex.species_label(species),
        ink,
        shadow,
        0,
    );
    // Category: an uncaught species prints eleven question marks instead
    // (`DexScreen_PrintMonCategory`), then ` POKéMON` follows the value.
    let category = if caught {
        entry.map(|e| e.category.clone()).unwrap_or_default()
    } else {
        "???????????".to_string()
    };
    let cat = category.split(' ').next().unwrap_or("").to_string();
    draw_text_small(fb, 16, 48, &cat, ink, shadow);
    draw_text_small(fb, 16 + small_width(&cat), 48, " POKéMON", ink, shadow);
    // Height and weight: the labels at the window's x 0, the values at x 30,
    // both printed under `MIN_LETTER_SPACING 5`.
    let (ht, wt) = match (caught, entry) {
        (true, Some(e)) => (e.feet_inches(), e.pounds()),
        _ => ("??'??".to_string(), "????.?".to_string()),
    };
    draw_text_small(fb, 16, 60, "HT", ink, shadow);
    draw_text_small_min_ls(fb, 46, 60, &ht, ink, shadow, 5);
    draw_text_small(fb, 16, 72, "WT", ink, shadow);
    draw_text_small_min_ls(fb, 46, 72, &wt, ink, shadow, 5);
    draw_text_small(fb, 46 + small_width_min_ls(&wt, 5), 72, " lbs.", ink, shadow);
    // The footprint sits at window (88,40) — screen (104,64) — and only a
    // caught species has one.
    if caught {
        if let Some(fp) = footprint {
            for y in 0..firered_data::FOOTPRINT_H {
                let hi = fp[y * 2] as u16;
                let lo = fp[y * 2 + 1] as u16;
                for x in 0..firered_data::FOOTPRINT_W {
                    let bit = if x < 8 { hi >> (7 - x) } else { lo >> (15 - x) };
                    if bit & 1 != 0 {
                        fb.set_pixel((104 + x as i32) as u32, (64 + y as i32) as u32, ink);
                    }
                }
            }
        }
    }

    // The dex text: FONT_NORMAL in the flavor window at (0,8) — screen y 96 —
    // its whole block centred on the longest line, every line then starting
    // at that x (`DexScreen_PrintMonFlavorText`). Its shadow is the window
    // palette's slot 2, one step darker than the rest of the page's text.
    if caught {
        if let Some(e) = entry {
            let lines: Vec<&str> = e.desc.split('\n').collect();
            let widest = lines.iter().map(|l| latin_width(l)).max().unwrap_or(0);
            let x = ((240 - widest) / 2).max(0);
            for (i, line) in lines.iter().enumerate() {
                draw_text_shadow_ls(fb, x, 96 + i as i32 * 14, line, ink, c(2), 0);
            }
        }
    }

    // The mon's front pic at its full 64x64 in the pic window at tile (19,3).
    if let Some(front) = front {
        for y in 0..64usize {
            for x in 0..64usize {
                let o = (y * 64 + x) * 4;
                if front[o + 3] == 0 {
                    continue;
                }
                let (px, py) = (152 + x as i32, 24 + y as i32);
                if (0..SCREEN_W).contains(&px) && (0..SCREEN_H).contains(&py) {
                    fb.set_pixel(
                        px as u32,
                        py as u32,
                        Rgba::new(front[o], front[o + 1], front[o + 2], 255),
                    );
                }
            }
        }
    }
}

impl StartMenu {

    /// One habitat page's own four slots: the species (`DEX_CATEGORY_PAGES`)
    /// and whether each has been caught (the plate prints a ball for those).
    pub(crate) fn category_page_slots(
        category: usize,
        page: usize,
        seen: &[String],
        caught: &[String],
    ) -> Vec<(String, bool)> {
        firered_data::dex_categories_gen::DEX_CATEGORY_PAGES
            .get(category)
            .and_then(|pages| pages.get(page))
            .map(|species| {
                species
                    .iter()
                    .filter(|name| seen.iter().any(|s| s == *name))
                    .map(|name| (name.to_string(), caught.iter().any(|c| c == name)))
                    .collect()
            })
            .unwrap_or_default()
    }
}
