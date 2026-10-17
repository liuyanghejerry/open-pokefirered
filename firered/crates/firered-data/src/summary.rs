//! The summary screen (src/pokemon_summary_screen.c): the page's own BG
//! tilemap, its 4bpp tile sheet, the bar strips and their palettes, as
//! `extract_summary` writes them.

/// The screen's tile sheet: 16x32 tiles of 4bpp nibbles, row-major.
pub fn bg_tiles() -> &'static [u8] {
    crate::studio_ui_tiles::tiles("summary").unwrap_or(include_bytes!("../../../assets/summary/bg_tiles.bin"))
}

/// The sheet's palette as RGBA: the page's tilemap names its bank in the
/// entry's top bits (7 banks of 16 colours).
pub fn bg_pal() -> &'static [u8] {
    crate::studio_ui_tiles::palette("summary").unwrap_or(include_bytes!("../../../assets/summary/bg_pal.bin"))
}

/// Summary's own eight32x8 OBJ frames, in source PSN/PRZ/SLP/FRZ/BRN/PKRS/FNT/blank order.
pub fn status_icon_sheet() -> &'static [u8] {
    include_bytes!("../../../assets/summary/status_icons.bin")
}

/// Original AILMENT_* value, excluding NONE and out-of-range bytes.
pub fn status_icon(ailment: u8) -> Option<&'static [u8]> {
    if !(1..=7).contains(&ailment) { return None; }
    let start=usize::from(ailment-1)*32*8*4;
    Some(&status_icon_sheet()[start..start+32*8*4])
}

/// All16 combinations of circle/square/triangle/heart in the Summary palette.
pub fn marking_sheet() -> &'static [u8] {
    include_bytes!("../../../assets/summary/markings.bin")
}

pub fn marking_combo(markings: u8) -> &'static [u8] {
    let start=usize::from(markings&15)*32*8*4;
    &marking_sheet()[start..start+32*8*4]
}

/// The separate8x8 cured-Pokerus OBJ; active Pokerus instead uses its status frame.
pub fn pokerus_cured_icon() -> &'static [u8] {
    include_bytes!("../../../assets/summary/pokerus_cured.bin")
}

/// The INFO page's 32x20 u16 tilemap (`gSummaryScreen_PageInfo_Tilemap`).
pub fn page_info_map() -> &'static [u8] {
    crate::studio_ui_tiles::layout("summary","page_info_map").unwrap_or(include_bytes!("../../../assets/summary/page_info_map.bin"))
}

/// An egg's INFO page, with its own field labels.
pub fn page_egg_map() -> &'static [u8] {
    include_bytes!("../../../assets/summary/page_egg_map.bin")
}

/// The SKILLS page's 32x20 u16 tilemap (`gSummaryScreen_PageSkills_Tilemap`).
pub fn page_skills_map() -> &'static [u8] {
    crate::studio_ui_tiles::layout("summary","page_skills_map").unwrap_or(include_bytes!("../../../assets/summary/page_skills_map.bin"))
}

/// The KNOWN MOVES page's 32x32 u16 tilemap (`gSummaryScreen_PageMoves_Tilemap`).
pub fn page_moves_map() -> &'static [u8] {
    crate::studio_ui_tiles::layout("summary","page_moves_map").unwrap_or(include_bytes!("../../../assets/summary/page_moves_map.bin"))
}

/// The same page with one move picked (`gSummaryScreen_PageMovesInfo_Tilemap`).
pub fn page_moves_info_map() -> &'static [u8] {
    crate::studio_ui_tiles::layout("summary","page_moves_info_map").unwrap_or(include_bytes!("../../../assets/summary/page_moves_info_map.bin"))
}

