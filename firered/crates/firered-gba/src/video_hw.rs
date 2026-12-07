//! Hybrid GBA Hardware Video Backend (`Mode 0` Overworld PPU + `Mode 3` Bitmap VRAM).
//!
//! - **Tier 1 (`Mode 0` Overworld Hardware PPU)**: Zero `FrameBuffer` in EWRAM (`0 B`!).
//!   Uploads `1,024` 4bpp primary+secondary tileset tiles to `0x0600_0000..0x0600_8000`
//!   on map load (plus dirty animated tiles per frame), streams `BG1`/`BG2`/`BG3` `32×32`
//!   screenblocks (`28..30` at `0x0600_E000..0x0600_F800`), `HOFS`/`VOFS`, `PLTT`, and
//!   1D-mapped `OAM` sprites (`0x0601_0000` + `0x0700_0000`) via `DMA3` inside VBlank.
//! - **Tier 2 (`Mode 3` `240×160` `BGR555` Hardware VRAM)**: Lazily allocates one
//!   `FrameBuffer` only while a non-field screen (Boot, Title, Oak Intro, Menus, Battle)
//!   is active, drops it immediately on return to Mode 0 or Flash `.sav` I/O, and blits
//!   only changed scanlines via an ARM32 `.iwram` routine + `DMA3`.

use alloc::boxed::Box;
use alloc::vec::Vec;
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_engine::render_config::RenderConfig;
use firered_app::boot::Root;
use firered_app::gba_ppu::{
    GbaFieldView, GbaHwSprite, pack_tile_4bpp_u16, take_dirty_tileset_bits,
};
use firered_data::platform::std_shim::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};

const SCREEN_W: usize = 240;
const SCREEN_H: usize = 160;

// ── GBA Display & DMA3 MMIO (strictly 16/32-bit volatile; NEVER 8-bit STRB!) ──
const REG_DISPCNT: *mut u16 = 0x0400_0000 as *mut u16;
const REG_BG0CNT: *mut u16 = 0x0400_0008 as *mut u16;
const REG_BG1CNT: *mut u16 = 0x0400_000A as *mut u16;
const REG_BG2CNT: *mut u16 = 0x0400_000C as *mut u16;
const REG_BG3CNT: *mut u16 = 0x0400_000E as *mut u16;

const REG_BG0HOFS: *mut u16 = 0x0400_0010 as *mut u16;
const REG_BG0VOFS: *mut u16 = 0x0400_0012 as *mut u16;
const REG_BG1HOFS: *mut u16 = 0x0400_0014 as *mut u16;
const REG_BG1VOFS: *mut u16 = 0x0400_0016 as *mut u16;
const REG_BG2HOFS: *mut u16 = 0x0400_0018 as *mut u16;
const REG_BG2VOFS: *mut u16 = 0x0400_001A as *mut u16;
const REG_BG3HOFS: *mut u16 = 0x0400_001C as *mut u16;
const REG_BG3VOFS: *mut u16 = 0x0400_001E as *mut u16;

const REG_BG2PA: *mut i16 = 0x0400_0020 as *mut i16;
const REG_BG2PB: *mut i16 = 0x0400_0022 as *mut i16;
const REG_BG2PC: *mut i16 = 0x0400_0024 as *mut i16;
const REG_BG2PD: *mut i16 = 0x0400_0026 as *mut i16;
const REG_BG2X: *mut i32 = 0x0400_0028 as *mut i32;
const REG_BG2Y: *mut i32 = 0x0400_002C as *mut i32;
const REG_BLDCNT: *mut u16 = 0x0400_0050 as *mut u16;

const REG_DMA3SAD: *mut u32 = 0x0400_00D4 as *mut u32;
const REG_DMA3DAD: *mut u32 = 0x0400_00D8 as *mut u32;
const REG_DMA3CNT: *mut u32 = 0x0400_00DC as *mut u32;

const DMA_ENABLE_32BIT: u32 = 0x8400_0000;
const DMA_ENABLE_16BIT: u32 = 0x8000_0000;

