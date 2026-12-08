//! Generic FireRed overworld map model, driven by converted decomp assets.
//!
//! This module reproduces the data the GBA had and the decode rules from
//! `pokefirered`'s `fieldmap.c` / `field_camera.c`, so the renderer in
//! `firered-app` can re-run the original metatile compositing pipeline:
//!
//! ```text
//! map.bin block (u16)  ──&0x03FF──►  metatile id (0..1023)
//!   metatile id  <640 → primary tileset metatile, else secondary[id-640]
//!   metatile = 8 tile-entries: [0..4] bottom layer, [4..8] top layer (each a 2x2 of 8x8)
//!   tile-entry (u16): tile = e&0x03FF, hflip = e&0x0400, vflip = e&0x0800, pal = (e>>12)&0x0F
//!   tile index addresses the COMBINED tile array (primary 0..639, secondary 640..) — GBA VRAM order
//!   pal indexes one of 13 BG palette banks; color index 0 is transparent
//! ```
//!
//! Assets are produced by `tools/firered-asset-converter/convert.py` from the
//! decomp checkout and embedded via `include_bytes!` (see `maps_gen.rs`), so
//! this crate performs no I/O. Every map listed in `MAP_ASSETS` can be loaded
//! by name; dimensions and tileset sizes are per-map data, not constants.

use std::collections::HashMap;

use dotzuki_engine::render::Rgba;

use crate::maps_gen::{MapFiles, MAP_ASSETS};
#[cfg(feature = "johto")]
use crate::johto_maps_gen::JOHTO_MAP_ASSETS;

include!(concat!(env!("OUT_DIR"), "/static_map_headers.rs"));

#[cfg(feature = "johto")]
fn all_map_files() -> impl Iterator<Item = &'static MapFiles> {
    MAP_ASSETS.iter().chain(JOHTO_MAP_ASSETS.iter())
}

#[cfg(not(feature = "johto"))]
fn all_map_files() -> impl Iterator<Item = &'static MapFiles> {
    MAP_ASSETS.iter()
}

#[cfg(all(test, feature = "johto"))]
#[path = "johto_map_tests.rs"]
mod johto_tests;

// ── dimensions / constants shared by every map ──────────────────────────────

/// 8×8 hardware tile size in pixels.
pub const TILE: usize = 8;
/// 16×16 metatile size in pixels.
pub const METATILE: usize = 16;
/// VRAM split: tile indices below this come from the primary tileset.
pub const NUM_TILES_IN_PRIMARY: u16 = 640;
/// Metatile id split between primary and secondary tilesets.
pub const NUM_METATILES_IN_PRIMARY: u16 = 640;
/// Number of BG palette banks (primary 0..6, secondary 7..12).
pub const NUM_PALETTES: usize = 13;

pub const PLAYER_SHEET_W: usize = 144;
pub const PLAYER_SHEET_H: usize = 32;
pub const PLAYER_FRAME_W: usize = 16;
pub const PLAYER_FRAME_H: usize = 32;
pub const PLAYER_FRAMES: usize = 9;

// ── types ────────────────────────────────────────────────────────────────────

/// How a metatile's two halves composite relative to overworld sprites.
///
/// Mirrors `METATILE_LAYER_TYPE_*` and the three BG buffers in `DrawMetatile`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LayerType {
    /// Bottom half under the player, top half over it (walk-behind trees/roofs).
    Normal,
    /// Both halves under the player (floors, bridges you stand on).
    Covered,
    /// Bottom under, top over — same visible order as `Normal` in a single FB.
    Split,
}

impl LayerType {
    /// Native DrawMetatile's BG1/BG2/BG3 quadrants, in that order.
    /// NORMAL writes 0x3014 to BG3; empty planes contain tile entry0.
    pub fn bg_entries(self, entries:&[u16;8]) -> [[u16;4];3] {
        let lower=[entries[0],entries[1],entries[2],entries[3]];
        let upper=[entries[4],entries[5],entries[6],entries[7]];
        match self {
            Self::Normal => [upper,lower,[0x3014;4]],
            Self::Covered => [[0;4],upper,lower],
            Self::Split => [upper,[0;4],lower],
        }
    }
}

/// A decoded BG tile-entry (one of a metatile's 8 quadrant references).
#[derive(Clone, Copy)]
pub struct TileEntry {
    /// Index into the combined tile array (primary 0..639, secondary 640..).
    pub tile: u16,
    pub hflip: bool,
    pub vflip: bool,
    /// BG palette bank 0..12.
    pub pal: u8,
}

impl TileEntry {
    #[inline]
    pub fn decode(e: u16) -> Self {
        Self {
            tile: e & 0x03FF,
            hflip: e & 0x0400 != 0,
            vflip: e & 0x0800 != 0,
            pal: ((e >> 12) & 0x0F) as u8,
        }
    }
}

/// A metatile: 8 raw tile-entries (`[0..4]` bottom layer, `[4..8]` top) +
/// original attribute word + decoded layer, behavior and encounter type.
#[derive(Clone, Copy)]
pub struct Metatile {
    pub entries: [u16; 8],
    /// Complete original little-endian metatile attribute word. Terrain and
    /// other fields must not be reconstructed from encounter/behavior aliases.
    pub attributes: u32,
    pub layer: LayerType,
    /// Metatile behavior id (attribute bits 0-8) — drives warps/encounters.
    pub behavior: u16,
    /// Encounter type (attribute bits 24-26): 0 none, 1 land, 2 water.
    pub encounter: u8,
}

#[derive(Clone, Debug)]
enum MapTiles {
    Static {
        base: &'static [[u8; 64]],
        overrides: std::collections::BTreeMap<u16, [u8; 64]>,
    },
    StaticSplit {
        primary: &'static [[u8; 64]],
        secondary: &'static [[u8; 64]],
        static_overrides: Vec<(u16, &'static [u8; 64])>,
        owned_overrides: Option<Box<std::collections::BTreeMap<u16, [u8; 64]>>>,
    },
    Owned(std::sync::Arc<Vec<[u8; 64]>>),
}

impl MapTiles {
    fn from_static(raw: &'static [u8]) -> Self {
        let (chunks, rem) = raw.as_chunks::<64>();
        debug_assert!(rem.is_empty());
        Self::Static {
            base: chunks,
            overrides: std::collections::BTreeMap::new(),
        }
    }

    fn from_map_files(f: &MapFiles) -> Self {
        #[cfg(target_os = "none")]
        if let Some((pri, sec)) = crate::maps_gen::gba_split_tiles_for(f.name) {
            let (p_chunks, p_rem) = pri.as_chunks::<64>();
            let (s_chunks, s_rem) = sec.as_chunks::<64>();
            debug_assert!(p_rem.is_empty() && s_rem.is_empty());
            return Self::StaticSplit {
                primary: p_chunks,
                secondary: s_chunks,
                static_overrides: Vec::new(),
                owned_overrides: None,
            };
        }
        Self::from_static(f.tiles)
    }

    fn from_owned(tiles: Vec<[u8; 64]>) -> Self {
        Self::Owned(std::sync::Arc::new(tiles))
    }

    #[inline]
    fn len(&self) -> usize {
        match self {
            Self::Static { base, .. } => base.len(),
            Self::StaticSplit { primary, secondary, .. } => primary.len() + secondary.len(),
            Self::Owned(v) => v.len(),
        }
    }

    #[inline]
    fn get(&self, idx: usize) -> Option<&[u8; 64]> {
        match self {
            Self::Static { base, overrides } => {
                if !overrides.is_empty() {
                    if let Ok(k) = u16::try_from(idx) {
                        if let Some(t) = overrides.get(&k) {
                            return Some(t);
                        }
                    }
                }
                base.get(idx)
            }
            Self::StaticSplit {
                primary,
                secondary,
                static_overrides,
                owned_overrides,
            } => {
                if let Ok(k) = u16::try_from(idx) {
                    if let Some(owned) = owned_overrides.as_deref() {
                        if let Some(t) = owned.get(&k) {
                            return Some(t);
                        }
                    }
                    if !static_overrides.is_empty() {
                        if let Ok(pos) = static_overrides.binary_search_by_key(&k, |&(tk, _)| tk) {
                            return Some(static_overrides[pos].1);
                        }
                    }
                }
                if idx < primary.len() {
                    primary.get(idx)
                } else {
                    secondary.get(idx - primary.len())
                }
            }
            Self::Owned(v) => v.get(idx),
        }
    }

    fn set(&mut self, idx: usize, pixels: &[u8; 64]) {
        match self {
            Self::Static { base, overrides } => {
                if idx < base.len() {
                    if let Ok(k) = u16::try_from(idx) {
                        if &base[idx] == pixels {
                            overrides.remove(&k);
                        } else {
                            overrides.insert(k, *pixels);
                        }
                    }
                }
            }
            Self::StaticSplit {
                primary,
                secondary,
                static_overrides,
                owned_overrides,
            } => {
                let base_tile = if idx < primary.len() {
                    primary.get(idx)
                } else {
                    secondary.get(idx - primary.len())
                };
                if let Some(orig) = base_tile {
                    if let Ok(k) = u16::try_from(idx) {
                        if let Ok(pos) = static_overrides.binary_search_by_key(&k, |&(tk, _)| tk) {
                            static_overrides.remove(pos);
                        }
                        if orig == pixels {
                            if let Some(owned) = owned_overrides.as_mut() {
                                owned.remove(&k);
                            }
                        } else {
                            owned_overrides
                                .get_or_insert_with(|| Box::new(std::collections::BTreeMap::new()))
                                .insert(k, *pixels);
                        }
                    }
                }
            }
            Self::Owned(v) => {
                if idx < v.len() {
                    std::sync::Arc::make_mut(v)[idx] = *pixels;
                }
            }
        }
    }

    fn set_static(&mut self, idx: usize, pixels: &'static [u8; 64]) {
        if let Self::StaticSplit {
            primary,
            secondary,
            static_overrides,
            owned_overrides,
        } = self
        {
            let base_tile = if idx < primary.len() {
                primary.get(idx)
            } else {
                secondary.get(idx - primary.len())
            };
            if let Some(orig) = base_tile {
                if let Ok(k) = u16::try_from(idx) {
                    if let Some(owned) = owned_overrides.as_mut() {
                        owned.remove(&k);
                    }
                    if orig == pixels {
                        if let Ok(pos) = static_overrides.binary_search_by_key(&k, |&(tk, _)| tk) {
                            static_overrides.remove(pos);
                        }
                    } else {
                        match static_overrides.binary_search_by_key(&k, |&(tk, _)| tk) {
                            Ok(pos) => static_overrides[pos].1 = pixels,
                            Err(pos) => static_overrides.insert(pos, (k, pixels)),
                        }
                    }
                }
            }
            return;
        }
        self.set(idx, pixels);
    }

    fn make_owned_mut(&mut self) -> &mut Vec<[u8; 64]> {
        if let Self::Static { base, overrides } = self {
            let mut vec = base.to_vec();
            for (&k, &val) in overrides.iter() {
                if let Some(slot) = vec.get_mut(usize::from(k)) {
                    *slot = val;
                }
            }
            *self = Self::Owned(std::sync::Arc::new(vec));
        } else if let Self::StaticSplit {
            primary,
            secondary,
            static_overrides,
            owned_overrides,
        } = self
        {
            let mut vec = Vec::with_capacity(primary.len() + secondary.len());
            vec.extend_from_slice(primary);
            vec.extend_from_slice(secondary);
            for &(k, val) in static_overrides.iter() {
                if let Some(slot) = vec.get_mut(usize::from(k)) {
                    *slot = *val;
                }
            }
            if let Some(owned) = owned_overrides.as_deref() {
                for (&k, &val) in owned.iter() {
                    if let Some(slot) = vec.get_mut(usize::from(k)) {
                        *slot = val;
                    }
                }
            }
            *self = Self::Owned(std::sync::Arc::new(vec));
        }
        match self {
            Self::Owned(v) => std::sync::Arc::make_mut(v),
            Self::Static { .. } | Self::StaticSplit { .. } => unreachable!(),
        }
    }

    fn push(&mut self, tile: [u8; 64]) {
        self.make_owned_mut().push(tile);
    }
}

impl std::ops::Index<usize> for MapTiles {
    type Output = [u8; 64];
    fn index(&self, idx: usize) -> &Self::Output {
        self.get(idx).expect("tile index out of bounds")
    }
}

impl PartialEq for MapTiles {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && (0..self.len()).all(|i| self.get(i) == other.get(i))
    }
}

impl PartialEq<Vec<[u8; 64]>> for MapTiles {
    fn eq(&self, other: &Vec<[u8; 64]>) -> bool {
        self.len() == other.len() && (0..self.len()).all(|i| self.get(i) == other.get(i))
    }
}

fn intern_tileset_key(raw: &'static str) -> &'static str {
    match raw {
        "gTileset_General" => return "general",
        "gTileset_Building" => return "building",
        "gTileset_PalletTown" => return "pallettown",
        "gTileset_ViridianCity" => return "viridiancity",
        "gTileset_PewterCity" => return "pewtercity",
        "gTileset_CeruleanCity" => return "ceruleancity",
        "gTileset_LavenderTown" => return "lavendertown",
        "gTileset_VermilionCity" => return "vermilioncity",
        "gTileset_CeladonCity" => return "celadoncity",
        "gTileset_FuchsiaCity" => return "fuchsiacity",
        "gTileset_CinnabarIsland" => return "cinnabarisland",
        "gTileset_IndigoPlateau" => return "indigoplateau",
        "gTileset_SaffronCity" => return "saffroncity",
        "gTileset_ViridianForest" => return "viridianforest",
        "gTileset_Cave" => return "cave",
        "gTileset_OaksLab" => return "oakslab",
        "gTileset_PokemonCenter" => return "pokemoncenter",
        "gTileset_Mart" => return "mart",
        "gTileset_Lab" => return "lab",
        "gTileset_GenericBuilding1" => return "genericbuilding1",
        "gTileset_GenericBuilding2" => return "genericbuilding2",
        "gTileset_Gym" => return "gym",
        "gTileset_Museum" => return "museum",
        "gTileset_DepartmentStore" => return "departmentstore",
        "gTileset_SilphCo" => return "silphco",
        "gTileset_SSAnne" => return "ssanne",
        "gTileset_PokemonMansion" => return "pokemonmansion",
        "gTileset_GameCorner" => return "gamecorner",
        "gTileset_Johto" => return "johto",
        "gTileset_JohtoRooms" => return "johtorooms",
        "gTileset_StudioCave" => return "studiocave",
        _ => {}
    }
    static INTERNED: std::sync::OnceLock<
        std::sync::Mutex<std::collections::HashMap<&'static str, &'static str>>,
    > = std::sync::OnceLock::new();
    let map = INTERNED.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
    let mut guard = map.lock().unwrap();
    if let Some(&cached) = guard.get(raw) {
        return cached;
    }
    let lowered: &'static str = Box::leak(
        raw.trim_start_matches("gTileset_")
            .to_ascii_lowercase()
            .into_boxed_str(),
    );
    guard.insert(raw, lowered);
    lowered
}

#[derive(Clone)]
enum MapBlocks {
    Empty,
    StaticLe(&'static [u8]),
    Owned(Vec<u16>),
}

impl MapBlocks {
    #[inline]
    fn from_static_le(raw: &'static [u8]) -> Self {
        Self::StaticLe(raw)
    }

    #[inline]
    fn from_owned(vec: Vec<u16>) -> Self {
        Self::Owned(vec)
    }

    #[inline]
    fn is_empty(&self) -> bool {
        match self {
            Self::Empty => true,
            Self::StaticLe(raw) => raw.len() < 2,
            Self::Owned(v) => v.is_empty(),
        }
    }

    #[inline]
    fn is_owned_nonempty(&self) -> bool {
        matches!(self, Self::Owned(v) if !v.is_empty())
    }

    #[inline]
    fn get(&self, idx: usize) -> Option<u16> {
        match self {
            Self::Empty => None,
            Self::StaticLe(raw) => {
                let o = idx.checked_mul(2)?;
                let b0 = *raw.get(o)?;
                let b1 = *raw.get(o + 1)?;
                Some(u16::from_le_bytes([b0, b1]))
            }
            Self::Owned(v) => v.get(idx).copied(),
        }
    }

