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
use crate::johto_maps_gen::JOHTO_MAP_ASSETS;

fn all_map_files() -> impl Iterator<Item = &'static MapFiles> {
    MAP_ASSETS.iter().chain(JOHTO_MAP_ASSETS.iter())
}

#[cfg(test)]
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
/// layer type + behavior byte + encounter type.
#[derive(Clone, Copy)]
pub struct Metatile {
    pub entries: [u16; 8],
    pub layer: LayerType,
    /// Metatile behavior id (attribute bits 0-8) — drives warps/encounters.
    pub behavior: u16,
    /// Encounter type (attribute bits 24-26): 0 none, 1 land, 2 water.
    pub encounter: u8,
}

/// The full decoded map + tilesets for one location.
#[derive(Clone)]
pub struct GameMap {
    name: &'static str,
    show_map_name: bool,
    /// Tileset identifiers (gTileset_*): the tileset-animation tables key on
    /// these (`src/tileset_anims.c`).
    primary_tileset: &'static str,
    secondary_tileset: &'static str,
    width: usize,
    height: usize,
    /// Combined indexed tiles, 64 indices (0..15) per 8×8 tile.
    tiles: Vec<[u8; 64]>,
    /// 13 BG palette banks of 16 colors; color 0 is transparent.
    palettes: [[Rgba; 16]; NUM_PALETTES],
    primary_metatiles: Vec<Metatile>,
    secondary_metatiles: Vec<Metatile>,
    /// `width * height` raw map-grid blocks.
    map: Vec<u16>,
    /// `(x, y, original)` pairs for runtime setmetatile overrides (restored
    /// by `restore_blocks` — e.g. Silph CARD KEY doors).
    block_undo: Vec<(i32, i32, u16)>,
    /// `border_w * border_h` border blocks (row-major).
    border: Vec<u16>,
    border_w: usize,
    border_h: usize,
    /// Raw events JSON (warps/objects/connections) from the converter.
    events_json: &'static str,
}

// Saved Studio layouts are authoring source, independent of generated assets.
#[derive(serde::Deserialize)]
struct StudioMetatile { entries: [u16; 8], attributes: u32 }
#[derive(serde::Deserialize)]
struct StudioPalette { bank: usize, colors: Vec<[u8; 4]> }
#[derive(serde::Deserialize)]
struct StudioGraphics { tiles: Vec<Vec<u8>>, palettes: Vec<StudioPalette> }
#[derive(serde::Deserialize)]
struct StudioLayout {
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
}
fn studio_layouts() -> &'static std::collections::HashMap<String, StudioLayout> {
    static CACHE: std::sync::OnceLock<std::collections::HashMap<String, StudioLayout>> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| {
        #[derive(serde::Deserialize)]
        struct Document { maps: std::collections::HashMap<String, StudioLayout> }
        serde_json::from_str::<Document>(include_str!("../../../assets/editor/map-layouts.json"))
            .expect("Studio map layouts parse").maps
    })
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

