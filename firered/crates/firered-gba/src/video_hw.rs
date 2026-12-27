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
    BATTLE_MODE0_IDENTITY, GbaBattleMode0State, GbaBattleView, GbaFieldView, GbaHwSprite,
    GbaIntroMovieView, GbaMode0ScanlineFx, GbaOamSlotMeta, GbaSaveStatsBg0Cache, GbaTitleView,
    MODE0_BG0_MAX_TILES, TITLE_MODE0_IDENTITY, pack_tile_4bpp_u16,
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
const REG_WIN0H: *mut u16 = 0x0400_0040 as *mut u16;
const REG_WIN1H: *mut u16 = 0x0400_0042 as *mut u16;
const REG_WIN0V: *mut u16 = 0x0400_0044 as *mut u16;
const REG_WIN1V: *mut u16 = 0x0400_0046 as *mut u16;
const REG_WININ: *mut u16 = 0x0400_0048 as *mut u16;
const REG_WINOUT: *mut u16 = 0x0400_004A as *mut u16;
const REG_MOSAIC: *mut u16 = 0x0400_004C as *mut u16;
const REG_BLDCNT: *mut u16 = 0x0400_0050 as *mut u16;
const REG_BLDALPHA: *mut u16 = 0x0400_0052 as *mut u16;
const REG_BLDY: *mut u16 = 0x0400_0054 as *mut u16;

const REG_DMA0SAD: *mut u32 = 0x0400_00B0 as *mut u32;
const REG_DMA0DAD: *mut u32 = 0x0400_00B4 as *mut u32;
const REG_DMA0CNT: *mut u32 = 0x0400_00B8 as *mut u32;

const REG_DMA3SAD: *mut u32 = 0x0400_00D4 as *mut u32;
const REG_DMA3DAD: *mut u32 = 0x0400_00D8 as *mut u32;
const REG_DMA3CNT: *mut u32 = 0x0400_00DC as *mut u32;

const DMA_ENABLE_32BIT: u32 = 0x8400_0000;
const DMA_ENABLE_16BIT: u32 = 0x8000_0000;
/// Enable (`0x8000`) | HBlank (`0x2000`) | 16-bit (`0x0000`) | Repeat (`0x0200`) | Dst Fixed (`0x0040`) | 1 hw
const DMA_HBLANK_16BIT_FIXED: u32 = 0xA240_0001;
/// Enable (`0x8000`) | HBlank (`0x2000`) | 32-bit (`0x0400`) | Repeat (`0x0200`) | Dst Inc/Reload (`0x0060`) | 3 words
const DMA_HBLANK_32BIT_RELOAD3: u32 = 0xA660_0003;

const BG_PLTT_BASE: usize = 0x0500_0000;
const OBJ_PLTT_BASE: usize = 0x0500_0200;
const VRAM_BASE: usize = 0x0600_0000;
const VRAM_CB2_BG0: usize = 0x0600_8000;
const VRAM_SB27: usize = 0x0600_D800;
const VRAM_SB28_BG1: usize = 0x0600_E000;
const VRAM_SB29_BG2: usize = 0x0600_E800;
const VRAM_SB30_BG3: usize = 0x0600_F000;
const VRAM_SB31_BG0: usize = 0x0600_F800;
const OBJ_VRAM_BASE: usize = 0x0601_0000;
const OAM_BASE: usize = 0x0700_0000;

/// Mode 0 | 1D OBJ (`0x0040`) | BG1 (`0x0200`) | BG2 (`0x0400`) | BG3 (`0x0800`) | OBJ (`0x1000`)
const DISPCNT_MODE0_FIELD: u16 = 0x1E40;
const DISPCNT_BG0_BIT: u16 = 0x0100;
const DISPCNT_WIN0_BIT: u16 = 0x2000;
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
    unsafe {
        core::ptr::write_volatile(REG_DMA0CNT, 0);
        core::ptr::write_volatile(REG_DMA3CNT, 0);
    }
    firered_data::packed_rgba::release_gba_decode_ring();
    init_shared_mode3_framebuffer();
    MODE3_SCRATCH_INVALIDATED.store(true, Ordering::Relaxed);
    let mut guard = SHARED_MODE3_FB.lock().expect("mode3 fb lock");
    let fb = guard.as_mut().expect("shared mode3 fb initialized");
    let start = fb.data.len() - firered_data::gba_sav::SAV_STREAM_SCRATCH_BYTES;
    f(&mut fb.data[start..])
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VideoMode {
    Uninit,
    Mode0Field,
    Mode0Title,
    Mode0Intro,
    Mode0Battle,
    Mode3Bitmap,
}

#[derive(Clone, Copy, Default)]
struct CachedObjGfx {
    cache_key: u64,
    tile_count: u16,
    unfaded_palette: [u16; 16],
}

#[derive(Clone, Copy, Default)]
struct VramObjSlot {
    cache_key: u64,
    base_tile: u16,
    tile_count: u16,
}

const MODE0_OBJ_GFX_CACHE_CAP: usize = 32;
const MODE0_VRAM_OBJ_SLOTS: usize = 64;

#[repr(C)]
struct Mode0FbPod {
    staged_unfaded_bg_pltt: [[u16; 16]; 16],
    staged_bg_pltt: [[u16; 16]; 16],
    staged_unfaded_obj_pltt: [[u16; 16]; 16],
    staged_obj_pltt: [[u16; 16]; 16],
    active_oam_slots: [GbaOamSlotMeta; 64],
    gfx_cache: [CachedObjGfx; MODE0_OBJ_GFX_CACHE_CAP],
    vram_slots: [VramObjSlot; MODE0_VRAM_OBJ_SLOTS],
    save_stats_cache: GbaSaveStatsBg0Cache,
}

impl Mode0FbPod {
    fn reset(&mut self) {
        self.staged_unfaded_bg_pltt = [[0; 16]; 16];
        self.staged_bg_pltt = [[0; 16]; 16];
        self.staged_unfaded_obj_pltt = [[0; 16]; 16];
        self.staged_obj_pltt = [[0; 16]; 16];
        self.active_oam_slots = [GbaOamSlotMeta::default(); 64];
        self.clear_gfx_cache();
    }

    fn clear_gfx_cache(&mut self) {
        self.gfx_cache = [CachedObjGfx::default(); MODE0_OBJ_GFX_CACHE_CAP];
        self.vram_slots = [VramObjSlot::default(); MODE0_VRAM_OBJ_SLOTS];
        self.save_stats_cache.key = 0;
        self.save_stats_cache.yes_no_key = 0;
    }
}

struct Mode0Staging {
    staged_map_identity: usize,
    last_unfaded_bg_pal_key: u64,
    last_pal_key: u64,
    last_sb_key: Option<(usize, u32, u32, i32, i32)>,
    last_sprites_gfx_key: u64,
    last_sprites_geom_key: Option<u64>,
    last_sprites_key: Option<u64>,
    last_bg0_gen: u64,
    bg_pltt_dirty: bool,
    obj_pltt_dirty: bool,
    sb_dirty: bool,
    oam_dirty: bool,
    oam_pos_only_dirty: bool,
    bg0_tiles_dirty: usize,
    bg0_enabled: bool,
    staged_bg0_vofs: u16,
    staged_mosaic: u8,
    staged_bld: Option<(u16, u16, u16)>,
    staged_has_scanline_fx: bool,
    active_hblank_buf: u8,
    staged_hblank_buf: u8,
    staged_win0_x: Option<(u8, u8)>,
    staged_obj_pal_count: usize,
    staged_hofs: u16,
    staged_vofs: u16,
    staged_dirty_tileset_bits: [u32; 32],
    staged_sprites: Vec<GbaHwSprite>,
    active_oam_count: usize,
    gfx_cache_hand: usize,
}

impl Mode0Staging {
    fn new() -> Self {
        Self {
            staged_map_identity: 0,
            last_unfaded_bg_pal_key: 0,
            last_pal_key: 0,
            last_sb_key: None,
            last_sprites_gfx_key: 0,
            last_sprites_geom_key: None,
            last_sprites_key: None,
            last_bg0_gen: 0,
            bg_pltt_dirty: true,
            obj_pltt_dirty: true,
            sb_dirty: true,
            oam_dirty: true,
            oam_pos_only_dirty: false,
            bg0_tiles_dirty: 0,
            bg0_enabled: false,
            staged_bg0_vofs: 0,
            staged_mosaic: 0,
            staged_bld: None,
            staged_has_scanline_fx: false,
            active_hblank_buf: 0,
            staged_hblank_buf: 0,
            staged_win0_x: None,
            staged_obj_pal_count: 0,
            staged_hofs: 0,
            staged_vofs: 0,
            staged_dirty_tileset_bits: [0; 32],
            staged_sprites: Vec::new(),
            active_oam_count: 0,
            gfx_cache_hand: 0,
        }
    }
}

const MODE0_OBJ_GFX_CACHE_FB_BASE: usize = 92_160; // 32 * 1,024 B = 32,768 B -> 92,160..124,928
const MODE0_POD_FB_BASE: usize = 124_928; // ~6.7 KiB POD arrays -> 124,928..135,168 <= 153,600 (`0 B` EWRAM heap!)

#[inline]
unsafe fn mode0_fb_pod_mut(fb_ptr: *mut FrameBuffer) -> &'static mut Mode0FbPod {
    const {
        assert!(MODE0_POD_FB_BASE + core::mem::size_of::<Mode0FbPod>() <= SCREEN_W * SCREEN_H * 4);
    }
    unsafe {
        let base = (*fb_ptr).data.as_mut_ptr().add(MODE0_POD_FB_BASE);
        debug_assert_eq!((base as usize) % core::mem::align_of::<Mode0FbPod>(), 0);
        &mut *(base as *mut Mode0FbPod)
    }
}

#[inline]
fn mode0_fb_obj_cache_slice(fb_data: &[u8], slot: usize, hw_len: usize) -> &[u16] {
    let byte_off = MODE0_OBJ_GFX_CACHE_FB_BASE + slot * 1024;
    let region = &fb_data[byte_off..byte_off + hw_len * 2];
    let (_pre, words, _post) = unsafe { region.align_to::<u16>() };
    words
}

#[inline]
fn mode0_fb_obj_cache_slice_mut(fb_data: &mut [u8], slot: usize, hw_len: usize) -> &mut [u16] {
    let byte_off = MODE0_OBJ_GFX_CACHE_FB_BASE + slot * 1024;
    let region = &mut fb_data[byte_off..byte_off + hw_len * 2];
    let (_pre, words, _post) = unsafe { region.align_to_mut::<u16>() };
    words
}

#[inline]
fn title_fb_palettes_mut(fb_data: &mut [u8]) -> (&mut [[u16; 16]; 16], &mut [u16; 16]) {
    let region = &mut fb_data[45_056..45_056 + (256 + 16) * 2];
    let (_pre, words, _post) = unsafe { region.align_to_mut::<u32>() };
    let hw = unsafe { core::slice::from_raw_parts_mut(words.as_mut_ptr() as *mut u16, 272) };
    let (bg, obj) = hw.split_at_mut(256);
    let bg_arr = unsafe { &mut *(bg.as_mut_ptr() as *mut [[u16; 16]; 16]) };
    (bg_arr, obj.try_into().unwrap())
}

#[inline]
fn title_fb_palettes_ptrs(fb_data: &[u8]) -> (*const u32, *const u32) {
    let region = &fb_data[45_056..45_056 + (256 + 16) * 2];
    let (_pre, words, _post) = unsafe { region.align_to::<u32>() };
    let base = words.as_ptr();
    unsafe { (base, base.add(128)) }
}