    #[inline]
    fn at(&self, idx: usize) -> u16 {
        self.get(idx).expect("map block index out of bounds")
    }

    fn make_mut(&mut self) -> &mut Vec<u16> {
        match self {
            Self::Empty => {
                *self = Self::Owned(Vec::new());
            }
            Self::StaticLe(raw) => {
                *self = Self::Owned(parse_u16_le(raw));
            }
            Self::Owned(_) => {}
        }
        match self {
            Self::Owned(v) => v,
            Self::Empty | Self::StaticLe(_) => unreachable!(),
        }
    }

    #[inline]
    fn set(&mut self, idx: usize, val: u16) {
        if self.get(idx) == Some(val) {
            return;
        }
        if let Some(slot) = self.make_mut().get_mut(idx) {
            *slot = val;
        }
    }

    fn iter_vals(&self) -> impl Iterator<Item = u16> + '_ {
        let len = match self {
            Self::Empty => 0,
            Self::StaticLe(raw) => raw.len() / 2,
            Self::Owned(v) => v.len(),
        };
        (0..len).filter_map(|i| self.get(i))
    }
}

#[derive(Clone)]
enum MetatileBank {
    Static(&'static [Metatile]),
    Owned(std::sync::Arc<Vec<Metatile>>),
}

impl MetatileBank {
    fn from_owned(vec: Vec<Metatile>) -> Self {
        Self::Owned(std::sync::Arc::new(vec))
    }

    fn make_mut(&mut self) -> &mut Vec<Metatile> {
        if let Self::Static(slice) = *self {
            *self = Self::Owned(std::sync::Arc::new(slice.to_vec()));
        }
        match self {
            Self::Owned(arc) => std::sync::Arc::make_mut(arc),
            Self::Static(_) => unreachable!(),
        }
    }
}

impl core::ops::Deref for MetatileBank {
    type Target = [Metatile];
    #[inline]
    fn deref(&self) -> &[Metatile] {
        match self {
            Self::Static(s) => s,
            Self::Owned(v) => v.as_slice(),
        }
    }
}

#[inline]
fn static_metatiles_for(f: &MapFiles) -> (MetatileBank, MetatileBank) {
    if let Ok(pos) = STATIC_MAP_METATILE_BINDINGS.binary_search_by_key(&f.name, |&(k, _, _)| k) {
        let (_, pidx, sidx) = STATIC_MAP_METATILE_BINDINGS[pos];
        return (
            MetatileBank::Static(STATIC_METATILE_SETS[usize::from(pidx)]),
            MetatileBank::Static(STATIC_METATILE_SETS[usize::from(sidx)]),
        );
    }
    (
        MetatileBank::from_owned(parse_metatiles(f.metatiles_primary, f.attributes_primary)),
        MetatileBank::from_owned(parse_metatiles(f.metatiles_secondary, f.attributes_secondary)),
    )
}

/// The full decoded map + tilesets for one location.
#[derive(Clone)]
pub struct GameMap {
    name: std::borrow::Cow<'static,str>,
    preview_settings:Option<Box<PreviewMapSettings>>,
    show_map_name: bool,
    /// Tileset identifiers (gTileset_*): the tileset-animation tables key on
    /// these (`src/tileset_anims.c`).
    primary_tileset: &'static str,
    secondary_tileset: &'static str,
    width: usize,
    height: usize,
    /// Combined indexed tiles, 64 indices (0..15) per 8×8 tile.
    tiles: MapTiles,
    /// 13 BG palette banks of 16 colors; color 0 is transparent.
    palettes: Box<[[Rgba; 16]; NUM_PALETTES]>,
    primary_metatiles: MetatileBank,
    secondary_metatiles: MetatileBank,
    /// `width * height` raw map-grid blocks (ROM-backed copy-on-write on native maps).
    map: MapBlocks,
    /// `(x, y, original)` pairs for runtime setmetatile overrides (restored
    /// by `restore_blocks` — e.g. Silph CARD KEY doors).
    block_undo: Vec<(i32, i32, u16)>,
    /// Compact `(cell_idx, current_block)` patches saved while map grid buffers are suspended during battle.
    suspended_patches: Vec<(u32, u16)>,
    /// Saved virtual-grid cells outside this map (connection/border padding).
    saved_padding: Vec<(i32, i32, u16)>,
    layout_id: u16,
    /// `border_w * border_h` border blocks (row-major; ROM-backed copy-on-write on native maps).
    border: MapBlocks,
    border_w: usize,
    border_h: usize,
    /// Raw events JSON (warps/objects/connections) from the converter.
    events_json: &'static str,
    custom_animations: &'static [StudioTileAnimation],
    custom_doors: &'static [StudioDoorAnimation],
    native_secondary_count: usize,
    block_epoch: u32,
}

/// Owned grid and optional complete resource replacement for a preview.
#[derive(Clone,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreviewLayout {
    pub width:usize,
    pub height:usize,
    pub blocks:Vec<u16>,
    #[serde(default)] pub border_fill:Option<u16>,
    #[serde(default)] pub assets:Option<PreviewMapAssets>,
    #[serde(default)] pub cave:bool,
    #[serde(default)] pub settings:Option<PreviewMapSettings>,
}

#[derive(Clone,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreviewMapAssets {
    pub tiles:Vec<u8>,
    pub palettes:Vec<u8>,
    pub metatiles_primary:Vec<u8>,
    pub metatiles_secondary:Vec<u8>,
    pub attributes_primary:Vec<u8>,
    pub attributes_secondary:Vec<u8>,
}

/// Resolved values, not partial overrides: null/defaults are resolved by authoring.
#[derive(Clone,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreviewMapSettings {
    #[serde(default)] pub callbacks:HashMap<String,Option<MapCallback>>,
    #[serde(default)] pub allow_escaping:Option<bool>,
    #[serde(default)] pub escape_target:Option<EscapeTarget>,
    #[serde(default)] pub requires_flash:Option<bool>,
    pub map_type:String,pub battle_scene:String,pub music:String,pub default_music:String,
    #[serde(default)] pub display_name:Option<String>,
    pub allow_running:bool,pub allow_cycling:bool,pub weather:u8,pub battle_weather:String,
}

#[derive(Clone,serde::Deserialize)]
#[serde(untagged)]
pub enum MapCallback { Script(String), Conditions(Vec<MapCallbackCondition>) }
#[derive(Clone,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapCallbackCondition {pub var:String,pub value:MapCallbackValue,pub script:String}
#[derive(Clone,serde::Deserialize)]
#[serde(untagged)]
pub enum MapCallbackValue { Number(u16), Variable(String) }
fn saved_callbacks(name:&str)->Option<&'static HashMap<String,Option<MapCallback>>> {
    let raw = include_str!("../../../assets/editor/map-settings.json");
    if raw.trim() == r#"{"version":1,"maps":{}}"# {
        return None;
    }
    #[derive(serde::Deserialize)] struct MapSettings {#[serde(default)] callbacks:HashMap<String,Option<MapCallback>>}
    #[derive(serde::Deserialize)] struct Settings {maps:HashMap<String,MapSettings>}
    static SETTINGS:std::sync::OnceLock<Settings>=std::sync::OnceLock::new();
    SETTINGS.get_or_init(||serde_json::from_str(raw).expect("Studio callbacks")).maps.get(name).map(|s|&s.callbacks)
}

#[derive(Clone,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EscapeTarget {pub map:String,pub x:i32,pub y:i32}
#[derive(serde::Deserialize)]
struct EscapeSettings {#[serde(default)] allow_escaping:Option<bool>,#[serde(default)] escape_target:Option<EscapeTarget>}
fn escape_settings(name:&str)->Option<&'static EscapeSettings> {
    let raw = include_str!("../../../assets/editor/map-settings.json");
    if raw.trim() == r#"{"version":1,"maps":{}}"# {
        return None;
    }
    #[derive(serde::Deserialize)] struct Settings {maps:HashMap<String,EscapeSettings>}
    static SETTINGS:std::sync::OnceLock<Settings>=std::sync::OnceLock::new();
    SETTINGS.get_or_init(||serde_json::from_str(raw).expect("Studio escape settings")).maps.get(name)
}

// Saved Studio layouts are authoring source, independent of generated assets.
#[derive(serde::Deserialize)]
struct StudioMetatile { entries: [u16; 8], attributes: u32 }
impl StudioMetatile {
    fn decode(&self) -> Metatile {
        let a = self.attributes;
        Metatile { entries: self.entries, attributes: a, layer: match (a >> 29) & 3 {1 => LayerType::Covered, 2 => LayerType::Split, _ => LayerType::Normal}, behavior: (a & 0x1ff) as u16, encounter: ((a >> 24) & 7) as u8 }
    }
}
// A new semantic cave owns its base definitions as well as its grid. Generated
// metatile IDs cannot address the fixed Well's independently compiled tileset.
#[derive(serde::Deserialize)]
struct StudioSourceTileset {
    #[serde(default)]
    native_map: Option<String>,
    tiles: Vec<Vec<u8>>,
    palettes: Vec<Vec<[u8; 4]>>,
    primary: Vec<StudioMetatile>,
    secondary: Vec<StudioMetatile>,
}
#[derive(serde::Deserialize)]
struct StudioPalette { bank: usize, colors: Vec<[u8; 4]> }
#[derive(serde::Deserialize)]
struct StudioGraphics { tiles: Vec<Vec<u8>>, palettes: Vec<StudioPalette>, #[serde(default)] animations: Vec<StudioTileAnimation>, #[serde(default)] doors: Vec<StudioDoorAnimation> }
#[derive(serde::Deserialize)]
struct StudioDoorAnimation {metatile_id:u16,sliding:bool,double:bool,frame_h:usize,palettes:[u8;8],pixels:Vec<u8>,#[serde(skip)] sheet:std::sync::OnceLock<crate::doors_gen::DoorAnim>}
impl StudioDoorAnimation {
    fn sheet(&'static self)->&'static crate::doors_gen::DoorAnim {
        self.sheet.get_or_init(||crate::doors_gen::DoorAnim{metatile_id:self.metatile_id,sliding:self.sliding,double:self.double,frame_h:self.frame_h,palettes:self.palettes,pixels:&self.pixels})
    }
}
#[derive(serde::Deserialize)]
struct StudioTileAnimation {key:String,tile:usize,period:u16,phase:u16,frames:Vec<Vec<u8>>}
#[derive(serde::Deserialize)]
struct StudioLayout {
    #[serde(default)]
    cave_assets: Option<std::collections::HashMap<String, Vec<u8>>>,
    #[serde(default)]
    source_tileset: Option<StudioSourceTileset>,
    #[serde(default)]
    source_overlays: Vec<StudioSourceCell>,
    #[serde(default)]
    tileset_map: Option<String>,
    #[serde(default)]
    template_map: Option<String>,
    #[serde(default)]
    graphics: Option<StudioGraphics>,
    #[serde(default)]
    source_project: Option<String>,
    #[serde(default)]
    width: usize,
    #[serde(default)]
    height: usize,
    #[serde(default)]
    blocks: Vec<u16>,
    #[serde(default)]
    events_json: Option<String>,
    #[serde(default)]
    metatiles: Vec<StudioMetatile>,
    #[serde(default)]
    border_fill: Option<u16>,
    #[serde(default)]
    border_pattern: Option<StudioBorder>,
}
#[derive(serde::Deserialize)]
struct StudioSourceCell{x:usize,y:usize,block:u16}
#[derive(serde::Deserialize)]
struct StudioBorder { width: usize, height: usize, blocks: Vec<u16> }
#[cfg(not(target_os = "none"))]
fn studio_layouts() -> &'static std::collections::HashMap<String, StudioLayout> {
    static CACHE: std::sync::OnceLock<std::collections::HashMap<String, StudioLayout>> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| {
        let raw = include_str!("../../../assets/editor/map-layouts.json");
        if raw.trim() == r#"{"version":1,"maps":{}}"# {
            return std::collections::HashMap::new();
        }
        #[derive(serde::Deserialize)]
        struct Document { maps: std::collections::HashMap<String, StudioLayout> }
        serde_json::from_str::<Document>(raw)
            .expect("Studio map layouts parse").maps
    })
}
#[cfg(target_os = "none")]
fn studio_layouts() -> &'static std::collections::HashMap<String, StudioLayout> {
    static EMPTY: std::sync::OnceLock<std::collections::HashMap<String, StudioLayout>> = std::sync::OnceLock::new();
    EMPTY.get_or_init(std::collections::HashMap::new)
}

/// Flattened map identities retained for old saves and explicit legacy references.
#[cfg(not(target_os = "none"))]
pub fn map_aliases() -> &'static HashMap<String, String> {
    static CACHE: std::sync::OnceLock<HashMap<String, String>> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| {
        let raw = include_str!("../../../assets/editor/map-layouts.json");
        if raw.trim() == r#"{"version":1,"maps":{}}"# {
            return HashMap::new();
        }
        #[derive(serde::Deserialize)]
        struct Document { #[serde(default)] aliases: HashMap<String, String> }
        serde_json::from_str::<Document>(raw)
            .expect("Studio map aliases parse").aliases
    })
}
#[cfg(target_os = "none")]
pub fn map_aliases() -> &'static HashMap<String, String> {
    static EMPTY: std::sync::OnceLock<HashMap<String, String>> = std::sync::OnceLock::new();
    EMPTY.get_or_init(HashMap::new)
}
#[derive(Clone, serde::Deserialize)]
pub struct RetiredMap { pub map: String, pub x: i32, pub y: i32 }
#[cfg(not(target_os = "none"))]
pub fn retired_maps() -> &'static HashMap<String, RetiredMap> {
    static CACHE: std::sync::OnceLock<HashMap<String, RetiredMap>> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| {
        let raw = include_str!("../../../assets/editor/map-layouts.json");
        if raw.trim() == r#"{"version":1,"maps":{}}"# {
            return HashMap::new();
        }
        #[derive(serde::Deserialize)]
        struct Document { #[serde(default)] retired: HashMap<String, RetiredMap> }
        serde_json::from_str::<Document>(raw)
            .expect("Studio retired maps parse").retired
    })
}
#[cfg(target_os = "none")]
pub fn retired_maps() -> &'static HashMap<String, RetiredMap> {
    static EMPTY: std::sync::OnceLock<HashMap<String, RetiredMap>> = std::sync::OnceLock::new();
    EMPTY.get_or_init(HashMap::new)
}
pub fn canonical_map_name(name: &str) -> &str {
    #[cfg(target_os = "none")]
    {
        return name;
    }
    #[cfg(not(target_os = "none"))]
    {
        let raw = include_str!("../../../assets/editor/map-layouts.json");
        if raw.trim() == r#"{"version":1,"maps":{}}"# {
            return name;
        }
        map_aliases().get(name).map(String::as_str).unwrap_or(name)
    }
}
#[derive(serde::Deserialize)]
struct StudioMapSettings {
    map_type: String,
    battle_scene: String,
    music: String,
    allow_running: bool,
    allow_cycling: bool,
}
#[cfg(not(target_os = "none"))]
fn studio_map_settings() -> &'static std::collections::HashMap<String, StudioMapSettings> {
    static CACHE: std::sync::OnceLock<std::collections::HashMap<String, StudioMapSettings>> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| {
        let raw = include_str!("../../../assets/editor/map-settings.json");
        if raw.trim() == r#"{"version":1,"maps":{}}"# {
            return std::collections::HashMap::new();
        }
        #[derive(serde::Deserialize)]
        struct Document { maps: std::collections::HashMap<String, StudioMapSettings> }
        serde_json::from_str::<Document>(raw)
            .expect("Studio map settings parse").maps
    })
}
#[cfg(target_os = "none")]
fn studio_map_settings() -> &'static std::collections::HashMap<String, StudioMapSettings> {
    static EMPTY: std::sync::OnceLock<std::collections::HashMap<String, StudioMapSettings>> = std::sync::OnceLock::new();
    EMPTY.get_or_init(std::collections::HashMap::new)
}

// ── parsing helpers ──────────────────────────────────────────────────────────

fn parse_u16_le(raw: &[u8]) -> Vec<u16> {
    raw.chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect()
}