/// BG3's fixed pane: the short icon pane while viewing details and the large
/// portrait pane on KNOWN MOVES. These are the original complete tilemaps.
pub fn moves_backdrop_map(details: bool) -> &'static [u8] {
    if details {
        include_bytes!("../../../assets/summary/moves_details_base_map.bin")
    } else {
        include_bytes!("../../../assets/summary/moves_base_map.bin")
    }
}

/// The move-selection cursor's red 64x32 frame. Preserve the original API for
/// callers that only need the moving red cursor.
pub fn move_cursor(left: bool) -> &'static [u8] {
    move_cursor_frame(left, false)
}

/// Red (ANIMCMD_FRAME(0)) or blue (ANIMCMD_FRAME(0x20)) half of the original
/// 64x64 sheet. The blue pair stays on the source row during a move swap.
pub fn move_cursor_frame(left: bool, blue: bool) -> &'static [u8] {
    let sheet: &'static [u8] = if left {
        include_bytes!("../../../assets/summary/move_cursor_left.bin")
    } else {
        include_bytes!("../../../assets/summary/move_cursor_right.bin")
    };
    let offset = usize::from(blue) * 64 * 32 * 4;
    &sheet[offset..offset + 64 * 32 * 4]
}

/// A move's own description (`gMoveDescriptionPointers`, keyed by the MOVE_*
/// name the move tables use). The text keeps the game's `\n` line breaks.
pub fn move_text(name: &str) -> Option<&'static str> {
    if let Some(text)=crate::Pokedex::shared().move_(name).and_then(|m|m.description.as_deref()){return Some(text);}
    static TABLE: std::sync::OnceLock<std::collections::HashMap<String, String>> =
        std::sync::OnceLock::new();
    let table = TABLE.get_or_init(|| {
        serde_json::from_str(include_str!("../../../assets/summary/move_text.json"))
            .unwrap_or_default()
    });
    table.get(name).map(String::as_str)
}

/// The ability line's text (`gAbilityNames` / `gAbilityDescriptionPointers`):
/// the description sentence for an ability's run-together upper-case name
/// ("BLAZE" -> "Ups FIRE moves in a pinch.").
pub fn ability_text(name: &str) -> Option<&'static str> {
    if let Some(a) = crate::studio_abilities::get(name) { return Some(&a.description); }
    if let Some(custom)=crate::authored_abilities::get(name) { return Some(&custom.description); }
    static TABLE: std::sync::OnceLock<std::collections::HashMap<String, String>> =
        std::sync::OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let raw = include_str!("../../../assets/summary/ability_text.json");
        serde_json::from_str(raw).unwrap_or_default()
    });
    table.get(name).map(String::as_str)
}

/// The HP bar's 96x8 fill strip (`gSummaryScreen_HpBar_Gfx`).
pub fn hp_bar() -> &'static [u8] {
    include_bytes!("../../../assets/summary/hp_bar.bin")
}

/// The EXP bar's 96x8 fill strip.
pub fn exp_bar() -> &'static [u8] {
    include_bytes!("../../../assets/summary/exp_bar.bin")
}

/// The bars' shared palette (`gSummaryScreen_HpExpBar_Pal`).
pub fn bar_pal() -> &'static [u8] {
    include_bytes!("../../../assets/summary/bar_pal.bin")
}

/// The HP bar's three shades (`sHpBarPals`: the sheet palette, then
/// hp_bar_yellow.gbapal and hp_bar_red.gbapal) as RGBA, 16 colours each.
pub fn bar_shades() -> &'static [u8] {
    include_bytes!("../../../assets/summary/bar_shades.bin")
}

/// The type chips (`BlitMenuInfoIcon` over `gMenuInfoElements_Gfx` and its
/// `pokemon_types.pal`): one 32x12 icon per TYPE_* id, NORMAL first.
pub fn type_icon(index: usize) -> &'static [u8] {
    let art = crate::studio_ui_art::sheet("types").unwrap_or(include_bytes!("../../../assets/summary/type_icons.bin"));
    let n = art.len() / (TYPE_ICON_W * TYPE_ICON_H * 4);
    let start = index.min(n - 1) * TYPE_ICON_W * TYPE_ICON_H * 4;
    &art[start..start + TYPE_ICON_W * TYPE_ICON_H * 4]
}

