//! Native FR tile/palette data, independently matched to the supplied ROM.
use std::sync::OnceLock;

macro_rules! asset {
    ($name:literal) => {
        include_bytes!(concat!("../../../assets/slot_machine_original/", $name))
    };
}
pub(super) const BG: &[u8] = asset!("bg.4bpp");
pub(super) const BG_MAP: &[u8] = asset!("bg.bin");
pub(super) const BG_PAL: &[u8] = asset!("bg.gbapal");
pub(super) const REELS: &[u8] = asset!("reel_icons.4bpp");
pub(super) const REEL_PAL: &[u8] = asset!("reel_icons.gbapal");
pub(super) const DIGITS: &[u8] = asset!("digits.4bpp");
pub(super) const DIGIT_PAL: &[u8] = asset!("digits.gbapal");
pub(super) const CLEFAIRY: &[u8] = asset!("clefairy.4bpp");
pub(super) const CLEFAIRY_PAL: &[u8] = asset!("clefairy.gbapal");
pub(super) const PRESSED: &[u8] = asset!("button_pressed.4bpp");
pub(super) const COMBOS: &[u8] = asset!("combos_window.4bpp");
pub(super) const COMBOS_MAP: &[u8] = asset!("combos_window.bin");
pub(super) const COMBOS_PAL: &[u8] = asset!("combos_window.gbapal");
pub(super) const MATCH_PAL: &[u8] = asset!("match_lines.gbapal");
pub(super) const LIGHT_PAL: &[u8] = asset!("payout_lights.gbapal");
pub(super) const CONTROL_PAL: &[u8] = asset!("stdpal_2.gbapal");
pub(super) const TEXT_PAL: &[u8] = asset!("stdpal_3.gbapal");
pub(super) const KEYPAD: &[u8] = asset!("keypad_icons.4bpp");

#[derive(serde::Deserialize)]
#[allow(non_snake_case)]
pub(super) struct Tables {
    pub sReelIconAffineParams: Vec<u16>,
    pub sReelIconBldY: Vec<u8>,
    pub sLineTiles_TLBR: Vec<usize>,
    pub sLineTiles_TopRow: Vec<usize>,
    pub sLineTiles_MiddleRow: Vec<usize>,
    pub sLineTiles_BottomRow: Vec<usize>,
    pub sLineTiles_BLTR: Vec<usize>,
    pub sReelButtonMapTileIdxs: Vec<usize>,
}
pub(super) fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| {
        serde_json::from_slice(asset!("tables.json")).expect("ROM-matched slot tables")
    })
}
pub(super) fn u16_at(bytes: &[u8], index: usize) -> u16 {
    bytes
        .get(index * 2..index * 2 + 2)
        .map(|v| u16::from_le_bytes([v[0], v[1]]))
        .unwrap_or(0)
}
/// Native 4bpp character order: tile rows, low nibble is the left pixel.
pub(super) fn tile(bytes: &[u8], index: usize, x: usize, y: usize) -> u8 {
    bytes
        .get(index * 32 + y * 4 + x / 2)
        .map(|v| (v >> ((x & 1) * 4)) & 15)
        .unwrap_or(0)
}
pub(super) fn sprite(bytes: &[u8], frame: usize, width: usize, x: usize, y: usize) -> u8 {
    tile(bytes, frame + y / 8 * (width / 8) + x / 8, x & 7, y & 7)
}