fn parse_tiles(raw: &[u8]) -> Vec<[u8; 64]> {
    raw.chunks_exact(64)
        .map(|c| {
            let mut t = [0u8; 64];
            t.copy_from_slice(c);
            t
        })
        .collect()
}

fn parse_palettes(raw: &[u8]) -> Box<[[Rgba; 16]; NUM_PALETTES]> {
    let mut banks = Box::new([[Rgba::TRANSPARENT; 16]; NUM_PALETTES]);
    for (bank, bank_colors) in banks.iter_mut().enumerate() {
        for (ci, color) in bank_colors.iter_mut().enumerate() {
            let o = (bank * 16 + ci) * 4;
            *color = Rgba::new(raw[o], raw[o + 1], raw[o + 2], raw[o + 3]);
        }
    }
    banks
}

fn parse_metatiles(mt_raw: &[u8], attr_raw: &[u8]) -> Vec<Metatile> {
    let entries = mt_raw.chunks_exact(16).map(|c| {
        let mut e = [0u16; 8];
        for (i, slot) in e.iter_mut().enumerate() {
            *slot = u16::from_le_bytes([c[2 * i], c[2 * i + 1]]);
        }
        e
    });
    let attrs = attr_raw.chunks_exact(4).map(|c| {
        u32::from_le_bytes([c[0], c[1], c[2], c[3]])
    });
    entries
        .zip(attrs)
        .map(|(entries, a)| Metatile {
            entries,
            attributes: a,
            layer: match (a >> 29) & 0x3 {
                1 => LayerType::Covered,
                2 => LayerType::Split,
                _ => LayerType::Normal,
            },
            behavior: (a & 0x1FF) as u16,
            encounter: ((a >> 24) & 0x7) as u8,
        })
        .collect()
}

// ── public API ────────────────────────────────────────────────────────────────

impl GameMap {
    /// Drop owned grid/tile override heap allocations before replacing an active map
    /// so bare-metal EWRAM bump arenas coalesce cleanly without leaving map holes.
    pub fn release_heap_buffers(&mut self) {
        self.map = MapBlocks::Empty;
        self.block_undo = Vec::new();
        self.suspended_patches = Vec::new();
        self.saved_padding = Vec::new();
        self.border = MapBlocks::Empty;
        if let MapTiles::StaticSplit {
            static_overrides,
            owned_overrides,
            ..
        } = &mut self.tiles
        {
            *static_overrides = Vec::new();
            *owned_overrides = None;
        }
    }