const BG_PLTT_BASE: usize = 0x0500_0000;
const OBJ_PLTT_BASE: usize = 0x0500_0200;
const VRAM_BASE: usize = 0x0600_0000;
const VRAM_CB2_BG0: usize = 0x0600_8000;
const VRAM_SB28_BG1: usize = 0x0600_E000;
const VRAM_SB29_BG2: usize = 0x0600_E800;
const VRAM_SB30_BG3: usize = 0x0600_F000;
const VRAM_SB31_BG0: usize = 0x0600_F800;
const OBJ_VRAM_BASE: usize = 0x0601_0000;
const OAM_BASE: usize = 0x0700_0000;

/// Mode 0 | 1D OBJ (`0x0040`) | BG1 (`0x0200`) | BG2 (`0x0400`) | BG3 (`0x0800`) | OBJ (`0x1000`)
const DISPCNT_MODE0_FIELD: u16 = 0x1E40;
const DISPCNT_BG0_BIT: u16 = 0x0100;
/// Mode 3 (`0x0003`) | BG2 (`0x0400`)
const DISPCNT_MODE3_BITMAP: u16 = 0x0403;

/// Shared Mode 3 `FrameBuffer` (`240×160×4 = 153,600` bytes = `150.0 KiB`).
/// Pre-allocated ONCE at the very base of EWRAM heap before `Root` construction
/// and kept permanently pinned so Mode 0 <-> Mode 3 transitions and `.sav` writes
/// NEVER suffer from 150 KiB contiguous heap fragmentation!
static SHARED_MODE3_FB: Mutex<Option<Box<FrameBuffer>>> = Mutex::new(None);
static MODE3_SCRATCH_INVALIDATED: AtomicBool = AtomicBool::new(false);

#[inline(never)]
pub fn init_shared_mode3_framebuffer() {
    let mut guard = SHARED_MODE3_FB.lock().expect("mode3 fb lock");
    if guard.is_none() {
        *guard = Some(Box::new(FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        )));
    }
}

pub fn release_mode3_framebuffer() {
    // Intentionally kept pinned at the base of EWRAM heap to prevent fragmentation.
}

