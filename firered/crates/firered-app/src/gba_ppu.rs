//! Narrow hardware PPU presentation view for `firered-gba` (Mode 0 Overworld BG/OAM).
//!
//! Keeps GBA hardware register I/O strictly inside the `firered-gba` platform shell
//! while exposing read-only Mode 0 tilemap, palette, animated-tile dirty bits, and
//! OAM sprite snapshots from `FireRedGame` with zero full-screen `FrameBuffer` allocation.

use dotzuki_engine::render::Rgba;
use firered_data::GameMap;
use std::sync::Mutex;

/// Convert 8-bit `Rgba` to 15-bit GBA `BGR555` (`0b0_bbbbb_ggggg_rrrrr`).
#[inline]
pub const fn rgba_to_bgr555(c: Rgba) -> u16 {
    ((c.r as u16) >> 3) | (((c.g as u16) >> 3) << 5) | (((c.b as u16) >> 3) << 10)
}

/// Pack one `8×8` indexed tile (`[u8; 64]`, values `0..16`) into `16` GBA 4bpp halfwords (`32` bytes).
#[inline]
pub fn pack_tile_4bpp_u16(pixels: &[u8; 64], out: &mut [u16; 16]) {
    for row in 0..8 {
        let b = row * 8;
        let w0 = u16::from(pixels[b] & 0x0F)
            | (u16::from(pixels[b + 1] & 0x0F) << 4)
            | (u16::from(pixels[b + 2] & 0x0F) << 8)
            | (u16::from(pixels[b + 3] & 0x0F) << 12);
        let w1 = u16::from(pixels[b + 4] & 0x0F)
            | (u16::from(pixels[b + 5] & 0x0F) << 4)
            | (u16::from(pixels[b + 6] & 0x0F) << 8)
            | (u16::from(pixels[b + 7] & 0x0F) << 12);
        out[row * 2] = w0;
        out[row * 2 + 1] = w1;
    }
}

/// 1,024-bit (`128`-byte) dirty bitset tracking which primary/secondary tileset
/// indices (`0..1024`) were updated by `tick_tileset_anims` since the last PPU sync.
static DIRTY_TILESET_BITS: Mutex<[u32; 32]> = Mutex::new([0; 32]);
static TILESET_ANIM_GEN: Mutex<u32> = Mutex::new(1);

pub fn mark_tileset_tile_dirty(tile_idx: usize) {
    if tile_idx < 1024 {
        if let Ok(mut bits) = DIRTY_TILESET_BITS.lock() {
            bits[tile_idx >> 5] |= 1u32 << (tile_idx & 31);
        }
        if let Ok(mut g) = TILESET_ANIM_GEN.lock() {
            *g = g.wrapping_add(1);
        }
    }
}

pub fn tileset_anim_generation() -> u32 {
    TILESET_ANIM_GEN.lock().map(|g| *g).unwrap_or(0)
}

pub fn take_dirty_tileset_bits() -> [u32; 32] {
    if let Ok(mut bits) = DIRTY_TILESET_BITS.lock() {
        let out = *bits;
        *bits = [0; 32];
        out
    } else {
        [0; 32]
    }
}

/// Supported GBA OAM sprite dimensions `(shape, size, width_px, height_px)`:
/// - `(0, 0)`: `8×8`
/// - `(0, 1)`: `16×16`
/// - `(1, 1)`: `32×16`
/// - `(2, 2)`: `16×32`
/// - `(0, 2)`: `32×32`
/// - `(0, 3)`: `64×64`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GbaSpriteDim {
    S8x8,
    S16x16,
    S32x16,
    S16x32,
    S32x32,
    S64x64,
}

impl GbaSpriteDim {
    pub fn pick(w: u32, h: u32) -> Self {
        if w <= 8 && h <= 8 {
            Self::S8x8
        } else if w <= 16 && h <= 16 {
            Self::S16x16
        } else if w <= 32 && h <= 16 {
            Self::S32x16
        } else if w <= 16 && h <= 32 {
            Self::S16x32
        } else if w <= 32 && h <= 32 {
            Self::S32x32
        } else {
            Self::S64x64
        }
    }

    #[inline]
    pub const fn size_px(self) -> (usize, usize) {
        match self {
            Self::S8x8 => (8, 8),
            Self::S16x16 => (16, 16),
            Self::S32x16 => (32, 16),
            Self::S16x32 => (16, 32),
            Self::S32x32 => (32, 32),
            Self::S64x64 => (64, 64),
        }
    }