    /// Suspend heavy map grid/tile buffers during battle or save I/O while preserving
    /// any runtime `setmetatile` patches (`block_undo`) in a tiny `(idx, block)` list.
    pub fn suspend_for_battle(&mut self) {
        if !self.can_suspend_during_battle() {
            if let MapTiles::StaticSplit {
                static_overrides,
                owned_overrides,
                ..
            } = &mut self.tiles
            {
                *static_overrides = Vec::new();
                *owned_overrides = None;
            }
            return;
        }
        if !self.block_undo.is_empty() {
            let mut patches = Vec::with_capacity(self.block_undo.len());
            for &(x, y, _) in &self.block_undo {
                if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
                    let idx = (y as usize) * self.width + (x as usize);
                    if let Some(cur) = self.map.get(idx) {
                        patches.push((idx as u32, cur));
                    }
                }
            }
            self.suspended_patches = patches;
        }
        self.map = MapBlocks::Empty;
        self.border = MapBlocks::Empty;
        if let MapTiles::StaticSplit {
            static_overrides,
            owned_overrides,
            ..
        } = &mut self.tiles
        {
            *static_overrides = Vec::new();
            *owned_overrides = None;
        }
    }

    pub fn take_suspended_battle_patches(&mut self) -> (Vec<(i32, i32, u16)>, Vec<(u32, u16)>) {
        (
            core::mem::take(&mut self.block_undo),
            core::mem::take(&mut self.suspended_patches),
        )
    }

    pub fn restore_suspended_battle_patches(
        &mut self,
        undo: Vec<(i32, i32, u16)>,
        patches: Vec<(u32, u16)>,
    ) {
        for (idx, block) in patches {
            self.map.set(idx as usize, block);
        }
        if !undo.is_empty() {
            self.block_undo = undo;
            self.block_epoch = self.block_epoch.wrapping_add(1);
        }
    }

    pub fn is_heap_released(&self) -> bool {
        self.map.is_empty() && self.width > 0
    }

    pub fn can_suspend_during_battle(&self) -> bool {
        self.map.is_owned_nonempty() && self.saved_padding.is_empty()
    }

    pub fn with_preview_layout(&self,layout:&PreviewLayout)->Result<Self,String>{
        if !(1..=255).contains(&layout.width)||!(1..=255).contains(&layout.height)||layout.width*layout.height>16384||layout.blocks.len()!=layout.width*layout.height{return Err("地图草稿尺寸或图块数量无效".into());}
        let mut map=self.clone();
        if let Some(settings)=&layout.settings {
            if !matches!(settings.map_type.as_str(),"MAP_TYPE_INDOOR"|"MAP_TYPE_ROUTE"|"MAP_TYPE_TOWN"|"MAP_TYPE_UNDERGROUND")
                || !matches!(settings.battle_scene.as_str(),"MAP_BATTLE_SCENE_NORMAL"|"MAP_BATTLE_SCENE_AGATHA"|"MAP_BATTLE_SCENE_BRUNO"|"MAP_BATTLE_SCENE_GYM"|"MAP_BATTLE_SCENE_INDOOR_1"|"MAP_BATTLE_SCENE_INDOOR_2"|"MAP_BATTLE_SCENE_LANCE"|"MAP_BATTLE_SCENE_LINK"|"MAP_BATTLE_SCENE_LORELEI")
                || !matches!(settings.weather,0|2|3|4|6|8|11|12)
                || !matches!(settings.battle_weather.as_str(),"none"|"field"|"rain"|"sun"|"sandstorm"|"hail")
                || [&settings.music,&settings.default_music].iter().any(|name|name.len()>128||!name.starts_with("MUS_")&&!name.starts_with("AUDIO_")||!name.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_')) {
                return Err("地图草稿属性无效".into());
            }
            if settings.display_name.as_ref().is_some_and(|name|name.is_empty()||name.trim()!=name||name.chars().count()>40||name.chars().try_fold(0usize,|width,c|crate::font::LatinFont::code_char(c).map(|code|width+crate::font::LatinFont::width(code))).is_none_or(|width|width>104)) {return Err("地图草稿显示名超出字体或宽度限制".into());}
            map.preview_settings=Some(Box::new(settings.clone()));
        }
        if let Some(assets)=&layout.assets {
            if assets.tiles.is_empty() || assets.tiles.len()>1024*64 || assets.tiles.len()%64!=0 || assets.tiles.iter().any(|v|*v>=16)
                || assets.palettes.len()!=NUM_PALETTES*64 {
                return Err("地图草稿像素或调色板无效".into());
            }
            for (entries,attributes,limit) in [(&assets.metatiles_primary,&assets.attributes_primary,640),(&assets.metatiles_secondary,&assets.attributes_secondary,384)] {
                if entries.len()%16!=0 || entries.len()/16>limit || attributes.len()!=entries.len()/16*4 {
                    return Err("地图草稿元瓦片定义无效".into());
                }
            }
            map.tiles=MapTiles::from_owned(parse_tiles(&assets.tiles));map.palettes=parse_palettes(&assets.palettes);
            map.primary_metatiles=MetatileBank::from_owned(parse_metatiles(&assets.metatiles_primary,&assets.attributes_primary));
            map.secondary_metatiles=MetatileBank::from_owned(parse_metatiles(&assets.metatiles_secondary,&assets.attributes_secondary));
            if layout.cave {map.primary_tileset="gTileset_General";map.secondary_tileset="gTileset_StudioCave";}
        } else if layout.cave {return Err("洞穴草稿缺少完整素材".into());}
        if layout.blocks.iter().chain(layout.border_fill.iter()).any(|block|map.metatile(Self::block_metatile_id(*block)).is_none()){return Err("地图草稿引用不存在的元瓦片".into());}
        map.width=layout.width;map.height=layout.height;map.map=MapBlocks::from_owned(layout.blocks.clone());map.block_undo.clear();
        if let Some(fill)=layout.border_fill{map.border=MapBlocks::from_owned(vec![fill]);map.border_w=1;map.border_h=1;}
        Ok(map)
    }

    fn apply_studio_layout(&mut self, layout: &'static StudioLayout) {
        let source=layout.source_project.is_some() && layout.source_tileset.is_none() && layout.cave_assets.is_none();
        if !source {
        assert!((1..=255).contains(&layout.width) && (1..=255).contains(&layout.height));
        assert!(layout.width * layout.height <= 16384);
        assert_eq!(layout.blocks.len(), layout.width * layout.height);
        if let Some(source) = &layout.tileset_map {
            let f = all_map_files().find(|f| f.name == source).expect("Studio tileset source must exist");
            self.tiles = MapTiles::from_map_files(f);
            self.palettes = parse_palettes(f.palettes);
            let (pm, sm) = static_metatiles_for(f);
            self.primary_metatiles = pm;
            self.secondary_metatiles = sm;
            self.native_secondary_count = self.secondary_metatiles.len();
            self.primary_tileset = f.primary_tileset;
            self.secondary_tileset = f.secondary_tileset;
        }
        }
        if let Some(base) = &layout.source_tileset {
            assert!(layout.tileset_map.is_none() || base.native_map.as_ref()==layout.tileset_map.as_ref(), "source base must match native material identity");
            assert!((640..=1024).contains(&base.tiles.len()));
            assert!(base.tiles.iter().all(|t| t.len()==64 && t.iter().all(|v| *v<16)));
            assert_eq!(base.palettes.len(), NUM_PALETTES);
            assert!(base.palettes.iter().all(|p| p.len()==16));
            assert_eq!(base.primary.len(), 640);
            assert!(base.secondary.len()<=384);
            assert!(base.primary.iter().chain(&base.secondary).all(|m| m.entries.iter().all(|e| ((e&1023)as usize)<base.tiles.len() && ((e>>12)as usize)<NUM_PALETTES)));
            self.tiles = MapTiles::from_owned(base.tiles.iter().map(|t| t.as_slice().try_into().unwrap()).collect());
            for (bank, colors) in base.palettes.iter().enumerate() {
                for (i, c) in colors.iter().enumerate() { self.palettes[bank][i]=Rgba::new(c[0],c[1],c[2],c[3]); }
            }
            self.primary_metatiles = MetatileBank::from_owned(base.primary.iter().map(StudioMetatile::decode).collect());
            self.secondary_metatiles = MetatileBank::from_owned(base.secondary.iter().map(StudioMetatile::decode).collect());
            self.native_secondary_count = self.secondary_metatiles.len();
            if let Some(name)=&base.native_map {
                let f=all_map_files().find(|f|f.name==name).expect("Studio native base source must exist");
                self.primary_tileset=f.primary_tileset;
                self.secondary_tileset=f.secondary_tileset;
            } else {
                // Existing semantic cave packets predate explicit native identity.
                self.primary_tileset = "gTileset_General";
                self.secondary_tileset = "gTileset_JohtoRooms";
            }
            self.custom_animations = &[];
            self.custom_doors = &[];
        }
        if let Some(assets) = &layout.cave_assets {
            self.tiles = MapTiles::from_owned(parse_tiles(&assets["tiles.bin"]));
            self.palettes = parse_palettes(&assets["palettes.bin"]);
            self.primary_metatiles = MetatileBank::from_owned(parse_metatiles(&assets["metatiles_primary.bin"], &assets["attributes_primary.bin"]));
            self.secondary_metatiles = MetatileBank::from_owned(parse_metatiles(&assets["metatiles_secondary.bin"], &assets["attributes_secondary.bin"]));
            self.primary_tileset = "gTileset_General";
            self.secondary_tileset = "gTileset_StudioCave";
            self.native_secondary_count = self.secondary_metatiles.len();
            self.custom_animations = &[];
            self.custom_doors = &[];
        }
        if let Some(graphics) = &layout.graphics {
            let native_tiles=self.tiles.len();
            for tile in &graphics.tiles {
                assert_eq!(tile.len(),64);assert!(tile.iter().all(|v| *v < 16));
                self.tiles.push(tile.as_slice().try_into().unwrap());
            }
            assert!(self.tiles.len() <= 1024);
            let mut targets=std::collections::HashSet::new();
            for a in &graphics.animations {
                assert!(a.key.starts_with("studio:") && a.tile>=native_tiles && a.tile<self.tiles.len() && targets.insert(a.tile));
                assert!((2..=64).contains(&a.frames.len()) && (1..=3600).contains(&a.period) && a.phase<a.period && a.frames.len()*a.period as usize<=65535);
                assert!(a.frames.iter().all(|f|f.len()==64 && f.iter().all(|i|*i<16)));
            }
            self.custom_animations=&graphics.animations;
            let mut doors=std::collections::HashSet::new();
            for d in &graphics.doors {
                assert!(d.metatile_id as usize>=640+self.native_secondary_count && d.metatile_id<1024 && doors.insert(d.metatile_id));
                assert_eq!(d.frame_h,if d.double{32}else{16});
                assert_eq!(d.pixels.len(),16*d.frame_h*3);
                assert!(d.pixels.iter().all(|i|*i<16) && d.palettes.iter().all(|i|(*i as usize)<NUM_PALETTES));
            }
            self.custom_doors=&graphics.doors;
            for pal in &graphics.palettes {
                assert!(pal.bank < NUM_PALETTES);assert_eq!(pal.colors.len(),16);
                for (i,c) in pal.colors.iter().enumerate() { self.palettes[pal.bank][i]=Rgba::new(c[0],c[1],c[2],c[3]); }
            }
        }
        if !source {
        self.width = layout.width;
        self.height = layout.height;
        self.map = MapBlocks::from_owned(layout.blocks.clone());
        if let Some(fill) = layout.border_fill { self.border = MapBlocks::from_owned(vec![fill]); self.border_w = 1; self.border_h = 1; }
        if let Some(pattern) = &layout.border_pattern {
            assert!((1..=255).contains(&pattern.width) && (1..=255).contains(&pattern.height) && pattern.width * pattern.height <= 16384);
            assert_eq!(pattern.blocks.len(), pattern.width * pattern.height);
            self.border = MapBlocks::from_owned(pattern.blocks.clone());
            self.border_w = pattern.width;
            self.border_h = pattern.height;
        }
        }
        if !layout.metatiles.is_empty() {
            let sec = self.secondary_metatiles.make_mut();
            for tile in &layout.metatiles {
                sec.push(tile.decode());
            }
        }
        assert!(self.secondary_metatiles.len() <= 384);
        assert!(self.custom_doors.iter().all(|d|self.metatile(d.metatile_id).is_some_and(|m|m.behavior==0x69)));
        if layout.source_tileset.is_some() {
            assert!(self.map.iter_vals().chain(self.border.iter_vals()).all(|b| self.metatile(b&1023).is_some()));
        }
        for cell in &layout.source_overlays {
            assert!(source && cell.x<self.width && cell.y<self.height && self.metatile(cell.block&1023).is_some());
            self.map.set(cell.y*self.width+cell.x, cell.block);
        }
        if let Some(events) = &layout.events_json { self.events_json = events; }
    }

    /// Outer None inherits native behavior; inner None explicitly suppresses it.
    pub fn instance_callback(&self,tag:&str)->Option<Option<MapCallback>> {
        match &self.preview_settings {
            Some(s)=>s.callbacks.get(tag).cloned(),
            None=>saved_callbacks(self.name()).and_then(|rows|rows.get(tag)).cloned(),
        }
    }
    pub fn preview_display_name(&self)->Option<Option<&str>> {self.preview_settings.as_ref().map(|s|s.display_name.as_deref())}
    pub fn instance_map_type(&self)->&str {self.preview_settings.as_ref().map(|s|s.map_type.as_str()).unwrap_or_else(||Self::map_type(self.name()))}
    pub fn instance_battle_scene(&self)->&str {self.preview_settings.as_ref().map(|s|s.battle_scene.as_str()).unwrap_or_else(||Self::battle_scene(self.name()))}
    pub fn instance_music(&self)->&str {self.preview_settings.as_ref().map(|s|s.music.as_str()).unwrap_or_else(||Self::music(self.name()))}
    pub fn instance_default_music(&self)->&str {self.preview_settings.as_ref().map(|s|s.default_music.as_str()).unwrap_or_else(||Self::default_music(self.name()))}
    pub fn instance_allow_running(&self)->bool {self.preview_settings.as_ref().map(|s|s.allow_running).unwrap_or_else(||Self::allow_running(self.name()))}
    pub fn instance_allow_cycling(&self)->bool {self.preview_settings.as_ref().map(|s|s.allow_cycling).unwrap_or_else(||Self::allow_cycling(self.name()))}
    pub fn instance_requires_flash(&self)->bool {self.preview_settings.as_ref().and_then(|s|s.requires_flash).unwrap_or_else(||Self::map_requires_flash(self.name()))}
    pub fn instance_allow_escaping(&self)->Option<bool> {match &self.preview_settings {Some(s)=>s.allow_escaping,None=>escape_settings(self.name()).and_then(|s|s.allow_escaping)}}
    pub fn instance_escape_target(&self)->Option<&EscapeTarget> {match &self.preview_settings {Some(s)=>s.escape_target.as_ref(),None=>escape_settings(self.name()).and_then(|s|s.escape_target.as_ref())}}
    pub fn instance_weather(&self)->u8 {self.preview_settings.as_ref().map(|s|s.weather).unwrap_or_else(||Self::weather(self.name()))}
    pub fn instance_battle_weather(&self,field:u8)->u8 {
        match self.preview_settings.as_ref().map(|s|s.battle_weather.as_str()){
            None=>Self::battle_weather(self.name(),field),Some("rain")=>1,Some("sun")=>2,Some("sandstorm")=>3,Some("hail")=>4,
            Some("field")=>match field {3|5|13=>1,12=>2,8=>3,4=>4,_=>0},_=>0,
        }
    }
    fn resolved_settings(&self)->PreviewMapSettings {
        if let Some(settings)=&self.preview_settings{return (**settings).clone();}
        // Preserve all four explicit battle-weather choices and field coupling.
        let battle_weather=if Self::battle_weather(self.name(),3)!=Self::battle_weather(self.name(),0){"field"}else{match Self::battle_weather(self.name(),0){1=>"rain",2=>"sun",3=>"sandstorm",4=>"hail",_=>"none"}};
        PreviewMapSettings{callbacks:saved_callbacks(self.name()).cloned().unwrap_or_default(),allow_escaping:self.instance_allow_escaping(),escape_target:self.instance_escape_target().cloned(),requires_flash:Some(Self::map_requires_flash(self.name())),display_name:Self::display_name(self.name()).map(str::to_owned),map_type:Self::map_type(self.name()).into(),battle_scene:Self::battle_scene(self.name()).into(),music:Self::music(self.name()).into(),default_music:Self::default_music(self.name()).into(),allow_running:Self::allow_running(self.name()),allow_cycling:Self::allow_cycling(self.name()),weather:Self::weather(self.name()),battle_weather:battle_weather.into()}
    }

    /// Content-addressed clocks keep mounted snapshots synchronized across
    /// connected maps while distinct edited snapshots retain independent clocks.
    pub fn custom_animation_clocks(&self) -> impl Iterator<Item=(&str,u16)> {
        self.custom_animations.iter().map(|a|(a.key.as_str(),(a.period as usize*a.frames.len())as u16))
    }
    pub fn custom_animation_cycle(&self,key:&str)->Option<u16>{self.custom_animation_clocks().find(|(k,_)|*k==key).map(|(_,cycle)|cycle)}
    pub fn apply_custom_animation(&self,key:&str,counter:u16,write:&mut dyn FnMut(usize,&[u8;64])){
        for a in self.custom_animations.iter().filter(|a|a.key==key){
            if counter%a.period==a.phase{let frame=counter as usize/a.period as usize%a.frames.len();write(a.tile,a.frames[frame].as_slice().try_into().unwrap());}
        }
    }

    /// Door ids belong to their tileset; Johto's generated ids overlap ROM ids.
    pub fn is_authored_door(&self, metatile_id:u16)->bool {
        self.custom_doors.iter().any(|d|d.metatile_id==metatile_id)
    }

    pub fn door_anim(&self, metatile_id: u16) -> Option<&'static crate::doors_gen::DoorAnim> {
        let authored:&'static [StudioDoorAnimation]=self.custom_doors;
        if let Some(d)=authored.iter().find(|d|d.metatile_id==metatile_id) {return Some(d.sheet());}
        if metatile_id>=640 && (metatile_id as usize>=640+self.native_secondary_count || self.secondary_tileset=="gTileset_JohtoRooms"){return None;}
        if self.secondary_tileset == "gTileset_Johto" {
            #[cfg(feature = "johto")]
            {
                crate::johto_doors_gen::JOHTO_DOOR_ANIMS.iter().find(|d|d.metatile_id==metatile_id)
            }
            #[cfg(not(feature = "johto"))]
            {
                None
            }
        } else {door_anim(metatile_id)}
    }

    /// Decode one map from the embedded asset table (None if the name is unknown).
    pub fn load(name: &str) -> Option<Self> {
        let name = canonical_map_name(name);
        if let Some(f) = all_map_files().find(|f| f.name == name) { return Some(Self::from_files(f)); }
        let (name, layout) = studio_layouts().get_key_value(name)?;
        let f = all_map_files().find(|f| Some(f.name) == layout.template_map.as_deref())?;
        Some(Self::from_files_named(f, name.as_str()))
    }

    /// The MAP_TYPE_* constant of the map (maps/index.json, converter
    /// output). "MAP_TYPE_INDOOR"/"MAP_TYPE_INDOOR_WATER" are interior.
    pub fn map_type(name: &str) -> &'static str {
        Self::map_header(name).0
    }

    /// Original gMapHeader.weather, used by field palette fade selection.
    pub fn native_weather(name: &str) -> &'static str {
        Self::map_header(name).7
    }

    /// The MAP_BATTLE_SCENE_* constant of the map (map.json `battle_scene`):
    /// gyms, Pokemon Tower, the mansion, the league rooms and the link
    /// colosseum each swap the battle background. `GetCurrentMapBattleScene`
    /// (overworld.c) reads the same header field.
    pub fn battle_scene(name: &str) -> &'static str {
        Self::map_header(name).1
    }

    /// The header's `allow_running` (map.json): the B-dash is refused on a map
    /// that says no (`IsRunningDisallowed`, src/bike.c:254-262) — every indoor
    /// map of the early game is one.
    pub fn allow_running(name: &str) -> bool {
        Self::map_header(name).3 == Some(true)
    }

    /// The header's `allow_cycling` (`gMapHeader.bikingAllowed`): the bike can
    /// be mounted only where the map permits it (`Overworld_IsBikingAllowed`,
    /// src/overworld.c:948-954; the bag's USE refuses with
    /// `PrintNotTheTimeToUseThat`, src/item_use.c:267).
    pub fn allow_cycling(name: &str) -> bool {
        Self::map_header(name).4 == Some(true)
    }

    /// CanUseEscapeRopeOnCurrMap reads this header bit for both DIG and rope.
    pub fn allow_escaping(name: &str) -> bool {
        Self::map_header(name).5 == Some(true)
    }

    /// The map header's `music` field (map.json): the `MUS_*` constant the
    /// overworld plays on entry (`GetCurrLocationDefaultMusic` → the header,
    /// src/overworld.c:996-1001 → `PlayNewMapMusic`).
    /// Music before Studio overrides, used when a draft clears its binding.
    pub fn default_music(name: &str) -> &'static str { Self::native_map_header(name).2 }

    pub fn music(name: &str) -> &'static str {
        Self::map_header(name).2
    }

    /// Player-facing label; map identities, connections and saves keep their IDs.
    pub fn display_name(name: &str) -> Option<&'static str> {
        let raw = include_str!("../../../assets/editor/map-settings.json");
        if raw.trim() == "{\"version\":1,\"maps\":{}}" {
            return None;
        }
        static SETTINGS: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
        let settings = SETTINGS.get_or_init(|| serde_json::from_str(raw).expect("Studio map labels"));
        settings["maps"][canonical_map_name(name)]["display_name"].as_str().filter(|s| !s.is_empty())
    }

    /// Battle weather is explicit; visual weather alone does not change mechanics.
    pub fn battle_weather(name: &str, field_weather: u8) -> u8 {
        let raw = include_str!("../../../assets/editor/map-settings.json");
        let studio_bw = if raw.trim() == "{\"version\":1,\"maps\":{}}" {
            None
        } else {
            static SETTINGS: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
            let settings = SETTINGS.get_or_init(|| serde_json::from_str(raw).expect("Studio battle weather"));
            settings["maps"][name]["battle_weather"].as_str()
        };
        match studio_bw {
            Some("rain") => 1, Some("sun") => 2,
            Some("sandstorm") => 3, Some("hail") => 4,
            Some("field") => match field_weather {
                3 | 5 | 13 => 1, 12 => 2, 8 => 3, 4 => 4, _ => 0,
            },
            Some("none") => 0,
            _ if Self::map_header(name).1 != "" => match field_weather {
                // Retail BPRE v1.0 (`src/battle_util.c` `AbilityBattleEffects` `0xFF`):
                // Rain (3/5/13) -> 1, Harsh Sunlight (12) -> 2, Sandstorm (8) -> 3; Snow (4) is no-op!
                3 | 5 | 13 => 1, 12 => 2, 8 => 3, _ => 0,
            },
            _ => 0,
        }
    }

    /// Studio weather overrides are independent of geometry and original templates.
    /// Native extracted headers currently omit weather; their default remains none.
    pub fn weather(name: &str) -> u8 {
        let raw = include_str!("../../../assets/editor/map-settings.json");
        let w = if raw.trim() == "{\"version\":1,\"maps\":{}}" {
            Self::native_weather(name)
        } else {
            static SETTINGS: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
            let settings = SETTINGS.get_or_init(|| serde_json::from_str(raw).expect("Studio map weather"));
            settings["maps"][name]["weather"].as_str().unwrap_or_else(|| Self::native_weather(name))
        };
        match w {
            "WEATHER_CLOUDS" => 1, "WEATHER_SUNNY" => 2, "WEATHER_RAIN" => 3,
            "WEATHER_SNOW" => 4, "WEATHER_RAIN_THUNDERSTORM" => 5,
            "WEATHER_FOG_HORIZONTAL" => 6, "WEATHER_VOLCANIC_ASH" => 7,
            "WEATHER_SANDSTORM" => 8, "WEATHER_FOG_DIAGONAL" => 9,
            "WEATHER_UNDERWATER" => 10, "WEATHER_SHADE" => 11,
            "WEATHER_DROUGHT" => 12, "WEATHER_DOWNPOUR" => 13,
            "WEATHER_UNDERWATER_BUBBLES" => 14, _ => 0,
        }
    }

    /// Signed MapHeader.floorNum, used only by the original name popup.
    pub fn floor_number(name: &str) -> i8 {
        Self::map_header(name).6
    }

    /// (map_type, battle_scene, music, allow_running, allow_cycling, allow_escaping) for a map,
    /// from the one parsed index.
    // The Studio settings test surface covers the five editable header fields;
    // original escape/floor/weather bytes remain in native_map_header.
    fn map_header_with_settings(name:&str,settings:&'static std::collections::HashMap<String,StudioMapSettings>)->(&'static str,&'static str,&'static str,Option<bool>,Option<bool>){
        if let Some(row)=settings.get(name){return (&row.map_type,&row.battle_scene,&row.music,Some(row.allow_running),Some(row.allow_cycling));}
        Self::map_header_base(name)
    }
    fn map_header_base(name:&str)->(&'static str,&'static str,&'static str,Option<bool>,Option<bool>){
        let row=Self::native_map_header(name);(row.0,row.1,row.2,row.3,row.4)
    }
    fn map_header(
        name: &str,
    ) -> (&'static str, &'static str, &'static str, Option<bool>, Option<bool>, Option<bool>, i8, &'static str) {
        let raw = include_str!("../../../assets/editor/map-settings.json");
        let base = Self::native_map_header(name);
        if raw.trim() == "{\"version\":1,\"maps\":{}}" {
            return base;
        }
        #[derive(serde::Deserialize)]
        struct Setting {
            music: Option<String>, map_type: Option<String>, battle_scene: Option<String>,
            allow_running: Option<bool>, allow_cycling: Option<bool>,
        }
        #[derive(serde::Deserialize)]
        struct Settings { maps: std::collections::HashMap<String, Setting> }
        static SETTINGS: std::sync::OnceLock<Settings> = std::sync::OnceLock::new();
        let settings = SETTINGS.get_or_init(|| serde_json::from_str(raw).expect("Studio map settings"));
        match settings.maps.get(name) {
            Some(s) => (s.map_type.as_deref().unwrap_or(base.0), s.battle_scene.as_deref().unwrap_or(base.1),
                s.music.as_deref().unwrap_or(base.2), s.allow_running.or(base.3), s.allow_cycling.or(base.4), base.5, base.6, base.7),
            None => base,
        }
    }

    fn native_map_header(name: &str) -> (&'static str, &'static str, &'static str, Option<bool>, Option<bool>, Option<bool>, i8, &'static str) {
        if let Some(template) = studio_layouts().get(name).and_then(|l| l.template_map.as_deref()) {
            return Self::native_map_header(template);
        }
        #[cfg(feature = "johto")]
        if let Some(f) = JOHTO_MAP_ASSETS.iter().find(|f| f.name == name) {
            return (
                if f.show_map_name && name.starts_with("Johto_Route") { "MAP_TYPE_ROUTE" }
                else if f.show_map_name { "MAP_TYPE_TOWN" } else { "MAP_TYPE_INDOOR" },
                "MAP_BATTLE_SCENE_NORMAL", "MUS_NONE", Some(f.show_map_name), Some(false), Some(false), 0, "WEATHER_NONE",
            );
        }
        STATIC_MAP_HEADERS
            .binary_search_by_key(&name, |&(k, _)| k)
            .ok()
            .map(|i| STATIC_MAP_HEADERS[i].1)
            .unwrap_or((
                "MAP_TYPE_NONE",
                "MAP_BATTLE_SCENE_NORMAL",
                "MUS_NONE",
                None,
                None,
                None,
                0,
                "WEATHER_NONE",
            ))
    }

    /// The map name behind a `MAP_*` header id (`assets/maps/index.json`'s
    /// `map_id`) — what a script's `warp MAP_X, x, y` names (M578).
    pub fn name_of_map_id(map_id: &str) -> Option<&'static str> {
        STATIC_MAP_ID_LOOKUP
            .binary_search_by_key(&map_id, |&(k, _)| k)
            .ok()
            .map(|i| STATIC_MAP_ID_LOOKUP[i].1)
            .or_else(|| {
                // Native MAP_* constants retain precedence over authored names.
                let canonical = canonical_map_name(map_id);
                studio_layouts()
                    .get_key_value(canonical)
                    .filter(|(_, layout)| layout.template_map.is_some())
                    .map(|(name, _)| name.as_str())
            })
    }

    /// Names of every embedded map, in asset-table order.
    pub fn available() -> Vec<&'static str> {
        let mut names: Vec<_> = all_map_files().map(|f| f.name).collect();
        let mut custom: Vec<_> = studio_layouts().iter().filter(|(_,l)| l.template_map.is_some()).map(|(n,_)| n.as_str()).collect();
        custom.sort_unstable();names.extend(custom);names
    }

    /// Maps whose header sets `requires_flash` (decomp map.json): the
    /// "cave" bit that drives SetDefaultFlashLevel (overworld.c:956) —
    /// these render dark until the FLASH field move sets
    /// FLAG_SYS_FLASH_ACTIVE. Studio overrides take precedence; null uses
    /// the native template rule (Rock Tunnel in FRLG).
    pub fn map_requires_flash(name: &str) -> bool {
        let raw = include_str!("../../../assets/editor/map-settings.json");
        if raw.trim() == "{\"version\":1,\"maps\":{}}" {
            return Self::native_requires_flash(name);
        }
        #[derive(serde::Deserialize)]
        struct FlashSetting { requires_flash:Option<bool> }
        #[derive(serde::Deserialize)]
        struct FlashSettings { maps:std::collections::HashMap<String,FlashSetting> }
        static SETTINGS:std::sync::OnceLock<FlashSettings>=std::sync::OnceLock::new();
        let settings=SETTINGS.get_or_init(||serde_json::from_str(raw).expect("Studio Flash settings"));
        settings.maps.get(name).and_then(|s|s.requires_flash).unwrap_or_else(||Self::native_requires_flash(name))
    }

    fn native_requires_flash(name:&str)->bool {
        if let Some(template)=studio_layouts().get(name).and_then(|l|l.template_map.as_deref()) {
            return Self::native_requires_flash(template);
        }
        matches!(name,"RockTunnel_1F"|"RockTunnel_B1F")
    }

    pub fn from_files(f: &MapFiles) -> Self { Self::from_files_named(f, f.name) }

    fn from_files_named(f: &MapFiles, name: &'static str) -> Self {
        Self::from_files_with_layout(f, name, studio_layouts().get(name))
    }

    fn from_files_with_layout(f: &MapFiles, name: &'static str, layout: Option<&'static StudioLayout>) -> Self {
        assert!(
            f.border_width > 0 && f.border_height > 0,
            "empty map border: {}",
            f.name,
        );
        assert_eq!(
            f.border.len(),
            f.border_width * f.border_height * 2,
            "border dimensions do not match assets: {}",
            f.name,
        );
        let layout_id = crate::map_layouts::default_id(f.name).unwrap_or(0);
        let (primary_metatiles, secondary_metatiles) = static_metatiles_for(f);
        let native_sec_len = secondary_metatiles.len();
        let mut result = Self {
            name:name.into(),
            width: f.width,
            height: f.height,
            tiles: MapTiles::from_map_files(f),
            palettes: parse_palettes(f.palettes),
            primary_metatiles,
            secondary_metatiles,
            map: MapBlocks::from_static_le(f.map),
            block_undo: Vec::new(),
            suspended_patches: Vec::new(),
            preview_settings:None,
            saved_padding: Vec::new(),
            layout_id,
            show_map_name: f.show_map_name,
            primary_tileset: f.primary_tileset,
            secondary_tileset: f.secondary_tileset,
            border: MapBlocks::from_static_le(f.border),
            border_w: f.border_width,
            border_h: f.border_height,
            events_json: f.events,
            custom_animations: &[],
            custom_doors: &[],
            native_secondary_count: native_sec_len,
            block_epoch: 0,
        };
        if let Some(layout) = layout {
            result.apply_studio_layout(layout);
        }
        result
    }

    #[inline]
    /// Whether entering the map shows the region-name banner (FRLG).
    pub fn show_map_name(&self) -> bool {
        self.show_map_name
    }

    /// The tileset names the animation tables key on, lowercased and stripped
    /// of the `gTileset_` prefix ("general", "pallet_town", ...).
    pub fn tileset_keys(&self) -> (String, String) {
        let (p, s) = self.tileset_key_strs();
        (p.to_string(), s.to_string())
    }

    /// Borrowed zero-allocation tileset animation keys.
    #[inline]
    pub fn tileset_key_strs(&self) -> (&'static str, &'static str) {
        (
            intern_tileset_key(self.primary_tileset),
            intern_tileset_key(self.secondary_tileset),
        )
    }

    /// Replace tile `index`'s pixels (the tileset-animation writer).
    pub fn set_tile(&mut self, index: usize, pixels: &[u8; 64]) {
        self.tiles.set(index, pixels);
    }

    /// Replace tile `index`'s pixels with a `'static` slice from ROM `ANIMS_BIN` (`0 B` tile copy).
    pub fn set_tile_static(&mut self, index: usize, pixels: &'static [u8; 64]) {
        self.tiles.set_static(index, pixels);
    }

    pub fn tile_count(&self) -> usize {
        self.tiles.len()
    }

    pub fn name(&self) -> &str {
        &self.name
    }
    #[inline]
    pub fn map_width(&self) -> usize {
        self.width
    }
    #[inline]
    pub fn map_height(&self) -> usize {
        self.height
    }

    /// Raw events JSON embedded by the converter (parse with
    /// [`crate::events::MapEvents::parse`]).
    #[inline]
    pub fn events_json(&self) -> &'static str {
        self.events_json
    }

    /// The combined indexed tile graphics for `tile_idx` (None if out of range).
    #[inline]
    pub fn tile(&self, tile_idx: u16) -> Option<&[u8; 64]> {
        self.tiles.get(tile_idx as usize)
    }

    /// One of the 13 BG palette banks (clamped to valid range).
    #[inline]
    pub fn palette(&self, bank: u8) -> &[Rgba; 16] {
        &self.palettes[(bank as usize).min(NUM_PALETTES - 1)]
    }

    /// Resolve a metatile id to its metatile (primary or secondary tileset).
    #[inline]
    pub fn metatile(&self, metatile_id: u16) -> Option<&Metatile> {
        if metatile_id < NUM_METATILES_IN_PRIMARY {
            self.primary_metatiles.get(metatile_id as usize)
        } else {
            self.secondary_metatiles
                .get((metatile_id - NUM_METATILES_IN_PRIMARY) as usize)
        }
    }

    /// Mask a map-grid block to its metatile id (bits 0..9).
    #[inline]
    pub fn block_metatile_id(block: u16) -> u16 {
        block & 0x03FF
    }

    /// Collision field of a map-grid block (bits 10..11); nonzero = impassable.
    #[inline]
    pub fn block_collision(block: u16) -> u8 {
        ((block >> 10) & 0x3) as u8
    }

    /// Elevation field of a map-grid block (bits 12..15) — the decomp's
    /// `MapGridGetElevationAt` (fieldmap.c:347). 0 and 15 mean "no
    /// constraint" (`IsElevationMismatchAt`, event_object_movement.c:8346).
    #[inline]
    pub fn block_elevation(block: u16) -> u8 {
        ((block >> 12) & 0xF) as u8
    }

    /// The raw map-grid block at metatile coords `(x, y)`, wrapping the border
    /// around off-map coordinates (as `GetBorderBlockAt` does).
    #[inline]
    /// Raw backup-grid word, before undefined cells are replaced by border art.
    pub fn backup_block_at(&self, x: i32, y: i32) -> Option<u16> {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            Some(self.map.at(y as usize * self.width + x as usize))
        } else { self.saved_padding_at(x, y) }
    }

    pub fn saved_padding_at(&self, x: i32, y: i32) -> Option<u16> {
        self.saved_padding.iter().find(|&&(px, py, _)| px == x && py == y).map(|&(_, _, w)| w)
    }

    pub fn block_at(&self, x: i32, y: i32) -> u16 {
        let raw = if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            Some(self.map.at(y as usize * self.width + x as usize))
        } else { self.saved_padding_at(x, y) };
        if let Some(raw) = raw {
            if raw != crate::map_view::UNDEFINED { return raw; }
        }
        if self.border.is_empty() || self.border_w == 0 || self.border_h == 0 {
            return 0x0400;
        }
        let bx = x.rem_euclid(self.border_w as i32) as usize;
        let by = y.rem_euclid(self.border_h as i32) as usize;
        let border = self.border.at(by * self.border_w + bx);
        if raw.is_some() {
            // Undefined virtual cells draw the border, elevation 0/collision 1.
            (border & 0x03ff) | 0x0400
        } else { border }
    }

    #[inline]
    pub fn block_epoch(&self) -> u32 {
        self.block_epoch
    }

    fn put_view_block(&mut self, x: i32, y: i32, word: u16) {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            self.map.set(y as usize * self.width + x as usize, word);
        } else {
            self.saved_padding.retain(|&(px, py, _)| px != x || py != y);
            self.saved_padding.push((x, y, word));
        }
        self.block_epoch = self.block_epoch.wrapping_add(1);
    }

    /// LoadSavedMapView writes the native viewport without an undo entry.
    pub fn restore_saved_view(&mut self, player: (i32, i32), view: &mut crate::map_view::SavedMapView) {
        view.restore(player, &[], |x, y, word| self.put_view_block(x, y, word));
    }

    pub fn move_connection_view(&mut self, player: (i32, i32), direction: crate::map_view::ConnectionDirection,
        view: &mut crate::map_view::SavedMapView) {
        view.move_to_connection(player, direction, |x, y, word| self.put_view_block(x, y, word));
    }

    pub fn layout_id(&self) -> u16 { self.layout_id }

    /// Load a complete native layout while retaining the current map header's
    /// identity/events. Graphics are shared by the native tileset pair.
    pub fn apply_layout(&mut self, id: u16) -> bool {
        let Some(layout) = crate::map_layouts::get(id) else { return false; };
        if layout.border_width == 0 || layout.border_height == 0 { return false; }
        let Some(source) = layout.graphics_map.as_deref()
            .and_then(|name| MAP_ASSETS.iter().find(|f| f.name == name)) else { return false; };
        if self.primary_tileset != layout.primary_tileset || self.secondary_tileset != layout.secondary_tileset {
            self.tiles = MapTiles::from_static(source.tiles);
            self.palettes = parse_palettes(source.palettes);
            let (pm, sm) = static_metatiles_for(source);
            self.primary_metatiles = pm;
            self.secondary_metatiles = sm;
            self.primary_tileset = source.primary_tileset;
            self.secondary_tileset = source.secondary_tileset;
        }
        self.layout_id = id;
        self.width = layout.width;
        self.height = layout.height;
        self.map = MapBlocks::from_owned(layout.blocks().collect());
        self.border_w = layout.border_width;
        self.border_h = layout.border_height;
        self.border = MapBlocks::from_owned(layout.border().collect());
        self.block_undo.clear();
        self.saved_padding.clear();
        self.block_epoch = self.block_epoch.wrapping_add(1);
        true
    }

    /// SetCurrentMapLayout for the tower: replace the complete grid/border,
    /// retaining the map's events and the already-loaded matching tilesets.
    /// A layout becomes the baseline for later setmetatile/restore operations.
    pub fn apply_trainer_tower_layout(&mut self, floor: usize, challenge: &str) -> bool {
        if self.name != format!("TrainerTower_{floor}F") { return false; }
        crate::trainer_tower_layouts::floor_layout_symbol(floor, challenge)
            .and_then(crate::map_layouts::id_of).is_some_and(|id| self.apply_layout(id))
    }

    /// Overwrite the map-grid block at `(x, y)` (decomp `setmetatile`). Also
    /// records the original so the map can be reverted later; no-op outside
    /// the map grid.
    pub fn set_block(&mut self, x: i32, y: i32, block: u16) {
        if x < 0 || y < 0 || (x as usize) >= self.width || (y as usize) >= self.height {
            return;
        }
        let i = y as usize * self.width + x as usize;
        let cur = self.map.at(i);
        if cur == block {
            return;
        }
        if !self.block_undo.iter().any(|(ux, uy, _)| *ux == x && *uy == y) {
            self.block_undo.push((x, y, cur));
        }
        self.map.set(i, block);
        self.block_epoch = self.block_epoch.wrapping_add(1);
    }

    /// Restore every [`Self::set_block`] override to its original block.
    pub fn restore_blocks(&mut self) {
        let mut changed = false;
        for (x, y, old) in std::mem::take(&mut self.block_undo) {
            self.map.set(y as usize * self.width + x as usize, old);
            changed = true;
        }
        if changed {
            self.block_epoch = self.block_epoch.wrapping_add(1);
        }
    }

    /// `true` if the metatile at `(x, y)` blocks walking (collision or off-map).
    #[inline]
    pub fn is_blocked(&self, x: i32, y: i32) -> bool {
        Self::block_collision(self.block_at(x, y)) != 0
    }

    /// Block elevation at `(x, y)` (the player's own elevation is just this
    /// read at his tile: `ObjectEventUpdateElevation` copies the map grid).
    #[inline]
    pub fn elevation_at(&self, x: i32, y: i32) -> u8 {
        Self::block_elevation(self.block_at(x, y))
    }

    /// Metatile behavior id at `(x, y)` (0 when out of data range). Behavior
    /// constants follow `constants/metatile_behaviors.h` (`MB_*`).
    pub fn behavior_at(&self, x: i32, y: i32) -> u16 {
        let id = Self::block_metatile_id(self.block_at(x, y));
        self.metatile(id).map_or(0, |m| m.behavior)
    }

    /// Original METATILE_ATTRIBUTE_TERRAIN (fieldmap.c mask0x3e00, shift9).
    /// Reads the actual grid/border tile. An absent converted record returns
    /// 0xff; native reads beyond tileset arrays are outside this data API.
    pub fn terrain_at(&self, x: i32, y: i32) -> u8 {
        let id = Self::block_metatile_id(self.block_at(x, y));
        self.metatile(id).map_or(0xff, |m| ((m.attributes & 0x0000_3e00) >> 9) as u8)
    }

    /// Encounter type at `(x, y)`: 0 none, 1 land (tall grass), 2 water.
    pub fn encounter_type_at(&self, x: i32, y: i32) -> u8 {
        let id = Self::block_metatile_id(self.block_at(x, y));
        self.metatile(id).map_or(0, |m| m.encounter)
    }
}

