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

#[derive(Clone)]
pub struct Anims {
    tilesets: std::sync::Arc<BTreeMap<String, TilesetAnims>>,
    authored: std::sync::Arc<BTreeMap<String, Vec<u8>>>,
}

fn authored_frames(doc: &serde_json::Value, native: &BTreeMap<String, TilesetAnims>) -> BTreeMap<String, Vec<u8>> {
    let mut result=BTreeMap::new();
    for bundle in doc["tilesets"].as_array().into_iter().flatten() {
        for (slot,key) in bundle["tileset_animations"].as_object().into_iter().flatten() {
            let decode=|| -> Option<Vec<u8>> {
                let (tileset,name)=slot.split_once('/')?;
                let spec=native.get(tileset)?.anims.iter().find(|a|a.name==name)?;
                let sprite=bundle["sprites"].as_array()?.iter().find(|s|s["id"].as_str()==key.as_str())?;
                let w=usize::try_from(sprite["width"].as_u64()?).ok()?;let h=usize::try_from(sprite["height"].as_u64()?).ok()?;
                if w==0 || h==0 || w>128 || h>128 || w%8!=0 || h%8!=0 || w*h!=spec.tiles*64 {return None}
                let frames=sprite["frames"].as_array()?;if frames.len()!=spec.frames{return None}
                let mut raw=Vec::with_capacity(spec.frames*spec.tiles*64);
                for frame in frames {let pixels=frame.as_array()?;if pixels.len()!=w*h{return None}
                    for tile in 0..spec.tiles {for y in 0..8 {for x in 0..8 {
                        let index=(tile/(w/8)*8+y)*w+tile%(w/8)*8+x;let ink=pixels[index].as_u64()?;if ink>15{return None}raw.push(ink as u8);
                    }}}
                }Some(raw)
            };
            if let Some(raw)=decode(){result.insert(slot.clone(),raw);}
        }
    }result
}

impl Anims {
    pub fn shared() -> &'static Self {
        static SHARED: std::sync::OnceLock<Anims> = std::sync::OnceLock::new();
        SHARED.get_or_init(Self::load_fresh)
    }

    fn load_fresh() -> Self {
        let f: AnimsFile = serde_json::from_str(ANIMS_JSON).expect("tileset_anims parse");
        let doc = serde_json::from_str(crate::studio_preview_resources::pixel_library())
            .expect("Studio pixel library");
        let authored = authored_frames(&doc, &f.tilesets);
        Self {
            tilesets: std::sync::Arc::new(f.tilesets),
            authored: std::sync::Arc::new(authored),
        }
    }

    pub fn load() -> Self {
        #[cfg(feature = "studio-preview")]
        {
            return Self::load_fresh();
        }
        #[cfg(not(feature = "studio-preview"))]
        {
            Self::shared().clone()
        }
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
            let (source, base) = if self.authored.is_empty() {
                (ANIMS_BIN, a.blob_offset)
            } else {
                let slot = format!("{tileset}/{}", a.name);
                self.authored
                    .get(&slot)
                    .map(|raw| (raw.as_slice(), 0))
                    .unwrap_or((ANIMS_BIN, a.blob_offset))
            };
            let start = base + frame * a.frame_bytes;
            let Some(bytes) = source.get(start..start + a.frame_bytes) else {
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
    fn authored_index_frames_preserve_tile_order_phase_and_native_unbound_slots() {
        let f:AnimsFile=serde_json::from_str(ANIMS_JSON).unwrap();let mut bundles=Vec::new();
        for (ts,spec) in &f.tilesets {for a in &spec.anims {
            let cols=(1..=a.tiles.min(8)).filter(|c|a.tiles%c==0).min_by_key(|c|(((*c as isize)-(a.tiles/c)as isize).abs(),std::cmp::Reverse(*c))).unwrap();
            let w=cols*8;let h=a.tiles/cols*8;
            let frames=(0..a.frames).map(|frame|(0..w*h).map(|p|{let x=p%w;let y=p/w;let tile=(y/8)*cols+x/8;(frame+tile+x%8+y%8)%16}).collect::<Vec<_>>()).collect::<Vec<_>>();
            bundles.push(serde_json::json!({"tileset_animations":{format!("{ts}/{}",a.name):"art"},"sprites":[{"id":"art","width":w,"height":h,"frames":frames}]}));
        }}
        let doc=serde_json::json!({"tilesets":bundles});let authored=authored_frames(&doc,&f.tilesets);assert_eq!(authored.len(),8);
        let engine=Anims{tilesets:std::sync::Arc::new(f.tilesets),authored:std::sync::Arc::new(authored)};
        for (ts,spec) in engine.tilesets.iter() {for counter in 0..spec.cycle {
            let mut actual=BTreeMap::new();engine.apply(ts,counter,&mut |tile,pixels|{actual.insert(tile,*pixels);});let mut expected=BTreeMap::new();
            for a in &spec.anims {if counter%a.period!=a.phase{continue}let frame=(counter/a.period)as usize%a.frames;
                for tile in 0..a.tiles {let pixels=std::array::from_fn(|p|((frame+tile+p%8+p/8)%16)as u8);expected.insert(a.tile_offset+tile,pixels);}
            }assert_eq!(actual,expected,"{ts} counter{counter}");
        }}
        // A bad binding falls back instead of panicking or corrupting native data.
        let bad=serde_json::json!({"tilesets":[{"tileset_animations":{"general/Flower":"art"},"sprites":[{"id":"art","width":16,"height":16,"frames":[[16]]}]}]});assert!(authored_frames(&bad,&engine.tilesets).is_empty());
        let f:AnimsFile=serde_json::from_str(ANIMS_JSON).unwrap();let plain=Anims{tilesets:std::sync::Arc::new(f.tilesets),authored:std::sync::Arc::new(BTreeMap::new())};let mut actual=Vec::new();plain.apply("general",2,&mut|tile,px|actual.push((tile,*px)));let flower=plain.get("general").unwrap().anims.iter().find(|a|a.name=="Flower").unwrap();assert_eq!(&actual[0].1[..],&ANIMS_BIN[flower.blob_offset..flower.blob_offset+64]);
    }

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