    /// `(attr0_shape_bits_14_15, attr1_size_bits_14_15)`
    #[inline]
    pub const fn oam_shape_size_bits(self) -> (u16, u16) {
        match self {
            Self::S8x8 => (0 << 14, 0 << 14),
            Self::S16x16 => (0 << 14, 1 << 14),
            Self::S32x16 => (1 << 14, 1 << 14),
            Self::S16x32 => (2 << 14, 2 << 14),
            Self::S32x32 => (0 << 14, 2 << 14),
            Self::S64x64 => (0 << 14, 3 << 14),
        }
    }

    #[inline]
    pub const fn tile_count_4bpp(self) -> usize {
        let (w, h) = self.size_px();
        (w / 8) * (h / 8)
    }
}

/// One hardware OAM sprite prepared in front-to-back OAM slot order.
#[derive(Clone, Debug)]
pub struct GbaHwSprite {
    pub x: i16,
    pub y: i16,
    pub priority: u8,
    pub dim: GbaSpriteDim,
    pub cache_key: u64,
    pub palette: [u16; 16],
    /// 1D-mapped 4bpp tiles (`tile_count_4bpp * 16` `u16` halfwords), populated
    /// on pose/palette change (`tiles_4bpp.is_empty()` not used; always exact length).
    pub tiles_4bpp: Vec<u16>,
}

/// Zero-copy Overworld Mode 0 snapshot for the current frame.
pub struct GbaFieldView<'a> {
    pub map: &'a GameMap,
    pub map_identity: usize,
    pub cam_x: i32,
    pub cam_y: i32,
    pub pal_cache_key: u64,
    pub(crate) game: &'a crate::game::FireRedGame,
}

impl<'a> GbaFieldView<'a> {
    /// Compute the 16 `BGR555` BG palettes with live weather + warp/palette fade applied.
    pub fn fill_bg_palettes(&self, out: &mut [[u16; 16]; 16]) {
        self.game.fill_gba_mode0_bg_palettes(out);
    }

    /// Stream the visible `17×12` metatile viewport (`34×24` 8×8 tiles) into the
    /// three `32×32` hardware screenblocks (`BG1` top/prio 1, `BG2` mid/prio 2, `BG3` bot/prio 3).
    pub fn fill_screenblocks(
        &self,
        bg1_sb: &mut [u16; 1024],
        bg2_sb: &mut [u16; 1024],
        bg3_sb: &mut [u16; 1024],
    ) {
        self.game
            .fill_gba_mode0_screenblocks(self.cam_x, self.cam_y, bg1_sb, bg2_sb, bg3_sb);
    }

    /// Returns `0` when no Mode 0 `BG0` overlay is visible, or a non-zero generation counter
    /// whenever the Quest Log playback header/description `BG0` overlay is active.
    pub fn bg0_overlay_generation(&self) -> u64 {
        self.game.gba_mode0_bg0_generation()
    }

    /// Populate Mode 0 `BG0` Screenblock 31 + Charblock 2 (`0..241` 4bpp tiles, palette bank 15),
    /// returning the number of 4bpp tiles written (`0` if `BG0` should stay disabled).
    pub fn fill_bg0_overlay(
        &self,
        bg0_sb: &mut [u16; 1024],
        bg0_tiles_cb2: &mut [u16; 241 * 16],
    ) -> usize {
        self.game.fill_gba_mode0_bg0_overlay(bg0_sb, bg0_tiles_cb2)
    }

    /// Collect visible field sprites in front-to-back hardware OAM order, reusing `scratch_canvas` (`>= 64×64`)
    /// and skipping RLE decode + 4bpp quantization whenever `(slot_idx, base_tile, tile_count, key)` hits VRAM cache.
    pub fn collect_sprites(
        &self,
        out: &mut Vec<GbaHwSprite>,
        scratch_canvas: &mut dotzuki_engine::render::FrameBuffer,
        lookup_cached: impl FnMut(usize, u16, u16, u64) -> Option<[u16; 16]>,
    ) {
        self.game.collect_gba_mode0_sprites(
            self.cam_x,
            self.cam_y,
            out,
            scratch_canvas,
            lookup_cached,
        );
    }
}

/// Lightweight status tuple `(phase, map_name, x, y, party_len, trainer_id)` for bare-metal telemetry.
#[derive(Clone, Copy, Debug)]
pub struct GbaRuntimeStatus<'a> {
    pub phase: &'static str,
    pub map_name: &'a str,
    pub player_x: i32,
    pub player_y: i32,
    pub party_len: usize,
    pub trainer_id: u32,
    pub in_battle: bool,
    pub menu_open: bool,
    pub dialogue_open: bool,
}
