//! Narrow hardware PPU presentation view for `firered-gba` (Mode 0 Overworld BG/OAM).
//!
//! Keeps GBA hardware register I/O strictly inside the `firered-gba` platform shell
//! while exposing read-only Mode 0 tilemap, palette, animated-tile dirty bits, and
//! OAM sprite snapshots from `FireRedGame` with zero full-screen `FrameBuffer` allocation.

use core::cell::Cell;
use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::GameMap;

/// Convert 8-bit `Rgba` to 15-bit GBA `BGR555` (`0b0_bbbbb_ggggg_rrrrr`).
#[inline]
pub const fn rgba_to_bgr555(c: Rgba) -> u16 {
    ((c.r as u16) >> 3) | (((c.g as u16) >> 3) << 5) | (((c.b as u16) >> 3) << 10)
}

/// Expand 15-bit GBA `BGR555` back to 8-bit `Rgba`.
#[inline]
pub const fn bgr555_to_rgba(bgr: u16) -> Rgba {
    let r5 = (bgr & 31) as u8;
    let g5 = ((bgr >> 5) & 31) as u8;
    let b5 = ((bgr >> 10) & 31) as u8;
    Rgba::new(
        (r5 << 3) | (r5 >> 2),
        (g5 << 3) | (g5 >> 2),
        (b5 << 3) | (b5 >> 2),
        255,
    )
}

/// Pack one `8×8` indexed tile (`[u8; 64]`, values `0..16`) into `16` GBA 4bpp halfwords (`32` bytes).
#[cfg_attr(
    all(target_os = "none", target_arch = "arm"),
    instruction_set(arm::a32)
)]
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

/// Instance-owned 1,024-bit (`128`-byte) dirty bitset tracking which primary/secondary
/// tileset indices (`0..1024`) were updated by `tick_tileset_anims` since the last PPU sync.
///
/// Owned per [`crate::game::FireRedGame`] instance (replacing the old process-global `Mutex`)
/// so concurrent tests and multi-instance Studio scene previews never steal or clobber
/// each other's animated-tile dirty bits.
#[derive(Clone, Debug)]
pub struct TilesetDirtyTracker {
    bits: Cell<[u32; 32]>,
    generation: Cell<u32>,
}

impl Default for TilesetDirtyTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl TilesetDirtyTracker {
    #[inline]
    pub const fn new() -> Self {
        Self {
            bits: Cell::new([0; 32]),
            generation: Cell::new(1),
        }
    }

    #[inline]
    pub fn mark_dirty(&self, tile_idx: usize) {
        if tile_idx < 1024 {
            let mut cur = self.bits.get();
            cur[tile_idx >> 5] |= 1u32 << (tile_idx & 31);
            self.bits.set(cur);
            self.generation.set(self.generation.get().wrapping_add(1));
        }
    }

    #[inline]
    pub fn generation(&self) -> u32 {
        self.generation.get()
    }

    #[inline]
    pub fn take_dirty_bits(&self) -> [u32; 32] {
        self.bits.replace([0; 32])
    }

    #[inline]
    pub fn clear(&self) {
        self.bits.set([0; 32]);
    }
}

/// FNV-1a 64-bit offset basis for deterministic hardware PPU cache keys.
pub const FNV1A_64_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;

/// Mix one `u64` word into an FNV-1a 64-bit digest.
#[inline]
pub const fn fnv1a_mix64(mut h: u64, v: u64) -> u64 {
    h ^= v;
    h.wrapping_mul(0x1000_0000_01b3)
}

/// Mix a byte slice (plus a trailing `0xFF` delimiter) into an FNV-1a 64-bit digest.
#[inline]
pub fn fnv1a_mix_bytes(mut h: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        h = (h ^ u64::from(b)).wrapping_mul(0x1000_0000_01b3);
    }
    (h ^ 0xFF).wrapping_mul(0x1000_0000_01b3)
}

/// Exact BPRE `BlendColor` (`src/palette.c`) 5-bit arithmetic-shift (`>> 4`) blend of one
/// `BGR555` entry toward `blend_bgr555` by `coeff` (`0..=16`).
#[inline]
pub const fn blend_bgr555_asr4(original: u16, blend_bgr555: u16, coeff: u8) -> u16 {
    if coeff == 0 {
        return original;
    }
    let y = coeff as i32;
    let r0 = (original & 31) as i32;
    let g0 = ((original >> 5) & 31) as i32;
    let b0 = ((original >> 10) & 31) as i32;
    let rd = (blend_bgr555 & 31) as i32;
    let gd = ((blend_bgr555 >> 5) & 31) as i32;
    let bd = ((blend_bgr555 >> 10) & 31) as i32;
    let r = (r0 + (((rd - r0) * y) >> 4)) as u16 & 31;
    let g = (g0 + (((gd - g0) * y) >> 4)) as u16 & 31;
    let b = (b0 + (((bd - b0) * y) >> 4)) as u16 & 31;
    r | (g << 5) | (b << 10)
}

