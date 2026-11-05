//! Original Fame Checker indexed graphics, raw text and tilemap operations.
//! The screen controller owns publication and callback timing; this module
//! never turns the encoded dialogue into host strings or repaints the artwork.
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};

#[derive(Deserialize)]
pub struct Graphic {
    #[serde(default)]
    pub width: usize,
    #[serde(default)]
    pub height: usize,
    #[serde(default)]
    pub tiles: Vec<u8>,
    pub palette: Vec<u16>,
}
#[derive(Deserialize)]
pub struct Npc {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
    pub palette: Vec<u16>,
    pub palette_slot: u8,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Window {
    pub bg: u8,
    pub tilemap_left: u8,
    pub tilemap_top: u8,
    pub width: u8,
    pub height: u8,
    pub palette_num: u8,
    pub base_block: u16,
}
#[derive(Deserialize)]
pub struct Data {
    pub texts: BTreeMap<String, Vec<u8>>,
    pub tables: BTreeMap<String, Vec<String>>,
    pub graphics: BTreeMap<String, Graphic>,
    pub maps: BTreeMap<String, Vec<u16>>,
    pub npc_ids: Vec<String>,
    pub npcs: BTreeMap<String, Npc>,
    pub list_names: Vec<Vec<u8>>,
    pub portraits: Vec<String>,
    pub windows: Vec<Window>,
}
pub fn data() -> &'static Data {
    static DATA: OnceLock<Data> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../assets/fame_checker_native/ui-data.json"
        ))
        .expect("extracted Fame Checker assets")
    })
}
impl Data {
    pub fn flavor(&self, person: usize, slot: usize) -> &[u8] {
        &self.texts[&self.tables["sFameCheckerFlavorTextPointers"][person * 6 + slot]]
    }
    pub fn location(&self, person: usize, slot: usize) -> &[u8] {
        &self.texts[&self.tables["sFlavorTextOriginLocationTexts"][person * 6 + slot]]
    }
    pub fn object_name(&self, person: usize, slot: usize) -> &[u8] {
        &self.texts[&self.tables["sFlavorTextOriginObjectNameTexts"][person * 6 + slot]]
    }
    pub fn pick_text(&self, person: usize, quote: bool) -> &[u8] {
        &self.texts
            [&self.tables["sFameCheckerNameAndQuotesPointers"][person + usize::from(quote) * 16]]
    }
    pub fn npc(&self, person: usize, slot: usize) -> &Npc {
        &self.npcs[&self.npc_ids[person * 6 + slot]]
    }
}

/// Original BG screen-block indexing, including BG1's second 32x32 block.
pub fn map_index(x: usize, y: usize) -> usize {
    (x / 32) * 1024 + y * 32 + x % 32
}

/// `UpdateInfoBoxTilemap`: fills in original call order; publication is left
/// to the caller, corresponding to CopyBgTilemapBufferToVram at function exit.
pub fn update_info_box(map: &mut [u16], state: i16) {
    let operations: &[[u16; 5]] = match state {
        0 | 3 => &[
            [0x8c, 14, 10, 1, 1],
            [0xa1, 15, 10, 10, 1],
            [0x8d, 25, 10, 1, 1],
            [0x8e, 26, 10, 1, 1],
            [0x8f, 14, 11, 1, 1],
            [0, 15, 11, 11, 1],
            [0x90, 26, 11, 1, 1],
            [0x91, 14, 12, 1, 1],
            [0xa3, 15, 12, 10, 1],
            [0x92, 25, 12, 1, 1],
            [0x93, 26, 12, 1, 1],
        ],
        1 => &[
            [0x9b, 14, 10, 1, 1],
            [0x9c, 15, 10, 11, 1],
            [0x96, 26, 10, 1, 1],
            [0x9d, 14, 11, 1, 1],
            [0, 15, 11, 11, 1],
            [0x90, 26, 11, 1, 1],
            [0x9e, 14, 12, 1, 1],
            [0x9f, 15, 12, 11, 1],
            [0x99, 26, 12, 1, 1],
        ],
        2 => &[
            [0x94, 14, 10, 1, 1],
            [0x95, 15, 10, 11, 1],
            [0x96, 26, 10, 1, 1],
            [0x8f, 14, 11, 1, 1],
            [0x9a, 15, 11, 11, 1],
            [0x90, 26, 11, 1, 1],
            [0x97, 14, 12, 1, 1],
            [0x98, 15, 12, 11, 1],
            [0x99, 26, 12, 1, 1],
        ],
        4 => &[
            [0x83, 14, 10, 1, 1],
            [0xa0, 15, 10, 10, 1],
            [0x84, 25, 10, 1, 1],
            [0x85, 26, 10, 1, 1],
            [0x86, 14, 11, 1, 1],
            [0xa2, 15, 11, 10, 1],
            [0x87, 25, 11, 1, 1],
            [0x88, 26, 11, 1, 1],
            [0x83, 14, 12, 1, 1],
            [0xa0, 15, 12, 10, 1],
            [0x84, 25, 12, 1, 1],
            [0x85, 26, 12, 1, 1],
        ],
        5 => &[[0, 14, 10, 13, 3]],
        _ => &[],
    };
    for &[tile, x, y, w, h] in operations {
        for dy in 0..h {
            for dx in 0..w {
                map[map_index(usize::from(x + dx), usize::from(y + dy))] = tile | 0x1000;
            }
        }
    }
}

