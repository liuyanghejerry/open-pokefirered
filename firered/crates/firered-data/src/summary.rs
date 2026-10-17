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

/// The INFO page's 32x20 u16 tilemap (`gSummaryScreen_PageInfo_Tilemap`).
pub fn page_info_map() -> &'static [u8] {
    crate::studio_ui_tiles::layout("summary","page_info_map").unwrap_or(include_bytes!("../../../assets/summary/page_info_map.bin"))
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

/// The move-selection cursor's 64x32 red frame (`sMoveSelectionCursorTiles_Left`
/// / `_Right`, frame 0 of each sheet), drawn at (120, y) and (184, y).
pub fn move_cursor(left: bool) -> &'static [u8] {
    if left {
        include_bytes!("../../../assets/summary/move_cursor_left.bin")
    } else {
        include_bytes!("../../../assets/summary/move_cursor_right.bin")
    }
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
