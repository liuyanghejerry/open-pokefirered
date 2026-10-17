//! Original map-preview headers and graphics pointers, verified against retail
//! BPRE. Rendering/preview tasks belong to the app; these are native records.
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewType { Cave, Forest, Any }

#[derive(Debug, Deserialize)]
pub struct MapPreviewScreen {
    pub map_section: String,
    pub section_id: u8,
    #[serde(rename="type")]
    pub kind: u8,
    pub flag: String,
    pub flag_id: u16,
    pub tiles: u32,
    pub tilemap: u32,
    pub palette: u32,
}

pub fn screens() -> &'static [MapPreviewScreen] {
    static SCREENS: OnceLock<Vec<MapPreviewScreen>> = OnceLock::new();
    SCREENS.get_or_init(|| serde_json::from_str(include_str!(
        "../../../assets/map_previews.json")).expect("retail map-preview records"))
}

pub fn screen_for_map(map: &str) -> Option<&'static MapPreviewScreen> {
    let section=crate::dex_area::map_section(map)?;
    screens().iter().find(|screen|screen.map_section==section)
}

/// MapHasPreviewScreen tests the table/type, irrespective of its visited flag.
pub fn has_preview(map: &str, kind: PreviewType) -> bool {
    screen_for_map(map).is_some_and(|screen|match kind {
        PreviewType::Cave=>screen.kind==0,
        PreviewType::Forest=>screen.kind==1,
        PreviewType::Any=>true,
    })
}

/// WarpFadeOutScreen's cross-section cave-preview exception precedes the
/// normal map-type transition table. Use exact native sections, not names.
pub fn overrides_warp_fade_to_black(from: &str, to: &str) -> bool {
    match (crate::dex_area::map_section(from),crate::dex_area::map_section(to)) {
        (Some(from),Some(to_section))=>from!=to_section && has_preview(to,PreviewType::Cave),
        _=>false,
    }
}

/// Retail preview BG0 data. The tilemap is 32 columns by 20 rows; the
/// visible screen uses its first 30 columns. Palette banks are 13 through 15.
#[derive(Clone, Copy)]
pub struct MapPreviewGraphics {
    pub tiles: &'static [u8],
    pub tilemap: &'static [u8],
    pub palette: &'static [u8],
}

impl MapPreviewGraphics {
    /// Native RGB555 before any palette blend, including BG color zero.
    pub fn pixel_rgb555(&self, x: usize, y: usize) -> Option<u16> {
        if x >= 240 || y >= 160 { return None; }
        let cell = ((y / 8) * 32 + x / 8) * 2;
        let entry = u16::from_le_bytes([*self.tilemap.get(cell)?, *self.tilemap.get(cell + 1)?]);
        let bank = (entry >> 12).checked_sub(13)? as usize;
        if bank >= 3 { return None; }
        let px = if entry & 0x400 != 0 { 7 - x % 8 } else { x % 8 };
        let py = if entry & 0x800 != 0 { 7 - y % 8 } else { y % 8 };
        let byte = *self.tiles.get((entry as usize & 0x3ff) * 32 + py * 4 + px / 2)?;
        let ink = if px % 2 == 0 { byte & 15 } else { byte >> 4 } as usize;
        let offset = (bank * 16 + ink) * 2;
        Some(u16::from_le_bytes([*self.palette.get(offset)?, *self.palette.get(offset + 1)?]))
    }
}

impl MapPreviewScreen {
    /// Original BG0 composition with `sMapNameWindow`: 13x2 tiles at (0,0),
    /// bank 14, white fill, centered FONT_NORMAL at y=2, red ink/gray shadow.
    /// Keep RGB555 for the native task's palette fade rather than baking RGB8.
    pub fn image_rgb555(&self, show_name: bool) -> Vec<u16> {
        use crate::font::{LatinFont, TextWindow};
        let graphics = self.graphics();
        let mut image = Vec::with_capacity(240 * 160);
        for y in 0..160 { for x in 0..240 {
            image.push(graphics.pixel_rgb555(x, y).expect("retail preview pixel"));
        }}
        if show_name {
            let name = crate::region_map::native_section_name_for_section(&self.map_section)
                .expect("retail preview section name");
            let codes = LatinFont::expand_codes(name);
            let width: u32 = codes.iter().map(|&c| LatinFont::width(c) as u32).sum();
            // The C expression uses u32 then passes the center to a u8 x.
            let mut x = (104u32.wrapping_sub(width) / 2) as u8 as i32;
            let mut window = TextWindow::new(104, 16, 1);
            for code in codes {
                let w = LatinFont::width(code);
                window.put_glyph(x, 2, w, 16, 4, 1, 3,
                    |gx, gy| LatinFont::shade(code, gx, gy));
                x += w as i32;
            }
            for y in 0..16 { for x in 0..104 {
                let index = (16 + window.at(x, y) as usize) * 2;
                image[y * 240 + x] = u16::from_le_bytes([
                    graphics.palette[index], graphics.palette[index + 1]]);
            }}
        }
        image
    }