pub const TYPE_ICON_W: usize = 32;
pub const TYPE_ICON_H: usize = 12;

/// The caught marker the Pokédex list prints on a registered species
/// (`BlitMenuInfoIcon(MENU_INFO_ICON_CAUGHT, ...)`, src/pokedex_screen.c:1557):
/// `sMenuInfoIcons[MENU_INFO_ICON_CAUGHT] = {12, 12, 0x00}` (list_menu.c:54) —
/// the same sheet the type chips come from, its top-left 12x12, RGBA.
pub fn caught_icon() -> &'static [u8] {
    crate::studio_ui_art::sheet("caught").unwrap_or(include_bytes!("../../../assets/summary/caught_icon.bin"))
}

pub const CAUGHT_ICON_W: usize = 12;
pub const CAUGHT_ICON_H: usize = 12;

/// The keypad icons the controls strip prints (`gKeypadIconTiles`,
/// `sKeypadIcons`): 8x12 per button, in the order the extractor wrote them —
/// A, B, LEFT, RIGHT, UPDOWN, LEFTRIGHT.
pub fn keypad_icon(index: usize) -> &'static [u8] {
    let art = crate::studio_ui_art::sheet("keypad").unwrap_or(include_bytes!("../../../assets/summary/keypad_icons.bin"));
    let stride = KEYPAD_ICON_W * KEYPAD_ICON_H * 4;
    let n = art.len() / stride;
    let start = index.min(n - 1) * stride;
    &art[start..start + stride]
}

pub const KEYPAD_ICON_W: usize = 8;
pub const KEYPAD_ICON_H: usize = 12;
/// Index of each icon in the extracted sheet.
pub const KEYPAD_A: usize = 0;
pub const KEYPAD_LEFT: usize = 2;
pub const KEYPAD_RIGHT: usize = 3;
pub const KEYPAD_UPDOWN: usize = 4;
pub const KEYPAD_LEFTRIGHT: usize = 5;

/// The page-progress bar (`PokeSum_DrawPageProgressTiles`): 48x16 RGBA, index
/// 0 transparent, drawn at screen (104, 0).
pub fn page_progress() -> &'static [u8] {
    include_bytes!("../../../assets/summary/page_progress.bin")
}

/// The one-page progress marker shown for an egg.
pub fn page_progress_egg() -> &'static [u8] {
    include_bytes!("../../../assets/summary/page_progress_egg.bin")
}

pub const PAGE_PROGRESS_W: usize = 48;
pub const PAGE_PROGRESS_H: usize = 16;

/// The same bar with the SKILLS page selected (`PokeSum_DrawPageProgressTiles`'
/// PSS_PAGE_SKILLS arm names its own six tiles).
pub fn page_progress_skills() -> &'static [u8] {
    include_bytes!("../../../assets/summary/page_progress_skills.bin")
}

/// …and with the KNOWN MOVES page selected.
pub fn page_progress_moves() -> &'static [u8] {
    include_bytes!("../../../assets/summary/page_progress_moves.bin")
}

/// …and with a move picked (`PSS_PAGE_MOVES_INFO`).
pub fn page_progress_moves_info() -> &'static [u8] {
    include_bytes!("../../../assets/summary/page_progress_moves_info.bin")
}

/// SELECT_MOVE has no other-page pills; the last two tiles mark details.
pub fn page_progress_select_move() -> &'static [u8] {
    include_bytes!("../../../assets/summary/page_progress_select_move.bin")
}

/// The screen's tilemap dimensions (30x20 tiles are on screen; the map is
/// 32 wide).
pub const MAP_W: usize = 32;
pub const MAP_H: usize = 20;
/// BG screen dimensions in tiles.
pub const SCREEN_TILES_W: usize = 30;
pub const SCREEN_TILES_H: usize = 20;