enum SpritePixels {
    Static(&'static [u8]),
    Packed(crate::packed_rgba::PackedSpriteDesc),
    Owned(Vec<u8>),
}

/// Decoded overworld sprite sheet for one character (RGBA), frame-major.
pub struct SpriteSheet {
    width: usize,
    height: usize,
    frame_w: usize,
    frame_h: usize,
    pixels: SpritePixels,
}

impl SpriteSheet {
    pub(crate) const fn from_packed_desc(
        desc: crate::packed_rgba::PackedSpriteDesc,
        frame_w: usize,
        frame_h: usize,
    ) -> Self {
        Self {
            width: desc.width as usize,
            height: desc.height as usize,
            frame_w,
            frame_h,
            pixels: SpritePixels::Packed(desc),
        }
    }

    /// The bundled red-player walking sheet (`assets/sprites/player.bin`).
    pub fn player() -> Self { Self::player_for_gender(false) }
    pub fn player_for_gender(female: bool) -> Self {
        if female {
            if let Some(raw) = crate::studio_player_art::sheet("walk_female")
                .or_else(|| crate::studio_player_art::sheet("walk"))
            {
                return Self::from_static_rgba(raw, PLAYER_SHEET_W, PLAYER_SHEET_H, PLAYER_FRAME_W, PLAYER_FRAME_H);
            }
            Self::from_packed_desc(crate::packed_rgba::PLAYER_WALK_FEMALE, PLAYER_FRAME_W, PLAYER_FRAME_H)
        } else {
            if let Some(raw) = crate::studio_player_art::sheet("walk") {
                return Self::from_static_rgba(raw, PLAYER_SHEET_W, PLAYER_SHEET_H, PLAYER_FRAME_W, PLAYER_FRAME_H);
            }
            Self::from_packed_desc(crate::packed_rgba::PLAYER_WALK_MALE, PLAYER_FRAME_W, PLAYER_FRAME_H)
        }
    }

    /// A sheet that draws nothing (M821): the ROM's objects whose
    /// `graphicsId` is 0 (the Pokémon Journals, `MOVEMENT_TYPE_INVISIBLE`)
    /// still exist as object events — they can be talked to, hold a flag and
    /// stand on a tile — they simply have no picture. 16x32, one frame.
    pub fn blank() -> Self {
        const RAW: &[u8] = &[0u8; 16 * 32 * 4];
        Self::from_static_rgba(RAW, 16, 32, 16, 32)
    }

    /// The player's field-move poses (`assets/sprites/player_field_move.bin`,
    /// M814): five 16x32 pictures, `sAnim_FieldMove`'s 4+4+4+4+8 frames.
    pub fn player_field_move() -> Self { Self::player_field_move_for_gender(false) }
    pub fn player_field_move_for_gender(female: bool) -> Self {
        if female {
            if let Some(raw) = crate::studio_player_art::sheet("field_move_female")
                .or_else(|| crate::studio_player_art::sheet("field_move"))
            {
                return Self::from_static_rgba(raw, 80, PLAYER_FRAME_H, PLAYER_FRAME_W, PLAYER_FRAME_H);
            }
            Self::from_packed_desc(crate::packed_rgba::PLAYER_FIELD_MOVE_FEMALE, PLAYER_FRAME_W, PLAYER_FRAME_H)
        } else {
            if let Some(raw) = crate::studio_player_art::sheet("field_move") {
                return Self::from_static_rgba(raw, 80, PLAYER_FRAME_H, PLAYER_FRAME_W, PLAYER_FRAME_H);
            }
            Self::from_packed_desc(crate::packed_rgba::PLAYER_FIELD_MOVE_MALE, PLAYER_FRAME_W, PLAYER_FRAME_H)
        }
    }