    pub fn graphics(&self) -> MapPreviewGraphics {
        macro_rules! bg {
            ($name:literal) => { MapPreviewGraphics {
                tiles: include_bytes!(concat!("../../../assets/map-previews/", $name, ".4bpp")),
                tilemap: include_bytes!(concat!("../../../assets/map-previews/", $name, ".tilemap.bin")),
                palette: include_bytes!(concat!("../../../assets/map-previews/", $name, ".gbapal")),
            } };
        }
        match self.map_section.as_str() {
            "MAPSEC_VIRIDIAN_FOREST" => bg!("MAPSEC_VIRIDIAN_FOREST"),
            "MAPSEC_MT_MOON" => bg!("MAPSEC_MT_MOON"),
            "MAPSEC_DIGLETTS_CAVE" => bg!("MAPSEC_DIGLETTS_CAVE"),
            "MAPSEC_ROCK_TUNNEL" => bg!("MAPSEC_ROCK_TUNNEL"),
            "MAPSEC_POKEMON_TOWER" => bg!("MAPSEC_POKEMON_TOWER"),
            "MAPSEC_KANTO_SAFARI_ZONE" => bg!("MAPSEC_KANTO_SAFARI_ZONE"),
            "MAPSEC_SEAFOAM_ISLANDS" => bg!("MAPSEC_SEAFOAM_ISLANDS"),
            "MAPSEC_POKEMON_MANSION" => bg!("MAPSEC_POKEMON_MANSION"),
            "MAPSEC_ROCKET_HIDEOUT" => bg!("MAPSEC_ROCKET_HIDEOUT"),
            "MAPSEC_SILPH_CO" => bg!("MAPSEC_SILPH_CO"),
            "MAPSEC_KANTO_VICTORY_ROAD" => bg!("MAPSEC_KANTO_VICTORY_ROAD"),
            "MAPSEC_CERULEAN_CAVE" => bg!("MAPSEC_CERULEAN_CAVE"),
            "MAPSEC_POWER_PLANT" => bg!("MAPSEC_POWER_PLANT"),
            "MAPSEC_MT_EMBER" => bg!("MAPSEC_MT_EMBER"),
            "MAPSEC_ROCKET_WAREHOUSE" => bg!("MAPSEC_ROCKET_WAREHOUSE"),
            "MAPSEC_MONEAN_CHAMBER" => bg!("MAPSEC_MONEAN_CHAMBER"),
            "MAPSEC_DOTTED_HOLE" => bg!("MAPSEC_DOTTED_HOLE"),
            "MAPSEC_BERRY_FOREST" => bg!("MAPSEC_BERRY_FOREST"),
            "MAPSEC_ICEFALL_CAVE" => bg!("MAPSEC_ICEFALL_CAVE"),
            "MAPSEC_LOST_CAVE" => bg!("MAPSEC_LOST_CAVE"),
            "MAPSEC_ALTERING_CAVE" => bg!("MAPSEC_ALTERING_CAVE"),
            "MAPSEC_PATTERN_BUSH" => bg!("MAPSEC_PATTERN_BUSH"),
            "MAPSEC_LIPTOO_CHAMBER" => bg!("MAPSEC_LIPTOO_CHAMBER"),
            "MAPSEC_WEEPTH_CHAMBER" => bg!("MAPSEC_WEEPTH_CHAMBER"),
            "MAPSEC_DILFORD_CHAMBER" => bg!("MAPSEC_DILFORD_CHAMBER"),
            "MAPSEC_SCUFIB_CHAMBER" => bg!("MAPSEC_SCUFIB_CHAMBER"),
            "MAPSEC_RIXY_CHAMBER" => bg!("MAPSEC_RIXY_CHAMBER"),
            "MAPSEC_VIAPOIS_CHAMBER" => bg!("MAPSEC_VIAPOIS_CHAMBER"),
            _ => unreachable!("preview record without retail graphics"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_preview_types_include_chambers_and_forest_exceptions() {
        assert_eq!(screens().len(),28);
        assert_eq!(screens().iter().filter(|s|s.kind==0).count(),20);
        assert_eq!(screens().iter().filter(|s|s.kind==1).count(),8);
        assert!(has_preview("MtMoon_1F",PreviewType::Cave));
        assert!(has_preview("MtMoon_B1F",PreviewType::Any));
        assert!(!has_preview("MtMoon_1F",PreviewType::Forest));
        assert!(has_preview("RocketHideout_B1F",PreviewType::Forest));
        assert!(!has_preview("RocketHideout_B1F",PreviewType::Cave));
        assert!(!has_preview("UndergroundPath_NorthSouthTunnel",PreviewType::Any));
        assert!(overrides_warp_fade_to_black("Route4","MtMoon_1F"));
        assert!(!overrides_warp_fade_to_black("MtMoon_B1F","MtMoon_1F"));
        assert!(!overrides_warp_fade_to_black("CeladonCity_GameCorner","RocketHideout_B1F"));
        let chambers:Vec<_>=screens().iter().filter(|s|s.map_section.ends_with("_CHAMBER")).collect();
        assert_eq!(chambers.len(),7);
        assert!(chambers.iter().all(|s|s.kind==0 && s.flag=="FLAG_WORLD_MAP_SEVEN_ISLAND_TANOBY_RUINS_MONEAN_CHAMBER"));
    }
}