/// Two-stage 5-bit `BGR555` fade blend matching `FireRedGame`'s Mode 0 field/global fade pipeline.
#[inline]
pub const fn blend_bgr555_dual(
    bgr: u16,
    target1_5: [i32; 3],
    coeff1: u8,
    target2_5: [u8; 3],
    coeff2: u8,
) -> u16 {
    if coeff1 == 0 && coeff2 == 0 {
        return bgr;
    }
    let mut r5 = (bgr & 31) as u32;
    let mut g5 = ((bgr >> 5) & 31) as u32;
    let mut b5 = ((bgr >> 10) & 31) as u32;
    if coeff1 != 0 {
        let c = if coeff1 > 16 { 16 } else { coeff1 as i32 };
        r5 = r5.wrapping_add(((target1_5[0] - r5 as i32) * c / 16) as u32) & 31;
        g5 = g5.wrapping_add(((target1_5[1] - g5 as i32) * c / 16) as u32) & 31;
        b5 = b5.wrapping_add(((target1_5[2] - b5 as i32) * c / 16) as u32) & 31;
    }
    if coeff2 != 0 {
        let gc = if coeff2 > 16 { 16 } else { coeff2 as i32 };
        r5 = r5.wrapping_add(((target2_5[0] as i32 - r5 as i32) * gc / 16) as u32) & 31;
        g5 = g5.wrapping_add(((target2_5[1] as i32 - g5 as i32) * gc / 16) as u32) & 31;
        b5 = b5.wrapping_add(((target2_5[2] as i32 - b5 as i32) * gc / 16) as u32) & 31;
    }
    (r5 as u16) | ((g5 as u16) << 5) | ((b5 as u16) << 10)
}

/// Unpack little-endian raw 4bpp VRAM bytes (`2` pixels per byte) into `u16` halfwords.
#[inline]
pub fn pack_raw_4bpp_le_to_u16(src_bytes: &[u8], dst_words: &mut [u16]) {
    let n = (src_bytes.len() / 2).min(dst_words.len());
    for i in 0..n {
        dst_words[i] = u16::from_le_bytes([src_bytes[i * 2], src_bytes[i * 2 + 1]]);
    }
}

/// Single-source-of-truth software rasterizer for a GBA Mode 0 4bpp `32×32` text background
/// (`BG0` Screenblock + Charblock `u16` words + `16×16` `BGR555` palettes).
///
/// Enables native 4bpp windows and menus to maintain ONE hardware VRAM/PLTT representation
/// that both DMAs directly on `firered-gba` and composites onto `FrameBuffer` on Desktop/Web/Mobile.
pub fn rasterize_mode0_bg0_to_fb(
    fb: &mut FrameBuffer,
    bg0_sb: &[u16; 1024],
    bg0_tiles_cb2: &[u16],
    bg_palettes: &[[u16; 16]; 16],
    bg0_hofs: u16,
    bg0_vofs: u16,
) {
    let w = (fb.width() as usize).min(240);
    let h = (fb.height() as usize).min(160);
    let max_tiles = bg0_tiles_cb2.len() / 16;
    let hofs = usize::from(bg0_hofs) & 0xFF;
    let vofs = usize::from(bg0_vofs) & 0xFF;

    for sy in 0..h {
        let wy = (sy + vofs) & 0xFF;
        let sb_row = (wy >> 3) * 32;
        let ty = wy & 7;
        for sx in 0..w {
            let wx = (sx + hofs) & 0xFF;
            let entry = bg0_sb[sb_row + (wx >> 3)];
            let tile_id = usize::from(entry & 0x03FF);
            if tile_id == 0 || tile_id >= max_tiles {
                continue;
            }
            let h_flip = (entry & 0x0400) != 0;
            let v_flip = (entry & 0x0800) != 0;
            let pal_bank = usize::from((entry >> 12) & 0x0F);
            let py = if v_flip { 7 - ty } else { ty };
            let px = if h_flip { 7 - (wx & 7) } else { wx & 7 };
            let word = bg0_tiles_cb2[tile_id * 16 + py * 2 + (px >> 2)];
            let color_idx = usize::from((word >> ((px & 3) * 4)) & 0x0F);
            if color_idx != 0 {
                let rgba = bgr555_to_rgba(bg_palettes[pal_bank][color_idx]);
                fb.set_pixel(sx as u32, sy as u32, rgba);
            }
        }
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
    /// `u16::MAX` = Player, `0..0xFFFE` = `Npc(i)`, `0xFFFE` = non-walker (door/emote/picture/etc.).
    pub owner_id: u16,
    pub palette: [u16; 16],
    pub unfaded_palette: [u16; 16],
    /// 1D-mapped 4bpp tiles (`tile_count_4bpp * 16` `u16` halfwords), populated
    /// on pose change (`tiles_4bpp.is_empty()` when hitting content-addressed OBJ cache).
    pub tiles_4bpp: Vec<u16>,
    /// Optional 8.8 fixed-point OAM affine matrix `[pa, pb, pc, pd]` (uses double-size OAM box).
    pub affine: Option<[i16; 4]>,
}

/// Compact metadata for an active hardware OAM slot (`0..64`) allowing zero-alloc
/// `(x, y)` OAM coordinate patching on walking frames when sprite graphics haven't changed.
#[derive(Clone, Copy, Default)]
pub struct GbaOamSlotMeta {
    pub owner_id: u16,
    pub priority: u8,
    pub dim: Option<GbaSpriteDim>,
}

/// Per-scanline HBlank DMA tables (`160` visible scanlines + `1` trailing dummy slot for line 159's HBlank).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GbaMode0ScanlineFx {
    /// `DMA0` -> `REG_WIN0H` (`(left << 8) | right`) or `REG_BLDY` (`0..=16`).
    /// `dma0_mode`: `0` = off, `1` = `WIN0H` (`WININ=0x3F, WINOUT=0`), `2` = `WIN0H` inverted (`WININ=0, WINOUT=0x3F`), `3` = `BLDY`.
    pub dma0_mode: u8,
    /// `DMA3` mode: `0` = off, `1` = `BG1HOFS..BG3VOFS` (`6 × u16`), `2` = `BG0HOFS` (`1 × u16` in `bg0_hofs[y]`).
    pub dma3_mode: u8,
    pub dma0_table: [u16; 161],
    pub bg0_hofs: [u16; 161],
    pub bg_ofs: [[u16; 6]; 161],
}

