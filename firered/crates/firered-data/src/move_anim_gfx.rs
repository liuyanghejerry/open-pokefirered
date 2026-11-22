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

/// One command of an `union AffineAnimCmd` table (include/sprite.h:117-124).
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum AffineOp {
    /// `AFFINEANIMCMD_FRAME(x, y, rot, dur)`: `dur != 0` adds the scales and
    /// the rotation to the running state, `dur == 0` *sets* them
    /// (`ApplyAffineAnimFrame`, src/sprite.c:1327-1340).
    Frame { x: i32, y: i32, rot: i32, dur: i32 },
    /// `AFFINEANIMCMD_JUMP(target)`: move the cursor, then apply the frame it
    /// lands on (`AffineAnimCmd_jump`, :1159-1168).
    Jump { target: i32 },
    /// `AFFINEANIMCMD_LOOP(count)`: jump back to this command `count` times
    /// (`AffineAnimCmd_loop`, :1113-1157).
    Loop { count: i32 },
    /// `AFFINEANIMCMD_END`: the table stops (its own `sprite->affineAnimEnded`).
    End,
}

/// A template's `.affineAnims`: the decomp table's symbol plus its variants
/// (one command list each).
#[derive(Deserialize)]
pub struct AffineGfx {
    /// The ROM's table symbol (`gAffineAnims_Droplet`), for the notes and for
    /// spotting templates that share one.
    pub table: String,
    pub variants: Vec<Vec<AffineOp>>,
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
    /// The affine OBJ can draw outside its source tile rectangle.
    #[serde(default)]
    pub double_size: bool,
    /// Animation variants (index = StartSpriteAnim argument).
    pub variants: Vec<Vec<AnimFrame>>,
    #[serde(rename = "loop", default)]
    pub loops: bool,
    /// `affineAnims`: `None` for `gDummySpriteAffineAnimTable` (a one-command
    /// table whose only command is END — `BeginAffineAnim` refuses those,
    /// src/sprite.c:1053-1058). Present for the 115 emitted templates whose
    /// sprites really scale/rotate.
    #[serde(default)]
    pub affine: Option<AffineGfx>,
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