/// Borrow a 32 KiB zero-alloc scratch region from the tail of `SHARED_MODE3_FB`
/// during Flash `.sav` read/write so `gba_sav` allocates `0 B` of sector/block
/// buffers on the EWRAM heap without ever dropping/fragmenting `SHARED_MODE3_FB`.
pub fn with_mode3_scratch<R>(f: impl FnOnce(&mut [u8]) -> R) -> R {
    init_shared_mode3_framebuffer();
    MODE3_SCRATCH_INVALIDATED.store(true, Ordering::Relaxed);
    let mut guard = SHARED_MODE3_FB.lock().expect("mode3 fb lock");
    let fb = guard.as_mut().expect("shared mode3 fb initialized");
    f(&mut fb.data[100_000..100_000 + firered_data::gba_sav::SAV_STREAM_SCRATCH_BYTES])
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VideoMode {
    Uninit,
    Mode0Field,
    Mode3Bitmap,
}

#[derive(Clone, Copy, Default)]
struct CachedObjSlot {
    cache_key: u64,
    base_tile: u16,
    tile_count: u16,
    palette: [u16; 16],
}

const MODE0_OBJ_CACHE_SLOTS: usize = 32;

struct Mode0Staging {
    staged_map_identity: usize,
    last_pal_key: u64,
    last_sb_key: Option<(usize, i32, i32)>,
    sb_age: u8,
    last_bg0_gen: u64,
    bg0_tiles_dirty: usize,
    bg0_enabled: bool,
    staged_bg_pltt: [[u16; 16]; 16],
    staged_obj_pltt: [[u16; 16]; 16],
    staged_hofs: u16,
    staged_vofs: u16,
    staged_sprites: Vec<GbaHwSprite>,
    obj_cache: [CachedObjSlot; MODE0_OBJ_CACHE_SLOTS],
}

impl Mode0Staging {
    #[inline(never)]
    fn new_boxed() -> Box<Self> {
        Box::new(Self {
            staged_map_identity: 0,
            last_pal_key: 0,
            last_sb_key: None,
            sb_age: 0,
            last_bg0_gen: 0,
            bg0_tiles_dirty: 0,
            bg0_enabled: false,
            staged_bg_pltt: [[0; 16]; 16],
            staged_obj_pltt: [[0; 16]; 16],
            staged_hofs: 0,
            staged_vofs: 0,
            staged_sprites: Vec::with_capacity(20),
            obj_cache: [CachedObjSlot::default(); MODE0_OBJ_CACHE_SLOTS],
        })
    }
}

#[inline]
fn mode0_fb_bg0_slices(fb_data: &mut [u8]) -> (&mut [u16; 1024], &mut [u16; 241 * 16]) {
    let region = &mut fb_data[73728..73728 + (1024 + 241 * 16) * 2];
    let (_prefix, words, _suffix) = unsafe { region.align_to_mut::<u32>() };
    let halfwords = unsafe {
        core::slice::from_raw_parts_mut(words.as_mut_ptr() as *mut u16, 1024 + 241 * 16)
    };
    let (sb, tiles) = halfwords.split_at_mut(1024);
    (sb.try_into().unwrap(), tiles.try_into().unwrap())
}

#[inline]
fn mode0_fb_bg0_ptrs(fb_data: &[u8]) -> (*const u32, *const u32) {
    let region = &fb_data[73728..73728 + (1024 + 241 * 16) * 2];
    let (_prefix, words, _suffix) = unsafe { region.align_to::<u32>() };
    let base = words.as_ptr();
    unsafe { (base, base.add(512)) }
}

#[inline]
fn mode0_fb_staging_slices(
    fb_data: &mut [u8],
) -> (
    &mut [u16; 1024],
    &mut [u16; 1024],
    &mut [u16; 1024],
    &mut [u16; 512],
) {
    let region = &mut fb_data[65536..73728];
    let (_prefix, words, _suffix) = unsafe { region.align_to_mut::<u32>() };
    let halfwords =
        unsafe { core::slice::from_raw_parts_mut(words.as_mut_ptr() as *mut u16, 3584) };
    let (bg1, rest) = halfwords.split_at_mut(1024);
    let (bg2, rest) = rest.split_at_mut(1024);
    let (bg3, oam) = rest.split_at_mut(1024);
    (
        bg1.try_into().unwrap(),
        bg2.try_into().unwrap(),
        bg3.try_into().unwrap(),
        oam.try_into().unwrap(),
    )
}

#[inline]
fn mode0_fb_staging_ptrs(fb_data: &[u8]) -> (*const u32, *const u32, *const u32, *const u32) {
    let region = &fb_data[65536..73728];
    let (_prefix, words, _suffix) = unsafe { region.align_to::<u32>() };
    let base = words.as_ptr();
    unsafe { (base, base.add(512), base.add(1024), base.add(1536)) }
}

pub struct VideoPresenter {
    mode: VideoMode,
    loaded_map_identity: usize,
    mode0: Box<Mode0Staging>,
    mode0_pending_commit: bool,
    mode0_full_tileset_needed: bool,
    // Mode 3 per-scanline dirty checksums + static-frame skip key + underlay key:
    mode3_row_hashes: [u32; SCREEN_H],
    mode3_last_static_key: Option<u64>,
    mode3_last_underlay_key: Option<u64>,
    mode3_pending_commit: bool,
    pub mode0_frames: u32,
    pub mode3_frames: u32,
}

impl VideoPresenter {
    #[inline(never)]
    pub fn new_boxed() -> Box<Self> {
        Box::new(Self {
            mode: VideoMode::Uninit,
            loaded_map_identity: 0,
            mode0: Mode0Staging::new_boxed(),
            mode0_pending_commit: false,
            mode0_full_tileset_needed: true,
            mode3_row_hashes: [0; SCREEN_H],
            mode3_last_static_key: None,
            mode3_last_underlay_key: None,
            mode3_pending_commit: false,
            mode0_frames: 0,
            mode3_frames: 0,
        })
    }

    pub fn active_mode(&self) -> VideoMode {
        self.mode
    }

    #[inline]
    pub fn has_mode0_pending(&self) -> bool {
        self.mode0_pending_commit
    }

    /// Render/stage the current frame (`draw` phase, executed before waiting for VBlank).
    pub fn prepare_frame(&mut self, root: &mut Root) {
        if let Some(view) = root.gba_field_view() {
            release_mode3_framebuffer();
            self.mode3_last_static_key = None;
            self.mode3_last_underlay_key = None;
            self.stage_mode0_field(&view);
            firered_data::packed_rgba::release_gba_decode_ring();
            self.mode0_pending_commit = true;
            self.mode3_pending_commit = false;
            self.mode0_frames = self.mode0_frames.wrapping_add(1);
            return;
        }

        // Tier 2: Mode 3 `240×160` software FrameBuffer -> hardware VRAM
        if !self.mode0.staged_sprites.is_empty() || self.mode0.staged_sprites.capacity() > 0 {
            self.mode0.staged_sprites = Vec::new();
        }
        firered_data::packed_rgba::release_gba_decode_ring();
        if self.mode != VideoMode::Mode3Bitmap
            || MODE3_SCRATCH_INVALIDATED.swap(false, Ordering::Relaxed)
        {
            self.mode3_row_hashes = [0; SCREEN_H];
            self.mode3_last_static_key = None;
            self.mode3_last_underlay_key = None;
        }
        let static_key = root.static_mode3_frame_key();
        if self.mode == VideoMode::Mode3Bitmap
            && static_key.is_some()
            && static_key == self.mode3_last_static_key
        {
            self.mode3_pending_commit = false;
            self.mode0_pending_commit = false;
            self.mode3_frames = self.mode3_frames.wrapping_add(1);
            return;
        }
        let mut guard = SHARED_MODE3_FB.lock().expect("mode3 fb lock");
        let fb = guard.get_or_insert_with(|| {
            Box::new(FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::BLACK,
            ))
        });
        let underlay_key = if self.mode == VideoMode::Mode3Bitmap {
            root.try_draw_mode3_incremental(fb, self.mode3_last_underlay_key)
        } else {
            None
        };
        if let Some(ukey) = underlay_key {
            self.mode3_last_underlay_key = Some(ukey);
        } else {
            root.draw_frame(fb);
            self.mode3_last_underlay_key = root.mode3_underlay_key();
        }
        firered_data::packed_rgba::release_gba_decode_ring();
        self.mode3_last_static_key = static_key;
        self.mode3_pending_commit = true;
        self.mode0_pending_commit = false;
        self.mode3_frames = self.mode3_frames.wrapping_add(1);
    }

    /// Commit staged PPU registers / VRAM transfers immediately inside VBlank!
    pub fn commit_vblank(&mut self, root: &Root) {
        if self.mode0_pending_commit {
            if let Some(map) = root.current_field_map() {
                self.commit_mode0_vblank(map);
            }
            self.mode0_pending_commit = false;
        } else if self.mode3_pending_commit {
            self.commit_mode3_vblank();
            self.mode3_pending_commit = false;
        }
    }

    fn stage_mode0_field(&mut self, view: &GbaFieldView<'_>) {
        let reset_cache =
            self.mode != VideoMode::Mode0Field || self.loaded_map_identity != view.map_identity;
        if reset_cache {
            self.mode0_full_tileset_needed = true;
        }
        let s = &mut *self.mode0;
        s.staged_map_identity = view.map_identity;
        if reset_cache {
            s.obj_cache = [CachedObjSlot::default(); MODE0_OBJ_CACHE_SLOTS];
            s.last_pal_key = 0;
            s.last_sb_key = None;
            s.sb_age = 0;
            s.last_bg0_gen = 0;
            s.bg0_tiles_dirty = 0;
            s.bg0_enabled = false;
        }
        if s.last_pal_key != view.pal_cache_key || reset_cache {
            view.fill_bg_palettes(&mut s.staged_bg_pltt);
            s.last_pal_key = view.pal_cache_key;
        }
        s.staged_hofs = (view.cam_x & 0xFF) as u16;
        s.staged_vofs = (view.cam_y & 0xFF) as u16;

        let mut guard = SHARED_MODE3_FB.lock().expect("mode3 fb lock");
        let scratch_fb = guard.get_or_insert_with(|| {
            Box::new(FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::BLACK,
            ))
        });
        {
            let obj_cache_ref = &s.obj_cache;
            view.collect_sprites(
                &mut s.staged_sprites,
                scratch_fb,
                |slot_idx, base_tile, need_tiles, key| {
                    if slot_idx < MODE0_OBJ_CACHE_SLOTS {
                        let c = obj_cache_ref[slot_idx];
                        if c.cache_key == key
                            && c.base_tile == base_tile
                            && c.tile_count == need_tiles
                        {
                            return Some(c.palette);
                        }
                    }
                    None
                },
            );
        }

        let (staged_bg1, staged_bg2, staged_bg3, staged_oam) =
            mode0_fb_staging_slices(&mut scratch_fb.data);

        let sb_key = (
            view.map_identity,
            view.cam_x.div_euclid(8),
            view.cam_y.div_euclid(8),
        );
        if s.last_sb_key != Some(sb_key) || s.sb_age >= 16 {
            staged_bg1.fill(0);
            staged_bg2.fill(0);
            staged_bg3.fill(0);
            view.fill_screenblocks(staged_bg1, staged_bg2, staged_bg3);
            s.last_sb_key = Some(sb_key);
            s.sb_age = 0;
        } else {
            s.sb_age += 1;
        }

        // Deduplicate up to 16 OBJ palettes and assign 1D OBJ VRAM tile ranges (`0..1024`):
        let mut pal_count = 0usize;
        let mut next_obj_tile = 0u16;
        for i in 0..128 {
            staged_oam[i * 4] = 0x0200; // Hide unused slots
            staged_oam[i * 4 + 1] = 0;
            staged_oam[i * 4 + 2] = 0;
        }

        for (slot_idx, sp) in s.staged_sprites.iter().enumerate().take(64) {
            let need_tiles = sp.dim.tile_count_4bpp() as u16;
            if next_obj_tile + need_tiles > 1024 {
                break;
            }
            // Find an existing matching OBJ palette or allocate a new bank (`0..16`):
            let mut pal_bank = None;
            for b in 0..pal_count {
                if s.staged_obj_pltt[b][1..] == sp.palette[1..] {
                    pal_bank = Some(b);
                    break;
                }
            }
            let bank = match pal_bank {
                Some(b) => b,
                None if pal_count < 16 => {
                    let b = pal_count;
                    s.staged_obj_pltt[b] = sp.palette;
                    pal_count += 1;
                    b
                }
                None => 15,
            };

            let (shape_bits, size_bits) = sp.dim.oam_shape_size_bits();
            let y_u16 = (sp.y as i32 & 0xFF) as u16;
            let x_u16 = (sp.x as i32 & 0x1FF) as u16;
            let prio_bits = u16::from(sp.priority & 3) << 10;
            let pal_bits = (bank as u16) << 12;

            staged_oam[slot_idx * 4] = y_u16 | shape_bits;
            staged_oam[slot_idx * 4 + 1] = x_u16 | size_bits;
            staged_oam[slot_idx * 4 + 2] = next_obj_tile | prio_bits | pal_bits;

            next_obj_tile += need_tiles;
        }

        let bg0_gen = view.bg0_overlay_generation();
        if bg0_gen == 0 {
            s.bg0_enabled = false;
            s.bg0_tiles_dirty = 0;
            s.last_bg0_gen = 0;
        } else if s.last_bg0_gen != bg0_gen {
            let (bg0_sb, bg0_tiles) = mode0_fb_bg0_slices(&mut scratch_fb.data);
            let n_tiles = view.fill_bg0_overlay(bg0_sb, bg0_tiles);
            s.bg0_tiles_dirty = n_tiles;
            s.bg0_enabled = n_tiles > 0;
            s.last_bg0_gen = bg0_gen;
        } else {
            s.bg0_tiles_dirty = 0;
        }
    }

    fn commit_mode0_vblank(&mut self, map: &firered_data::GameMap) {
        let s = &mut *self.mode0;
        let guard = SHARED_MODE3_FB.lock().expect("mode3 fb lock");
        let Some(fb) = guard.as_ref() else {
            return;
        };
        let (bg1_ptr, bg2_ptr, bg3_ptr, oam_ptr) = mode0_fb_staging_ptrs(&fb.data);
        let (bg0_sb_ptr, bg0_tiles_ptr) = mode0_fb_bg0_ptrs(&fb.data);
        unsafe {
            core::ptr::write_volatile(REG_BLDCNT, 0);
            if self.mode != VideoMode::Mode0Field {
                // Clear Mode 3 bitmap overlap in Charblocks 0..2 & Screenblocks 28..31 before enabling Mode 0:
                core::ptr::write_volatile(REG_BG0CNT, 0x1F08); // SB 31, CB 2, prio 0
                core::ptr::write_volatile(REG_BG1CNT, 0x1C01); // SB 28, CB 0, prio 1
                core::ptr::write_volatile(REG_BG2CNT, 0x1D02); // SB 29, CB 0, prio 2
                core::ptr::write_volatile(REG_BG3CNT, 0x1E03); // SB 30, CB 0, prio 3
                core::ptr::write_volatile(REG_BG0HOFS, 0);
                core::ptr::write_volatile(REG_BG0VOFS, 0);
                self.mode = VideoMode::Mode0Field;
                self.mode0_full_tileset_needed = true;
            }

            if self.mode0_full_tileset_needed || self.loaded_map_identity != s.staged_map_identity {
                let mut packed_tile = [0u16; 16];
                for tile_idx in 0..1024usize {
                    let dst = (VRAM_BASE + tile_idx * 32) as *mut u32;
                    if let Some(px) = map.tile(tile_idx as u16) {
                        pack_tile_4bpp_u16(px, &mut packed_tile);
                        dma3_copy_u32(packed_tile.as_ptr() as *const u32, dst, 8);
                    } else {
                        for w in 0..8 {
                            core::ptr::write_volatile(dst.add(w), 0);
                        }
                    }
                }
                let _ = take_dirty_tileset_bits();
                self.loaded_map_identity = s.staged_map_identity;
                self.mode0_full_tileset_needed = false;
            } else {
                // Upload ONLY animated water/flower tiles dirtied since last frame!
                let dirty = take_dirty_tileset_bits();
                let mut packed_tile = [0u16; 16];
                for (word_i, &bits) in dirty.iter().enumerate() {
                    if bits == 0 {
                        continue;
                    }
                    let mut m = bits;
                    while m != 0 {
                        let bit = m.trailing_zeros() as usize;
                        m &= m - 1;
                        let tile_idx = word_i * 32 + bit;
                        if let Some(px) = map.tile(tile_idx as u16) {
                            pack_tile_4bpp_u16(px, &mut packed_tile);
                            let dst = (VRAM_BASE + tile_idx * 32) as *mut u32;
                            dma3_copy_u32(packed_tile.as_ptr() as *const u32, dst, 8);
                        }
                    }
                }
            }

            // Stream BG palettes (`512 B`), OBJ palettes (`512 B`), Screenblocks `28..30` (`3 × 2 KiB`), and `OAM` (`1 KiB`):
            dma3_copy_u32(
                s.staged_bg_pltt.as_ptr() as *const u32,
                BG_PLTT_BASE as *mut u32,
                128,
            );
            dma3_copy_u32(
                s.staged_obj_pltt.as_ptr() as *const u32,
                OBJ_PLTT_BASE as *mut u32,
                128,
            );
            dma3_copy_u32(bg1_ptr, VRAM_SB28_BG1 as *mut u32, 512);
            dma3_copy_u32(bg2_ptr, VRAM_SB29_BG2 as *mut u32, 512);
            dma3_copy_u32(bg3_ptr, VRAM_SB30_BG3 as *mut u32, 512);

            // Upload dirty 1D OBJ 4bpp tiles (`0x0601_0000`):
            let mut next_obj_tile = 0u16;
            for (slot_idx, sp) in s.staged_sprites.iter().enumerate().take(64) {
                let need_tiles = sp.dim.tile_count_4bpp() as u16;
                if next_obj_tile + need_tiles > 1024 {
                    break;
                }
                let hit = slot_idx < MODE0_OBJ_CACHE_SLOTS && {
                    let cached = s.obj_cache[slot_idx];
                    sp.cache_key != 0
                        && cached.cache_key == sp.cache_key
                        && cached.base_tile == next_obj_tile
                        && cached.tile_count == need_tiles
                };
                if !hit && !sp.tiles_4bpp.is_empty() {
                    let dst = (OBJ_VRAM_BASE + usize::from(next_obj_tile) * 32) as *mut u16;
                    dma3_copy_u16(sp.tiles_4bpp.as_ptr(), dst, sp.tiles_4bpp.len());
                    if slot_idx < MODE0_OBJ_CACHE_SLOTS {
                        s.obj_cache[slot_idx] = CachedObjSlot {
                            cache_key: sp.cache_key,
                            base_tile: next_obj_tile,
                            tile_count: need_tiles,
                            palette: sp.palette,
                        };
                    }
                }
                next_obj_tile += need_tiles;
            }

            dma3_copy_u32(oam_ptr, OAM_BASE as *mut u32, 256);

            if s.bg0_tiles_dirty > 0 {
                dma3_copy_u32(
                    bg0_tiles_ptr,
                    VRAM_CB2_BG0 as *mut u32,
                    s.bg0_tiles_dirty * 8,
                );
                dma3_copy_u32(bg0_sb_ptr, VRAM_SB31_BG0 as *mut u32, 512);
                s.bg0_tiles_dirty = 0;
            }

            core::ptr::write_volatile(REG_BG0HOFS, 0);
            core::ptr::write_volatile(REG_BG0VOFS, 0);
            core::ptr::write_volatile(REG_BG1HOFS, s.staged_hofs);
            core::ptr::write_volatile(REG_BG1VOFS, s.staged_vofs);
            core::ptr::write_volatile(REG_BG2HOFS, s.staged_hofs);
            core::ptr::write_volatile(REG_BG2VOFS, s.staged_vofs);
            core::ptr::write_volatile(REG_BG3HOFS, s.staged_hofs);
            core::ptr::write_volatile(REG_BG3VOFS, s.staged_vofs);
            let dispcnt = if s.bg0_enabled {
                DISPCNT_MODE0_FIELD | DISPCNT_BG0_BIT
            } else {
                DISPCNT_MODE0_FIELD
            };
            core::ptr::write_volatile(REG_DISPCNT, dispcnt);
        }
        s.staged_sprites.clear();
    }

    fn commit_mode3_vblank(&mut self) {
        let guard = SHARED_MODE3_FB.lock().expect("mode3 fb lock");
        let Some(fb) = guard.as_ref() else {
            return;
        };
        unsafe {
            if self.mode != VideoMode::Mode3Bitmap {
                core::ptr::write_volatile(REG_BLDCNT, 0);
                core::ptr::write_volatile(REG_BG2CNT, 0);
                core::ptr::write_volatile(REG_BG2HOFS, 0);
                core::ptr::write_volatile(REG_BG2VOFS, 0);
                core::ptr::write_volatile(REG_BG2PA, 0x0100);
                core::ptr::write_volatile(REG_BG2PB, 0);
                core::ptr::write_volatile(REG_BG2PC, 0);
                core::ptr::write_volatile(REG_BG2PD, 0x0100);
                core::ptr::write_volatile(REG_BG2X, 0);
                core::ptr::write_volatile(REG_BG2Y, 0);
                self.mode = VideoMode::Mode3Bitmap;
                self.mode3_row_hashes = [0; SCREEN_H];
            }
            blit_dirty_rows_rgba_to_mode3_vram(&fb.data, &mut self.mode3_row_hashes);
            core::ptr::write_volatile(REG_DISPCNT, DISPCNT_MODE3_BITMAP);
        }
    }
}