impl Default for GbaMode0ScanlineFx {
    fn default() -> Self {
        Self {
            dma0_mode: 0,
            dma3_mode: 0,
            dma0_table: [0; 161],
            bg0_hofs: [0; 161],
            bg_ofs: [[0; 6]; 161],
        }
    }
}

/// Maximum 4bpp tiles staged into Mode 0 `BG0` (`Charblock 2` holds up to 512 tiles).
pub const MODE0_BG0_MAX_TILES: usize = 320;

/// Zero-copy Overworld Mode 0 snapshot for the current frame.
pub struct GbaFieldView<'a> {
    pub map: &'a GameMap,
    pub map_identity: usize,
    pub block_epoch: u32,
    pub cam_x: i32,
    pub cam_y: i32,
    pub bg0_vofs: u16,
    pub mosaic: u8,
    /// Optional `(bldcnt, bldalpha, bldy)` hardware color-special-effects registers.
    pub bld: Option<(u16, u16, u16)>,
    pub has_scanline_fx: bool,
    pub unfaded_pal_cache_key: u64,
    pub pal_cache_key: u64,
    pub ql_salt: u64,
    pub door_salt: u32,
    pub sprites_geom_key: u64,
    pub sprites_cache_key: u64,
    /// Optional hardware `REG_WIN0H` `(left, right)` range (`Task_BarnDoorWipe` on door exit).
    pub win0_x: Option<(u8, u8)>,
    pub(crate) game: &'a crate::game::FireRedGame,
}

impl<'a> GbaFieldView<'a> {
    /// Consume and reset the per-instance 1,024-bit animated-tileset dirty mask on `self.game`.
    #[inline]
    pub fn take_dirty_tileset_bits(&self) -> [u32; 32] {
        self.game.tileset_dirty.take_dirty_bits()
    }

    /// Lazily compute the pure-walker sprite graphics digest ONLY when `sprites_geom_key`
    /// actually changed (`0` ticks spent on stationary frames in multi-NPC rooms!).
    pub fn compute_sprites_gfx_key(&self) -> u64 {
        self.game.compute_gba_mode0_sprites_gfx_key(
            self.cam_x,
            self.cam_y,
            self.ql_salt,
            self.door_salt,
        )
    }
    /// Populate per-scanline HBlank DMA tables when `self.has_scanline_fx` is `true`.
    pub fn fill_scanline_fx(&self, fx: &mut GbaMode0ScanlineFx) {
        self.game
            .fill_gba_mode0_scanline_fx(self.cam_x, self.cam_y, fx);
    }
    /// Compute the 16 unfaded `BGR555` BG palettes (with live weather/gamma/Quest Log applied)
    /// and apply the current frame's fade into `out`.
    pub fn fill_bg_palettes_with_unfaded(
        &self,
        unfaded_out: &mut [[u16; 16]; 16],
        out: &mut [[u16; 16]; 16],
    ) {
        self.game
            .fill_gba_mode0_bg_palettes_with_unfaded(unfaded_out, out);
    }
    /// Fast 5-bit integer re-blend of cached unfaded BG palettes (preserves bank 12/13 overlay slots).
    pub fn reblend_bg_palettes(
        &self,
        unfaded: &[[u16; 16]; 16],
        out: &mut [[u16; 16]; 16],
    ) {
        self.game.reblend_gba_mode0_bg_palettes(unfaded, out);
    }
    /// Fast 5-bit integer re-blend of active OBJ palette banks when only fade coefficients changed.
    pub fn reblend_obj_palettes(
        &self,
        unfaded: &[[u16; 16]],
        out: &mut [[u16; 16]],
    ) {
        self.game.reblend_gba_mode0_obj_palettes(unfaded, out);
    }
    /// Compute the 16 `BGR555` BG palettes with live weather + warp/palette fade applied.
    pub fn fill_bg_palettes(&self, out: &mut [[u16; 16]; 16]) {
        self.game.fill_gba_mode0_bg_palettes(out);
    }