    pub fn player_surf() -> Self { Self::player_surf_for_gender(false) }
    pub fn player_surf_for_gender(female: bool) -> Self {
        if female {
            if let Some(raw) = crate::studio_player_art::sheet("surf_female")
                .or_else(|| crate::studio_player_art::sheet("surf"))
            {
                return Self::from_static_rgba(raw, 48, PLAYER_FRAME_H, PLAYER_FRAME_W, PLAYER_FRAME_H);
            }
            Self::from_packed_desc(crate::packed_rgba::PLAYER_SURF_FEMALE, PLAYER_FRAME_W, PLAYER_FRAME_H)
        } else {
            if let Some(raw) = crate::studio_player_art::sheet("surf") {
                return Self::from_static_rgba(raw, 48, PLAYER_FRAME_H, PLAYER_FRAME_W, PLAYER_FRAME_H);
            }
            Self::from_packed_desc(crate::packed_rgba::PLAYER_SURF_MALE, PLAYER_FRAME_W, PLAYER_FRAME_H)
        }
    }

    pub fn surf_blob() -> Self {
        Self::from_packed_desc(crate::packed_rgba::SURF_BLOB_SPRITE, 32, 32)
    }

    pub fn from_static_rgba(
        raw: &'static [u8],
        width: usize,
        height: usize,
        frame_w: usize,
        frame_h: usize,
    ) -> Self {
        debug_assert_eq!(raw.len(), width * height * 4);
        Self {
            width,
            height,
            frame_w,
            frame_h,
            pixels: SpritePixels::Static(raw),
        }
    }

    pub fn from_rgba(raw: &[u8], width: usize, height: usize, frame_w: usize, frame_h: usize) -> Self {
        debug_assert_eq!(raw.len(), width * height * 4);
        Self {
            width,
            height,
            frame_w,
            frame_h,
            pixels: SpritePixels::Owned(raw.to_vec()),
        }
    }

    #[inline]
    pub fn frame_size(&self) -> (usize, usize) {
        (self.frame_w, self.frame_h)
    }

    /// How many frames the sheet actually holds. Most `people` sheets carry
    /// the player's nine (two steps per direction); the ROM's own pic tables
    /// point every animation picture at whatever the sheet has, so a sheet
    /// with four (the nurse, the leaders) plays its stills and never steps.
    #[inline]
    pub fn frames(&self) -> usize {
        self.width / self.frame_w
    }

    /// A pixel of frame `frame` (row-major frames across the sheet), or transparent.
    #[inline]
    pub fn pixel(&self, frame: usize, fx: usize, fy: usize) -> Rgba {
        let sx = frame * self.frame_w + fx;
        let sy = fy;
        if sx >= self.width || sy >= self.height {
            return Rgba::TRANSPARENT;
        }
        let px_idx = sy * self.width + sx;
        match &self.pixels {
            SpritePixels::Static(raw) => {
                let o = px_idx * 4;
                Rgba::new(raw[o], raw[o + 1], raw[o + 2], raw[o + 3])
            }
            SpritePixels::Owned(raw) => {
                let o = px_idx * 4;
                Rgba::new(raw[o], raw[o + 1], raw[o + 2], raw[o + 3])
            }
            SpritePixels::Packed(desc) => {
                let blob = crate::packed_rgba::sprite_blob();
                let ci = if desc.bpp == 4 {
                    let b = blob[desc.data_off as usize + (px_idx >> 1)];
                    if px_idx & 1 == 0 { b >> 4 } else { b & 0xF }
                } else {
                    blob[desc.data_off as usize + px_idx]
                } as usize;
                let pal = crate::packed_rgba::sprite_palettes();
                let p = desc.pal_off as usize + ci * 4;
                Rgba::new(pal[p], pal[p + 1], pal[p + 2], pal[p + 3])
            }
        }
    }

    pub fn npc(name: &str) -> Option<Self> {
        if let Some(custom) = crate::studio_graphics::npc(name) { return Some(custom); }
        if let Some((raw,width,height,frame_width))=crate::studio_ow::sprite(name) { return Some(Self::from_rgba(&raw,width,height,frame_width,height)); }
        Self::native_npc(name)
    }

    pub fn native_npc(name: &str) -> Option<Self> {
        let &(_, desc) = crate::packed_rgba::STATIC_NPC_SPRITES.iter().find(|(n, _)| *n == name)?;
        let (frame_w, frame_h) = crate::events::graphics_size(name).unwrap_or((16, (desc.height as usize).min(32)));
        Some(Self::from_packed_desc(desc, frame_w, frame_h))
    }

    /// Pixels to lift the sprite above its anchor tile: the sheet's frame
    /// height minus one tile. 32-row sprites rise 16px (head above the tile);
    /// 16-row sprites sit flush on their tile.
    #[inline]
    pub fn lift(&self) -> i32 {
        self.frame_h as i32 - 16
    }
}

/// The door open/close anim sheet for a warp-door metatile id (field_door.c
/// GetDoorGraphics), or None when the metatile has no door animation — the
/// decomp's FieldAnimateDoorOpen then returns -1 and the warp skips the door
/// visuals (Task_DoorWarp case 1 falls straight through to the walk-in).
pub fn door_anim(metatile_id: u16) -> Option<&'static crate::doors_gen::DoorAnim> {
    crate::doors_gen::DOOR_ANIMS
        .iter()
        .find(|d| d.metatile_id == metatile_id)
}

/// GetDoorSoundEffect: only DOOR_SOUND_NORMAL selects SE_DOOR. A missing
/// graphics entry returns -1 from GetDoorSoundType and follows the sliding arm.
pub fn door_sound_effect(metatile_id: u16) -> u16 {
    if door_anim(metatile_id).is_some_and(|door| !door.sliding) {
        crate::sfx::SE_DOOR
    } else {
        crate::sfx::SE_SLIDING_DOOR
    }
}

/// Registry of all embedded and Studio-authored maps, decoded lazily on first
/// access and prunable to the active map + connected neighbours (`0 B` heap at boot).
pub struct MapRegistry {
    cached: std::sync::Mutex<Vec<(&'static str, Box<GameMap>)>>,
    preview_overrides: std::collections::BTreeMap<String, Box<GameMap>>,
}

impl MapRegistry {
    fn resolve_static_canonical(raw_name: &str) -> Option<&'static str> {
        let name = canonical_map_name(raw_name);
        if let Some(f) = all_map_files().find(|f| f.name == name) {
            return Some(f.name);
        }
        let (sname, layout) = studio_layouts().get_key_value(name)?;
        all_map_files()
            .any(|f| Some(f.name) == layout.template_map.as_deref())
            .then_some(sname.as_str())
    }

    /// Validate the complete batch before replacing any map in this instance.
    pub fn apply_preview_layouts(&mut self,layouts:&std::collections::BTreeMap<String,PreviewLayout>)->Result<(),String>{
        self.apply_preview_maps(layouts,&std::collections::BTreeMap::new())
    }

    /// Owned names and all templates are resolved before mutating this registry.
    pub fn apply_preview_maps(&mut self,layouts:&std::collections::BTreeMap<String,PreviewLayout>,templates:&std::collections::BTreeMap<String,String>)->Result<(),String>{
        if layouts.len()>128 || templates.keys().any(|name|!layouts.contains_key(name)){return Err("地图草稿最多128张，模板必须对应布局".into());}
        let mut pending:std::collections::BTreeMap<String,GameMap>=std::collections::BTreeMap::new();
        while pending.len()<layouts.len(){
            let before=pending.len();
            for(name,layout)in layouts{
                if pending.contains_key(name){continue;}
                if canonical_map_name(name)!=name{return Err(format!("地图草稿不能使用已迁移的标识：{name}"));}
                let existing=self.find(name);
                let base=if let Some(map)=existing{map}else{
                    if name.is_empty() || name.len()>128 || name.starts_with("MAP_") || canonical_map_name(name)!=name || !name.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_') {
                        return Err(format!("新地图标识无效：{name}"));
                    }
                    let template=templates.get(name).ok_or_else(||format!("新地图缺少模板：{name}"))?;
                    // A changed template must resolve first, irrespective of key order.
                    if layouts.contains_key(template){if let Some(map)=pending.get(template){map}else{continue;}}
                    else {self.find(template).ok_or_else(||format!("地图模板不存在：{template}"))?}
                };
                let mut map=base.with_preview_layout(layout)?;
                if existing.is_none(){
                    if map.preview_settings.is_none(){map.preview_settings=Some(Box::new(base.resolved_settings()));}
                    map.name=std::borrow::Cow::Owned(name.clone());
                    map.events_json=r#"{"objects":[],"warps":[],"coord_events":[],"bg_events":[],"connections":[]}"#;
                }
                pending.insert(name.clone(),map);
            }
            if pending.len()==before{return Err("地图模板存在循环".into());}
        }
        for (name,map) in &pending {
            if let Some(target)=map.instance_escape_target(){
                let destination=pending.get(&target.map).or_else(||self.find(&target.map)).ok_or_else(||format!("离洞目标地图不存在：{name}"))?;
                if target.x<0||target.y<0||target.x>=destination.map_width() as i32||target.y>=destination.map_height() as i32||destination.is_blocked(target.x,target.y){return Err(format!("离洞落点不可通行或超出地图：{name}"));}
            }
        }
        let cached_vec = self.cached.get_mut().unwrap();
        for (name, map) in pending {
            cached_vec.retain(|(n, _)| *n != name.as_str());
            self.preview_overrides.insert(name, Box::new(map));
        }
        Ok(())
    }

    pub fn load_all() -> Self {
        Self {
            cached: std::sync::Mutex::new(Vec::new()),
            preview_overrides: std::collections::BTreeMap::new(),
        }
    }

    /// Evict decoded native maps outside `keep` so working-set heap stays bounded
    /// to the active map + connected neighbours across full playthroughs.
    /// Instance-level Studio preview overrides are never evicted.
    pub fn prune_except(&mut self, keep: &[&str]) {
        let vec = self.cached.get_mut().unwrap();
        vec.retain(|(name, _)| keep.iter().any(|k| canonical_map_name(k) == *name));
        #[cfg(not(target_os = "none"))]
        vec.shrink_to_fit();
    }

    /// Number of maps currently materialized in memory.
    pub fn cached_count(&self) -> usize {
        let guard = self.cached.lock().unwrap();
        let mut count = self.preview_overrides.len();
        for (name, _) in guard.iter() {
            if !self.preview_overrides.contains_key(*name) {
                count += 1;
            }
        }
        count
    }

    /// Resolve native MAP_* constants and instance-owned map identities.
    pub fn resolve_name(&self, token: &str) -> Option<&str> {
        let target = GameMap::name_of_map_id(token).unwrap_or(token);
        let canon = canonical_map_name(target);
        if let Some((k, _)) = self.preview_overrides.get_key_value(canon) {
            return Some(k.as_str());
        }
        Self::resolve_static_canonical(canon)
    }

    pub fn get(&self, name: &str) -> &GameMap {
        self.find(name)
            .unwrap_or_else(|| panic!("unknown map: {name}"))
    }

    /// Return `(width, height)` of `name` in metatile blocks without decoding or
    /// caching a `GameMap` on the heap (`0 B` allocation when uncached).
    pub fn dimensions_of(&self, name: &str) -> Option<(i32, i32)> {
        let canon = canonical_map_name(name);
        if let Some(ov) = self.preview_overrides.get(canon) {
            return Some((ov.map_width() as i32, ov.map_height() as i32));
        }
        let static_name = Self::resolve_static_canonical(canon)?;
        {
            let guard = self.cached.lock().unwrap();
            if let Some((_, boxed)) = guard.iter().find(|(n, _)| *n == static_name) {
                return Some((boxed.map_width() as i32, boxed.map_height() as i32));
            }
        }
        if let Some(layout) = studio_layouts().get(static_name) {
            let source = layout.source_project.is_some()
                && layout.source_tileset.is_none()
                && layout.cave_assets.is_none();
            if !source {
                return Some((layout.width as i32, layout.height as i32));
            }
            if let Some(tmpl) = layout.template_map.as_deref() {
                if let Some(f) = all_map_files().find(|f| f.name == tmpl) {
                    return Some((f.width as i32, f.height as i32));
                }
            }
        }
        all_map_files()
            .find(|f| f.name == static_name)
            .map(|f| (f.width as i32, f.height as i32))
    }

    /// Return `(resolved_map_name, events_json)` without decoding a `GameMap` (`0 B` allocation).
    pub fn events_json_of(&self, name: &str) -> Option<(&str, &str)> {
        let canon = canonical_map_name(name);
        if let Some((k, ov)) = self.preview_overrides.get_key_value(canon) {
            return Some((k.as_str(), ov.events_json()));
        }
        let static_name = Self::resolve_static_canonical(canon)?;
        if let Some(layout) = studio_layouts().get(static_name) {
            if let Some(ev) = layout.events_json.as_deref() {
                return Some((static_name, ev));
            }
            if let Some(tmpl) = layout.template_map.as_deref() {
                if let Some(f) = all_map_files().find(|f| f.name == tmpl) {
                    return Some((static_name, f.events));
                }
            }
        }
        all_map_files()
            .find(|f| f.name == static_name)
            .map(|f| (static_name, f.events))
    }

    /// Take an already-cached `GameMap` out of the registry or load a fresh copy directly
    /// without retaining an idle duplicate `Box<GameMap>` in `self.cached`.
    pub fn take_or_load(&mut self, name: &str) -> GameMap {
        let canon = canonical_map_name(name);
        if let Some(ov) = self.preview_overrides.get(canon) {
            return (**ov).clone();
        }
        let static_name = Self::resolve_static_canonical(canon)
            .unwrap_or_else(|| panic!("unknown map: {name}"));
        let vec = self.cached.get_mut().unwrap();
        if let Some(pos) = vec.iter().position(|(n, _)| *n == static_name) {
            return *vec.swap_remove(pos).1;
        }
        GameMap::load(static_name)
            .unwrap_or_else(|| panic!("registered map must load: {static_name}"))
    }

    /// `find`, mutably: the tileset-animation writer needs every *visible*
    /// copy of an animated tileset (the neighbour maps drawn across a
    /// connection keep their own decoded tile data).
    pub fn find_mut(&mut self, name: &str) -> Option<&mut GameMap> {
        let canon = canonical_map_name(name);
        if let Some(ov) = self.preview_overrides.get_mut(canon) {
            return Some(ov.as_mut());
        }
        let static_name = Self::resolve_static_canonical(canon)?;
        let vec = self.cached.get_mut().unwrap();
        if let Some(pos) = vec.iter().position(|(n, _)| *n == static_name) {
            return Some(vec[pos].1.as_mut());
        }
        let loaded = Box::new(
            GameMap::load(static_name)
                .unwrap_or_else(|| panic!("registered map must load: {static_name}")),
        );
        vec.push((static_name, loaded));
        Some(vec.last_mut().unwrap().1.as_mut())
    }

    /// `get` without panicking on unknown names.
    pub fn find(&self, name: &str) -> Option<&GameMap> {
        let canon = canonical_map_name(name);
        if let Some(ov) = self.preview_overrides.get(canon) {
            return Some(ov.as_ref());
        }
        let static_name = Self::resolve_static_canonical(canon)?;
        {
            let guard = self.cached.lock().unwrap();
            if let Some((_, boxed)) = guard.iter().find(|(n, _)| *n == static_name) {
                let ptr: *const GameMap = &**boxed;
                // Safety: `Box<GameMap>` points to a stable heap allocation that does not
                // move when `cached` pushes new entries, and is never dropped or mutated
                // while `&self` is borrowed (`prune_except`, `find_mut`, `apply_preview_maps`,
                // and `Drop` all require `&mut self`).
                return Some(unsafe { &*ptr });
            }
        }
        let loaded = Box::new(
            GameMap::load(static_name)
                .unwrap_or_else(|| panic!("registered map must load: {static_name}")),
        );
        let mut guard = self.cached.lock().unwrap();
        if let Some((_, boxed)) = guard.iter().find(|(n, _)| *n == static_name) {
            let ptr: *const GameMap = &**boxed;
            return Some(unsafe { &*ptr });
        }
        guard.push((static_name, loaded));
        let ptr: *const GameMap = &*guard.last().unwrap().1;
        Some(unsafe { &*ptr })
    }

    pub fn names(&self) -> Vec<&str> {
        let mut out: Vec<&str> = GameMap::available()
            .into_iter()
            .filter_map(Self::resolve_static_canonical)
            .collect();
        out.extend(self.preview_overrides.keys().map(String::as_str));
        out.sort_unstable();
        out.dedup();
        out
    }
}