#[inline]
unsafe fn dma3_copy_u32(src: *const u32, dst: *mut u32, words: usize) {
    if words == 0 {
        return;
    }
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    unsafe {
        core::ptr::write_volatile(REG_DMA3SAD, src as u32);
        core::ptr::write_volatile(REG_DMA3DAD, dst as u32);
        core::ptr::write_volatile(REG_DMA3CNT, DMA_ENABLE_32BIT | (words as u32));
    }
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
}

#[inline]
unsafe fn dma3_copy_u16(src: *const u16, dst: *mut u16, halfwords: usize) {
    if halfwords == 0 {
        return;
    }
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    unsafe {
        core::ptr::write_volatile(REG_DMA3SAD, src as u32);
        core::ptr::write_volatile(REG_DMA3DAD, dst as u32);
        core::ptr::write_volatile(REG_DMA3CNT, DMA_ENABLE_16BIT | (halfwords as u32));
    }
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
}

/// Two-stage multiply-free ARM32 IWRAM dirty-scanline blitter:
/// - Stage 1: Fast 8-pixel unrolled `u32` XOR/shift row hash over `rgba_bytes` (`0` BGR555 bit
///   extractions on clean rows!).
/// - Stage 2: Only when `row_hashes[y] != h`, packs `120` `u32` `BGR555` pairs into zero-waitstate
///   IWRAM `line_words` and bursts `DMA3` (`120` 32-bit words) into Mode 3 VRAM!
#[instruction_set(arm::a32)]
#[link_section = ".iwram"]
#[inline(never)]
unsafe fn blit_dirty_rows_rgba_to_mode3_vram(rgba_bytes: &[u8], row_hashes: &mut [u32; SCREEN_H]) {
    if rgba_bytes.len() < SCREEN_W * SCREEN_H * 4 {
        return;
    }
    let mut line_words = [0u32; SCREEN_W / 2]; // 480 B = 120 u32 words in 32-bit zero-waitstate IWRAM
    let src_u32 = rgba_bytes.as_ptr() as *const u32;

    let mut y = 0usize;
    while y < SCREEN_H {
        let row_ptr = unsafe { src_u32.add(y * SCREEN_W) };
        let mut h0 = 0x9E37_79B9u32.wrapping_add((y as u32) << 16);
        let mut h1 = 0x85EB_CA6Bu32;
        let mut x = 0usize;
        while x < SCREEN_W {
            let p0 = unsafe { *row_ptr.add(x) } & 0x00F8_F8F8;
            let p1 = unsafe { *row_ptr.add(x + 1) } & 0x00F8_F8F8;
            let p2 = unsafe { *row_ptr.add(x + 2) } & 0x00F8_F8F8;
            let p3 = unsafe { *row_ptr.add(x + 3) } & 0x00F8_F8F8;
            h0 = ((h0 << 5) | (h0 >> 27)).wrapping_add(p0) ^ p2;
            h1 = ((h1 << 7) | (h1 >> 25)).wrapping_add(p1) ^ p3;
            x += 4;
        }
        let mut h = h0 ^ ((h1 << 11) | (h1 >> 21));
        if h == 0 {
            h = 1;
        }
        if row_hashes[y] != h {
            row_hashes[y] = h;
            let mut pair = 0usize;
            while pair < SCREEN_W / 2 {
                let px = pair * 2;
                let c0 = unsafe { *row_ptr.add(px) };
                let c1 = unsafe { *row_ptr.add(px + 1) };
                let c2 = unsafe { *row_ptr.add(px + 2) };
                let c3 = unsafe { *row_ptr.add(px + 3) };

                let bgr0 = ((c0 >> 3) & 0x001F) | ((c0 >> 6) & 0x03E0) | ((c0 >> 9) & 0x7C00);
                let bgr1 = ((c1 >> 3) & 0x001F) | ((c1 >> 6) & 0x03E0) | ((c1 >> 9) & 0x7C00);
                line_words[pair] = bgr0 | (bgr1 << 16);

                let bgr2 = ((c2 >> 3) & 0x001F) | ((c2 >> 6) & 0x03E0) | ((c2 >> 9) & 0x7C00);
                let bgr3 = ((c3 >> 3) & 0x001F) | ((c3 >> 6) & 0x03E0) | ((c3 >> 9) & 0x7C00);
                line_words[pair + 1] = bgr2 | (bgr3 << 16);

                pair += 2;
            }
            let vram_row = (VRAM_BASE + y * SCREEN_W * 2) as *mut u32;
            unsafe {
                dma3_copy_u32(line_words.as_ptr(), vram_row, SCREEN_W / 2);
            }
        }
        y += 1;
    }
}