/// One tilemap entry: tile index, h/v flip and the palette bank.
pub fn entry(map: &[u8], tx: usize, ty: usize) -> (usize, bool, bool, usize) {
    let i = (ty * MAP_W + tx) * 2;
    let e = u16::from_le_bytes([map[i], map[i + 1]]);
    (
        (e & 0x3FF) as usize,
        e & 0x400 != 0,
        e & 0x800 != 0,
        ((e >> 12) & 0xF) as usize,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_cursor_colours_match_complete_original_indexed_sheets() {
        // Independent expansion of the original P-mode 64x64 PNGs. Index0
        // is transparent; the red/blue ANIMCMD offsets are 0 and0x20 tiles.
        let original = include_bytes!("../tests/fixtures/summary_move_cursor_original_rgba.bin");
        assert_eq!(original.len(), 4 * 64 * 32 * 4);
        for (side, left) in [true, false].into_iter().enumerate() {
            for blue in [false, true] {
                let offset = (side * 2 + usize::from(blue)) * 64 * 32 * 4;
                assert_eq!(move_cursor_frame(left, blue), &original[offset..offset + 64 * 32 * 4]);
            }
            assert_eq!(move_cursor(left), move_cursor_frame(left, false));
            assert_ne!(move_cursor_frame(left, false), move_cursor_frame(left, true));
        }
    }

    /// The INFO page's map is a real screen's worth of entries, and its first
    /// cells carry tile/palette data rather than blanks.
    #[test]
    fn page_info_map_is_a_screen() {
        // Each page's map is a screen or more of entries, and carries the
        // tiles it owns: the INFO and SKILLS pages draw both halves, the KNOWN
        // MOVES page only the right one and the picked-move page only its
        // lower-left box (the rest is the layer below).
        for (map, least) in [
            (page_info_map(), 350),
            (page_egg_map(), 350),
            (page_skills_map(), 350),
            (page_moves_map(), 250),
            (page_moves_info_map(), 200),
        ] {
            assert_eq!(map.len() % (MAP_W * 2), 0);
            assert!(map.len() >= MAP_W * MAP_H * 2);
            let drawn = (0..SCREEN_TILES_H)
                .flat_map(|ty| (0..SCREEN_TILES_W).map(move |tx| (tx, ty)))
                .filter(|&(tx, ty)| entry(map, tx, ty).0 > 0)
                .count();
            assert!(drawn > least, "the page's tiles ({drawn} of 600 cells)");
        }
        assert!(bg_tiles().len() >= 16 * 32 * 64 / 4 * 4, "a 4bpp sheet");
        assert!(bg_pal().len() >= 7 * 16 * 4, "the tilemap's banks");
        // The bars ship pixel indices: the HP bar is drawn in one of three
        // shades, so no colour is baked into the strip.
        assert_eq!(hp_bar().len(), 96 * 8);
        assert_eq!(exp_bar().len(), 96 * 8);
        assert_eq!(bar_pal().len(), 16 * 4);
        assert_eq!(bar_shades().len(), 3 * 16 * 4);
        assert_eq!(
            ability_text("BLAZE"),
            Some("Ups FIRE moves in a pinch."),
            "the ability line's text"
        );
        assert_eq!(ability_text("NOT_AN_ABILITY"), None);
        assert_eq!(move_cursor(true).len(), 64 * 32 * 4);
        assert_eq!(move_cursor(false).len(), 64 * 32 * 4);
        assert_eq!(
            move_text("SCRATCH"),
            Some("Hard, pointed, and\nsharp claws rake\nthe foe."),
            "a move's own description"
        );
    }
}

#[cfg(test)]
#[path = "summary_indicators_asset_tests.rs"]
mod indicator_asset_tests;