    /// Non-zero key whenever an active door open/close animation blanks door metatiles in BG1..BG3.
    pub fn door_anim_key(&self) -> u32 {
        self.game.gba_mode0_door_anim_key()
    }

    /// Stream the visible `16×12` metatile viewport (`32×24` 8×8 tiles) into the
    /// three `32×32` hardware screenblocks (`BG1` top/prio 1, `BG2` mid/prio 2, `BG3` bot/prio 3).
    pub fn fill_screenblocks(
        &self,
        bg1_sb: &mut [u16; 1024],
        bg2_sb: &mut [u16; 1024],
        bg3_sb: &mut [u16; 1024],
    ) {
        let mx0 = self.cam_x.div_euclid(16);
        let my0 = (self.cam_y - 8).div_euclid(16);
        self.fill_screenblocks_rect(mx0, mx0 + 15, my0, my0 + 11, bg1_sb, bg2_sb, bg3_sb);
    }

    /// Stream an inclusive metatile sub-rectangle `mx0..=mx1, my0..=my1` into the toroidal `32×32` screenblocks.
    pub fn fill_screenblocks_rect(
        &self,
        mx0: i32,
        mx1: i32,
        my0: i32,
        my1: i32,
        bg1_sb: &mut [u16; 1024],
        bg2_sb: &mut [u16; 1024],
        bg3_sb: &mut [u16; 1024],
    ) {
        self.game
            .fill_gba_mode0_screenblocks_rect(mx0, mx1, my0, my1, bg1_sb, bg2_sb, bg3_sb);
    }

    /// Returns `0` when no Mode 0 `BG0` overlay is visible, or a non-zero generation counter
    /// whenever a Mode 0 `BG0` overlay (Quest Log, field dialogue/signpost/Yes-No, or map banner) is active.
    pub fn bg0_overlay_generation(&self) -> u64 {
        self.game.gba_mode0_bg0_generation(self.pal_cache_key)
    }

    /// Populate Mode 0 `BG0` Screenblock 31 + Charblock 2 (`0..MODE0_BG0_MAX_TILES` 4bpp tiles,
    /// using BG palette banks 13..=15), returning `(num_tiles_written, updated_bg_palettes)`.
    pub fn fill_bg0_overlay(
        &self,
        bg0_sb: &mut [u16; 1024],
        bg0_tiles_cb2: &mut [u16; MODE0_BG0_MAX_TILES * 16],
        scratch_fb: &mut dotzuki_engine::render::FrameBuffer,
        bg_palettes: &mut [[u16; 16]; 16],
    ) -> (usize, bool) {
        let mut dummy = GbaSaveStatsBg0Cache::default();
        self.fill_bg0_overlay_cached(bg0_sb, bg0_tiles_cb2, scratch_fb, bg_palettes, &mut dummy)
    }

    /// Like [`Self::fill_bg0_overlay`], reusing `save_cache` across frames while `bg0_tiles_cb2`
    /// remains resident in `SHARED_MODE3_FB`.
    pub fn fill_bg0_overlay_cached(
        &self,
        bg0_sb: &mut [u16; 1024],
        bg0_tiles_cb2: &mut [u16; MODE0_BG0_MAX_TILES * 16],
        scratch_fb: &mut dotzuki_engine::render::FrameBuffer,
        bg_palettes: &mut [[u16; 16]; 16],
        save_cache: &mut GbaSaveStatsBg0Cache,
    ) -> (usize, bool) {
        self.game.fill_gba_mode0_bg0_overlay_cached(
            bg0_sb,
            bg0_tiles_cb2,
            scratch_fb,
            bg_palettes,
            self.pal_cache_key,
            save_cache,
        )
    }

    /// Collect visible field sprites in front-to-back hardware OAM order, reusing `scratch_canvas` (`>= 64×64`)
    /// and skipping RLE decode + 4bpp quantization whenever `(tile_count, key)` hits the content-addressed OBJ cache.
    pub fn collect_sprites(
        &self,
        out: &mut Vec<GbaHwSprite>,
        scratch_canvas: &mut dotzuki_engine::render::FrameBuffer,
        lookup_cached: impl FnMut(u16, u64) -> Option<[u16; 16]>,
    ) {
        self.game.collect_gba_mode0_sprites(
            self.cam_x,
            self.cam_y,
            out,
            scratch_canvas,
            lookup_cached,
        );
    }

    /// Zero-alloc OAM `(x, y)` coordinate fast-path for walking frames where `sprites_gfx_key`
    /// is unchanged: updates `staged_oam[0..slots.len()*4]` in place (and reports any Y-rank
    /// slot permutation via `perm_out` so the caller can permute `vram_slots` without rebuilding).
    pub fn try_update_oam_positions(
        &self,
        slots: &mut [GbaOamSlotMeta],
        staged_oam: &mut [u16; 512],
        perm_out: &mut Option<[u8; 64]>,
    ) -> bool {
        self.game.try_update_gba_mode0_oam_positions(
            self.cam_x,
            self.cam_y,
            slots,
            staged_oam,
            perm_out,
        )
    }
}