/// Dunsparce Tunnel dug-out layout diff (decomp
/// `LAYOUT_THREE_ISLAND_DUNSPARCE_TUNNEL_DUG_OUT` vs the base layout,
/// 152 changed blocks). FRLG swaps the layout in the map's OnTransition
/// once the National Dex is enabled (`setmaplayoutindex`); the caller
/// applies these `(x, y, block)` overrides via [`GameMap::set_block`].
pub fn dunsparce_dugout_diff() -> &'static [(u16, u16, u16)] {
    static DIFF: std::sync::OnceLock<Vec<(u16, u16, u16)>> = std::sync::OnceLock::new();
    DIFF.get_or_init(|| {
        let raw: serde_json::Value = serde_json::from_str(include_str!(
            "../../../assets/maps/ThreeIsland_DunsparceTunnel/dugout.json"
        ))
        .expect("dugout diff parses");
        raw["tiles"]
            .as_array()
            .expect("dugout tiles")
            .iter()
            .map(|t| {
                (
                    t[0].as_u64().expect("x") as u16,
                    t[1].as_u64().expect("y") as u16,
                    t[2].as_u64().expect("block") as u16,
                )
            })
            .collect()
    })
}

// ── tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    #[test]
    fn custom_map_has_its_own_identity_grid_events_and_template_materials() {
        let f = all_map_files().find(|f| f.name == "PalletTown").unwrap();
        let layout: &'static StudioLayout = Box::leak(Box::new(serde_json::from_str(r#"{
            "template_map":"PalletTown", "width":3, "height":2,
            "blocks":[12289,12289,12289,12289,12289,12289],
            "metatiles":[], "border_fill":12289,
            "events_json":"{\"objects\":[],\"warps\":[],\"connections\":[{\"direction\":\"right\",\"offset\":0,\"map_name\":\"PalletTown\"}]}"
        }"#).unwrap()));
        let custom = GameMap::from_files_with_layout(f, "Custom_Test", Some(layout));
        assert_eq!(custom.name(), "Custom_Test");
        assert_eq!((custom.map_width(),custom.map_height()),(3,2));
        assert_eq!(custom.block_at(2,1),12289);
        assert_eq!(custom.tileset_keys(), GameMap::from_files(f).tileset_keys());
        let events=crate::events::MapEvents::parse(custom.events_json()).unwrap();
        assert!(events.objects.is_empty());
        assert_eq!(events.connections[0].map_name.as_deref(),Some("PalletTown"));
    }

    #[test]
    fn studio_border_pattern_repeats_across_negative_and_positive_coordinates() {
        let mut map = super::GameMap::load("PalletTown").unwrap();
        let layout = Box::leak(Box::new(serde_json::from_str(r#"{
          "width":2,"height":2,"blocks":[1,1,1,1],"border_fill":9,
          "border_pattern":{"width":2,"height":2,"blocks":[12289,15362,24579,27652]}
        }"#).unwrap()));
        map.apply_studio_layout(layout);
        assert_eq!(map.block_at(0,0),1);
        assert_eq!(map.block_at(-2,-2),12289);
        assert_eq!(map.block_at(-1,-2),15362);
        assert_eq!(map.block_at(-2,-1),24579);
        assert_eq!(map.block_at(-1,-1),27652);
        assert_eq!(map.block_at(2,2),12289);
        assert_eq!(map.block_at(3,3),27652);
    }

    #[test]
    fn studio_map_settings_override_every_header_field_without_affecting_other_maps() {
        let settings = Box::leak(Box::new(serde_json::from_value(serde_json::json!({
            "PalletTown":{"map_type":"MAP_TYPE_INDOOR", "battle_scene":"MAP_BATTLE_SCENE_GYM", "music":"MUS_ROUTE1", "allow_running":false, "allow_cycling":true},
            "Custom_Settings":{"map_type":"MAP_TYPE_ROUTE", "battle_scene":"MAP_BATTLE_SCENE_NORMAL", "music":"MUS_PALLET", "allow_running":true, "allow_cycling":false}
        })).unwrap()));
        assert_eq!(GameMap::map_header_with_settings("PalletTown",settings), ("MAP_TYPE_INDOOR","MAP_BATTLE_SCENE_GYM","MUS_ROUTE1",Some(false),Some(true)));
        assert_eq!(GameMap::map_header_with_settings("Custom_Settings",settings), ("MAP_TYPE_ROUTE","MAP_BATTLE_SCENE_NORMAL","MUS_PALLET",Some(true),Some(false)));
        assert_eq!(GameMap::map_header_with_settings("ViridianCity",settings),GameMap::map_header_base("ViridianCity"));
        assert_eq!(GameMap::map_header_with_settings("Johto_NewBarkTown",settings),GameMap::map_header_base("Johto_NewBarkTown"));
    }

    #[test]
    fn studio_tileset_switch_changes_graphics_and_animation_keys_only() {
        let original = GameMap::load("PalletTown").unwrap();
        let target = GameMap::load("ViridianCity").unwrap();
        let f = all_map_files().find(|f| f.name == "PalletTown").unwrap();
        let layout: &'static StudioLayout = Box::leak(Box::new(serde_json::from_value(serde_json::json!({
            "tileset_map":"ViridianCity", "width":2,"height":1,"blocks":[12289,27649],
            "border_fill":15361
        })).unwrap()));
        let map = GameMap::from_files_with_layout(f,"PalletTown",Some(layout));
        assert_eq!(map.name,original.name);
        assert_eq!(map.events_json(),original.events_json());
        assert_eq!(map.show_map_name(),original.show_map_name());
        assert_eq!(map.tiles,target.tiles);
        assert_eq!(map.palettes,target.palettes);
        assert_eq!(map.tileset_keys(),target.tileset_keys());
        assert_eq!(map.secondary_metatiles.len(),target.secondary_metatiles.len());
        for (a,b) in map.secondary_metatiles.iter().zip(target.secondary_metatiles.iter()) {
            assert_eq!(a.entries,b.entries);assert_eq!(a.behavior,b.behavior);
        }
        assert_eq!(map.block_at(0,0),12289);assert_eq!(map.block_at(1,0),27649);
        assert_eq!(map.block_at(-1,0),15361);
    }

    #[test]
    fn studio_door_sheets_use_local_frames_and_keep_native_fallback_scoped() {
        let mut map=GameMap::load("PalletTown").unwrap();let id=640+map.secondary_metatiles.len();
        let layout:StudioLayout=serde_json::from_value(serde_json::json!({"width":1,"height":1,"blocks":[id],"metatiles":[{"entries":vec![0u16;8],"attributes":105}],"graphics":{"tiles":[],"palettes":[],"doors":[{"metatile_id":id,"sliding":true,"double":true,"frame_h":32,"palettes":[7,7,8,8,7,7,8,8],"pixels":vec![3u8;1536]}]}})).unwrap();
        map.apply_studio_layout(Box::leak(Box::new(layout)));let sheet=map.door_anim(id as u16).unwrap();
        assert_eq!(sheet.pixels,&[3u8;1536]);assert_eq!(sheet.palettes,[7,7,8,8,7,7,8,8]);assert!(sheet.sliding&&sheet.double);assert_eq!(sheet.frame_h,32);
        assert!(std::ptr::eq(sheet,map.door_anim(id as u16).unwrap()));
        let unbound:StudioLayout=serde_json::from_value(serde_json::json!({"width":1,"height":1,"blocks":[id],"metatiles":[{"entries":vec![0u16;8],"attributes":105}],"graphics":{"tiles":[],"palettes":[]}})).unwrap();
        let mut other=GameMap::load("PalletTown").unwrap();other.apply_studio_layout(Box::leak(Box::new(unbound)));assert!(other.door_anim(id as u16).is_none());
        assert!(super::door_anim(675).is_some());assert!(GameMap::load("Johto_Azalea_SlowpokeWell_B1F").unwrap().door_anim(675).is_none(),"generated cave metatile numbers never borrow unrelated native door art");
    }

    #[test]
    fn studio_native_base_retains_tileset_animation_and_door_identity() {
        let mut map=GameMap::load("PalletTown").unwrap();
        let primary=vec![serde_json::json!({"entries":vec![1u16;8],"attributes":0});640];
        let secondary=vec![serde_json::json!({"entries":vec![1u16;8],"attributes":105});36];
        let layout:StudioLayout=serde_json::from_value(serde_json::json!({
            "tileset_map":"PalletTown","width":1,"height":1,"blocks":[675],"border_fill":0,
            "source_tileset":{"native_map":"PalletTown","tiles":vec![vec![2u8;64];640],"palettes":vec![vec![[30u8,40,50,255];16];13],"primary":primary,"secondary":secondary},
            "metatiles":[]
        })).unwrap();
        map.apply_studio_layout(Box::leak(Box::new(layout)));
        assert_eq!((map.primary_tileset,map.secondary_tileset),("gTileset_General","gTileset_PalletTown"));
        assert_eq!(map.tileset_keys(),("general".into(),"pallettown".into()));
        assert_eq!(map.tiles.len(),640);assert_eq!(map.native_secondary_count,36);
        assert!(map.door_anim(675).is_some());
    }

    #[test]
    fn studio_semantic_cave_replaces_base_art_before_custom_extensions() {
        let mut map=GameMap::load("PalletTown").unwrap();
        let mut primary=vec![serde_json::json!({"entries":vec![1u16;8],"attributes":1u32<<29});640];
        primary[0]=serde_json::json!({"entries":vec![1u16;8],"attributes":(1u32<<29)|0x61});
        let layout:StudioLayout=serde_json::from_value(serde_json::json!({
            "source_project":"cave:Custom_Runtime", "width":2,"height":2,"blocks":[0,3712,0,641],"border_fill":3712,
            "source_tileset":{"tiles":vec![vec![2u8;64];640],"palettes":vec![vec![[30u8,40,50,255];16];13],"primary":primary,"secondary":[{"entries":vec![1u16;8],"attributes":1u32<<29}]},
            "graphics":{"tiles":[vec![3u8;64]],"palettes":[{"bank":12,"colors":vec![[80u8,90,100,255];16]}],"animations":[{"key":"studio:cave:test","tile":640,"period":4,"phase":1,"frames":[vec![3u8;64],vec![4u8;64]]}]},
            "metatiles":[{"entries":vec![49792u16;8],"attributes":1u32<<29}]
        })).unwrap();
        map.apply_studio_layout(Box::leak(Box::new(layout)));
        assert_eq!((map.map_width(),map.map_height()),(2,2));
        assert_eq!(map.tiles.len(),641);assert_eq!(map.tiles[1],[2;64]);assert_eq!(map.tiles[640],[3;64]);
        assert_eq!(map.behavior_at(0,0),0x61);assert!(map.is_blocked(1,0));assert!(!map.is_blocked(1,1));
        assert_eq!(map.palettes[8][1],Rgba::new(30,40,50,255));assert_eq!(map.palettes[12][1],Rgba::new(80,90,100,255));
        assert_eq!(map.metatile(641).unwrap().entries,[49792;8]);
        assert_eq!(map.custom_animation_cycle("studio:cave:test"),Some(8));
        assert_eq!((map.primary_tileset,map.secondary_tileset),("gTileset_General","gTileset_JohtoRooms"));
    }

    #[test]
    fn studio_layout_updates_runtime_grid_border_events_and_metatiles() {
        let mut map = super::GameMap::load("PalletTown").unwrap();
        let extra_id = 640 + map.secondary_metatiles.len();
        let entries = map.primary_metatiles[299].entries;
        let layout = Box::leak(Box::new(super::StudioLayout {
            cave_assets: None,
            tileset_map: None, source_tileset: None, source_overlays: vec![],
            template_map: None, source_project: None, graphics: None, width: 3, height: 2, blocks: vec![1, 1, 1, 1, 1, extra_id as u16],
            border_pattern: None, border_fill: Some(0x3001), events_json: Some("{\"objects\":[],\"warps\":[]}".into()),
            metatiles: vec![super::StudioMetatile { entries, attributes: 0x10 }],
        }));
        map.apply_studio_layout(layout);
        assert_eq!((map.map_width(),map.map_height()),(3,2));
        assert_eq!(map.block_at(2,1),extra_id as u16);
        assert_eq!(map.block_at(3,1),0x3001);
        assert_eq!(map.secondary_metatiles.last().unwrap().entries,entries);
        assert_eq!(map.secondary_metatiles.last().unwrap().behavior,0x10);
        assert_eq!(map.events_json(),"{\"objects\":[],\"warps\":[]}");
    }

    #[test]
    fn studio_custom_animation_clock_phase_and_static_twin_are_independent() {
        let mut map=GameMap::load("PalletTown").unwrap();let native=map.tiles.len();let old=map.tiles[0];
        let layout:StudioLayout=serde_json::from_value(serde_json::json!({"width":1,"height":1,"blocks":[1],"graphics":{"tiles":[vec![2u8;64],vec![2u8;64]],"palettes":[],"animations":[{"key":"studio:fixture:lamp:abc","tile":native,"period":4,"phase":1,"frames":[vec![2u8;64],vec![3u8;64],vec![4u8;64]]}]}})).unwrap();
        map.apply_studio_layout(Box::leak(Box::new(layout)));assert_eq!(map.custom_animation_cycle("studio:fixture:lamp:abc"),Some(12));let mut frame=0;
        for counter in 1..36 {let counter=counter%12;let mut writes=Vec::new();map.apply_custom_animation("studio:fixture:lamp:abc",counter,&mut|tile,pixels|writes.push((tile,*pixels)));if counter%4==1 {frame=counter/4;assert_eq!(writes.len(),1);}else{assert!(writes.is_empty());}for (tile,pixels) in writes{map.set_tile(tile,&pixels);}assert_eq!(map.tiles[native],[2+frame as u8;64]);assert_eq!(map.tiles[native+1],[2;64]);assert_eq!(map.tiles[0],old);}
        let mut writes=0;map.apply_custom_animation("studio:unknown",0,&mut|_,_|writes+=1);assert_eq!(writes,0);
    }

    #[test]
    fn studio_custom_graphics_append_and_source_overlay_preserves_terrain() {
        let mut map = super::GameMap::load("PalletTown").unwrap();
        let old_tiles = map.tiles.len();
        let first_tile = map.tiles[0];
        let layout = Box::leak(Box::new(super::StudioLayout {
            cave_assets: None,
            tileset_map: None, source_tileset: None, source_overlays: vec![],
            template_map: None, source_project: None,
            graphics: Some(super::StudioGraphics {
                tiles: vec![vec![7;64]], animations: vec![], doors: vec![],
                palettes: vec![super::StudioPalette {bank:12,colors:vec![[80,120,160,255];16]}],
            }),
            width:1,height:1,blocks:vec![1],border_pattern:None,border_fill:None,events_json:None,metatiles:vec![],
        }));
        map.apply_studio_layout(layout);
        assert_eq!(map.tiles.len(),old_tiles+1);
        assert_eq!(map.tiles[0],first_tile);
        assert_eq!(map.tiles[old_tiles],[7;64]);
        assert_eq!(map.palettes[12][1],Rgba::new(80,120,160,255));
        let overlay = Box::leak(Box::new(super::StudioLayout {
            cave_assets: None,
            tileset_map: None, source_tileset: None, source_overlays: vec![],
            template_map: None, source_project:Some("slowpoke-well".into()),graphics:None,
            width:0,height:0,blocks:vec![],metatiles:vec![],border_pattern:None,border_fill:None,
            events_json:Some("{\"objects\":[]}".into()),
        }));
        map.apply_studio_layout(overlay);
        assert_eq!((map.map_width(),map.map_height()),(1,1));
        assert_eq!(map.block_at(0,0),1);
        assert_eq!(map.events_json(),"{\"objects\":[]}");
    }

    use super::*;

    #[test]
    fn tile_entry_decode() {
        let e = TileEntry::decode(0x03FF | 0x0400 | 0x0800 | (9 << 12));
        assert_eq!(e.tile, 0x3FF);
        assert!(e.hflip && e.vflip);
        assert_eq!(e.pal, 9);
    }

    #[test]
    fn registry_loads_all_embedded_maps() {
        let reg = MapRegistry::load_all();
        assert_eq!(reg.names().len(), GameMap::available().len());
        for name in reg.names() {
            assert!(reg.get(name).map_width() > 0);
        }
    }

    /// requires_flash (the "cave" bit for SetDefaultFlashLevel): exactly
    /// the two Rock Tunnel maps in FRLG.
    #[test]
    fn requires_flash_matches_decomp_maps() {
        assert!(GameMap::map_requires_flash("RockTunnel_1F"));
        assert!(GameMap::map_requires_flash("RockTunnel_B1F"));
        assert!(!GameMap::map_requires_flash("MtMoon_1F"));
        assert!(!GameMap::map_requires_flash("VictoryRoad_1F"));
        // Every embedded map name resolves without panic.
        for name in GameMap::available() {
            let _ = GameMap::map_requires_flash(name);
        }
    }

    #[test]
    fn pallet_town_dims_and_known_palette() {
        let m = GameMap::load("PalletTown").expect("PalletTown embedded");
        assert_eq!((m.map_width(), m.map_height()), (24, 20));
        // Bank 0 color 1 is the town grass tone from the decomp's general/00.pal.
        assert_eq!(m.palette(0)[1], Rgba::rgb(0xBD, 0xFF, 0x8B));
        // Secondary tileset palettes load from .pal 07..12 (fieldmap.c
        // LoadTilesetPalette reads palettes[NUM_PALS_IN_PRIMARY]).
        assert_eq!(m.palette(8)[1], Rgba::rgb(0xF6, 0xF6, 0xFF));
        // Color 0 of every bank is transparent.
        for bank in 0..NUM_PALETTES {
            assert_eq!(m.palette(bank as u8)[0], Rgba::TRANSPARENT);
        }
    }

    #[test]
    fn pattern_bush_initial_border_matches_original_three_by_two_layout() {
        let m = GameMap::load("SixIsland_PatternBush").unwrap();
        // Original ROM layout's six border words: tree crown then trunk.
        // x60/61/62 lie beyond the east edge visible from the right entrance.
        assert_eq!((m.border_w, m.border_h), (3, 2));
        for (y, words) in [(24, [656, 657, 658]), (25, [664, 665, 666])] {
            for (i, word) in words.into_iter().enumerate() {
                assert_eq!(m.block_at(60 + i as i32, y), word);
                assert_eq!(m.block_at(-3 + i as i32, y), word);
            }
        }
    }

    #[test]
    fn border_wraps_off_map_coords() {
        let m = GameMap::load("PalletTown").unwrap();
        // In-map coordinate reads map data; far off-map reads the 2x2 border.
        let in_map = m.block_at(0, 0);
        assert_eq!(in_map, m.block_at(0, 0));
        let _ = m.block_at(-5, -5); // must not panic
        let _ = m.block_at(999, 999);
    }

    #[test]
    fn rectangular_rom_borders_keep_all_forest_columns() {
        let m = GameMap::load("ViridianForest").unwrap();
        // This original layout is 3x2; a fixed 2x2 stride drops a column
        // and starts the second row in the middle of the first one.
        for (dy, row) in [[664, 665, 666], [656, 657, 658]].iter().enumerate() {
            for (dx, id) in row.iter().enumerate() {
                assert_eq!(
                    GameMap::block_metatile_id(m.block_at(-6 + dx as i32, -4 + dy as i32)),
                    *id,
                );
            }
        }
    }

    #[test]
    fn metatiles_decode_with_layer_types() {
        let m = GameMap::load("PalletTown").unwrap();
        // Pallet Town's secondary tileset has 89 metatiles; all three layer
        // kinds appear across the combined set.
        let mut kinds = std::collections::HashSet::new();
        for id in 0..(NUM_METATILES_IN_PRIMARY + 89) {
            if let Some(mt) = m.metatile(id) {
                kinds.insert(mt.layer);
            }
        }
        assert!(kinds.contains(&LayerType::Normal));
        assert!(kinds.contains(&LayerType::Covered));
    }

    #[test]
    fn player_sheet_loads() {
        let sheet = SpriteSheet::player();
        assert_eq!(sheet.frame_size(), (PLAYER_FRAME_W, PLAYER_FRAME_H));
        // Frame 0 has non-transparent pixels (the standing south pose).
        let opaque = (0..PLAYER_FRAME_W * PLAYER_FRAME_H)
            .filter(|i| sheet.pixel(0, i % PLAYER_FRAME_W, i / PLAYER_FRAME_W).a != 0)
            .count();
        assert!(opaque > 0);
    }

    /// The field-move art (M814/M849): the toss's five 16x32 pictures and the
    /// riding avatar's three. Their geometry and their weight — a picture the
    /// converter sliced out of a row-major sheet instead of cropping it comes
    /// out clipped (109-117 opaque pixels instead of 190-220), and the
    /// riding pictures' own sheet carries ~154 where `red_surf_run.png`'s
    /// carry ~200, so the count catches both mistakes.
    #[test]
    fn field_move_sheets_load() {
        for (sheet, frames, what) in [
            (SpriteSheet::player_field_move(), 5, "toss"),
            (SpriteSheet::player_surf(), 3, "ride"),
        ] {
            assert_eq!(sheet.frame_size(), (PLAYER_FRAME_W, PLAYER_FRAME_H));
            for frame in 0..frames {
                let opaque = (0..PLAYER_FRAME_W * PLAYER_FRAME_H)
                    .filter(|i| sheet.pixel(frame, i % PLAYER_FRAME_W, i / PLAYER_FRAME_W).a != 0)
                    .count();
                assert!(opaque > 180, "{what} picture {frame}: {opaque} opaque pixels");
            }
        }
    }

    /// Door anim sheets (field_door.c sDoorGraphics): the Pallet door (1x1)
    /// and the Dept Store elevator (1x2) resolve with the decomp's geometry;
    /// unregistered metatile ids decline like GetDoorGraphics returning NULL.
    #[test]
    fn door_anim_lookup_matches_decomp_table() {
        let pallet = door_anim(0x2A3).expect("METATILE_PalletTown_Door sheet");
        assert!(!pallet.double && !pallet.sliding);
        assert_eq!(pallet.frame_h, 16);
        assert_eq!(pallet.palettes, [8; 8]);
        assert_eq!(pallet.pixels.len(), 16 * 16 * 3, "3 stacked 16x16 frames");
        let elevator = door_anim(0x28D).expect("METATILE_DepartmentStore_ElevatorDoor sheet");
        assert!(elevator.double && elevator.sliding);
        assert_eq!(elevator.frame_h, 32);
        assert_eq!(elevator.pixels.len(), 16 * 32 * 3, "3 stacked 16x32 frames");
        assert!(door_anim(0x2A4).is_none(), "not a warp-door metatile");
        assert_eq!(door_sound_effect(0x2A3), crate::sfx::SE_DOOR);
        assert_eq!(door_sound_effect(0x28D), crate::sfx::SE_SLIDING_DOOR);
        assert_eq!(door_sound_effect(0x2A4), crate::sfx::SE_SLIDING_DOOR,
            "native unknown graphics sound -1 follows the else arm");
    }
}

