//! Move-animation sprite graphics (assets/move_anim_gfx.bin +
//! assets/move_anim_sprites.json), generated from the pret/pokefirered
//! checkout by scripts/gen_move_anim_sprites.py.
//!
//! Each tag stores a linear 8x8-tile array of 4bpp pixel indices plus its
//! 16-color GBA palette (RGB888).  Templates carry their OAM size and the
//! decomp anim tables (per-variant frame lists of tileOffset/duration/
//! hFlip), so the renderer can draw real sprite frames for an AnimSprite.

use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

const GFX_BIN: &[u8] = include_bytes!("../../../assets/move_anim_gfx.bin");
const GFX_INDEX: &str = include_str!("../../../assets/move_anim_sprites.json");

#[derive(Deserialize)]
pub struct TagGfx {
    /// Byte offset of this tag's tile array in the .bin (1 byte per pixel).
    pub off: usize,
    pub tiles: usize,
    /// 16-color GBA palette, RGB888; index 0 is transparent for OBJ.
    pub pal: Vec<[u8; 3]>,
}

#[derive(Deserialize)]
pub struct AnimFrame {
    /// Linear tile offset of this frame's block within the tag sheet.
    pub off: i32,
    /// Display duration in frames.
    pub dur: i32,
    #[serde(default)]
    pub hf: bool,
    #[serde(default)]
    pub vf: bool,
}

#[derive(Deserialize)]
pub struct TemplateGfx {
    pub tag: String,
    /// OAM pixel size (8/16/32/64).
    pub w: u32,
    pub h: u32,
    /// `objMode = ST_OAM_OBJ_BLEND`: the hardware alpha-blends this sprite
    /// against what is behind it at the live BLDALPHA coefficients, while an
    /// `ST_OAM_OBJ_NORMAL` one draws opaque — `setalpha`'s own `12, 8` only
    /// sets those coefficients (Cmd_setalpha), so the OAM mode is what says
    /// who mixes with the background.
    #[serde(default)]
    pub blend: bool,
    /// Animation variants (index = StartSpriteAnim argument).
    pub variants: Vec<Vec<AnimFrame>>,
    #[serde(rename = "loop", default)]
    pub loops: bool,
}

#[derive(Deserialize)]
struct GfxIndex {
    tags: HashMap<String, TagGfx>,
    templates: HashMap<String, TemplateGfx>,
}

pub struct MoveAnimGfx {
    index: GfxIndex,
    bin: &'static [u8],
}

impl MoveAnimGfx {
    pub fn shared() -> &'static MoveAnimGfx {
        static GFX: OnceLock<MoveAnimGfx> = OnceLock::new();
        GFX.get_or_init(|| MoveAnimGfx {
            index: serde_json::from_str(GFX_INDEX).expect("parse move_anim_sprites.json"),
            bin: GFX_BIN,
        })
    }

    pub fn template(&self, name: &str) -> Option<&TemplateGfx> {
        self.index.templates.get(name)
    }

    /// One 8x8 tile's pixel indices (64 bytes) for a tag sheet.
    pub fn tile(&self, tag: &str, tile: usize) -> Option<&'static [u8]> {
        let t = self.index.tags.get(tag)?;
        if tile >= t.tiles {
            return None;
        }
        let start = t.off + tile * 64;
        self.bin.get(start..start + 64)
    }

    pub fn palette(&self, tag: &str) -> Option<&[[u8; 3]]> {
        self.index.tags.get(tag).map(|t| t.pal.as_slice())
    }
}