/// Sentinel `loaded_map_identity` reserved for Hardware `Mode 0` `TitleScreen`.
pub const TITLE_MODE0_IDENTITY: usize = usize::MAX - 1;

/// Sentinel `loaded_map_identity` reserved for Hardware `Mode 0` `Battle`.
pub const BATTLE_MODE0_IDENTITY: usize = usize::MAX - 2;

/// Sentinel `loaded_map_identity` values reserved for Hardware `Mode 0` `BootScreens` `Scene2` & `Scene3`.
pub const INTRO_S2_MODE0_IDENTITY: usize = usize::MAX - 3;
pub const INTRO_S3_MODE0_IDENTITY: usize = usize::MAX - 4;

/// Persistent per-battle caching & staged palette/register state for Hardware `Mode 0` `Battle`.
/// Compact (`~2.4 KiB`), allocated ONLY while `Mode0Battle` is active and dropped on exit.
pub struct GbaBattleMode0State {
    pub last_terrain_key: u64,
    pub last_bg3_pal_key: u64,
    pub last_bg0_content_key: u64,
    pub last_bg0_base_key: u64,
    pub last_bg0_revealed: u16,
    pub last_bg0_arrow: u8,
    pub bg0_ewram_valid: bool,
    pub last_bg0_pal_key: u64,
    pub last_enemy_pic_key: u64,
    pub last_enemy_pal_key: u64,
    pub last_player_pic_key: u64,
    pub last_player_pal_key: u64,
    pub last_enemy_hb_key: u64,
    pub last_enemy_hb_pal_key: u64,
    pub last_player_hb_key: u64,
    pub last_player_hb_pal_key: u64,
    pub last_vfx_key: u64,
    pub last_vfx_pal_key: u64,
    pub last_oam_key: u64,

    pub unfaded_bg3_pal: [Rgba; 32],
    pub bg3_pal_len: u8,
    pub unfaded_bg0_pal: [Rgba; 224],
    pub bg0_pal_len: u8,
    pub unfaded_enemy_pic_pal: [Rgba; 47],
    pub enemy_pic_pal_len: u8,
    pub unfaded_player_pic_pal: [Rgba; 48],
    pub player_pic_pal_len: u8,
    pub unfaded_enemy_hb_pal: [Rgba; 32],
    pub enemy_hb_pal_len: u8,
    pub unfaded_player_hb_pal: [Rgba; 40],
    pub player_hb_pal_len: u8,
    pub unfaded_shadow_pal: [Rgba; 4],
    pub shadow_pal_len: u8,
    pub cached_tray_oam: [[u16; 3]; 16],
    pub cached_tray_oam_len: u8,
    pub cached_tray_tiles: u8,
    pub cached_tray_pal_len: u8,
    pub unfaded_tray_pal: [Rgba; 88],

    pub staged_bg_pltt: [u16; 256],
    pub staged_obj_pltt: [u16; 256],

    pub scratch_head_dirty: bool,
    pub bg3_tiles_words: u16,
    pub bg0_sb_init_needed: bool,
    pub bg0_tiles_dirty: bool,
    pub bg0_lvlbox_shown: bool,
    pub bg0_lvlbox_tiles_dirty: bool,
    pub enemy_pic_dirty: bool,
    pub player_pic_dirty: bool,
    pub enemy_hb_dirty: bool,
    pub player_hb_dirty: bool,
    pub player_hb_ewram_valid: bool,
    pub vfx_tiles_words: u16,
    pub bg_pltt_dirty: bool,
    pub obj_pltt_dirty: bool,
    pub oam_dirty: bool,

    pub bg3_hofs: u16,
    pub bg3_vofs: u16,
    pub bld: Option<(u16, u16, u16)>,
}