#[inline]
fn intro_fb_palettes_mut(fb_data: &mut [u8]) -> (&mut [[u16; 16]; 16], &mut [[u16; 16]; 16]) {
    let region = &mut fb_data[73_728..73_728 + 512 * 2];
    let (_pre, words, _post) = unsafe { region.align_to_mut::<u32>() };
    let hw = unsafe { core::slice::from_raw_parts_mut(words.as_mut_ptr() as *mut u16, 512) };
    let (bg, obj) = hw.split_at_mut(256);
    let bg_arr = unsafe { &mut *(bg.as_mut_ptr() as *mut [[u16; 16]; 16]) };
    let obj_arr = unsafe { &mut *(obj.as_mut_ptr() as *mut [[u16; 16]; 16]) };
    (bg_arr, obj_arr)
}

#[inline]
fn intro_fb_palettes_ptrs(fb_data: &[u8]) -> (*const u32, *const u32) {
    let region = &fb_data[73_728..73_728 + 512 * 2];
    let (_pre, words, _post) = unsafe { region.align_to::<u32>() };
    let base = words.as_ptr();
    unsafe { (base, base.add(128)) }
}

const HBLANK_FX_STRIDE: usize = 2688;

#[inline]
fn mode0_fb_hblank_fx_mut(fb_data: &mut [u8], buf_idx: u8) -> &mut GbaMode0ScanlineFx {
    debug_assert!(core::mem::size_of::<GbaMode0ScanlineFx>() <= HBLANK_FX_STRIDE);
    let base = 86016 + (usize::from(buf_idx & 1)) * HBLANK_FX_STRIDE;
    let region = &mut fb_data[base..base + HBLANK_FX_STRIDE];
    let (_prefix, words, _suffix) = unsafe { region.align_to_mut::<u32>() };
    unsafe { &mut *(words.as_mut_ptr() as *mut GbaMode0ScanlineFx) }
}

#[inline]
fn mode0_fb_hblank_fx_ref(fb_data: &[u8], buf_idx: u8) -> &GbaMode0ScanlineFx {
    let base = 86016 + (usize::from(buf_idx & 1)) * HBLANK_FX_STRIDE;
    let region = &fb_data[base..base + HBLANK_FX_STRIDE];
    let (_prefix, words, _suffix) = unsafe { region.align_to::<u32>() };
    unsafe { &*(words.as_ptr() as *const GbaMode0ScanlineFx) }
}

#[inline]
fn mode0_fb_bg0_slices(
    fb_data: &mut [u8],
) -> (&mut [u16; 1024], &mut [u16; MODE0_BG0_MAX_TILES * 16]) {
    let total_hw = 1024 + MODE0_BG0_MAX_TILES * 16;
    let region = &mut fb_data[73728..73728 + total_hw * 2];
    let (_prefix, words, _suffix) = unsafe { region.align_to_mut::<u32>() };
    let halfwords =
        unsafe { core::slice::from_raw_parts_mut(words.as_mut_ptr() as *mut u16, total_hw) };
    let (sb, tiles) = halfwords.split_at_mut(1024);
    (sb.try_into().unwrap(), tiles.try_into().unwrap())
}

