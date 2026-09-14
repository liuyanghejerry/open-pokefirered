//! The summary screen (src/pokemon_summary_screen.c): the page's own BG
//! tilemap, its 4bpp tile sheet, the bar strips and their palettes, as
//! `extract_summary` writes them.

/// The screen's tile sheet: 16x32 tiles of 4bpp nibbles, row-major.
pub fn bg_tiles() -> &'static [u8] {
    include_bytes!("../../../assets/summary/bg_tiles.bin")
}

/// The sheet's palette as RGBA: the page's tilemap names its bank in the
/// entry's top bits (7 banks of 16 colours).
pub fn bg_pal() -> &'static [u8] {
    include_bytes!("../../../assets/summary/bg_pal.bin")
}

/// The INFO page's 32x20 u16 tilemap (`gSummaryScreen_PageInfo_Tilemap`).
pub fn page_info_map() -> &'static [u8] {
    include_bytes!("../../../assets/summary/page_info_map.bin")
}

/// The SKILLS page's 32x20 u16 tilemap (`gSummaryScreen_PageSkills_Tilemap`).
pub fn page_skills_map() -> &'static [u8] {
    include_bytes!("../../../assets/summary/page_skills_map.bin")
}

/// The KNOWN MOVES page's 32x32 u16 tilemap (`gSummaryScreen_PageMoves_Tilemap`).
pub fn page_moves_map() -> &'static [u8] {
    include_bytes!("../../../assets/summary/page_moves_map.bin")
}

/// The ability line's text (`gAbilityNames` / `gAbilityDescriptionPointers`):
/// the description sentence for an ability's run-together upper-case name
/// ("BLAZE" -> "Ups FIRE moves in a pinch.").
pub fn ability_text(name: &str) -> Option<&'static str> {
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
    let art = include_bytes!("../../../assets/summary/type_icons.bin");
    let n = art.len() / (TYPE_ICON_W * TYPE_ICON_H * 4);
    let start = index.min(n - 1) * TYPE_ICON_W * TYPE_ICON_H * 4;
    &art[start..start + TYPE_ICON_W * TYPE_ICON_H * 4]
}

pub const TYPE_ICON_W: usize = 32;
pub const TYPE_ICON_H: usize = 12;

/// The keypad icons the controls strip prints (`gKeypadIconTiles`,
/// `sKeypadIcons`): 8x12 per button, in the order the extractor wrote them —
/// A, B, LEFT, RIGHT, UPDOWN, LEFTRIGHT.
pub fn keypad_icon(index: usize) -> &'static [u8] {
    let art = include_bytes!("../../../assets/summary/keypad_icons.bin");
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
        for map in [page_info_map(), page_skills_map(), page_moves_map()] {
            assert_eq!(map.len() % (MAP_W * 2), 0);
            assert!(map.len() >= MAP_W * MAP_H * 2);
            // A drawn page: most of the screen's cells carry tiles (the INFO
            // and SKILLS pages draw both halves, the KNOWN MOVES page only the
            // right one — its left half is the layer below).
            let drawn = (0..SCREEN_TILES_H)
                .flat_map(|ty| (0..SCREEN_TILES_W).map(move |tx| (tx, ty)))
                .filter(|&(tx, ty)| entry(map, tx, ty).0 > 0)
                .count();
            assert!(drawn > 250, "the page's tiles ({drawn} of 600 cells)");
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
    }
}