impl Default for GbaBattleMode0State {
    fn default() -> Self {
        Self {
            last_terrain_key: 0,
            last_bg3_pal_key: 0,
            last_bg0_content_key: 0,
            last_bg0_base_key: 0,
            last_bg0_revealed: 0,
            last_bg0_arrow: 0,
            bg0_ewram_valid: false,
            last_bg0_pal_key: 0,
            last_enemy_pic_key: 0,
            last_enemy_pal_key: 0,
            last_player_pic_key: 0,
            last_player_pal_key: 0,
            last_enemy_hb_key: 0,
            last_enemy_hb_pal_key: 0,
            last_player_hb_key: 0,
            last_player_hb_pal_key: 0,
            last_vfx_key: 0,
            last_vfx_pal_key: 0,
            last_oam_key: 0,
            unfaded_bg3_pal: [Rgba::TRANSPARENT; 32],
            bg3_pal_len: 0,
            unfaded_bg0_pal: [Rgba::TRANSPARENT; 224],
            bg0_pal_len: 0,
            unfaded_enemy_pic_pal: [Rgba::TRANSPARENT; 47],
            enemy_pic_pal_len: 0,
            unfaded_player_pic_pal: [Rgba::TRANSPARENT; 48],
            player_pic_pal_len: 0,
            unfaded_enemy_hb_pal: [Rgba::TRANSPARENT; 32],
            enemy_hb_pal_len: 0,
            unfaded_player_hb_pal: [Rgba::TRANSPARENT; 40],
            player_hb_pal_len: 0,
            unfaded_shadow_pal: [Rgba::TRANSPARENT; 4],
            shadow_pal_len: 0,
            cached_tray_oam: [[0; 3]; 16],
            cached_tray_oam_len: 0,
            cached_tray_tiles: 0,
            cached_tray_pal_len: 0,
            unfaded_tray_pal: [Rgba::TRANSPARENT; 88],
            staged_bg_pltt: [0; 256],
            staged_obj_pltt: [0; 256],
            scratch_head_dirty: false,
            bg3_tiles_words: 0,
            bg0_sb_init_needed: true,
            bg0_tiles_dirty: false,
            bg0_lvlbox_shown: false,
            bg0_lvlbox_tiles_dirty: false,
            enemy_pic_dirty: false,
            player_pic_dirty: false,
            enemy_hb_dirty: false,
            player_hb_dirty: false,
            player_hb_ewram_valid: false,
            vfx_tiles_words: 0,
            bg_pltt_dirty: true,
            obj_pltt_dirty: true,
            oam_dirty: true,
            bg3_hofs: 8,
            bg3_vofs: 0,
            bld: None,
        }
    }
}

impl GbaBattleMode0State {
    pub fn reset_caches(&mut self) {
        self.last_terrain_key = 0;
        self.last_bg3_pal_key = 0;
        self.last_bg0_content_key = 0;
        self.last_bg0_base_key = 0;
        self.last_bg0_revealed = 0;
        self.last_bg0_arrow = 0;
        self.bg0_ewram_valid = false;
        self.last_bg0_pal_key = 0;
        self.last_enemy_pic_key = 0;
        self.last_enemy_pal_key = 0;
        self.last_player_pic_key = 0;
        self.last_player_pal_key = 0;
        self.last_enemy_hb_key = 0;
        self.last_enemy_hb_pal_key = 0;
        self.last_player_hb_key = 0;
        self.last_player_hb_pal_key = 0;
        self.last_vfx_key = 0;
        self.last_vfx_pal_key = 0;
        self.last_oam_key = 0;
        self.shadow_pal_len = 0;
        self.cached_tray_oam_len = 0;
        self.cached_tray_tiles = 0;
        self.cached_tray_pal_len = 0;
        self.player_hb_ewram_valid = false;
        self.bg0_sb_init_needed = true;
        self.bg0_lvlbox_shown = false;
        self.bg0_lvlbox_tiles_dirty = false;
        self.bg_pltt_dirty = true;
        self.obj_pltt_dirty = true;
        self.oam_dirty = true;
    }
}

/// Cached `16×11` `Save Stats` window (`BG0` tiles `1..next_tile` + `BG_PLTT[14]`) so typewriter
/// characters in `"Would you like to save the game?"` / `"RED saved the game!"` skip redrawing
/// and re-quantizing the static stats box on 44/45 frames.
#[derive(Clone, Copy)]
pub struct GbaSaveStatsBg0Cache {
    pub key: u64,
    pub next_tile: u16,
    pub pal14: [u16; 16],
    pub sb_rows: [[u16; 16]; 11],
    pub yes_no_key: u64,
    pub yes_no_tile_count: u8,
    pub yes_no_pal13: [u16; 16],
    pub yes_no_sb: [[u16; 8]; 6],
    pub yes_no_tiles: [[u16; 16]; 36],
}

impl Default for GbaSaveStatsBg0Cache {
    fn default() -> Self {
        Self {
            key: 0,
            next_tile: 1,
            pal14: [0; 16],
            sb_rows: [[0; 16]; 11],
            yes_no_key: 0,
            yes_no_tile_count: 0,
            yes_no_pal13: [0; 16],
            yes_no_sb: [[0; 8]; 6],
            yes_no_tiles: [[0; 16]; 36],
        }
    }
}

/// Zero-framebuffer Hardware `Mode 0` snapshot for single `Battle` (`BG3` 8bpp Terrain +
/// `BG0` 8bpp Message/Menu Plane + 1D `8bpp` OAM Battlers/Healthboxes/VFX + Affine `0..1`).
pub struct GbaBattleView<'a> {
    pub(crate) battle: &'a crate::battle::Battle,
    pub(crate) exit_fade: Option<&'a crate::fade::FastBlackFade>,
    pub(crate) global_fade: Option<([i32; 3], u8)>,
}

impl<'a> GbaBattleView<'a> {
    /// Stage all dirty `BG3`, `BG0`, `OBJ_VRAM`, `PLTT`, and `OAM` slices into `state` + `scratch_fb`.
    /// Returns `false` if this frame requires an exotic fallback to `Mode 3` (e.g. >192 dynamic VFX tiles).
    pub fn try_stage(
        &self,
        state: &mut GbaBattleMode0State,
        scratch_fb: &mut dotzuki_engine::render::FrameBuffer,
        force_reset: bool,
    ) -> bool {
        self.battle.try_stage_gba_mode0(
            self.exit_fade,
            self.global_fade,
            state,
            scratch_fb,
            force_reset,
        )
    }
}