fn parse_palettes(raw: &[u8]) -> [[Rgba; 16]; NUM_PALETTES] {
    let mut banks = [[Rgba::TRANSPARENT; 16]; NUM_PALETTES];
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
    fn apply_studio_layout(&mut self, layout: &'static StudioLayout) {
        if layout.source_project.is_some() {
            if let Some(events) = &layout.events_json { self.events_json = events; }
            return;
        }
        assert!((1..=255).contains(&layout.width) && (1..=255).contains(&layout.height));
        assert!(layout.width * layout.height <= 16384);
        assert_eq!(layout.blocks.len(), layout.width * layout.height);
        if let Some(graphics) = &layout.graphics {
            for tile in &graphics.tiles {
                assert_eq!(tile.len(),64);assert!(tile.iter().all(|v| *v < 16));
                self.tiles.push(tile.as_slice().try_into().unwrap());
            }
            assert!(self.tiles.len() <= 1024);
            for pal in &graphics.palettes {
                assert!(pal.bank < NUM_PALETTES);assert_eq!(pal.colors.len(),16);
                for (i,c) in pal.colors.iter().enumerate() { self.palettes[pal.bank][i]=Rgba::new(c[0],c[1],c[2],c[3]); }
            }
        }
        self.width = layout.width;
        self.height = layout.height;
        self.map = layout.blocks.clone();
        if let Some(fill) = layout.border_fill { self.border = vec![fill]; self.border_w = 1; self.border_h = 1; }
        for tile in &layout.metatiles {
            let a = tile.attributes;
            self.secondary_metatiles.push(Metatile {entries: tile.entries, layer: match (a >> 29) & 3 {1 => LayerType::Covered, 2 => LayerType::Split, _ => LayerType::Normal}, behavior: (a & 0x1ff) as u16, encounter: ((a >> 24) & 7) as u8});
        }
        assert!(self.secondary_metatiles.len() <= 384);
        if let Some(events) = &layout.events_json { self.events_json = events; }
    }

    /// Door ids belong to their tileset; Johto's generated ids overlap ROM ids.
    pub fn door_anim(&self, metatile_id: u16) -> Option<&'static crate::doors_gen::DoorAnim> {
        if self.secondary_tileset == "gTileset_Johto" {
            crate::johto_doors_gen::JOHTO_DOOR_ANIMS
                .iter()
                .find(|d| d.metatile_id == metatile_id)
        } else {
            door_anim(metatile_id)
        }
    }

    /// Decode one map from the embedded asset table (None if the name is unknown).
    pub fn load(name: &str) -> Option<Self> {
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

    /// The map header's `music` field (map.json): the `MUS_*` constant the
    /// overworld plays on entry (`GetCurrLocationDefaultMusic` → the header,
    /// src/overworld.c:996-1001 → `PlayNewMapMusic`).
    pub fn music(name: &str) -> &'static str {
        Self::map_header(name).2
    }

    /// (map_type, battle_scene, music, allow_running, allow_cycling) for a map,
    /// from the one parsed index.
    fn map_header(
        name: &str,
    ) -> (&'static str, &'static str, &'static str, Option<bool>, Option<bool>) {
        if let Some(template) = studio_layouts().get(name).and_then(|l| l.template_map.as_deref()) {
            return Self::map_header(template);
        }
        if let Some(f) = JOHTO_MAP_ASSETS.iter().find(|f| f.name == name) {
            return (
                if f.show_map_name && name.starts_with("Johto_Route") { "MAP_TYPE_ROUTE" }
                else if f.show_map_name { "MAP_TYPE_TOWN" } else { "MAP_TYPE_INDOOR" },
                "MAP_BATTLE_SCENE_NORMAL", "MUS_NONE", Some(f.show_map_name), Some(false),
            );
        }
        #[derive(serde::Deserialize)]
        struct IdxMap {
            name: String,
            #[serde(rename = "map_type")]
            ty: String,
            battle_scene: Option<String>,
            music: Option<String>,
            allow_running: Option<bool>,
            allow_cycling: Option<bool>,
        }
        #[derive(serde::Deserialize)]
        struct Idx {
            maps: Vec<IdxMap>,
        }
        type Row = (&'static str, &'static str, &'static str, Option<bool>, Option<bool>);
        static INDEX: std::sync::OnceLock<std::collections::HashMap<&'static str, Row>> =
            std::sync::OnceLock::new();
        let index = INDEX.get_or_init(|| {
            let idx: Idx =
                serde_json::from_str(include_str!("../../../assets/maps/index.json"))
                    .expect("maps index parses");
            idx.maps
                .into_iter()
                .map(|m| {
                    let n: &'static str = Box::leak(m.name.into_boxed_str());
                    let t: &'static str = Box::leak(m.ty.into_boxed_str());
                    let s: &'static str = Box::leak(
                        m.battle_scene
                            .unwrap_or_else(|| "MAP_BATTLE_SCENE_NORMAL".into())
                            .into_boxed_str(),
                    );
                    let mu: &'static str =
                        Box::leak(m.music.unwrap_or_else(|| "MUS_NONE".into()).into_boxed_str());
                    (n, (t, s, mu, m.allow_running, m.allow_cycling))
                })
                .collect()
        });
        index.get(name).copied().unwrap_or((
            "MAP_TYPE_NONE",
            "MAP_BATTLE_SCENE_NORMAL",
            "MUS_NONE",
            None,
            None,
        ))
    }

    /// The map name behind a `MAP_*` header id (`assets/maps/index.json`'s
    /// `map_id`) — what a script's `warp MAP_X, x, y` names (M578). The
    /// `formatwarp` macro writes the map group/number pair; the extractor
    /// keeps the id, so this resolves it back.
    pub fn name_of_map_id(map_id: &str) -> Option<&'static str> {
        static LOOKUP: std::sync::OnceLock<std::collections::HashMap<String, &'static str>> =
            std::sync::OnceLock::new();
        let lookup = LOOKUP.get_or_init(|| {
            #[derive(serde::Deserialize)]
            struct Entry {
                name: String,
                map_id: String,
            }
            #[derive(serde::Deserialize)]
            struct Index {
                maps: Vec<Entry>,
            }
            let idx: Index =
                serde_json::from_str(include_str!("../../../assets/maps/index.json"))
                    .expect("maps index parses");
            idx.maps
                .into_iter()
                .map(|e| {
                    let n: &'static str = Box::leak(e.name.into_boxed_str());
                    (e.map_id, n)
                })
                .collect()
        });
        lookup.get(map_id).copied()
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
    /// FLAG_SYS_FLASH_ACTIVE. Exactly Rock Tunnel in FRLG.
    pub fn map_requires_flash(name: &str) -> bool {
        matches!(name, "RockTunnel_1F" | "RockTunnel_B1F")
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
        let mut result = Self {
            name,
            width: f.width,
            height: f.height,
            tiles: parse_tiles(f.tiles),
            palettes: parse_palettes(f.palettes),
            primary_metatiles: parse_metatiles(f.metatiles_primary, f.attributes_primary),
            secondary_metatiles: parse_metatiles(f.metatiles_secondary, f.attributes_secondary),
            map: parse_u16_le(f.map),
            block_undo: Vec::new(),
            show_map_name: f.show_map_name,
            primary_tileset: f.primary_tileset,
            secondary_tileset: f.secondary_tileset,
            border: parse_u16_le(f.border),
            border_w: f.border_width,
            border_h: f.border_height,
            events_json: f.events,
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
        let key = |name: &str| {
            name.trim_start_matches("gTileset_")
                .to_ascii_lowercase()
        };
        (key(self.primary_tileset), key(self.secondary_tileset))
    }

    /// Replace tile `index`'s pixels (the tileset-animation writer).
    pub fn set_tile(&mut self, index: usize, pixels: &[u8; 64]) {
        if let Some(t) = self.tiles.get_mut(index) {
            *t = *pixels;
        }
    }

    pub fn tile_count(&self) -> usize {
        self.tiles.len()
    }

    pub fn name(&self) -> &'static str {
        self.name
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
    pub fn block_at(&self, x: i32, y: i32) -> u16 {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            self.map[y as usize * self.width + x as usize]
        } else {
            let bx = x.rem_euclid(self.border_w as i32) as usize;
            let by = y.rem_euclid(self.border_h as i32) as usize;
            self.border[by * self.border_w + bx]
        }
    }

    /// Overwrite the map-grid block at `(x, y)` (decomp `setmetatile`). Also
    /// records the original so the map can be reverted later; no-op outside
    /// the map grid.
    pub fn set_block(&mut self, x: i32, y: i32, block: u16) {
        if x < 0 || y < 0 || (x as usize) >= self.width || (y as usize) >= self.height {
            return;
        }
        let i = y as usize * self.width + x as usize;
        if self.map[i] == block {
            return;
        }
        if !self.block_undo.iter().any(|(ux, uy, _)| *ux == x && *uy == y) {
            self.block_undo.push((x, y, self.map[i]));
        }
        self.map[i] = block;
    }

    /// Restore every [`Self::set_block`] override to its original block.
    pub fn restore_blocks(&mut self) {
        for (x, y, old) in std::mem::take(&mut self.block_undo) {
            self.map[y as usize * self.width + x as usize] = old;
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

    /// Encounter type at `(x, y)`: 0 none, 1 land (tall grass), 2 water.
    pub fn encounter_type_at(&self, x: i32, y: i32) -> u8 {
        let id = Self::block_metatile_id(self.block_at(x, y));
        self.metatile(id).map_or(0, |m| m.encounter)
    }
}

/// Decoded overworld sprite sheet for one character (RGBA), frame-major.
pub struct SpriteSheet {
    width: usize,
    height: usize,
    frame_w: usize,
    frame_h: usize,
    pixels: Vec<Rgba>,
}

impl SpriteSheet {
    /// The bundled red-player walking sheet (`assets/sprites/player.bin`).
    pub fn player() -> Self {
        const RAW: &[u8] = include_bytes!("../../../assets/sprites/player.bin");
        Self::from_rgba(RAW, PLAYER_SHEET_W, PLAYER_SHEET_H, PLAYER_FRAME_W, PLAYER_FRAME_H)
    }

    /// A sheet that draws nothing (M821): the ROM's objects whose
    /// `graphicsId` is 0 (the Pokémon Journals, `MOVEMENT_TYPE_INVISIBLE`)
    /// still exist as object events — they can be talked to, hold a flag and
    /// stand on a tile — they simply have no picture. 16x32, one frame.
    pub fn blank() -> Self {
        const RAW: &[u8] = &[0u8; 16 * 32 * 4];
        Self::from_rgba(RAW, 16, 32, 16, 32)
    }

    /// The player's field-move poses (`assets/sprites/player_field_move.bin`,
    /// M814): five 16x32 pictures, `sAnim_FieldMove`'s 4+4+4+4+8 frames.
    pub fn player_field_move() -> Self {
        const RAW: &[u8] = include_bytes!("../../../assets/sprites/player_field_move.bin");
        Self::from_rgba(RAW, 80, PLAYER_FRAME_H, PLAYER_FRAME_W, PLAYER_FRAME_H)
    }

    /// The riding avatar's own pictures (`assets/sprites/player_surf.bin`,
    /// M849): three 16x32, red_surf_run.png's 0,1,2 — `sPicTable_RedSurf` is
    /// twelve `overworld_frame`s over exactly those three
    /// (src/data/object_events/object_event_pic_tables.h:71-84), and
    /// `sAnimTable_RedGreenSurf` reads picture 0 facing south, 1 north, 2 west
    /// (east is 2 flipped) *and* 9/10/11 for the `ANIM_GET_ON_OFF_POKEMON_*`
    /// hop, which that table maps to the same three
    /// (src/data/object_events/object_event_anims.h:1173-1198).
    pub fn player_surf() -> Self {
        const RAW: &[u8] = include_bytes!("../../../assets/sprites/player_surf.bin");
        Self::from_rgba(RAW, 3 * PLAYER_FRAME_W, PLAYER_FRAME_H, PLAYER_FRAME_W, PLAYER_FRAME_H)
    }

    /// The water blob (`assets/sprites/surf_blob.bin`, M849): `gObjectEvent
    /// Pic_SurfBlob`'s six 32x32 pictures — south 0/1, north 2/3, west 4/5
    /// (east is west flipped), 48 frames a picture
    /// (`sSurfBlobAnim_FaceSouth` …, src/data/field_effects/
    /// field_effect_objects.h:174-215).
    pub fn surf_blob() -> Self {
        const RAW: &[u8] = include_bytes!("../../../assets/sprites/surf_blob.bin");
        Self::from_rgba(RAW, 6 * 32, 32, 32, 32)
    }

    pub fn from_rgba(raw: &[u8], width: usize, height: usize, frame_w: usize, frame_h: usize) -> Self {
        debug_assert_eq!(raw.len(), width * height * 4);
        Self {
            width,
            height,
            frame_w,
            frame_h,
            pixels: raw
                .chunks_exact(4)
                .map(|c| Rgba::new(c[0], c[1], c[2], c[3]))
                .collect(),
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
        self.pixels[sy * self.width + sx]
    }

    /// Load an NPC sheet by asset name from the embedded sprite table
    /// (None when the gfx id was variable-resolved / not extracted).
    ///
    /// Sheet geometry: 16px-wide frames, laid out horizontally. Most object
    /// sprites are 16x32 (two tiles tall: body above, feet on the anchor
    /// tile); flat objects (item balls, fossils, cut trees) are 16x16 and get
    /// a 16px frame so the renderer bottom-aligns them onto their tile.
    pub fn npc(name: &str) -> Option<Self> {
        let s = crate::sprites_gen::NPC_SPRITES.iter().find(|s| s.name == name)?;
        let frame_h = if s.height >= 32 { 32 } else { 16 };
        Some(Self::from_rgba(s.pixels, s.width, s.height, 16, frame_h))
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

/// All embedded maps decoded up front — cheap (tens of KB each) and lets the
/// world switch maps without a load hitch.
pub struct MapRegistry {
    maps: Vec<GameMap>,
    by_name: HashMap<&'static str, usize>,
}

impl MapRegistry {
    pub fn load_all() -> Self {
        let maps: Vec<GameMap> = GameMap::available().into_iter().filter_map(GameMap::load).collect();
        let by_name = maps
            .iter()
            .enumerate()
            .map(|(i, m)| (m.name, i))
            .collect();
        Self { maps, by_name }
    }

    pub fn get(&self, name: &str) -> &GameMap {
        &self.maps[self.by_name[name]]
    }

    /// `find`, mutably: the tileset-animation writer needs every *visible*
    /// copy of an animated tileset (the neighbour maps drawn across a
    /// connection keep their own decoded tile data).
    pub fn find_mut(&mut self, name: &str) -> Option<&mut GameMap> {
        let i = *self.by_name.get(name)?;
        self.maps.get_mut(i)
    }

    /// `get` without panicking on unknown names.
    pub fn find(&self, name: &str) -> Option<&GameMap> {
        self.by_name.get(name).map(|&i| &self.maps[i])
    }

    pub fn names(&self) -> Vec<&'static str> {
        self.maps.iter().map(|m| m.name).collect()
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
    fn studio_layout_updates_runtime_grid_border_events_and_metatiles() {
        let mut map = super::GameMap::load("PalletTown").unwrap();
        let extra_id = 640 + map.secondary_metatiles.len();
        let entries = map.primary_metatiles[299].entries;
        let layout = Box::leak(Box::new(super::StudioLayout {
            template_map: None, source_project: None, graphics: None, width: 3, height: 2, blocks: vec![1, 1, 1, 1, 1, extra_id as u16],
            border_fill: Some(0x3001), events_json: Some("{\"objects\":[],\"warps\":[]}".into()),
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
    fn studio_custom_graphics_append_and_source_overlay_preserves_terrain() {
        let mut map = super::GameMap::load("PalletTown").unwrap();
        let old_tiles = map.tiles.len();
        let first_tile = map.tiles[0];
        let layout = Box::leak(Box::new(super::StudioLayout {
            template_map: None, source_project: None,
            graphics: Some(super::StudioGraphics {
                tiles: vec![vec![7;64]],
                palettes: vec![super::StudioPalette {bank:12,colors:vec![[80,120,160,255];16]}],
            }),
            width:1,height:1,blocks:vec![1],border_fill:None,events_json:None,metatiles:vec![],
        }));
        map.apply_studio_layout(layout);
        assert_eq!(map.tiles.len(),old_tiles+1);
        assert_eq!(map.tiles[0],first_tile);
        assert_eq!(map.tiles[old_tiles],[7;64]);
        assert_eq!(map.palettes[12][1],Rgba::new(80,120,160,255));
        let overlay = Box::leak(Box::new(super::StudioLayout {
            template_map: None, source_project:Some("slowpoke-well".into()),graphics:None,
            width:0,height:0,blocks:vec![],metatiles:vec![],border_fill:None,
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
    }
}