/// The loader keeps BG1's picture panel one screen to the right until PICK.
pub fn initial_maps() -> [Vec<u16>; 4] {
    let data = data();
    let mut maps = [
        vec![0; 1024],
        vec![0; 2048],
        data.maps["2"].clone(),
        data.maps["3"].clone(),
    ];
    // Palette argument 0x11 means copy source palette (bg.c).
    for y in 0..32 {
        for x in 0..32 {
            maps[1][map_index(x + 30, y)] = data.maps["1"][y * 32 + x];
        }
    }
    update_info_box(&mut maps[1], 4);
    maps
}

/// One non-transparent native tilemap pixel; palette index zero is transparent.
pub fn bg_pixel(map: &[u16], width: usize, x: usize, y: usize) -> Option<u16> {
    let d = data();
    let entry = map[map_index((x % width) / 8, (y % 256) / 8)];
    let sx = if entry & 0x400 != 0 { 7 - x % 8 } else { x % 8 };
    let sy = if entry & 0x800 != 0 { 7 - y % 8 } else { y % 8 };
    let bg = &d.graphics["bg"];
    let offset = usize::from(entry & 0x3ff) * 32 + sy * 4 + sx / 2;
    let byte = bg.tiles.get(offset).copied().unwrap_or(0);
    let index = (byte >> ((sx % 2) * 4)) & 15;
    (index != 0).then(|| bg.palette[usize::from(entry >> 12) * 16 + usize::from(index)])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fame_ui_assets_retain_original_tables_dimensions_and_text_controls() {
        let d = data();
        assert_eq!(d.npc_ids.len(), 96);
        assert_eq!(d.portraits.len(), 16);
        assert_eq!(d.graphics["bg"].tiles.len(), 165 * 32);
        assert_eq!(d.graphics["bg"].palette.len(), 32);
        assert_eq!(d.graphics["spinning_pokeball"].tiles.len(), 15 * 32);
        for name in &d.portraits {
            let p = &d.graphics[name];
            assert_eq!((p.width, p.height, p.tiles.len()), (64, 64, 2048));
        }
        for npc in d.npcs.values() {
            assert_eq!(npc.pixels.len(), npc.width * npc.height);
            assert!(npc.pixels.iter().all(|&q| q < 16));
            assert_eq!(npc.palette.len(), 16);
        }
        assert!(
            d.flavor(0, 0).contains(&0xfb),
            "original prompt requires a page break"
        );
        assert!(
            d.pick_text(0, true).windows(2).any(|p| p == [253, 1]),
            "PLAYER placeholder stays encoded"
        );
        assert!(
            d.flavor(0, 3).windows(2).any(|p| p == [253, 6]),
            "RIVAL placeholder stays encoded"
        );
        for raw in d.texts.values() {
            assert_eq!(raw.last(), Some(&255));
        }
        assert_eq!(
            d.windows.iter().map(|w| w.base_block).collect::<Vec<_>>(),
            [20, 100, 148, 252]
        );
    }
    #[test]
    fn fame_info_box_matches_original_c_map_writes() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "../../../assets/fame_checker_native/original/info-box-cases.json"
        ))
        .unwrap();
        for case in cases.as_array().unwrap() {
            let state = case["state"].as_i64().unwrap() as i16;
            let mut map = vec![0x5a5a; 2048];
            update_info_box(&mut map, state);
            let expected: Vec<u16> = serde_json::from_value(case["map"].clone()).unwrap();
            assert_eq!(map, expected, "state {state}");
            assert_eq!(
                case["copies"], 1,
                "original queues one map copy even for unknown states"
            );
        }
    }
}
