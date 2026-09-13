//! Tileset animations (`src/tileset_anims.c`): on a fixed cadence a tileset's
//! dispatcher copies one frame's worth of tiles into a fixed tile range, so
//! grass flowers, water, waterfalls and the like move without redrawing the
//! map. The tileset counter resets on map load and wraps at the tileset's
//! `cycle` length; each animation fires when `counter % period == phase` and
//! takes frame `counter / period` (mod its frame count).
//!
//! Data comes from `assets/tileset_anims.json` + `.bin` (converted from
//! `data/tilesets/{primary,secondary}/<tileset>/anim/*` — 64 index bytes per
//! 8x8 tile, the same layout as a map's `tiles.bin`).

use serde::Deserialize;
use std::collections::BTreeMap;

const ANIMS_JSON: &str = include_str!("../../../assets/tileset_anims.json");
const ANIMS_BIN: &[u8] = include_bytes!("../../../assets/tileset_anims.bin");

#[derive(Deserialize, Debug, Clone)]
pub struct TilesetAnim {
    /// Decomp name (`Flower`, `Water_Current_LandWatersEdge`, ...).
    pub name: String,
    /// First tile index in the tileset the frames are written to.
    pub tile_offset: usize,
    /// How many 8x8 tiles a frame covers.
    pub tiles: usize,
    /// Fire when `counter % period == phase`.
    pub period: u16,
    pub phase: u16,
    /// Number of frames (the animation cycles through them).
    pub frames: usize,
    pub frame_bytes: usize,
    /// Byte offset of frame 0 inside the data blob.
    pub blob_offset: usize,
}

#[derive(Deserialize, Debug, Clone)]
pub struct TilesetAnims {
    /// "primary" / "secondary" (which VRAM half the tiles live in).
    pub kind: String,
    /// Counter wrap length (`sPrimaryTilesetAnimCounterMax`).
    pub cycle: u16,
    pub anims: Vec<TilesetAnim>,
}

#[derive(Deserialize)]
struct AnimsFile {
    tilesets: BTreeMap<String, TilesetAnims>,
}

pub struct Anims {
    tilesets: BTreeMap<String, TilesetAnims>,
}

impl Anims {
    pub fn load() -> Self {
        let f: AnimsFile = serde_json::from_str(ANIMS_JSON).expect("tileset_anims parse");
        Self { tilesets: f.tilesets }
    }

    pub fn get(&self, tileset: &str) -> Option<&TilesetAnims> {
        self.tilesets.get(tileset)
    }

    /// Wrapping counter length for a tileset (0 when it has no animations).
    pub fn cycle(&self, tileset: &str) -> u16 {
        self.get(tileset).map(|t| t.cycle).unwrap_or(0)
    }

    /// One animation tick: write every frame that is due at `counter` into
    /// `tiles` (palette-index pixels, 64 bytes per tile).
    pub fn apply(&self, tileset: &str, counter: u16, tiles: &mut dyn FnMut(usize, &[u8; 64])) {
        let Some(ts) = self.tilesets.get(tileset) else { return };
        for a in &ts.anims {
            if a.period == 0 || a.frames == 0 || counter % a.period != a.phase {
                continue;
            }
            let frame = (counter / a.period) as usize % a.frames;
            let start = a.blob_offset + frame * a.frame_bytes;
            let Some(bytes) = ANIMS_BIN.get(start..start + a.frame_bytes) else {
                continue;
            };
            for i in 0..a.tiles {
                let off = i * 64;
                let mut px = [0u8; 64];
                px.copy_from_slice(&bytes[off..off + 64]);
                tiles(a.tile_offset + i, &px);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn general_tileset_table_matches_decomp() {
        let a = Anims::load();
        let ts = a.get("general").expect("general tileset animations");
        assert_eq!(ts.cycle, 640, "sPrimaryTilesetAnimCounterMax");
        let flower = ts.anims.iter().find(|x| x.name == "Flower").expect("flower");
        assert_eq!((flower.tile_offset, flower.tiles), (508, 4));
        assert_eq!((flower.period, flower.phase, flower.frames), (16, 2, 5));
        let water = ts
            .anims
            .iter()
            .find(|x| x.name == "Water_Current_LandWatersEdge")
            .expect("water");
        assert_eq!((water.tile_offset, water.tiles), (416, 48));
        assert_eq!((water.period, water.phase, water.frames), (16, 1, 8));
        let sand = ts
            .anims
            .iter()
            .find(|x| x.name == "SandWatersEdge")
            .expect("sand water edge");
        assert_eq!((sand.tile_offset, sand.tiles), (464, 18));
        assert_eq!((sand.period, sand.phase, sand.frames), (8, 0, 8));
    }

    /// The dispatcher's cadence: the flower frame changes once per 16 ticks
    /// and cycles through all five frames.
    #[test]
    fn flower_cycles_every_sixteen_ticks() {
        let a = Anims::load();
        let mut seen = Vec::new();
        let mut current = vec![[0u8; 64]; 512];
        for counter in 0..=16 * 5 {
            let mut writes = Vec::new();
            a.apply("general", counter, &mut |idx, px| {
                writes.push(idx);
                current[idx] = *px;
            });
            if writes.contains(&508) {
                seen.push(current[508]);
            }
        }
        assert_eq!(seen.len(), 5, "five flower frames in one cycle");
        for i in 1..seen.len() {
            assert_ne!(seen[i], seen[i - 1], "each frame differs from the last");
        }
    }
}