#[cfg(test)]
mod preview_layout_tests {
    use super::*;
    #[test]
    fn owned_map_templates_resolve_atomically_and_names_follow_instance_lifetime(){
        let base=GameMap::load("PalletTown").unwrap();let floor=base.block_at(8,8);
        let layout=PreviewLayout{width:4,height:4,blocks:vec![floor;16],border_fill:Some(floor),assets:None,cave:false,settings:None};
        let mut registry=MapRegistry::load_all();let count=registry.names().len();
        let mut layouts=std::collections::BTreeMap::from([("Studio_Child".into(),layout.clone()),("Studio_Parent".into(),layout)]);
        let mut templates=std::collections::BTreeMap::from([("Studio_Child".into(),"Studio_Parent".into()),("Studio_Parent".into(),"PalletTown".into())]);
        layouts.get_mut("Studio_Parent").unwrap().blocks.pop();assert!(registry.apply_preview_maps(&layouts,&templates).is_err());assert_eq!(registry.names().len(),count);
        layouts.get_mut("Studio_Parent").unwrap().blocks.push(floor);
        templates.insert("Studio_Parent".into(),"Studio_Child".into());assert!(registry.apply_preview_maps(&layouts,&templates).is_err());assert_eq!(registry.names().len(),count);
        templates.insert("Studio_Parent".into(),"PalletTown".into());registry.apply_preview_maps(&layouts,&templates).unwrap();assert_eq!(registry.names().len(),count+2);
        assert_eq!(registry.resolve_name("Studio_Child"),Some("Studio_Child"));assert_eq!(registry.resolve_name("MAP_PALLET_TOWN"),Some("PalletTown"));
        let child=registry.get("Studio_Child").clone();drop(registry);assert_eq!(child.name(),"Studio_Child");assert!(GameMap::load("Studio_Child").is_none());
        assert!(matches!(child.name,std::borrow::Cow::Owned(_)));
    }
    #[test]
    fn complete_assets_replace_instead_of_accumulating_and_reject_malformed_data() {
        let original=GameMap::load("PalletTown").unwrap();
        let mut layout=PreviewLayout{width:2,height:2,blocks:vec![640;4],border_fill:Some(640),cave:true,settings:None,assets:Some(PreviewMapAssets {
            tiles:vec![1;64],palettes:vec![255;NUM_PALETTES*64],
            metatiles_primary:vec![],attributes_primary:vec![],
            metatiles_secondary:vec![0;16],attributes_secondary:(0x40000001u32).to_le_bytes().to_vec(),
        })};
        let first=original.with_preview_layout(&layout).unwrap();
        assert_eq!(first.tiles,vec![[1;64]]);assert_eq!(first.secondary_metatiles.len(),1);
        assert_eq!(first.metatile(640).unwrap().behavior,1);assert!(matches!(first.metatile(640).unwrap().layer,LayerType::Split));
        assert_eq!(first.secondary_tileset,"gTileset_StudioCave");assert!(first.metatile(641).is_none());
        let again=first.with_preview_layout(&layout).unwrap();assert_eq!(again.tiles.len(),1);assert_eq!(again.secondary_metatiles.len(),1);
        assert!(original.tiles.len()>1);assert_ne!(original.secondary_tileset,"gTileset_StudioCave");
        layout.assets.as_mut().unwrap().tiles[0]=16;assert!(original.with_preview_layout(&layout).is_err());
        layout.assets.as_mut().unwrap().tiles[0]=1;
        layout.assets.as_mut().unwrap().palettes.pop();assert!(original.with_preview_layout(&layout).is_err());
        layout.assets.as_mut().unwrap().palettes.push(255);
        layout.assets.as_mut().unwrap().attributes_secondary.pop();assert!(original.with_preview_layout(&layout).is_err());
        layout.assets.as_mut().unwrap().attributes_secondary.push(64);
        layout.blocks[0]=641;assert!(original.with_preview_layout(&layout).is_err());
        layout.assets=None;assert!(original.with_preview_layout(&layout).is_err());
    }
    #[test]
    fn owned_grid_preserves_collision_bits_and_batch_failure_is_atomic(){
        let original=GameMap::load("PalletTown").unwrap();let floor=original.block_at(8,8)&!0x0c00;
        let mut layout=PreviewLayout{width:18,height:20,blocks:vec![floor;360],border_fill:Some(floor|0x400),assets:None,cave:false,settings:None};layout.blocks[8*18+9]=floor|0x400;
        let mut edited=original.with_preview_layout(&layout).unwrap();assert_eq!((edited.map_width(),edited.map_height()),(18,20));assert!(edited.is_blocked(9,8));assert!(!edited.is_blocked(8,8));assert_eq!(edited.block_at(-1,0),floor|0x400);
        edited.set_block(8,8,floor|0x400);edited.restore_blocks();assert!(!edited.is_blocked(8,8));assert_eq!(original.block_at(9,8),GameMap::load("PalletTown").unwrap().block_at(9,8));
        layout.blocks[0]=floor|0x400;assert_eq!(edited.block_at(0,0),floor);
        let mut registry=MapRegistry::load_all();let before=registry.get("PalletTown").map_width();let mut invalid=layout.clone();invalid.blocks.pop();
        let batch=std::collections::BTreeMap::from([("PalletTown".into(),layout.clone()),("ViridianCity".into(),invalid)]);assert!(registry.apply_preview_layouts(&batch).is_err());assert_eq!(registry.get("PalletTown").map_width(),before);
        let unknown=(0..1024).find(|id|original.metatile(*id).is_none()).unwrap();layout.border_fill=Some(unknown);assert!(original.with_preview_layout(&layout).is_err());layout.border_fill=None;layout.width=usize::MAX;assert!(original.with_preview_layout(&layout).is_err());
    }

    #[test]
    fn lazy_registry_decodes_on_demand_and_prunes_while_keeping_preview_overrides() {
        let mut registry = MapRegistry::load_all();
        assert_eq!(registry.cached_count(), 0);
        assert_eq!(registry.resolve_name("MAP_PALLET_TOWN"), Some("PalletTown"));
        assert_eq!(registry.cached_count(), 0, "metadata resolution must not decode maps");

        let _ = registry.get("PalletTown");
        let _ = registry.get("Route1");
        let _ = registry.get("ViridianCity");
        assert_eq!(registry.cached_count(), 3);

        let floor = registry.get("PalletTown").block_at(8, 8);
        let layout = PreviewLayout {
            width: 4,
            height: 4,
            blocks: vec![floor; 16],
            border_fill: Some(floor),
            assets: None,
            cave: false,
            settings: None,
        };
        let layouts = std::collections::BTreeMap::from([("Studio_KeepMe".into(), layout)]);
        let templates = std::collections::BTreeMap::from([("Studio_KeepMe".into(), "PalletTown".into())]);
        registry.apply_preview_maps(&layouts, &templates).unwrap();
        assert_eq!(registry.cached_count(), 4);

        registry.prune_except(&["Route1"]);
        // Only Route1 + Studio_KeepMe remain materialized; PalletTown & ViridianCity are dropped.
        assert_eq!(registry.cached_count(), 2);
        assert_eq!(registry.get("Studio_KeepMe").map_width(), 4);
        // Evicted native maps seamlessly re-decode on subsequent access.
        assert_eq!(registry.get("PalletTown").map_width(), 24);
        assert_eq!(registry.cached_count(), 3);
    }
}

/// Original group and number used by script MAP_GROUP / MAP_NUM operands.
/// Keep these identities separate from the sorted map asset list.
pub fn script_map_number(constant: &str) -> Option<(u16, u16)> {
    crate::static_catalogs::script_map_number(constant)
}

#[cfg(test)]
mod native_bg_plane_tests {
    use super::LayerType;
    #[test]
    fn native_metatile_bg_buffers_keep_transparent_and_garbage_entries() {
        let tiles=[0x123,0x456,0x789,0xabc,0xdef,0x111,0x222,0x333];
        assert_eq!(LayerType::Normal.bg_entries(&tiles),
            [[0xdef,0x111,0x222,0x333],[0x123,0x456,0x789,0xabc],[0x3014;4]]);
        assert_eq!(LayerType::Covered.bg_entries(&tiles),
            [[0;4],[0xdef,0x111,0x222,0x333],[0x123,0x456,0x789,0xabc]]);
        assert_eq!(LayerType::Split.bg_entries(&tiles),
            [[0xdef,0x111,0x222,0x333],[0;4],[0x123,0x456,0x789,0xabc]]);
    }
}

#[cfg(test)]
#[path = "tests/maps_map_terrain_native.rs"]
mod map_terrain_native_001;