/// Zero-framebuffer Hardware `Mode 0` snapshot for `TitleScreen` (Charizard + 8bpp Logo +
/// Press Start + Border + 64 OAM Embers + `OBJWIN` Slash + HBlank `BLDY` startup flash).
pub struct GbaTitleView<'a> {
    pub bg2_hofs: u16,
    pub logo_shown: bool,
    pub copy_lit: bool,
    pub field_lit: bool,
    pub lighten_bg1: bool,
    /// Optional `(left, right, outside_bg_bits)` when `SlideWin0` is active.
    pub win0: Option<(u8, u8, u8)>,
    /// Optional top-left `(x, y)` of the `64×64` `ST_OAM_OBJ_WINDOW` `Slash` sprite.
    pub slash_objwin: Option<(i16, i16)>,
    pub pal_key: u64,
    pub oam_key: u64,
    pub(crate) title: &'a crate::title::TitleScreen,
}

impl<'a> GbaTitleView<'a> {
    /// One-time tile deduplication & packing of `TitleScreen`'s 4 BG layers + 10 Ember frames +
    /// 64×64 Slash `OBJWIN` mask into a 45 KiB scratch region (`0..45,056` of `SHARED_MODE3_FB`):
    /// - `scratch_u32[0..4096]`: `Charblock 0` (`16 KiB` 8bpp `LOGO_ART`)
    /// - `scratch_u32[4096..8192]`: `Charblock 1` (`16 KiB` 4bpp `BOX_ART` + `COPY_ART` + `FIELD_ART`)
    /// - `scratch_u32[8192..10240]`: `Screenblocks 28..31` (`8 KiB`: `SB28=BG1`, `SB29=BG2`, `SB30=BG3`, `SB31=BG0`)
    /// - `scratch_u32[10240..11264]`: `OBJ VRAM tiles 0..128` (`4 KiB`: `0..40` = 10 `16×16` flames, `64..128` = `64×64` slash)
    pub fn build_static_vram(scratch_u32: &mut [u32]) {
        crate::title::build_gba_title_static_vram(scratch_u32);
    }

    /// Fill all `16 × 16` `BGR555` BG palette entries (`0..208` 8bpp logo, `208..224` box,
    /// `224..240` border, `240..256` copyright/press-start) and `OBJ_PLTT[0]` (ember flames).
    pub fn fill_palettes(&self, bg_pltt: &mut [[u16; 16]; 16], obj_pltt0: &mut [u16; 16]) {
        self.title.fill_gba_title_palettes(bg_pltt, obj_pltt0);
    }

    /// Fill `128` hardware OAM entries (`Slash` `OBJWIN` at slot `0` + up to `64` priority-3 Embers).
    pub fn fill_oam(&self, staged_oam: &mut [u16; 512]) {
        self.title.fill_gba_title_oam(self.slash_objwin, staged_oam);
    }

    /// Populate `dma0_table[0..161]` with `v.scanlines` (`REG_BLDY` per scanline during Charizard startup flash).
    pub fn fill_scanlines(&self, dma0_table: &mut [u16; 161]) {
        self.title.fill_gba_title_scanlines(dma0_table);
    }
}

/// Zero-framebuffer Hardware `Mode 0` snapshot for `BootScreens` Opening Movie `Scene2` & `Scene3`
/// (`8bpp` Forest `BG3` + `4bpp` Plants/Close-up/Giant-Gengar `BG1`/`BG2` + 1D `OAM` Normal & Affine-Double Sprites + `WIN0`/`WIN1` Letterbox).
pub struct GbaIntroMovieView<'a> {
    pub vram_identity: usize,
    pub obj_vram_words: usize,
    pub pal_key: u64,
    pub oam_key: u64,
    pub dispcnt: u16,
    pub bg1_cnt: u16,
    pub bg2_cnt: u16,
    pub bg3_cnt: u16,
    pub bg1_hofs: u16,
    pub bg1_vofs: u16,
    pub bg2_hofs: u16,
    pub bg2_vofs: u16,
    pub bg3_hofs: u16,
    pub bg3_vofs: u16,
    pub win0h: u16,
    pub win0v: u16,
    pub win1h: u16,
    pub win1v: u16,
    pub winin: u16,
    pub winout: u16,
    pub(crate) boot: &'a crate::boot::BootScreens,
}

impl<'a> GbaIntroMovieView<'a> {
    /// One-time tile deduplication & 1D OAM packing into `scratch_bytes` (`SHARED_MODE3_FB`):
    /// - `0..16,384` (`u32[0..4096]`): `Charblock 0` (`16 KiB` 8bpp `BG3` Forest)
    /// - `16,384..32,768` (`u32[4096..8192]`): `Charblock 1` (`16 KiB` 4bpp `BG1`/`BG2` foregrounds)
    /// - `32,768..43,008` (`u32[8192..10752]`): `Screenblocks 27..31` (`10 KiB` at `0x0600_D800..0x0601_0000`)
    /// - `43,008..64,512` (`u32[10752..10752 + obj_vram_words]`): `1D OBJ VRAM` (`0x0601_0000..`)
    pub fn build_static_vram(&self, scratch_bytes: &mut [u8]) {
        self.boot.build_gba_intro_movie_static_vram(scratch_bytes);
    }

