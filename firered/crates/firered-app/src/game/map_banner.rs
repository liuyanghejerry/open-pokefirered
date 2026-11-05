use super::*;

/// Map-name banner lifetime (map_name_popup.c Task_MapNamePopup): slide-in
/// 12 frames + hold 121 (timer > 120) + slide-out 12.
pub(super) const BANNER_SLIDE_IN: u32 = 12;

pub(super) const BANNER_HOLD: u32 = 121;

pub(super) const BANNER_FRAMES: u32 = BANNER_SLIDE_IN + BANNER_HOLD + BANNER_SLIDE_IN;

/// `MapNamePopupCreateWindow`'s window template (map_name_popup.c:147): bg 0,
/// tile (1, 29), 14x2 tiles — 112x16 px. Measured on the ROM's own popup
/// frame (docs/regression-m628): once settled the window's *content* sits at
/// (8, 0) — the frame's top edge is off-screen, its bottom rings land on rows
/// 16..21, and the name's pen (content y + 2) puts the first ink row at 5.
pub(super) const BANNER_WINDOW_X: i32 = 8;

pub(super) const BANNER_WINDOW_Y: i32 = 0;

pub(super) const BANNER_WINDOW_W: i32 = 112;

pub(super) const BANNER_WINDOW_H: i32 = 16;

/// MapNamePopupCreateWindow expands the original 14-tile window by five
/// tiles for ordinary floors and eight for the roof (floorNum == 127).
pub(super) fn banner_window_width(name:&str)->i32 {
    match GameMap::floor_number(name) {
        0=>BANNER_WINDOW_W,
        127=>BANNER_WINDOW_W+8*8,
        _=>BANNER_WINDOW_W+5*8,
    }
}

/// Original region name plus the signed floor byte. Custom maps outside the
/// original header table retain their readable asset-name fallback.
pub(super) fn banner_text(name: &str) -> String {
    if let Some(label) = GameMap::display_name(name) { return label.to_owned(); }
    // GetMapName(regionMapSectionId, 0), then MapNamePopupAppendFloorNum.
    // A room/floor suffix in the asset identifier is not a native floor byte.
    if let Some(section)=firered_data::region_map::native_section_name(name) {
        let floor=GameMap::floor_number(name);
        return match floor {
            0=>section.to_owned(),
            127=>format!("{section} ROOFTOP"),
            n if n<0=>format!("{section} B{}F",-(n as i16)),
            n=>format!("{section} {n}F"),
        };
    }

    default_banner_text(name)
}

pub(super) fn default_banner_text(name: &str) -> String {
    let name = name.strip_prefix("Johto_").unwrap_or(name);
    let clean = name.replace('_', " ");
    let cs: Vec<char> = clean.chars().collect();
    let mut out = String::new();
    for (i, c) in cs.iter().enumerate() {
        if i > 0 {
            let prev = cs[i - 1];
            if (prev.is_lowercase() && c.is_uppercase())
                || (prev.is_alphabetic() && c.is_numeric())
            {
                out.push(' ');
            }
        }
        out.push(*c);
    }
    out.to_uppercase()
}