#[inline]
fn mode0_fb_bg0_ptrs(fb_data: &[u8]) -> (*const u32, *const u32) {
    let total_hw = 1024 + MODE0_BG0_MAX_TILES * 16;
    let region = &fb_data[73728..73728 + total_hw * 2];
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
    loaded_pri_tileset: usize,
    loaded_sec_tileset: usize,
    mode0: Mode0Staging,
    mode0_pending_commit: bool,
    mode0_full_tileset_needed: bool,
    // Hardware Mode 0 Battle staging (allocated lazily ONLY during Mode0Battle, dropped on Overworld/Save):
    battle_mode0: Option<Box<GbaBattleMode0State>>,
    battle_pending_commit: bool,
    // Hardware Mode 0 TitleScreen staging (0 B extra heap; uses SHARED_MODE3_FB):
    title_pending_commit: bool,
    title_static_vram_needed: bool,
    title_bg_pltt_dirty: bool,
    title_obj_pltt_dirty: bool,
    title_oam_dirty: bool,
    title_active_hblank_buf: u8,
    title_staged_hblank_buf: u8,
    title_bg2_hofs: u16,
    title_flags: u8, // bit0=logo_shown, bit1=copy_lit, bit2=field_lit, bit3=lighten_bg1, bit4=slash_objwin
    title_win0: Option<(u8, u8, u8)>,
    title_last_pal_key: u64,
    title_last_oam_key: u64,
    // Hardware Mode 0 Opening Movie `Scene2` & `Scene3` staging (0 B extra heap; uses SHARED_MODE3_FB):
    intro_pending_commit: bool,
    intro_static_vram_needed: bool,
    intro_staged_identity: usize,
    intro_obj_vram_words: usize,
    intro_bg_pltt_dirty: bool,
    intro_obj_pltt_dirty: bool,
    intro_oam_dirty: bool,
    intro_last_pal_key: u64,
    intro_last_oam_key: u64,
    intro_dispcnt: u16,
    intro_bg1_cnt: u16,
    intro_bg2_cnt: u16,
    intro_bg3_cnt: u16,
    intro_bg1_hofs: u16,
    intro_bg1_vofs: u16,
    intro_bg2_hofs: u16,
    intro_bg2_vofs: u16,
    intro_bg3_hofs: u16,
    intro_bg3_vofs: u16,
    intro_win0h: u16,
    intro_win0v: u16,
    intro_win1h: u16,
    intro_win1v: u16,
    intro_winin: u16,
    intro_winout: u16,
    // Mode 3 per-scanline dirty checksums + static-frame skip key + underlay key + hardware BLDY:
    mode3_row_hashes: [u32; SCREEN_H],
    mode3_last_static_key: Option<u64>,
    mode3_last_underlay_key: Option<u64>,
    mode3_dirty_y: (u8, u8),
    mode3_dirty_x: (u8, u8),
    mode3_active_bld: (u16, u16),
    mode3_staged_bld: (u16, u16),
    mode3_bld_only_commit: bool,
    mode3_direct_bgr555: bool,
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
            loaded_pri_tileset: 0,
            loaded_sec_tileset: 0,
            mode0: Mode0Staging::new(),
            mode0_pending_commit: false,
            mode0_full_tileset_needed: true,
            battle_mode0: None,
            battle_pending_commit: false,
            title_pending_commit: false,
            title_static_vram_needed: true,
            title_bg_pltt_dirty: false,
            title_obj_pltt_dirty: false,
            title_oam_dirty: false,
            title_active_hblank_buf: 0,
            title_staged_hblank_buf: 0,
            title_bg2_hofs: 0,
            title_flags: 0,
            title_win0: None,
            title_last_pal_key: 0,
            title_last_oam_key: 0,
            intro_pending_commit: false,
            intro_static_vram_needed: true,
            intro_staged_identity: 0,
            intro_obj_vram_words: 0,
            intro_bg_pltt_dirty: false,
            intro_obj_pltt_dirty: false,
            intro_oam_dirty: false,
            intro_last_pal_key: 0,
            intro_last_oam_key: 0,
            intro_dispcnt: 0,
            intro_bg1_cnt: 0,
            intro_bg2_cnt: 0,
            intro_bg3_cnt: 0,
            intro_bg1_hofs: 0,
            intro_bg1_vofs: 0,
            intro_bg2_hofs: 0,
            intro_bg2_vofs: 0,
            intro_bg3_hofs: 0,
            intro_bg3_vofs: 0,
            intro_win0h: 0,
            intro_win0v: 0,
            intro_win1h: 0,
            intro_win1v: 0,
            intro_winin: 0,
            intro_winout: 0,
            mode3_row_hashes: [0; SCREEN_H],
            mode3_last_static_key: None,
            mode3_last_underlay_key: None,
            mode3_dirty_y: (0, SCREEN_H as u8),
            mode3_dirty_x: (0, SCREEN_W as u8),
            mode3_active_bld: (0, 0),
            mode3_staged_bld: (0, 0),
            mode3_bld_only_commit: false,
            mode3_direct_bgr555: false,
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
            || self.title_pending_commit
            || self.intro_pending_commit
            || self.battle_pending_commit
    }

    /// Render/stage the current frame (`draw` phase, executed before waiting for VBlank).
    pub fn prepare_frame(&mut self, root: &mut Root) {
        self.intro_pending_commit = false;
        if let Some(view) = root.gba_field_view() {
            self.battle_mode0 = None;
            release_mode3_framebuffer();
            self.mode3_last_static_key = None;
            self.mode3_last_underlay_key = None;
            self.mode3_active_bld = (0, 0);
            self.mode3_staged_bld = (0, 0);
            self.mode3_bld_only_commit = false;
            self.mode3_direct_bgr555 = false;
            self.stage_mode0_field(&view);
            firered_data::packed_rgba::release_gba_decode_ring();
            self.mode0_pending_commit = true;
            self.title_pending_commit = false;
            self.battle_pending_commit = false;
            self.mode3_pending_commit = false;
            self.mode0_frames = self.mode0_frames.wrapping_add(1);
            return;
        }

        if let Some(iview) = root.gba_intro_movie_view() {
            self.battle_mode0 = None;
            self.mode0.staged_sprites = Vec::new();
            release_mode3_framebuffer();
            self.mode3_last_static_key = None;
            self.mode3_last_underlay_key = None;
            self.mode3_active_bld = (0, 0);
            self.mode3_staged_bld = (0, 0);
            self.mode3_bld_only_commit = false;
            self.mode3_direct_bgr555 = false;
            self.stage_mode0_intro(&iview);
            firered_data::packed_rgba::release_gba_decode_ring();
            self.intro_pending_commit = true;
            self.title_pending_commit = false;
            self.mode0_pending_commit = false;
            self.battle_pending_commit = false;
            self.mode3_pending_commit = false;
            self.mode0_frames = self.mode0_frames.wrapping_add(1);
            return;
        }

        if let Some(tview) = root.gba_title_view() {
            self.battle_mode0 = None;
            self.mode0.staged_sprites = Vec::new();
            release_mode3_framebuffer();
            self.mode3_last_static_key = None;
            self.mode3_last_underlay_key = None;
            self.mode3_active_bld = (0, 0);
            self.mode3_staged_bld = (0, 0);
            self.mode3_bld_only_commit = false;
            self.mode3_direct_bgr555 = false;
            self.stage_mode0_title(&tview);
            firered_data::packed_rgba::release_gba_decode_ring();
            self.title_pending_commit = true;
            self.mode0_pending_commit = false;
            self.battle_pending_commit = false;
            self.mode3_pending_commit = false;
            self.mode0_frames = self.mode0_frames.wrapping_add(1);
            return;
        }

        if let Some(bview) = root.gba_battle_view() {
            self.mode0.staged_sprites = Vec::new();
            firered_data::packed_rgba::release_gba_decode_ring();
            if self.try_stage_mode0_battle(&bview) {
                release_mode3_framebuffer();
                self.mode3_last_static_key = None;
                self.mode3_last_underlay_key = None;
                self.mode3_active_bld = (0, 0);
                self.mode3_staged_bld = (0, 0);
                self.mode3_bld_only_commit = false;
                self.mode3_direct_bgr555 = false;
                self.battle_pending_commit = true;
                self.mode0_pending_commit = false;
                self.title_pending_commit = false;
                self.mode3_pending_commit = false;
                self.mode0_frames = self.mode0_frames.wrapping_add(1);
                return;
            }
        }

        // Tier 2: Mode 3 `240×160` software FrameBuffer -> hardware VRAM
        self.battle_mode0 = None;
        self.mode0.staged_sprites = Vec::new();
        self.battle_pending_commit = false;
        firered_data::packed_rgba::release_gba_decode_ring();
        if self.mode != VideoMode::Mode3Bitmap
            || MODE3_SCRATCH_INVALIDATED.swap(false, Ordering::Relaxed)
        {
            self.mode3_row_hashes = [0; SCREEN_H];
            self.mode3_last_static_key = None;
            self.mode3_last_underlay_key = None;
            self.mode3_active_bld = (0, 0);
            self.mode3_direct_bgr555 = false;
        }

        if let Some((base_key, to_white, evy)) = root.gba_mode3_hw_fade() {
            let evy_c = evy.min(16);
            let staged_bld = if evy_c == 0 {
                (0u16, 0u16)
            } else if to_white {
                (0x00A4u16, u16::from(evy_c))
            } else {
                (0x00E4u16, u16::from(evy_c))
            };
            self.mode3_staged_bld = staged_bld;
            let fade_ukey = root.gba_mode3_hw_fade_underlay_key();
            let underlay_matches_fade = match (self.mode3_last_underlay_key, fade_ukey) {
                (Some(lk), Some(fk)) => {
                    if lk == fk {
                        true
                    } else if (fk >> 48) == 0xAA11 && (lk >> 48) == 0xAA15 {
                        let target_page = (fk >> 16) & 7;
                        ((fk >> 24) & 0x3FF) == 0
                            && ((lk >> 40) & 7) == target_page
                            && ((lk >> 36) & 7) == target_page
                            && ((lk >> 24) & 0xFF) == 0
                            && ((lk >> 19) & 0x1F) == 0
                    } else if (fk >> 48) == 0xAA12 && (lk >> 48) == 0xAA18 {
                        let target_page = (fk >> 32) & 0xF;
                        let fk_cur = (fk >> 28) & 7;
                        let fk_r = (fk >> 45) & 7;
                        let fk_b = (fk >> 42) & 7;
                        let fk_er = (fk >> 39) & 7;
                        let fk_ey = (fk >> 36) & 7;
                        ((lk >> 40) & 0x1F) == 16
                            && ((lk >> 32) & 0xF) == target_page
                            && ((lk >> 36) & 7) == fk_cur
                            && ((lk >> 28) & 0xF) == fk_r
                            && ((lk >> 24) & 0xF) == fk_b
                            && ((lk >> 20) & 0xF) == fk_er
                            && ((lk >> 16) & 0xF) == fk_ey
                    } else {
                        false
                    }
                }
                _ => false,
            };
            let can_reuse_vram = evy_c >= 16
                || (self.mode == VideoMode::Mode3Bitmap
                    && ((base_key != 0
                        && (self.mode3_last_static_key == Some(base_key) || underlay_matches_fade))
                        || base_key == 0));
            if can_reuse_vram {
                if base_key == 0 && evy_c < 16 {
                    self.mode3_last_static_key = None;
                    self.mode3_last_underlay_key = None;
                } else if base_key != 0 && evy_c < 16 {
                    self.mode3_last_static_key = Some(base_key);
                }
                if self.mode != VideoMode::Mode3Bitmap || self.mode3_active_bld != staged_bld {
                    self.mode3_bld_only_commit = true;
                    self.mode3_pending_commit = true;
                } else {
                    self.mode3_bld_only_commit = false;
                    self.mode3_pending_commit = false;
                }
                self.mode0_pending_commit = false;
                self.title_pending_commit = false;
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
            if self.mode3_direct_bgr555 {
                self.mode3_direct_bgr555 = false;
                self.mode3_row_hashes = [0; SCREEN_H];
            }
            root.draw_gba_mode3_hw_fade_base(fb);
            firered_data::packed_rgba::release_gba_decode_ring();
            self.mode3_dirty_y = (0, SCREEN_H as u8);
            self.mode3_dirty_x = (0, SCREEN_W as u8);
            self.mode3_last_static_key = (base_key != 0).then_some(base_key);
            self.mode3_last_underlay_key = root.gba_mode3_hw_fade_underlay_key();
            self.mode3_bld_only_commit = false;
            self.mode3_pending_commit = true;
            self.mode0_pending_commit = false;
            self.title_pending_commit = false;
            self.mode3_frames = self.mode3_frames.wrapping_add(1);
            return;
        }

        self.mode3_staged_bld = (0, 0);
        let static_key = root.static_mode3_frame_key();
        if self.mode == VideoMode::Mode3Bitmap
            && static_key.is_some()
            && static_key == self.mode3_last_static_key
        {
            if self.mode3_active_bld != (0, 0) {
                self.mode3_bld_only_commit = true;
                self.mode3_pending_commit = true;
            } else {
                self.mode3_bld_only_commit = false;
                self.mode3_pending_commit = false;
            }
            self.mode0_pending_commit = false;
            self.title_pending_commit = false;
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
        let force_bgr_clear = self.mode != VideoMode::Mode3Bitmap || !self.mode3_direct_bgr555;
        if let Some((y0, y1)) = root.try_draw_gba_mode3_bgr555(&mut fb.data, force_bgr_clear) {
            firered_data::packed_rgba::release_gba_decode_ring();
            self.mode3_direct_bgr555 = true;
            self.mode3_dirty_y = (y0, y1);
            self.mode3_dirty_x = (0, SCREEN_W as u8);
            self.mode3_last_static_key = static_key;
            self.mode3_last_underlay_key = None;
            self.mode3_bld_only_commit = false;
            self.mode3_pending_commit = true;
            self.mode0_pending_commit = false;
            self.title_pending_commit = false;
            self.mode3_frames = self.mode3_frames.wrapping_add(1);
            return;
        }
        if self.mode3_direct_bgr555 {
            self.mode3_direct_bgr555 = false;
            self.mode3_row_hashes = [0; SCREEN_H];
            self.mode3_last_underlay_key = None;
        }
        let prev_underlay = self.mode3_last_underlay_key;
        let underlay_key = if self.mode == VideoMode::Mode3Bitmap {
            root.try_draw_mode3_incremental(fb, prev_underlay)
        } else {
            None
        };
        if let Some(ukey) = underlay_key {
            self.mode3_dirty_y = if (ukey >> 56) == 0xA9 {
                if (ukey & 0x8) == 0 {
                    (112, SCREEN_H as u8)
                } else if (ukey & 0x10) != 0 {
                    (16, 115)
                } else {
                    (16, SCREEN_H as u8)
                }
            } else if (ukey >> 48) == 0x7171 || (ukey >> 52) == 0xAA1 {
                (((ukey >> 8) & 0xFF) as u8, (ukey & 0xFF) as u8)
            } else if (ukey >> 48) == 0xD9F0 && (ukey & 1) == 0 {
                (112, SCREEN_H as u8)
            } else if (ukey >> 60) == 0xB {
                if let Some(prev) = prev_underlay.filter(|p| (*p >> 60) == 0xB) {
                    const BANDS: [(u8, u8); 4] = [(0, 48), (48, 68), (68, 112), (112, SCREEN_H as u8)];
                    let force_top = ((ukey >> 45) & 0x7FFF) == 0x7FFF;
                    let diff = ukey ^ prev;
                    let d = [
                        force_top || ((diff >> 45) & 0x7FFF) != 0,
                        force_top || ((diff >> 30) & 0x7FFF) != 0,
                        force_top || ((diff >> 15) & 0x7FFF) != 0,
                        (diff & 0x7FFF) != 0,
                    ];
                    let first = d.iter().position(|&b| b);
                    let last = d.iter().rposition(|&b| b);
                    match (first, last) {
                        (Some(f), Some(l)) => (BANDS[f].0, BANDS[l].1),
                        _ => (0, 0),
                    }
                } else {
                    (0, SCREEN_H as u8)
                }
            } else {
                (0, SCREEN_H as u8)
            };
            self.mode3_dirty_x = if (ukey >> 56) == 0xA9 && (ukey & 0x18) == 0x18 {
                (72, 228)
            } else if (ukey >> 48) == 0xAA11 {
                (224, 240)
            } else if (ukey >> 48) == 0xAA12 && ((ukey >> 31) & 1) != 0 {
                (0, 36)
            } else if (ukey >> 48) == 0xAA12 && ((ukey >> 27) & 1) != 0 {
                (220, 240)
            } else if (ukey >> 48) == 0xAA15 && ((ukey >> 45) & 1) != 0 {
                (224, 240)
            } else if (ukey >> 48) == 0xAA15 && ((ukey >> 46) & 1) != 0 {
                (8, 224)
            } else if (ukey >> 48) == 0xAA16 && (ukey & 0xFFFF) == 0x1080 {
                let min_off = ((ukey >> 32) & 0xFF) as u8;
                let max_off = ((ukey >> 16) & 0xFF) as u8;
                (
                    72u8.saturating_add(min_off),
                    (168u16 + u16::from(max_off)).min(SCREEN_W as u16) as u8,
                )
            } else if (ukey >> 48) == 0xAA14 && (ukey & 0xFFFF) == 0x1070 {
                (84, 156)
            } else if (ukey >> 48) == 0xAA17 && ((ukey >> 16) & 1) != 0 {
                (32, 168)
            } else if (ukey >> 48) == 0xAA17 && ((ukey >> 17) & 1) != 0 {
                (16, 224)
            } else if (ukey >> 48) == 0xAA10 {
                match (ukey >> 46) & 3 {
                    1 => (184, 232),
                    2 => (24, 176),
                    3 => (24, 188),
                    _ => (24, 232),
                }
            } else if (ukey >> 48) == 0xAA18 && ((ukey >> 47) & 1) != 0 {
                (220, 240)
            } else if (ukey >> 48) == 0xAA18 && ((ukey >> 46) & 1) != 0 {
                (0, 36)
            } else if (ukey >> 48) == 0xAA18 && ((ukey >> 45) & 1) != 0 {
                (8, 232)
            } else {
                (0, SCREEN_W as u8)
            };
            self.mode3_last_underlay_key = Some(ukey);
        } else {
            root.draw_frame(fb);
            self.mode3_dirty_y = (0, SCREEN_H as u8);
            self.mode3_dirty_x = (0, SCREEN_W as u8);
            self.mode3_last_underlay_key = root.mode3_underlay_key();
        }
        firered_data::packed_rgba::release_gba_decode_ring();
        self.mode3_last_static_key = static_key;
        self.mode3_bld_only_commit = false;
        self.mode3_pending_commit = true;
        self.mode0_pending_commit = false;
        self.title_pending_commit = false;
        self.battle_pending_commit = false;
        self.mode3_frames = self.mode3_frames.wrapping_add(1);
    }

    /// Commit staged PPU registers / VRAM transfers immediately inside VBlank!
    pub fn commit_vblank(&mut self, root: &Root) {
        if self.mode0_pending_commit {
            if let Some(map) = root.current_field_map() {
                self.commit_mode0_vblank(map);
            }
            self.mode0_pending_commit = false;
        } else if self.title_pending_commit {
            self.commit_title_mode0_vblank();
            self.title_pending_commit = false;
        } else if self.intro_pending_commit {
            self.commit_intro_mode0_vblank();
            self.intro_pending_commit = false;
        } else if self.battle_pending_commit {
            self.commit_battle_mode0_vblank();
            self.battle_pending_commit = false;
        } else if self.mode3_pending_commit {
            self.commit_mode3_vblank();
            self.mode3_pending_commit = false;
        }
    }

    fn stage_mode0_intro(&mut self, view: &GbaIntroMovieView<'_>) {
        let reset = self.mode != VideoMode::Mode0Intro
            || self.loaded_map_identity != view.vram_identity
            || MODE3_SCRATCH_INVALIDATED.swap(false, Ordering::Relaxed);
        let mut guard = SHARED_MODE3_FB.lock().expect("mode3 fb lock");
        let scratch_fb = guard.get_or_insert_with(|| {
            Box::new(FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::BLACK,
            ))
        });
        if reset {
            view.build_static_vram(&mut scratch_fb.data);
            self.intro_static_vram_needed = true;
            self.intro_staged_identity = view.vram_identity;
            self.intro_obj_vram_words = view.obj_vram_words;
            self.intro_last_pal_key = 0;
            self.intro_last_oam_key = 0;
        }
        if reset || self.intro_last_pal_key != view.pal_key {
            let (bg_pltt, obj_pltt) = intro_fb_palettes_mut(&mut scratch_fb.data);
            view.fill_palettes(bg_pltt, obj_pltt);
            self.intro_bg_pltt_dirty = true;
            self.intro_obj_pltt_dirty = true;
            self.intro_last_pal_key = view.pal_key;
        }
        if reset || self.intro_last_oam_key != view.oam_key {
            let (_, _, _, staged_oam) = mode0_fb_staging_slices(&mut scratch_fb.data);
            view.fill_oam(staged_oam);
            self.intro_oam_dirty = true;
            self.intro_last_oam_key = view.oam_key;
        }
        self.intro_dispcnt = view.dispcnt;
        self.intro_bg1_cnt = view.bg1_cnt;
        self.intro_bg2_cnt = view.bg2_cnt;
        self.intro_bg3_cnt = view.bg3_cnt;
        self.intro_bg1_hofs = view.bg1_hofs;
        self.intro_bg1_vofs = view.bg1_vofs;
        self.intro_bg2_hofs = view.bg2_hofs;
        self.intro_bg2_vofs = view.bg2_vofs;
        self.intro_bg3_hofs = view.bg3_hofs;
        self.intro_bg3_vofs = view.bg3_vofs;
        self.intro_win0h = view.win0h;
        self.intro_win0v = view.win0v;
        self.intro_win1h = view.win1h;
        self.intro_win1v = view.win1v;
        self.intro_winin = view.winin;
        self.intro_winout = view.winout;
    }

    fn commit_intro_mode0_vblank(&mut self) {
        let guard = SHARED_MODE3_FB.lock().expect("mode3 fb lock");
        let Some(fb) = guard.as_ref() else {
            return;
        };
        let (_, _, _, oam_ptr) = mode0_fb_staging_ptrs(&fb.data);
        let (bg_pal_ptr, obj_pal_ptr) = intro_fb_palettes_ptrs(&fb.data);
        unsafe {
            core::ptr::write_volatile(REG_DMA0CNT, 0);
            core::ptr::write_volatile(REG_DMA3CNT, 0);
            let entering = self.mode != VideoMode::Mode0Intro;
            if entering {
                self.mode = VideoMode::Mode0Intro;
                self.loaded_pri_tileset = 0;
                self.loaded_sec_tileset = 0;
                core::ptr::write_volatile(REG_MOSAIC, 0);
                core::ptr::write_volatile(REG_BLDCNT, 0);
                core::ptr::write_volatile(REG_BLDALPHA, 0);
                core::ptr::write_volatile(REG_BLDY, 0);
            }
            if self.intro_static_vram_needed
                || self.loaded_map_identity != self.intro_staged_identity
            {
                let (_pre, words, _post) = fb.data[..64_512].align_to::<u32>();
                let base = words.as_ptr();
                dma3_copy_u32(base, VRAM_BASE as *mut u32, 8192); // CB0 (16 KiB) + CB1 (16 KiB)
                dma3_copy_u32(base.add(8192), VRAM_SB27 as *mut u32, 2560); // SB27..SB31 (10 KiB)
                if self.intro_obj_vram_words > 0 {
                    dma3_copy_u32(
                        base.add(10_752),
                        OBJ_VRAM_BASE as *mut u32,
                        self.intro_obj_vram_words.min(5376),
                    );
                }
                self.loaded_map_identity = self.intro_staged_identity;
                self.intro_static_vram_needed = false;
            }
            if entering || self.intro_bg_pltt_dirty {
                dma3_copy_u32(bg_pal_ptr, BG_PLTT_BASE as *mut u32, 128);
                self.intro_bg_pltt_dirty = false;
            }
            if entering || self.intro_obj_pltt_dirty {
                dma3_copy_u32(obj_pal_ptr, OBJ_PLTT_BASE as *mut u32, 40); // 5 OBJ palette banks
                self.intro_obj_pltt_dirty = false;
            }
            if entering || self.intro_oam_dirty {
                dma3_copy_u32(oam_ptr, OAM_BASE as *mut u32, 256);
                self.intro_oam_dirty = false;
            }

            core::ptr::write_volatile(REG_BG1CNT, self.intro_bg1_cnt);
            core::ptr::write_volatile(REG_BG2CNT, self.intro_bg2_cnt);
            core::ptr::write_volatile(REG_BG3CNT, self.intro_bg3_cnt);
            core::ptr::write_volatile(REG_BG1HOFS, self.intro_bg1_hofs);
            core::ptr::write_volatile(REG_BG1VOFS, self.intro_bg1_vofs);
            core::ptr::write_volatile(REG_BG2HOFS, self.intro_bg2_hofs);
            core::ptr::write_volatile(REG_BG2VOFS, self.intro_bg2_vofs);
            core::ptr::write_volatile(REG_BG3HOFS, self.intro_bg3_hofs);
            core::ptr::write_volatile(REG_BG3VOFS, self.intro_bg3_vofs);
            core::ptr::write_volatile(REG_WIN0H, self.intro_win0h);
            core::ptr::write_volatile(REG_WIN0V, self.intro_win0v);
            core::ptr::write_volatile(REG_WIN1H, self.intro_win1h);
            core::ptr::write_volatile(REG_WIN1V, self.intro_win1v);
            core::ptr::write_volatile(REG_WININ, self.intro_winin);
            core::ptr::write_volatile(REG_WINOUT, self.intro_winout);
            core::ptr::write_volatile(REG_DISPCNT, self.intro_dispcnt);
        }
    }

    fn try_stage_mode0_battle(&mut self, view: &GbaBattleView<'_>) -> bool {
        let force_reset = self.mode != VideoMode::Mode0Battle
            || self.loaded_map_identity != BATTLE_MODE0_IDENTITY
            || self.battle_mode0.is_none()
            || MODE3_SCRATCH_INVALIDATED.swap(false, Ordering::Relaxed);
        let bs = self
            .battle_mode0
            .get_or_insert_with(|| Box::new(GbaBattleMode0State::default()));
        let mut guard = SHARED_MODE3_FB.lock().expect("mode3 fb lock");
        let scratch_fb = guard.get_or_insert_with(|| {
            Box::new(FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::BLACK,
            ))
        });
        view.try_stage(bs, scratch_fb, force_reset)
    }

    fn commit_battle_mode0_vblank(&mut self) {
        let Some(bs) = self.battle_mode0.as_mut() else {
            return;
        };
        let guard = SHARED_MODE3_FB.lock().expect("mode3 fb lock");
        let Some(fb) = guard.as_ref() else {
            return;
        };
        let (_pre, fb_words, _post) = unsafe { fb.data.align_to::<u32>() };
        let base = fb_words.as_ptr();
        unsafe {
            core::ptr::write_volatile(REG_DMA0CNT, 0);
            core::ptr::write_volatile(REG_DMA3CNT, 0);
            let entering = self.mode != VideoMode::Mode0Battle
                || self.loaded_map_identity != BATTLE_MODE0_IDENTITY;
            if entering {
                self.mode = VideoMode::Mode0Battle;
                self.loaded_map_identity = BATTLE_MODE0_IDENTITY;
                self.loaded_pri_tileset = 0;
                self.loaded_sec_tileset = 0;
                core::ptr::write_volatile(REG_BG0CNT, 0x1F88); // Prio 0, CB 2, 8bpp, SB 31
                core::ptr::write_volatile(REG_BG3CNT, 0x1E83); // Prio 3, CB 0, 8bpp, SB 30
                core::ptr::write_volatile(REG_MOSAIC, 0);
            }
            if entering || bs.bg0_sb_init_needed {
                let zero_tile = [0u32; 16];
                dma3_copy_u32(zero_tile.as_ptr(), VRAM_CB2_BG0 as *mut u32, 16);
                // Zero-stack direct 32-bit VRAM screenblock init (`-2,048 B` IWRAM stack!):
                let sb31_vram = VRAM_SB31_BG0 as *mut u32;
                for i in 0..512usize {
                    core::ptr::write_volatile(sb31_vram.add(i), 0);
                }
                for ty in 0..6usize {
                    let row_ptr = sb31_vram.add((14 + ty) * 16);
                    let base_tile = (1 + ty * 30) as u32;
                    for pair in 0..15usize {
                        let t0 = base_tile + (pair * 2) as u32;
                        core::ptr::write_volatile(row_ptr.add(pair), t0 | ((t0 + 1) << 16));
                    }
                }
                if bs.bg0_lvlbox_shown {
                    for dy in 0..7usize {
                        let row_ptr = sb31_vram.add((7 + dy) * 16 + 9);
                        let base_tile = (181 + dy * 12) as u32;
                        for pair in 0..6usize {
                            let t0 = base_tile + (pair * 2) as u32;
                            core::ptr::write_volatile(row_ptr.add(pair), t0 | ((t0 + 1) << 16));
                        }
                    }
                }
                bs.bg0_sb_init_needed = false;
            }
            if bs.bg3_tiles_words > 0 {
                dma3_copy_u32(base, VRAM_SB30_BG3 as *mut u32, 512);
                dma3_copy_u32(
                    base.add(512),
                    VRAM_BASE as *mut u32,
                    usize::from(bs.bg3_tiles_words),
                );
                bs.bg3_tiles_words = 0;
            }
            if bs.bg0_tiles_dirty {
                dma3_copy_u32(
                    base.add(107_520 / 4),
                    (VRAM_CB2_BG0 + 64) as *mut u32,
                    11_520 / 4,
                );
                bs.bg0_tiles_dirty = false;
            }
            if bs.bg0_lvlbox_tiles_dirty {
                dma3_copy_u32(
                    base.add(146_432 / 4),
                    (VRAM_CB2_BG0 + 181 * 64) as *mut u32,
                    5_376 / 4,
                );
                bs.bg0_lvlbox_tiles_dirty = false;
            }
            if bs.enemy_pic_dirty {
                dma3_copy_u32(base.add(119_040 / 4), OBJ_VRAM_BASE as *mut u32, 1024);
                bs.enemy_pic_dirty = false;
            }
            if bs.player_pic_dirty {
                dma3_copy_u32(
                    base.add(123_136 / 4),
                    (OBJ_VRAM_BASE + 0x1000) as *mut u32,
                    1024,
                );
                bs.player_pic_dirty = false;
            }
            if bs.enemy_hb_dirty {
                dma3_copy_u32(
                    base.add(127_232 / 4),
                    (OBJ_VRAM_BASE + 0x2000) as *mut u32,
                    1024,
                );
                bs.enemy_hb_dirty = false;
            }
            if bs.player_hb_dirty {
                dma3_copy_u32(
                    base.add(131_328 / 4),
                    (OBJ_VRAM_BASE + 0x3000) as *mut u32,
                    2048,
                );
                bs.player_hb_dirty = false;
            }
            if bs.vfx_tiles_words > 0 {
                dma3_copy_u32(
                    base.add(139_520 / 4),
                    (OBJ_VRAM_BASE + 0x5000) as *mut u32,
                    usize::from(bs.vfx_tiles_words),
                );
                bs.vfx_tiles_words = 0;
            }
            if entering || bs.bg_pltt_dirty {
                dma3_copy_u32(
                    bs.staged_bg_pltt.as_ptr() as *const u32,
                    BG_PLTT_BASE as *mut u32,
                    128,
                );
                bs.bg_pltt_dirty = false;
            }
            if entering || bs.obj_pltt_dirty {
                dma3_copy_u32(
                    bs.staged_obj_pltt.as_ptr() as *const u32,
                    OBJ_PLTT_BASE as *mut u32,
                    128,
                );
                bs.obj_pltt_dirty = false;
            }
            if entering || bs.oam_dirty {
                dma3_copy_u32(base.add(151_808 / 4), OAM_BASE as *mut u32, 256);
                bs.oam_dirty = false;
            }
            core::ptr::write_volatile(REG_BG0HOFS, 0);
            core::ptr::write_volatile(REG_BG0VOFS, 0);
            core::ptr::write_volatile(REG_BG3HOFS, bs.bg3_hofs);
            core::ptr::write_volatile(REG_BG3VOFS, bs.bg3_vofs);
            if let Some((bldcnt, bldalpha, bldy)) = bs.bld {
                core::ptr::write_volatile(REG_BLDCNT, bldcnt);
                core::ptr::write_volatile(REG_BLDALPHA, bldalpha);
                core::ptr::write_volatile(REG_BLDY, bldy);
            } else {
                core::ptr::write_volatile(REG_BLDCNT, 0);
                core::ptr::write_volatile(REG_BLDALPHA, 0);
                core::ptr::write_volatile(REG_BLDY, 0);
            }
            // Mode 0 (`0`) | 1D OBJ (`0x0040`) | BG0 (`0x0100`) | BG3 (`0x0800`) | OBJ (`0x1000`)
            core::ptr::write_volatile(REG_DISPCNT, 0x1940);
        }
    }

    fn stage_mode0_title(&mut self, view: &GbaTitleView<'_>) {
        let reset = self.mode != VideoMode::Mode0Title
            || self.loaded_map_identity != TITLE_MODE0_IDENTITY
            || MODE3_SCRATCH_INVALIDATED.swap(false, Ordering::Relaxed);
        let mut guard = SHARED_MODE3_FB.lock().expect("mode3 fb lock");
        let scratch_fb = guard.get_or_insert_with(|| {
            Box::new(FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::BLACK,
            ))
        });
        if reset {
            let (_pre, words, _post) = unsafe { scratch_fb.data[..45056].align_to_mut::<u32>() };
            GbaTitleView::build_static_vram(words);
            self.title_static_vram_needed = true;
            self.title_last_pal_key = 0;
            self.title_last_oam_key = 0;
        }
        if reset || self.title_last_pal_key != view.pal_key {
            let (staged_bg_pltt, staged_obj_pltt0) = title_fb_palettes_mut(&mut scratch_fb.data);
            view.fill_palettes(staged_bg_pltt, staged_obj_pltt0);
            self.title_bg_pltt_dirty = true;
            self.title_obj_pltt_dirty = true;
            self.title_last_pal_key = view.pal_key;
        }
        if reset || self.title_last_oam_key != view.oam_key {
            let (_, _, _, staged_oam) = mode0_fb_staging_slices(&mut scratch_fb.data);
            view.fill_oam(staged_oam);
            self.title_oam_dirty = true;
            self.title_last_oam_key = view.oam_key;
        }
        if view.lighten_bg1 {
            let back_buf = self.title_active_hblank_buf ^ 1;
            let fx = mode0_fb_hblank_fx_mut(&mut scratch_fb.data, back_buf);
            fx.dma0_mode = 3;
            fx.dma3_mode = 0;
            view.fill_scanlines(&mut fx.dma0_table);
            self.title_staged_hblank_buf = back_buf;
        }
        self.title_bg2_hofs = view.bg2_hofs;
        self.title_flags = u8::from(view.logo_shown)
            | (u8::from(view.copy_lit) << 1)
            | (u8::from(view.field_lit) << 2)
            | (u8::from(view.lighten_bg1) << 3)
            | (u8::from(view.slash_objwin.is_some()) << 4);
        self.title_win0 = view.win0;
    }

    fn commit_title_mode0_vblank(&mut self) {
        let guard = SHARED_MODE3_FB.lock().expect("mode3 fb lock");
        let Some(fb) = guard.as_ref() else {
            return;
        };
        let (_, _, _, oam_ptr) = mode0_fb_staging_ptrs(&fb.data);
        let (bg_pal_ptr, obj_pal_ptr) = title_fb_palettes_ptrs(&fb.data);
        unsafe {
            core::ptr::write_volatile(REG_DMA0CNT, 0);
            core::ptr::write_volatile(REG_DMA3CNT, 0);
            let entering = self.mode != VideoMode::Mode0Title;
            if entering {
                self.mode = VideoMode::Mode0Title;
                self.loaded_pri_tileset = 0;
                self.loaded_sec_tileset = 0;
                core::ptr::write_volatile(REG_BG0CNT, 0x1F80); // Prio 0, CB 0, 8bpp, SB 31
                core::ptr::write_volatile(REG_BG1CNT, 0x1C05); // Prio 1, CB 1, 4bpp, SB 28
                core::ptr::write_volatile(REG_BG2CNT, 0x1D06); // Prio 2, CB 1, 4bpp, SB 29
                core::ptr::write_volatile(REG_BG3CNT, 0x1E07); // Prio 3, CB 1, 4bpp, SB 30
                core::ptr::write_volatile(REG_MOSAIC, 0);
            }
            if self.title_static_vram_needed || self.loaded_map_identity != TITLE_MODE0_IDENTITY {
                let (_pre, words, _post) = fb.data[..45056].align_to::<u32>();
                let base = words.as_ptr();
                dma3_copy_u32(base, VRAM_BASE as *mut u32, 8192); // CB0 (16 KiB) + CB1 (16 KiB)
                dma3_copy_u32(base.add(8192), VRAM_SB28_BG1 as *mut u32, 2048); // SB28..SB31 (8 KiB)
                dma3_copy_u32(base.add(10240), OBJ_VRAM_BASE as *mut u32, 1024); // OBJ tiles 0..128 (4 KiB)
                self.loaded_map_identity = TITLE_MODE0_IDENTITY;
                self.title_static_vram_needed = false;
            }
            if entering || self.title_bg_pltt_dirty {
                dma3_copy_u32(bg_pal_ptr, BG_PLTT_BASE as *mut u32, 128);
                self.title_bg_pltt_dirty = false;
            }
            if entering || self.title_obj_pltt_dirty {
                dma3_copy_u32(obj_pal_ptr, OBJ_PLTT_BASE as *mut u32, 8);
                self.title_obj_pltt_dirty = false;
            }
            if entering || self.title_oam_dirty {
                dma3_copy_u32(oam_ptr, OAM_BASE as *mut u32, 256);
                self.title_oam_dirty = false;
            }

            core::ptr::write_volatile(REG_BG0HOFS, 0);
            core::ptr::write_volatile(REG_BG0VOFS, 0);
            core::ptr::write_volatile(REG_BG1HOFS, 0);
            core::ptr::write_volatile(REG_BG1VOFS, 0);
            core::ptr::write_volatile(REG_BG2HOFS, self.title_bg2_hofs);
            core::ptr::write_volatile(REG_BG2VOFS, 0);
            core::ptr::write_volatile(REG_BG3HOFS, 0);
            core::ptr::write_volatile(REG_BG3VOFS, 0);

            let logo_shown = (self.title_flags & 1) != 0;
            let copy_lit = (self.title_flags & 2) != 0;
            let field_lit = (self.title_flags & 4) != 0;
            let lighten_bg1 = (self.title_flags & 8) != 0;
            let slash_on = (self.title_flags & 16) != 0;

            let mut dispcnt: u16 = 0x1240; // Mode 0 | 1D OBJ | BG1 | OBJ
            if logo_shown {
                dispcnt |= DISPCNT_BG0_BIT;
            }
            if copy_lit {
                dispcnt |= 0x0400; // BG2
            }
            if field_lit {
                dispcnt |= 0x0800; // BG3
            }

            if lighten_bg1 {
                core::ptr::write_volatile(REG_BLDCNT, 0x0082); // TGT1_BG1 | LIGHTEN
                core::ptr::write_volatile(REG_BLDALPHA, 0);
                self.title_active_hblank_buf = self.title_staged_hblank_buf;
                let fx = mode0_fb_hblank_fx_ref(&fb.data, self.title_active_hblank_buf);
                core::ptr::write_volatile(REG_BLDY, fx.dma0_table[0]);
                core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
                core::ptr::write_volatile(REG_DMA0SAD, fx.dma0_table.as_ptr().add(1) as u32);
                core::ptr::write_volatile(REG_DMA0DAD, REG_BLDY as u32);
                core::ptr::write_volatile(REG_DMA0CNT, DMA_HBLANK_16BIT_FIXED);
            } else {
                if slash_on {
                    core::ptr::write_volatile(REG_BLDCNT, 0x0081); // TGT1_BG0 | LIGHTEN
                    core::ptr::write_volatile(REG_BLDALPHA, 0);
                    core::ptr::write_volatile(REG_BLDY, 13);
                    dispcnt |= 0x8000; // OBJWIN_ON
                } else {
                    core::ptr::write_volatile(REG_BLDCNT, 0);
                    core::ptr::write_volatile(REG_BLDALPHA, 0);
                    core::ptr::write_volatile(REG_BLDY, 0);
                }

                let winout_low: u16 = if let Some((l, r, out_bg_bits)) = self.title_win0 {
                    dispcnt |= DISPCNT_WIN0_BIT;
                    core::ptr::write_volatile(REG_WIN0H, (u16::from(l) << 8) | u16::from(r));
                    core::ptr::write_volatile(REG_WIN0V, SCREEN_H as u16);
                    core::ptr::write_volatile(REG_WININ, 0x001F);
                    u16::from(out_bg_bits & 0x0F) | 0x0010
                } else {
                    core::ptr::write_volatile(REG_WININ, 0x001F);
                    0x001F
                };
                if slash_on {
                    core::ptr::write_volatile(REG_WINOUT, winout_low | 0x3F00);
                } else if self.title_win0.is_some() {
                    core::ptr::write_volatile(REG_WINOUT, winout_low);
                }
            }

            core::ptr::write_volatile(REG_DISPCNT, dispcnt);
        }
    }

    fn stage_mode0_field(&mut self, view: &GbaFieldView<'_>) {
        let reset_cache = self.mode != VideoMode::Mode0Field
            || self.loaded_map_identity != view.map_identity
            || MODE3_SCRATCH_INVALIDATED.swap(false, Ordering::Relaxed);
        if reset_cache {
            self.mode0_full_tileset_needed = true;
        }
        let s = &mut self.mode0;
        let mut guard = SHARED_MODE3_FB.lock().expect("mode3 fb lock");
        let scratch_fb = guard.get_or_insert_with(|| {
            Box::new(FrameBuffer::new(
                RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::BLACK,
            ))
        });
        let fb_ptr: *mut FrameBuffer = &mut **scratch_fb;
        let pod = unsafe { mode0_fb_pod_mut(fb_ptr) };

        s.staged_map_identity = view.map_identity;
        let newly_dirty = view.take_dirty_tileset_bits();
        for (dst, src) in s
            .staged_dirty_tileset_bits
            .iter_mut()
            .zip(newly_dirty.iter())
        {
            *dst |= *src;
        }
        if reset_cache {
            pod.reset();
            s.gfx_cache_hand = 0;
            s.last_unfaded_bg_pal_key = 0;
            s.last_pal_key = 0;
            s.last_sb_key = None;
            s.last_sprites_gfx_key = 0;
            s.last_sprites_geom_key = None;
            s.last_sprites_key = None;
            s.last_bg0_gen = 0;
            s.staged_obj_pal_count = 0;
            s.active_oam_count = 0;
            s.bg_pltt_dirty = true;
            s.obj_pltt_dirty = true;
            s.sb_dirty = true;
            s.oam_dirty = true;
            s.oam_pos_only_dirty = false;
            s.bg0_tiles_dirty = 0;
            s.bg0_enabled = false;
        }
        if s.last_pal_key != view.pal_cache_key || reset_cache {
            if !reset_cache && s.last_unfaded_bg_pal_key == view.unfaded_pal_cache_key {
                view.reblend_bg_palettes(&pod.staged_unfaded_bg_pltt, &mut pod.staged_bg_pltt);
            } else {
                view.fill_bg_palettes_with_unfaded(
                    &mut pod.staged_unfaded_bg_pltt,
                    &mut pod.staged_bg_pltt,
                );
                s.last_unfaded_bg_pal_key = view.unfaded_pal_cache_key;
            }
            s.last_pal_key = view.pal_cache_key;
            s.bg_pltt_dirty = true;
        }
        let prev_mosaic_on = s.staged_mosaic > 0;
        s.staged_hofs = (view.cam_x & 0xFF) as u16;
        s.staged_vofs = (view.cam_y & 0xFF) as u16;
        s.staged_bg0_vofs = view.bg0_vofs;
        s.staged_mosaic = view.mosaic;
        s.staged_bld = view.bld;
        s.staged_has_scanline_fx = view.has_scanline_fx;
        s.staged_win0_x = view.win0_x;

        if view.has_scanline_fx {
            let back_buf = s.active_hblank_buf ^ 1;
            let fx = unsafe { mode0_fb_hblank_fx_mut(&mut (*fb_ptr).data, back_buf) };
            view.fill_scanline_fx(fx);
            s.staged_hblank_buf = back_buf;
        }

        let mosaic_toggled = prev_mosaic_on != (s.staged_mosaic > 0);
        let geom_changed = reset_cache
            || mosaic_toggled
            || s.last_sprites_geom_key != Some(view.sprites_geom_key);
        let fade_only_sprites =
            !geom_changed && s.last_sprites_key != Some(view.sprites_cache_key);
        let mut need_full_oam_build = false;
        if geom_changed {
            let gfx_key = view.compute_sprites_gfx_key();
            let can_try_pos_only = !reset_cache
                && !mosaic_toggled
                && gfx_key != 0
                && s.last_sprites_gfx_key == gfx_key
                && s.active_oam_count > 0;
            let mut oam_perm = None;
            let did_pos_only = if can_try_pos_only {
                let (_, _, _, staged_oam) =
                    unsafe { mode0_fb_staging_slices(&mut (*fb_ptr).data) };
                view.try_update_oam_positions(
                    &mut pod.active_oam_slots[..s.active_oam_count],
                    staged_oam,
                    &mut oam_perm,
                )
            } else {
                false
            };
            if did_pos_only {
                if let Some(perm) = oam_perm {
                    let old_vram = pod.vram_slots;
                    for new_i in 0..s.active_oam_count {
                        pod.vram_slots[new_i] = old_vram[perm[new_i] as usize];
                    }
                }
                s.last_sprites_geom_key = Some(view.sprites_geom_key);
                if s.last_sprites_key != Some(view.sprites_cache_key) {
                    let n = s.staged_obj_pal_count;
                    view.reblend_obj_palettes(
                        &pod.staged_unfaded_obj_pltt[..n],
                        &mut pod.staged_obj_pltt[..n],
                    );
                    s.last_sprites_key = Some(view.sprites_cache_key);
                    s.obj_pltt_dirty = true;
                }
                s.oam_pos_only_dirty = true;
            } else {
                need_full_oam_build = true;
                let gfx_cache_ref = &pod.gfx_cache;
                view.collect_sprites(
                    &mut s.staged_sprites,
                    unsafe { &mut *fb_ptr },
                    |need_tiles, key| {
                        if key != 0 {
                            for c in gfx_cache_ref {
                                if c.cache_key == key && c.tile_count == need_tiles {
                                    return Some(c.unfaded_palette);
                                }
                            }
                        }
                        None
                    },
                );
                for sp in &mut s.staged_sprites {
                    if sp.cache_key == 0 || sp.tiles_4bpp.is_empty() {
                        continue;
                    }
                    let need_tiles = sp.dim.tile_count_4bpp() as u16;
                    let hw_len = usize::from(need_tiles) * 16;
                    let already = pod
                        .gfx_cache
                        .iter()
                        .any(|c| c.cache_key == sp.cache_key && c.tile_count == need_tiles);
                    if !already && hw_len <= 1024 && sp.tiles_4bpp.len() >= hw_len {
                        let idx = if need_tiles > 32 {
                            let even = (s.gfx_cache_hand + (s.gfx_cache_hand & 1))
                                % MODE0_OBJ_GFX_CACHE_CAP;
                            s.gfx_cache_hand = even.wrapping_add(2);
                            pod.gfx_cache[even + 1] = CachedObjGfx::default();
                            even
                        } else {
                            let i = s.gfx_cache_hand % MODE0_OBJ_GFX_CACHE_CAP;
                            s.gfx_cache_hand = s.gfx_cache_hand.wrapping_add(1);
                            if (i & 1) == 1 && pod.gfx_cache[i - 1].tile_count > 32 {
                                pod.gfx_cache[i - 1] = CachedObjGfx::default();
                            }
                            i
                        };
                        unsafe {
                            mode0_fb_obj_cache_slice_mut(&mut (*fb_ptr).data, idx, hw_len)
                                .copy_from_slice(&sp.tiles_4bpp[..hw_len]);
                        }
                        pod.gfx_cache[idx] = CachedObjGfx {
                            cache_key: sp.cache_key,
                            tile_count: need_tiles,
                            unfaded_palette: sp.unfaded_palette,
                        };
                    }
                    sp.tiles_4bpp = Vec::new();
                }
                s.last_sprites_gfx_key = gfx_key;
                s.last_sprites_geom_key = Some(view.sprites_geom_key);
                s.last_sprites_key = Some(view.sprites_cache_key);
                s.oam_dirty = true;
                s.oam_pos_only_dirty = false;
                s.obj_pltt_dirty = true;
            }
        } else if fade_only_sprites {
            let n = s.staged_obj_pal_count;
            view.reblend_obj_palettes(
                &pod.staged_unfaded_obj_pltt[..n],
                &mut pod.staged_obj_pltt[..n],
            );
            s.last_sprites_key = Some(view.sprites_cache_key);
            s.obj_pltt_dirty = true;
        }

        let bg0_gen = view.bg0_overlay_generation();
        if bg0_gen == 0 {
            s.bg0_enabled = false;
            s.bg0_tiles_dirty = 0;
            s.last_bg0_gen = 0;
            pod.save_stats_cache.key = 0;
        } else if s.last_bg0_gen != bg0_gen {
            // Note: `fill_bg0_overlay_cached` only writes scratch rows `y = 0..48` (`bytes 0..46,080`)
            // and `bg0` slices (`bytes 73,728..86,016`), never overlapping `65,536..73,728` or `86,016..`.
            let (bg0_sb, bg0_tiles) = unsafe { mode0_fb_bg0_slices(&mut (*fb_ptr).data) };
            let (n_tiles, touched_pal) = view.fill_bg0_overlay_cached(
                bg0_sb,
                bg0_tiles,
                unsafe { &mut *fb_ptr },
                &mut pod.staged_bg_pltt,
                &mut pod.save_stats_cache,
            );
            if touched_pal {
                s.bg_pltt_dirty = true;
            }
            s.bg0_tiles_dirty = n_tiles;
            s.bg0_enabled = n_tiles > 0;
            s.last_bg0_gen = bg0_gen;
        }

        let (staged_bg1, staged_bg2, staged_bg3, staged_oam) =
            unsafe { mode0_fb_staging_slices(&mut (*fb_ptr).data) };

        let mx0 = view.cam_x.div_euclid(16);
        let my0 = (view.cam_y - 8).div_euclid(16);
        let door_key = view.door_anim_key();
        let sb_key = (view.map_identity, view.block_epoch, door_key, mx0, my0);
        if s.last_sb_key != Some(sb_key) {
            let did_incremental = match s.last_sb_key {
                Some((pm, pe, pd, pmx0, pmy0))
                    if !reset_cache
                        && pm == view.map_identity
                        && pe == view.block_epoch
                        && pd == 0
                        && door_key == 0
                        && (mx0 - pmx0).abs() + (my0 - pmy0).abs() == 1 =>
                {
                    if mx0 == pmx0 + 1 {
                        view.fill_screenblocks_rect(
                            mx0 + 15,
                            mx0 + 15,
                            my0,
                            my0 + 11,
                            staged_bg1,
                            staged_bg2,
                            staged_bg3,
                        );
                    } else if mx0 == pmx0 - 1 {
                        view.fill_screenblocks_rect(
                            mx0,
                            mx0,
                            my0,
                            my0 + 11,
                            staged_bg1,
                            staged_bg2,
                            staged_bg3,
                        );
                    } else if my0 == pmy0 + 1 {
                        view.fill_screenblocks_rect(
                            mx0,
                            mx0 + 15,
                            my0 + 11,
                            my0 + 11,
                            staged_bg1,
                            staged_bg2,
                            staged_bg3,
                        );
                    } else {
                        view.fill_screenblocks_rect(
                            mx0,
                            mx0 + 15,
                            my0,
                            my0,
                            staged_bg1,
                            staged_bg2,
                            staged_bg3,
                        );
                    }
                    true
                }
                _ => false,
            };
            if !did_incremental {
                staged_bg1.fill(0);
                staged_bg2.fill(0);
                staged_bg3.fill(0);
                view.fill_screenblocks_rect(
                    mx0,
                    mx0 + 15,
                    my0,
                    my0 + 11,
                    staged_bg1,
                    staged_bg2,
                    staged_bg3,
                );
            }
            s.last_sb_key = Some(sb_key);
            s.sb_dirty = true;
        }

        if need_full_oam_build {
            // Deduplicate up to 16 OBJ palettes (by unfaded palette so fade-only frames reblend in place!)
            // and assign 1D OBJ VRAM tile ranges (`0..1024`):
            let mut pal_count = 0usize;
            let mut next_obj_tile = 0u16;
            let mut next_affine = 0usize;
            let mut emitted_count = 0usize;
            let obj_mosaic_bit = if s.staged_mosaic > 0 { 0x1000u16 } else { 0 };
            for i in 0..128 {
                staged_oam[i * 4] = 0x0200; // Hide unused slots
                staged_oam[i * 4 + 1] = 0;
                staged_oam[i * 4 + 2] = 0;
                staged_oam[i * 4 + 3] = 0;
            }

            for (slot_idx, sp) in s.staged_sprites.iter().enumerate().take(64) {
                let need_tiles = sp.dim.tile_count_4bpp() as u16;
                if next_obj_tile + need_tiles > 1024 {
                    break;
                }
                let mut pal_bank = None;
                for b in 0..pal_count {
                    if pod.staged_unfaded_obj_pltt[b][1..] == sp.unfaded_palette[1..] {
                        pal_bank = Some(b);
                        break;
                    }
                }
                let bank = match pal_bank {
                    Some(b) => b,
                    None if pal_count < 16 => {
                        let b = pal_count;
                        pod.staged_unfaded_obj_pltt[b] = sp.unfaded_palette;
                        pod.staged_obj_pltt[b] = sp.palette;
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

                if let Some([pa, pb, pc, pd]) = sp.affine.filter(|_| next_affine < 32) {
                    let m = next_affine;
                    next_affine += 1;
                    staged_oam[m * 16 + 3] = pa as u16;
                    staged_oam[m * 16 + 7] = pb as u16;
                    staged_oam[m * 16 + 11] = pc as u16;
                    staged_oam[m * 16 + 15] = pd as u16;
                    staged_oam[slot_idx * 4] = y_u16 | 0x0300 | obj_mosaic_bit | shape_bits;
                    staged_oam[slot_idx * 4 + 1] = x_u16 | ((m as u16) << 9) | size_bits;
                } else {
                    staged_oam[slot_idx * 4] = y_u16 | obj_mosaic_bit | shape_bits;
                    staged_oam[slot_idx * 4 + 1] = x_u16 | size_bits;
                }
                staged_oam[slot_idx * 4 + 2] = next_obj_tile | prio_bits | pal_bits;

                pod.active_oam_slots[slot_idx] = GbaOamSlotMeta {
                    owner_id: sp.owner_id,
                    priority: sp.priority,
                    dim: Some(sp.dim),
                };
                emitted_count = slot_idx + 1;
                next_obj_tile += need_tiles;
            }
            s.active_oam_count = emitted_count;
            s.staged_obj_pal_count = pal_count;
        }
    }

    fn commit_mode0_vblank(&mut self, map: &firered_data::GameMap) {
        let s = &mut self.mode0;
        let mut guard = SHARED_MODE3_FB.lock().expect("mode3 fb lock");
        let Some(fb) = guard.as_mut() else {
            return;
        };
        let fb_ptr: *mut FrameBuffer = &mut **fb;
        let pod = unsafe { mode0_fb_pod_mut(fb_ptr) };
        let (bg1_ptr, bg2_ptr, bg3_ptr, oam_ptr) =
            unsafe { mode0_fb_staging_ptrs(&(*fb_ptr).data) };
        let (bg0_sb_ptr, bg0_tiles_ptr) = unsafe { mode0_fb_bg0_ptrs(&(*fb_ptr).data) };
        unsafe {
            core::ptr::write_volatile(REG_DMA0CNT, 0);
            core::ptr::write_volatile(REG_DMA3CNT, 0);
            let entering_mode0 = self.mode != VideoMode::Mode0Field;
            let bg_mosaic_bit = if s.staged_mosaic > 0 { 0x0040u16 } else { 0 };
            if entering_mode0 {
                core::ptr::write_volatile(REG_BG0CNT, 0x1F08); // SB 31, CB 2, prio 0
                self.mode = VideoMode::Mode0Field;
                self.mode0_full_tileset_needed = true;
                pod.vram_slots = [VramObjSlot::default(); MODE0_VRAM_OBJ_SLOTS];
            }
            core::ptr::write_volatile(REG_BG1CNT, 0x1C01 | bg_mosaic_bit);
            core::ptr::write_volatile(REG_BG2CNT, 0x1D02 | bg_mosaic_bit);
            core::ptr::write_volatile(REG_BG3CNT, 0x1E03 | bg_mosaic_bit);
            let mos = u16::from(s.staged_mosaic & 0x0F);
            core::ptr::write_volatile(
                REG_MOSAIC,
                mos | (mos << 4) | (mos << 8) | (mos << 12),
            );

            if self.mode0_full_tileset_needed || self.loaded_map_identity != s.staged_map_identity {
                let (pri_k, sec_k) = map.tileset_key_strs();
                let pri_ptr = pri_k.as_ptr() as usize;
                let sec_ptr = sec_k.as_ptr() as usize;
                let pri_count = firered_data::NUM_TILES_IN_PRIMARY as usize; // 640 (`20 × 32`)
                let need_pri = entering_mode0 || pri_ptr != self.loaded_pri_tileset || pri_ptr == 0;
                let need_sec = entering_mode0 || sec_ptr != self.loaded_sec_tileset || sec_ptr == 0;
                let dirty = core::mem::take(&mut s.staged_dirty_tileset_bits);

                // Pack dirty ranges in `32`-tile (`1 KiB`) bursts instead of `1,024` separate `DMA3` calls!
                let mut batch = [0u16; 32 * 16];
                let mut upload_range = |start_t: usize, end_t: usize| {
                    let mut chunk = start_t;
                    while chunk < end_t {
                        let cnt = (end_t - chunk).min(32);
                        for i in 0..cnt {
                            let dst_tile: &mut [u16; 16] =
                                (&mut batch[i * 16..(i + 1) * 16]).try_into().unwrap();
                            if let Some(px) = map.tile((chunk + i) as u16) {
                                pack_tile_4bpp_u16(px, dst_tile);
                            } else {
                                dst_tile.fill(0);
                            }
                        }
                        dma3_copy_u32(
                            batch.as_ptr() as *const u32,
                            (VRAM_BASE + chunk * 32) as *mut u32,
                            cnt * 8,
                        );
                        chunk += cnt;
                    }
                };

                if need_pri && need_sec {
                    upload_range(0, 1024);
                } else {
                    if need_pri {
                        upload_range(0, pri_count);
                    } else {
                        let mut packed_tile = [0u16; 16];
                        for (word_i, &bits) in dirty[..pri_count / 32].iter().enumerate() {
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
                    if need_sec {
                        upload_range(pri_count, 1024);
                    } else {
                        let mut packed_tile = [0u16; 16];
                        for (off_i, &bits) in dirty[pri_count / 32..].iter().enumerate() {
                            let word_i = pri_count / 32 + off_i;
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
                }
                self.loaded_pri_tileset = pri_ptr;
                self.loaded_sec_tileset = sec_ptr;
                self.loaded_map_identity = s.staged_map_identity;
                self.mode0_full_tileset_needed = false;
            } else {
                let dirty = core::mem::take(&mut s.staged_dirty_tileset_bits);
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

            if entering_mode0 || s.bg_pltt_dirty {
                dma3_copy_u32(
                    pod.staged_bg_pltt.as_ptr() as *const u32,
                    BG_PLTT_BASE as *mut u32,
                    128,
                );
                s.bg_pltt_dirty = false;
            }
            if entering_mode0 || s.obj_pltt_dirty {
                dma3_copy_u32(
                    pod.staged_obj_pltt.as_ptr() as *const u32,
                    OBJ_PLTT_BASE as *mut u32,
                    128,
                );
                s.obj_pltt_dirty = false;
            }
            if entering_mode0 || s.sb_dirty {
                dma3_copy_u32(bg1_ptr, VRAM_SB28_BG1 as *mut u32, 512);
                dma3_copy_u32(bg2_ptr, VRAM_SB29_BG2 as *mut u32, 512);
                dma3_copy_u32(bg3_ptr, VRAM_SB30_BG3 as *mut u32, 512);
                s.sb_dirty = false;
            }

            if entering_mode0 || s.oam_dirty {
                let mut next_obj_tile = 0u16;
                for (slot_idx, sp) in s.staged_sprites.iter().enumerate().take(64) {
                    let need_tiles = sp.dim.tile_count_4bpp() as u16;
                    if next_obj_tile + need_tiles > 1024 {
                        break;
                    }
                    let vram_hit = sp.cache_key != 0 && {
                        let cached = pod.vram_slots[slot_idx];
                        cached.cache_key == sp.cache_key
                            && cached.base_tile == next_obj_tile
                            && cached.tile_count == need_tiles
                    };
                    if !vram_hit {
                        let tiles_opt: Option<&[u16]> = if !sp.tiles_4bpp.is_empty() {
                            Some(sp.tiles_4bpp.as_slice())
                        } else if sp.cache_key != 0 {
                            pod.gfx_cache
                                .iter()
                                .enumerate()
                                .find(|(_, c)| {
                                    c.cache_key == sp.cache_key && c.tile_count == need_tiles
                                })
                                .map(|(idx, _)| {
                                    mode0_fb_obj_cache_slice(
                                        &(*fb_ptr).data,
                                        idx,
                                        usize::from(need_tiles) * 16,
                                    )
                                })
                        } else {
                            None
                        };
                        if let Some(tiles) = tiles_opt.filter(|t| !t.is_empty()) {
                            let dst = (OBJ_VRAM_BASE + usize::from(next_obj_tile) * 32) as *mut u16;
                            dma3_copy_u16(tiles.as_ptr(), dst, tiles.len());
                            let end_tile = next_obj_tile + need_tiles;
                            for vs in &mut pod.vram_slots {
                                if vs.tile_count > 0
                                    && vs.base_tile < end_tile
                                    && next_obj_tile < vs.base_tile + vs.tile_count
                                {
                                    *vs = VramObjSlot::default();
                                }
                            }
                            pod.vram_slots[slot_idx] = VramObjSlot {
                                cache_key: sp.cache_key,
                                base_tile: next_obj_tile,
                                tile_count: need_tiles,
                            };
                        }
                    }
                    next_obj_tile += need_tiles;
                }
                dma3_copy_u32(oam_ptr, OAM_BASE as *mut u32, 256);
                s.oam_dirty = false;
                s.oam_pos_only_dirty = false;
            } else if s.oam_pos_only_dirty {
                dma3_copy_u32(oam_ptr, OAM_BASE as *mut u32, 256);
                s.oam_pos_only_dirty = false;
            }

            if s.bg0_tiles_dirty > 0 {
                dma3_copy_u32(
                    bg0_tiles_ptr,
                    VRAM_CB2_BG0 as *mut u32,
                    s.bg0_tiles_dirty * 8,
                );
                dma3_copy_u32(bg0_sb_ptr, VRAM_SB31_BG0 as *mut u32, 512);
                s.bg0_tiles_dirty = 0;
            }

            if let Some((bldcnt, bldalpha, bldy)) = s.staged_bld {
                core::ptr::write_volatile(REG_BLDCNT, bldcnt);
                core::ptr::write_volatile(REG_BLDALPHA, bldalpha);
                core::ptr::write_volatile(REG_BLDY, bldy);
            } else {
                core::ptr::write_volatile(REG_BLDCNT, 0);
                core::ptr::write_volatile(REG_BLDALPHA, 0);
                core::ptr::write_volatile(REG_BLDY, 0);
            }

            core::ptr::write_volatile(REG_BG0HOFS, 0);
            core::ptr::write_volatile(REG_BG0VOFS, s.staged_bg0_vofs);
            core::ptr::write_volatile(REG_BG1HOFS, s.staged_hofs);
            core::ptr::write_volatile(REG_BG1VOFS, s.staged_vofs);
            core::ptr::write_volatile(REG_BG2HOFS, s.staged_hofs);
            core::ptr::write_volatile(REG_BG2VOFS, s.staged_vofs);
            core::ptr::write_volatile(REG_BG3HOFS, s.staged_hofs);
            core::ptr::write_volatile(REG_BG3VOFS, s.staged_vofs);
            let mut dispcnt = if s.bg0_enabled {
                DISPCNT_MODE0_FIELD | DISPCNT_BG0_BIT
            } else {
                DISPCNT_MODE0_FIELD
            };
            if let Some((left, right)) = s.staged_win0_x {
                core::ptr::write_volatile(REG_WIN0H, (u16::from(left) << 8) | u16::from(right));
                core::ptr::write_volatile(REG_WIN0V, SCREEN_H as u16);
                core::ptr::write_volatile(REG_WININ, 0x003F);
                core::ptr::write_volatile(REG_WINOUT, 0x0000);
                dispcnt |= DISPCNT_WIN0_BIT;
            }

            if s.staged_has_scanline_fx {
                s.active_hblank_buf = s.staged_hblank_buf;
                let fx = mode0_fb_hblank_fx_ref(&(*fb_ptr).data, s.active_hblank_buf);
                match fx.dma0_mode {
                    1 | 2 => {
                        core::ptr::write_volatile(REG_WIN0H, fx.dma0_table[0]);
                        core::ptr::write_volatile(REG_WIN0V, SCREEN_H as u16);
                        if fx.dma0_mode == 2 {
                            core::ptr::write_volatile(REG_WININ, 0x0000);
                            core::ptr::write_volatile(REG_WINOUT, 0x003F);
                        } else {
                            core::ptr::write_volatile(REG_WININ, 0x003F);
                            core::ptr::write_volatile(REG_WINOUT, 0x0000);
                        }
                        dispcnt |= DISPCNT_WIN0_BIT;
                        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
                        core::ptr::write_volatile(REG_DMA0SAD, fx.dma0_table.as_ptr().add(1) as u32);
                        core::ptr::write_volatile(REG_DMA0DAD, REG_WIN0H as u32);
                        core::ptr::write_volatile(REG_DMA0CNT, DMA_HBLANK_16BIT_FIXED);
                    }
                    3 => {
                        core::ptr::write_volatile(REG_BLDY, fx.dma0_table[0]);
                        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
                        core::ptr::write_volatile(REG_DMA0SAD, fx.dma0_table.as_ptr().add(1) as u32);
                        core::ptr::write_volatile(REG_DMA0DAD, REG_BLDY as u32);
                        core::ptr::write_volatile(REG_DMA0CNT, DMA_HBLANK_16BIT_FIXED);
                    }
                    _ => {}
                }
                match fx.dma3_mode {
                    1 => {
                        let r0 = fx.bg_ofs[0];
                        core::ptr::write_volatile(REG_BG1HOFS, r0[0]);
                        core::ptr::write_volatile(REG_BG1VOFS, r0[1]);
                        core::ptr::write_volatile(REG_BG2HOFS, r0[2]);
                        core::ptr::write_volatile(REG_BG2VOFS, r0[3]);
                        core::ptr::write_volatile(REG_BG3HOFS, r0[4]);
                        core::ptr::write_volatile(REG_BG3VOFS, r0[5]);
                        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
                        core::ptr::write_volatile(REG_DMA3SAD, fx.bg_ofs.as_ptr().add(1) as u32);
                        core::ptr::write_volatile(REG_DMA3DAD, REG_BG1HOFS as u32);
                        core::ptr::write_volatile(REG_DMA3CNT, DMA_HBLANK_32BIT_RELOAD3);
                    }
                    2 => {
                        core::ptr::write_volatile(REG_BG0HOFS, fx.bg0_hofs[0]);
                        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
                        core::ptr::write_volatile(REG_DMA3SAD, fx.bg0_hofs.as_ptr().add(1) as u32);
                        core::ptr::write_volatile(REG_DMA3DAD, REG_BG0HOFS as u32);
                        core::ptr::write_volatile(REG_DMA3CNT, DMA_HBLANK_16BIT_FIXED);
                    }
                    _ => {}
                }
            }
            core::ptr::write_volatile(REG_DISPCNT, dispcnt);
        }
        s.staged_sprites.clear();
    }

    fn commit_mode3_vblank(&mut self) {
        unsafe {
            core::ptr::write_volatile(REG_DMA0CNT, 0);
            core::ptr::write_volatile(REG_DMA3CNT, 0);
            let entering_mode3 = self.mode != VideoMode::Mode3Bitmap;
            if entering_mode3 {
                core::ptr::write_volatile(REG_MOSAIC, 0);
                core::ptr::write_volatile(REG_BLDALPHA, 0);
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
                self.loaded_pri_tileset = 0;
                self.loaded_sec_tileset = 0;
                self.mode3_row_hashes = [0; SCREEN_H];
            }
            if !self.mode3_bld_only_commit {
                let guard = SHARED_MODE3_FB.lock().expect("mode3 fb lock");
                if let Some(fb) = guard.as_ref() {
                    if self.mode3_direct_bgr555 {
                        let (y_start, y_end) = if entering_mode3 {
                            (0usize, SCREEN_H)
                        } else {
                            (
                                usize::from(self.mode3_dirty_y.0).min(SCREEN_H),
                                usize::from(self.mode3_dirty_y.1).min(SCREEN_H),
                            )
                        };
                        if fb.data.len() >= SCREEN_W * SCREEN_H * 2
                            && y_start < y_end
                            && y_end <= SCREEN_H
                        {
                            let src_u32 =
                                (fb.data.as_ptr() as *const u32).add(y_start * (SCREEN_W / 2));
                            let dst_u32 = (VRAM_BASE + y_start * SCREEN_W * 2) as *mut u32;
                            dma3_copy_u32(src_u32, dst_u32, (y_end - y_start) * (SCREEN_W / 2));
                        }
                    } else {
                        let (y_start, y_end, x_start, x_end) = if entering_mode3 {
                            (0usize, SCREEN_H, 0usize, SCREEN_W)
                        } else {
                            (
                                usize::from(self.mode3_dirty_y.0).min(SCREEN_H),
                                usize::from(self.mode3_dirty_y.1).min(SCREEN_H),
                                usize::from(self.mode3_dirty_x.0).min(SCREEN_W),
                                usize::from(self.mode3_dirty_x.1).min(SCREEN_W),
                            )
                        };
                        if fb.data.len() >= SCREEN_W * SCREEN_H * 4
                            && y_start < y_end
                            && y_end <= SCREEN_H
                            && x_start < x_end
                            && x_end <= SCREEN_W
                        {
                            blit_dirty_rows_rgba_to_mode3_vram(
                                fb.data.as_ptr() as *const u32,
                                self.mode3_row_hashes.as_mut_ptr(),
                                y_start,
                                y_end,
                                x_start,
                                x_end,
                            );
                        }
                    }
                }
            }
            self.mode3_bld_only_commit = false;
            let (bldcnt, bldy) = self.mode3_staged_bld;
            core::ptr::write_volatile(REG_BLDCNT, bldcnt);
            core::ptr::write_volatile(REG_BLDY, bldy);
            self.mode3_active_bld = (bldcnt, bldy);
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

/// Single-pass ARM32 IWRAM Mode 3 scanline converter & dirty-row `DMA3` blitter:
/// Reads EWRAM `rgba_bytes` ONLY ONCE per scanline (saving 153.6 KiB of 16-bit EWRAM bus reads
/// on full-screen updates!), converts 4 pixels at a time into IWRAM `line_words` (`BGR555` pairs)
/// while computing a 64-bit-equivalent 2-lane row hash, and bursts `DMA3` ONLY on changed rows!
#[instruction_set(arm::a32)]
#[link_section = ".iwram"]
#[inline(never)]
unsafe fn blit_dirty_rows_rgba_to_mode3_vram(
    src_u32: *const u32,
    hash_ptr: *mut u32,
    y_start: usize,
    y_end: usize,
    x_start: usize,
    x_end: usize,
) {
    let x0 = (x_start & !3).min(SCREEN_W);
    let x1 = ((x_end + 3) & !3).min(SCREEN_W);
    if x0 >= x1 || y_start >= y_end {
        return;
    }
    let pair_start = x0 >> 1;
    let pair_end = x1 >> 1;
    let pair_len = (pair_end - pair_start) as u32;
    let x_seed = ((x0 as u32) << 24) | ((x1 as u32) << 8);
    let mut line_words = [0u32; SCREEN_W / 2]; // 480 B = 120 u32 words in 32-bit zero-waitstate IWRAM
    let line_ptr = line_words.as_mut_ptr();
    let dma_src_addr = unsafe { line_ptr.add(pair_start) } as u32;

    let mut prev_c = 0x0102_0304u32; // Impossible alpha (`0x01 != 0xFF`) ensures miss until matched
    let mut prev_w = 0u32;
    let mut y = y_start;
    while y < y_end {
        let row_ptr = unsafe { src_u32.add(y * SCREEN_W) };
        let mut h0 = 0x9E37_79B9u32.wrapping_add((y as u32) << 16) ^ x_seed;
        let mut h1 = 0x85EB_CA6Bu32;
        let mut pair = pair_start;
        while pair < pair_end {
            let p = unsafe { row_ptr.add(pair * 2) };
            let c0 = unsafe { *p };
            let c1 = unsafe { *p.add(1) };
            let c2 = unsafe { *p.add(2) };
            let c3 = unsafe { *p.add(3) };

            let (w0, w1) = if c0 == prev_c && c1 == prev_c && c2 == prev_c && c3 == prev_c {
                (prev_w, prev_w)
            } else {
                let bgr0 = ((c0 & 0xF8) >> 3) | ((c0 & 0xF800) >> 6) | ((c0 & 0xF8_0000) >> 9);
                let bgr1 = if c1 == c0 {
                    bgr0
                } else {
                    ((c1 & 0xF8) >> 3) | ((c1 & 0xF800) >> 6) | ((c1 & 0xF8_0000) >> 9)
                };
                let word0 = bgr0 | (bgr1 << 16);
                let word1 = if c2 == c0 && c3 == c1 {
                    if c1 == c0 {
                        prev_c = c0;
                        prev_w = word0;
                    }
                    word0
                } else {
                    let bgr2 = ((c2 & 0xF8) >> 3) | ((c2 & 0xF800) >> 6) | ((c2 & 0xF8_0000) >> 9);
                    let bgr3 = ((c3 & 0xF8) >> 3) | ((c3 & 0xF800) >> 6) | ((c3 & 0xF8_0000) >> 9);
                    let w = bgr2 | (bgr3 << 16);
                    if c3 == c2 {
                        prev_c = c2;
                        prev_w = w;
                    }
                    w
                };
                (word0, word1)
            };

            unsafe {
                let dst = line_ptr.add(pair);
                *dst = w0;
                *dst.add(1) = w1;
            }
            h0 = ((h0 << 5) | (h0 >> 27)).wrapping_add(w0);
            h1 = ((h1 << 7) | (h1 >> 25)).wrapping_add(w1);
            pair += 2;
        }
        let mut h = h0 ^ ((h1 << 11) | (h1 >> 21));
        if h == 0 {
            h = 1;
        }
        let prev_h = unsafe { *hash_ptr.add(y) };
        if prev_h != h {
            let vram_row_addr = (VRAM_BASE + (y * SCREEN_W + x0) * 2) as u32;
            core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
            unsafe {
                *hash_ptr.add(y) = h;
                core::ptr::write_volatile(REG_DMA3SAD, dma_src_addr);
                core::ptr::write_volatile(REG_DMA3DAD, vram_row_addr);
                core::ptr::write_volatile(REG_DMA3CNT, DMA_ENABLE_32BIT | pair_len);
            }
            core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        }
        y += 1;
    }
}