    pub fn fill_palettes(
        &self,
        bg_pltt: &mut [[u16; 16]; 16],
        obj_pltt: &mut [[u16; 16]; 16],
    ) {
        self.boot.fill_gba_intro_movie_palettes(bg_pltt, obj_pltt);
    }

    pub fn fill_oam(&self, staged_oam: &mut [u16; 512]) {
        self.boot.fill_gba_intro_movie_oam(staged_oam);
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

#[cfg(test)]
mod tests {
    use super::*;
    use dotzuki_engine::render_config::RenderConfig;

    #[test]
    fn tileset_dirty_trackers_are_isolated_per_instance() {
        let tracker_a = TilesetDirtyTracker::new();
        let tracker_b = TilesetDirtyTracker::new();

        tracker_a.mark_dirty(5);
        tracker_a.mark_dirty(641);
        tracker_a.mark_dirty(2048); // Out-of-range index ignored cleanly.
        tracker_b.mark_dirty(33);

        assert_eq!(tracker_a.generation(), 3);
        assert_eq!(tracker_b.generation(), 2);

        let bits_a = tracker_a.take_dirty_bits();
        assert_eq!(bits_a[0], 1 << 5);
        assert_eq!(bits_a[641 >> 5], 1 << (641 & 31));
        assert_eq!(tracker_a.take_dirty_bits(), [0; 32]);

        // Taking from instance A never clears or mutates instance B.
        let bits_b = tracker_b.take_dirty_bits();
        assert_eq!(bits_b[1], 1 << 1);
        assert_eq!(bits_b[0], 0);
    }

    #[test]
    fn bgr555_blending_primitives_match_hardware_endpoints_and_rounding() {
        let white = 0x7FFFu16;
        let black = 0x0000u16;
        assert_eq!(blend_bgr555_asr4(white, black, 0), white);
        assert_eq!(blend_bgr555_asr4(white, black, 16), black);
        // ASR #4 floor on negative delta: 31 + ((-31 * 1) >> 4) = 31 - 2 = 29
        assert_eq!(blend_bgr555_asr4(31, 0, 1), 29);
        // Truncating /16 on negative delta: 31 + ((-31 * 1) / 16) = 31 - 1 = 30
        assert_eq!(blend_bgr555_dual(31, [0, 0, 0], 1, [0, 0, 0], 0), 30);
        assert_eq!(blend_bgr555_dual(white, [0, 0, 0], 16, [31, 31, 31], 0), black);
    }

    #[test]
    fn mode0_bg0_rasterizer_supports_palettes_flips_transparency_and_scroll() {
        let mut fb = FrameBuffer::new(RenderConfig::new(16, 8), Rgba::new(1, 2, 3, 255));
        let mut sb = [0u16; 1024];
        let mut cb2 = [0u16; 32]; // Tile 0 (unused) + Tile 1
        let mut pals = [[0u16; 16]; 16];

        let red = Rgba::rgb(248, 0, 0);
        let blue = Rgba::rgb(0, 0, 248);
        pals[14][1] = rgba_to_bgr555(red);
        pals[14][2] = rgba_to_bgr555(blue);

        // Build one 8x8 indexed tile: top-left pixel = 1 (red), bottom-right pixel = 2 (blue), rest = 0 (transparent).
        let mut tile_px = [0u8; 64];
        tile_px[0] = 1;
        tile_px[63] = 2;
        let dst_tile: &mut [u16; 16] = (&mut cb2[16..32]).try_into().unwrap();
        pack_tile_4bpp_u16(&tile_px, dst_tile);

        // Cell (0, 0): normal orientation, palette 14, tile 1.
        sb[0] = (14u16 << 12) | 1;
        // Cell (1, 0): H-flip (0x0400) + V-flip (0x0800), palette 14, tile 1.
        sb[1] = (14u16 << 12) | 0x0C00 | 1;

        rasterize_mode0_bg0_to_fb(&mut fb, &sb, &cb2, &pals, 0, 0);

        assert_eq!(fb.get_pixel(0, 0), Some(bgr555_to_rgba(pals[14][1])));
        assert_eq!(fb.get_pixel(7, 7), Some(bgr555_to_rgba(pals[14][2])));
        // Transparent index 0 preserves backdrop!
        assert_eq!(fb.get_pixel(1, 0), Some(Rgba::new(1, 2, 3, 255)));
        // Flipped cell swaps (0,0) <-> (7,7) into (8..16, 0..8):
        assert_eq!(fb.get_pixel(8, 0), Some(bgr555_to_rgba(pals[14][2])));
        assert_eq!(fb.get_pixel(15, 7), Some(bgr555_to_rgba(pals[14][1])));
    }
}
