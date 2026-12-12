//! Hardware `Mode 0` presentation staging for single `Battle` on bare-metal GBA (`firered-gba`).
//!
//! Eliminates per-frame `240×160` software `Mode 3` redraws (`~300 KiB/frame` of 16-bit EWRAM/VRAM
//! bus traffic) by mapping the battle scene directly onto the GBA hardware PPU:
//! - **`BG3` (`Priority 3`, `8bpp`, `CB 0` `0x0600_0000`, `SB 30` `0x0600_F000`)**:
//!   Deduplicated `8×8` `8bpp` tiles of `BattleTerrain` (`<= 120` tiles, `BG_PLTT[0..32]`), uploaded
//!   ONCE per battle and scrolled/faded via `REG_BG3HOFS/VOFS` + `BG_PLTT[0..32]`.
//! - **`BG0` (`Priority 0`, `8bpp`, `CB 2` `0x0600_8000`, `SB 31` `0x0600_F800`)**:
//!   `30 × 6 = 180` fixed `8bpp` tiles (`1..=180`, `BG_PLTT[32..256]`) covering `y = 112..160`
//!   (textbox, typewriter dialogue, red arrow, Action Menu, Move Select, Oak voiceover), rebuilt
//!   ONLY when `bg0_content_key` changes and masking tall playfield sprites at `y = 112` in hardware.
//! - **`1D 8bpp OAM` (`0x0601_0000..0x0601_7FFF`, `OBJ_PLTT[0..256]`, `OBJ Priority 1`)**:
//!   - Units `0..128` (`4 KiB`, `OBJ_PLTT[1..48]`): Enemy `64×64` Mon / Trainer Portrait + Affine `0`.
//!   - Units `128..256` (`4 KiB`, `OBJ_PLTT[48..96]`): Player `64×64` Mon / Trainer Back + Affine `1`.
//!   - Units `256..384` (`4 KiB`, `OBJ_PLTT[96..128]`): Enemy `128×32` Healthbox (`2 × 64×32`).
//!   - Units `384..640` (`8 KiB`, `OBJ_PLTT[128..168]`): Player `128×64` Healthbox (`2 × 64×64`).
//!   - Units `640..1024` (`12 KiB`, `192` `8×8` tiles, `OBJ_PLTT[168..256]`): Sparse Dynamic VFX
//!     (`BallAnim`, `PartyTray`, `MoveAnim`, `Sendout` balls & particles, `Enemy Shadow`).

use super::*;
use crate::gba_ppu::{GbaBattleMode0State, bgr555_to_rgba, rgba_to_bgr555};
use dotzuki_engine::render::{FrameBuffer, Rgba};

const W: usize = 240;
const PLAYFIELD_H: usize = 112;
const PLAYFIELD_BYTES: usize = W * PLAYFIELD_H * 4; // 107,520

const OFF_BG0_TILES: usize = 107_520; // 180 * 64 = 11,520 B -> 119,040
const OFF_ENEMY_PIC: usize = 119_040; // 4,096 B -> 123,136
const OFF_PLAYER_PIC: usize = 123_136; // 4,096 B -> 127,232
const OFF_ENEMY_HB: usize = 127_232; // 4,096 B -> 131,328
const OFF_PLAYER_HB: usize = 131_328; // 8,192 B -> 139,520
const OFF_VFX_TILES: usize = 139_520; // 108 * 64 = 6,912 B -> 146,432
const OFF_BG0_LVLBOX_TILES: usize = 146_432; // 84 * 64 = 5,376 B -> 151,808
const OFF_STAGED_OAM: usize = 151_808; // 512 * 2 = 1,024 B -> 152,832
const MAX_VFX_TILES: usize = 108;

#[inline]
fn mix64(mut h: u64, v: u64) -> u64 {
    h ^= v;
    h.wrapping_mul(0x1000_0000_01b3)
}

#[inline]
fn mix_bytes(mut h: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        h = (h ^ u64::from(b)).wrapping_mul(0x1000_0000_01b3);
    }
    (h ^ 0xFF).wrapping_mul(0x1000_0000_01b3)
}

#[inline]
fn status_tag(s: &StatusCondition) -> u64 {
    match s {
        StatusCondition::None => 0,
        StatusCondition::Sleep(_) => 1,
        StatusCondition::Poison => 2,
        StatusCondition::Burn => 3,
        StatusCondition::Freeze => 4,
        StatusCondition::Paralysis => 5,
        _ => 6,
    }
}

#[inline]
fn apply_global_fade(mut c: Rgba, global_fade: Option<([i32; 3], u8)>) -> Rgba {
    if let Some((t5, coeff)) = global_fade {
        if coeff > 0 {
            c.r = crate::fade::blend5(c.r, t5[0], coeff);
            c.g = crate::fade::blend5(c.g, t5[1], coeff);
            c.b = crate::fade::blend5(c.b, t5[2], coeff);
        }
    }
    c
}

/// Stack-allocated `BGR555` color deduplicator mapping opaque `Rgba` pixels into a fixed
/// hardware `8bpp` palette range `[base_hw .. base_hw + cap)`, with an optional overflow range.
struct PalQuantizer<'a> {
    unfaded: &'a mut [Rgba],
    len: usize,
    base_hw: u8,
    overflow: Option<(&'a mut [Rgba], &'a mut usize, u8)>,
    nearest_fallback: bool,
    hash_key: [u16; 128],
    hash_val: [u8; 128],
    last_u32: u32,
    last_idx: u8,
    has_last: bool,
}

impl<'a> PalQuantizer<'a> {
    fn new(unfaded: &'a mut [Rgba], base_hw: u8) -> Self {
        Self {
            unfaded,
            len: 0,
            base_hw,
            overflow: None,
            nearest_fallback: false,
            hash_key: [0; 128],
            hash_val: [0; 128],
            last_u32: 0,
            last_idx: 0,
            has_last: false,
        }
    }

    fn with_existing(unfaded: &'a mut [Rgba], existing_len: usize, base_hw: u8) -> Self {
        let mut q = Self::new(unfaded, base_hw);
        let n = existing_len.min(q.unfaded.len());
        q.len = n;
        for i in 0..n {
            let bgr = rgba_to_bgr555(q.unfaded[i]);
            let key = bgr | 0x8000;
            let mut slot = ((u32::from(bgr).wrapping_mul(0x9E37_79B9)) >> 25) as usize;
            for _ in 0..128 {
                if q.hash_key[slot] == 0 || q.hash_key[slot] == key {
                    q.hash_key[slot] = key;
                    q.hash_val[slot] = base_hw.wrapping_add(i as u8);
                    break;
                }
                slot = (slot + 1) & 127;
            }
        }
        q
    }

    fn with_overflow(
        mut self,
        ov_slice: &'a mut [Rgba],
        ov_len: &'a mut usize,
        ov_base_hw: u8,
    ) -> Self {
        self.overflow = Some((ov_slice, ov_len, ov_base_hw));
        self
    }

    fn with_nearest_fallback(mut self) -> Self {
        self.nearest_fallback = true;
        self
    }

    #[inline(always)]
    fn map_rgba_u32(&mut self, px_u32: u32) -> Option<u8> {
        if (px_u32 >> 24) == 0 {
            return Some(0);
        }
        if self.has_last && px_u32 == self.last_u32 {
            return Some(self.last_idx);
        }
        let bgr = (((px_u32 >> 3) & 31)
            | (((px_u32 >> 11) & 31) << 5)
            | (((px_u32 >> 19) & 31) << 10)) as u16;
        let key = bgr | 0x8000;
        let slot = ((u32::from(bgr).wrapping_mul(0x9E37_79B9)) >> 25) as usize;
        let k0 = unsafe { *self.hash_key.get_unchecked(slot) };
        if k0 == key {
            let idx = unsafe { *self.hash_val.get_unchecked(slot) };
            self.last_u32 = px_u32;
            self.last_idx = idx;
            self.has_last = true;
            return Some(idx);
        }
        self.map_rgba_u32_slow(px_u32, bgr, key, slot)
    }

    #[cfg_attr(
        all(target_os = "none", target_arch = "arm"),
        instruction_set(arm::a32)
    )]
    #[inline(never)]
    fn map_rgba_u32_slow(&mut self, px_u32: u32, bgr: u16, key: u16, mut slot: usize) -> Option<u8> {
        for _ in 0..128 {
            let k = self.hash_key[slot];
            if k == key {
                let idx = self.hash_val[slot];
                self.last_u32 = px_u32;
                self.last_idx = idx;
                self.has_last = true;
                return Some(idx);
            }
            if k == 0 {
                let norm = bgr555_to_rgba(bgr);
                let hw_idx = if self.len < self.unfaded.len() {
                    let i = self.len;
                    self.unfaded[i] = norm;
                    self.len += 1;
                    self.base_hw.wrapping_add(i as u8)
                } else if let Some((ref mut ov_s, ref mut ov_l, ov_base)) = self.overflow {
                    if **ov_l >= ov_s.len() {
                        return None;
                    }
                    let i = **ov_l;
                    ov_s[i] = norm;
                    **ov_l += 1;
                    ov_base.wrapping_add(i as u8)
                } else if self.nearest_fallback && self.len > 0 {
                    let tr = i32::from(bgr & 31);
                    let tg = i32::from((bgr >> 5) & 31);
                    let tb = i32::from((bgr >> 10) & 31);
                    let mut best = 0usize;
                    let mut best_d = i32::MAX;
                    for (ci, &c) in self.unfaded[..self.len].iter().enumerate() {
                        let dr = tr - i32::from(c.r >> 3);
                        let dg = tg - i32::from(c.g >> 3);
                        let db = tb - i32::from(c.b >> 3);
                        let d = dr * dr + dg * dg + db * db;
                        if d < best_d {
                            best_d = d;
                            best = ci;
                        }
                    }
                    self.base_hw.wrapping_add(best as u8)
                } else {
                    return None;
                };
                self.hash_key[slot] = key;
                self.hash_val[slot] = hw_idx;
                self.last_u32 = px_u32;
                self.last_idx = hw_idx;
                self.has_last = true;
                return Some(hw_idx);
            }
            slot = (slot + 1) & 127;
        }
        None
    }
}

/// Unpack a `64×64` `MODE_4BPP` `PackedRgba` sheet directly from ROM into `64` 1D-mapped `8bpp`
/// OAM tiles (`4,096 B`) without touching the scratch `FrameBuffer`.
fn pack_64x64_4bpp_rom_to_8bpp_oam(
    src4: &[u8],
    pal64: &[u8; 64],
    shiny_species: Option<&str>,
    faint_rows: usize,
    base_hw: u8,
    unfaded_out: &mut [Rgba],
    tiles_out: &mut [u8],
) -> usize {
    let mut index_map = [0u8; 16];
    let mut pal_len = 0usize;
    for i in 0..16 {
        let p = i * 4;
        if pal64[p + 3] == 0 {
            index_map[i] = 0;
        } else {
            let rgb = match shiny_species {
                Some(sp) => firered_data::battle_bg::remap_shiny_rgb(
                    sp,
                    [pal64[p], pal64[p + 1], pal64[p + 2]],
                ),
                None => [pal64[p], pal64[p + 1], pal64[p + 2]],
            };
            unfaded_out[pal_len] = Rgba::new(rgb[0], rgb[1], rgb[2], 255);
            index_map[i] = base_hw.wrapping_add(pal_len as u8);
            pal_len += 1;
        }
    }
    let max_y = faint_rows.min(64);
    for ty in 0..8usize {
        for tx in 0..8usize {
            let tile_dst = &mut tiles_out[(ty * 8 + tx) * 64..(ty * 8 + tx + 1) * 64];
            for py in 0..8usize {
                let y = ty * 8 + py;
                let row_dst = &mut tile_dst[py * 8..py * 8 + 8];
                if y >= max_y {
                    row_dst.fill(0);
                    continue;
                }
                let src_row_off = y * 32 + tx * 4;
                for bx in 0..4usize {
                    let b = src4[src_row_off + bx];
                    row_dst[bx * 2] = index_map[(b >> 4) as usize];
                    row_dst[bx * 2 + 1] = index_map[(b & 0xF) as usize];
                }
            }
        }
    }
    pal_len
}

/// Direct zero-canvas ROM `64×64` RGBA -> `8bpp` 1D OAM tile packer (`4,096` bytes) for
/// player trainer-back throw frames (`RED` / `LEAF` / `OLD_MAN`), bypassing `scratch_fb`.
fn pack_64x64_rgba_rom_to_8bpp_oam(
    src_rgba: &[u8],
    base_hw: u8,
    unfaded_out: &mut [Rgba; 48],
    tiles_out: &mut [u8],
) -> Option<usize> {
    if src_rgba.len() < 64 * 64 * 4 {
        return None;
    }
    let mut pal_u32 = [0u32; 48];
    let mut pal_len = 0usize;
    let mut mru0_c = 0u32;
    let mut mru0_i = 0u8;
    let mut mru1_c = 0u32;
    let mut mru1_i = 0u8;

    for ty in 0..8usize {
        for tx in 0..8usize {
            let tile_dst = &mut tiles_out[(ty * 8 + tx) * 64..(ty * 8 + tx + 1) * 64];
            for py in 0..8usize {
                let y = ty * 8 + py;
                let row_dst = &mut tile_dst[py * 8..py * 8 + 8];
                let src_row_base = (y * 64 + tx * 8) * 4;
                for px in 0..8usize {
                    let o = src_row_base + px * 4;
                    if src_rgba[o + 3] == 0 {
                        row_dst[px] = 0;
                        continue;
                    }
                    let key = u32::from_le_bytes([src_rgba[o], src_rgba[o + 1], src_rgba[o + 2], 255]);
                    let hw = if key == mru0_c && mru0_i != 0 {
                        mru0_i
                    } else if key == mru1_c && mru1_i != 0 {
                        mru1_i
                    } else if let Some(pos) = pal_u32[..pal_len].iter().position(|&c| c == key) {
                        let idx = base_hw.wrapping_add(pos as u8);
                        mru1_c = mru0_c;
                        mru1_i = mru0_i;
                        mru0_c = key;
                        mru0_i = idx;
                        idx
                    } else if pal_len < 48 {
                        pal_u32[pal_len] = key;
                        unfaded_out[pal_len] =
                            Rgba::new(src_rgba[o], src_rgba[o + 1], src_rgba[o + 2], 255);
                        let idx = base_hw.wrapping_add(pal_len as u8);
                        pal_len += 1;
                        mru1_c = mru0_c;
                        mru1_i = mru0_i;
                        mru0_c = key;
                        mru0_i = idx;
                        idx
                    } else {
                        return None;
                    };
                    row_dst[px] = hw;
                }
            }
        }
    }
    Some(pal_len)
}

/// Apply `PictureWindow` (`Stats` / `Metal` / `Cure`) onto a `64×64` sprite drawn at `(0, 0)` of `fb`,
/// while evaluating screen-space ripple/mask functions at the sprite's real screen `origin`.
fn apply_picture_window_local_64x64(
    fb: &mut FrameBuffer,
    anim: &crate::move_anim::MoveAnim<'_>,
    mask: crate::move_anim::PictureWindow,
    screen_origin: (i32, i32),
) {
    use crate::move_anim::PictureWindow;
    for py in 0..64usize {
        for px in 0..64usize {
            let Some(cur) = fb.get_pixel(px as u32, py as u32) else {
                continue;
            };
            if cur.a == 0 {
                continue;
            }
            let x = screen_origin.0 + px as i32;
            let y = screen_origin.1 + py as i32;
            if !(0..W as i32).contains(&x) || !(0..PLAYFIELD_H as i32).contains(&y) {
                continue;
            }
            let (color, eva, evb) = match mask {
                PictureWindow::Stats(stat) => {
                    if let Some(color) = anim.stat_mask_color(&stat, x, y) {
                        blend_pixel(fb, px as i32, py as i32, color, u32::from(stat.alpha), None);
                    }
                    continue;
                }
                PictureWindow::Metal(metal) => (metal.color(x, y), 8, 12),
                PictureWindow::Cure(cure) => {
                    let alpha = u32::from(cure.alpha());
                    (cure.color(x, y), alpha, 16 - alpha)
                }
            };
            if let Some(src) = color {
                let dst = expand5(cur);
                let src5 = expand5(src);
                fb.set_pixel(
                    px as u32,
                    py as u32,
                    Rgba::rgb(
                        blend_alpha(src5.r, dst.r, eva, evb),
                        blend_alpha(src5.g, dst.g, eva, evb),
                        blend_alpha(src5.b, dst.b, eva, evb),
                    ),
                );
            }
        }
    }
}

#[derive(Clone, Copy)]
struct MruPal4 {
    c: [u32; 4],
    i: [u8; 4],
    valid: u8,
}

impl MruPal4 {
    const fn new() -> Self {
        Self {
            c: [0; 4],
            i: [0; 4],
            valid: 0,
        }
    }

    #[inline(always)]
    fn push(&mut self, color: u32, idx: u8) {
        self.c[3] = self.c[2];
        self.i[3] = self.i[2];
        self.c[2] = self.c[1];
        self.i[2] = self.i[1];
        self.c[1] = self.c[0];
        self.i[1] = self.i[0];
        self.c[0] = color;
        self.i[0] = idx;
        if self.valid < 4 {
            self.valid += 1;
        }
    }
}

/// Fast `8×8` tile quantizer (`RGBA u32` -> `64 B` `8bpp`) using a 4-entry MRU cache and solid-row
/// 32-bit packing (`4 × u32` writes per solid row!). Returns `false` only if palette capacity overflows.
#[cfg_attr(
    all(target_os = "none", target_arch = "arm"),
    instruction_set(arm::a32)
)]
#[cfg_attr(target_os = "none", link_section = ".iwram")]
#[inline(never)]
fn quantize_tile_8bpp_fast(
    fb_u32: &mut [u32],
    fb_w: usize,
    px0: usize,
    py0: usize,
    clear_src: bool,
    q: &mut PalQuantizer<'_>,
    mru: &mut MruPal4,
    dst64: &mut [u8],
) -> bool {
    #[inline(always)]
    fn lookup_px(v: u32, q: &mut PalQuantizer<'_>, mru: &mut MruPal4) -> Option<u8> {
        if (v >> 24) == 0 {
            Some(0)
        } else if mru.valid >= 1 && v == mru.c[0] {
            Some(mru.i[0])
        } else if mru.valid >= 2 && v == mru.c[1] {
            Some(mru.i[1])
        } else if mru.valid >= 3 && v == mru.c[2] {
            Some(mru.i[2])
        } else if mru.valid >= 4 && v == mru.c[3] {
            Some(mru.i[3])
        } else {
            let mapped = q.map_rgba_u32(v)?;
            mru.push(v, mapped);
            Some(mapped)
        }
    }

    let dst_ptr = dst64.as_mut_ptr() as *mut u32;
    let fb_base = fb_u32.as_mut_ptr();
    for py in 0..8usize {
        let row_start = (py0 + py) * fb_w + px0;
        let row_ptr = unsafe { fb_base.add(row_start) };
        let p0 = unsafe { *row_ptr };
        let solid = p0 == unsafe { *row_ptr.add(1) }
            && p0 == unsafe { *row_ptr.add(2) }
            && p0 == unsafe { *row_ptr.add(3) }
            && p0 == unsafe { *row_ptr.add(4) }
            && p0 == unsafe { *row_ptr.add(5) }
            && p0 == unsafe { *row_ptr.add(6) }
            && p0 == unsafe { *row_ptr.add(7) };
        if solid {
            if clear_src && p0 != 0 {
                for k in 0..8usize {
                    unsafe {
                        *row_ptr.add(k) = 0;
                    }
                }
            }
            let Some(idx) = lookup_px(p0, q, mru) else {
                return false;
            };
            let rep = u32::from(idx) * 0x0101_0101;
            unsafe {
                *dst_ptr.add(py * 2) = rep;
                *dst_ptr.add(py * 2 + 1) = rep;
            }
            continue;
        }
        let mut w_lo = 0u32;
        let mut w_hi = 0u32;
        for px in 0..8usize {
            let v = unsafe { *row_ptr.add(px) };
            if clear_src && v != 0 {
                unsafe {
                    *row_ptr.add(px) = 0;
                }
            }
            let Some(idx) = lookup_px(v, q, mru) else {
                return false;
            };
            if px < 4 {
                w_lo |= u32::from(idx) << (px * 8);
            } else {
                w_hi |= u32::from(idx) << ((px - 4) * 8);
            }
        }
        unsafe {
            *dst_ptr.add(py * 2) = w_lo;
            *dst_ptr.add(py * 2 + 1) = w_hi;
        }
    }
    true
}

/// Extract a `(w_tiles * 8) × (h_tiles * 8)` sprite drawn at `(0, 0)` of `fb` into 1D `8bpp`
/// OAM tiles while zeroing the read pixels of `fb` in the same pass.
#[cfg_attr(
    all(target_os = "none", target_arch = "arm"),
    instruction_set(arm::a32)
)]
fn pack_canvas_rect_to_8bpp_oam_and_clear(
    fb_u32: &mut [u32],
    fb_w: usize,
    x_tile0: usize,
    w_tiles: usize,
    h_tiles: usize,
    q: &mut PalQuantizer<'_>,
    tiles_out: &mut [u8],
) -> bool {
    let mut mru = MruPal4::new();
    for ty in 0..h_tiles {
        for tx in 0..w_tiles {
            let dst = &mut tiles_out[(ty * w_tiles + tx) * 64..(ty * w_tiles + tx + 1) * 64];
            let px0 = (x_tile0 + tx) * 8;
            let py0 = ty * 8;
            if !quantize_tile_8bpp_fast(fb_u32, fb_w, px0, py0, true, q, &mut mru, dst) {
                return false;
            }
        }
    }
    true
}

/// Compute the tight horizontal `8×8` tile range `(tx0, tx1)` (`0..=30`) covered by one side's `PartyTray`.
fn party_tray_tile_x_bounds(tray: &PartyTray, is_opponent: bool) -> (usize, usize) {
    let side = usize::from(is_opponent);
    let hide_at = tray.hide_at[side];
    let bar_x2 = tray_bar_x2(tray.t, hide_at, is_opponent);
    let bar_x = if is_opponent { 8 } else { 232 };
    let left = if is_opponent {
        bar_x + bar_x2 - 32
    } else {
        bar_x + bar_x2 - 96
    };
    let w = firered_data::battle_bg::PARTY_SUMMARY_BAR_W as i32;
    let exiting = hide_at.is_some_and(|h| tray.t > h);
    let bar_w = if is_opponent || !exiting {
        w
    } else {
        w * 3 / 2
    };
    let mut min_x = left.clamp(0, W as i32);
    let mut max_x = (left + bar_w).clamp(0, W as i32);
    for slot in 0..6usize {
        let sprite = if is_opponent { 5 - slot } else { slot };
        let x = if is_opponent {
            30 + 10 * sprite as i32
        } else {
            160 + 10 * sprite as i32
        };
        let mut x2 = tray_ball_x2(tray.t, tray_ball_delay(slot, is_opponent), is_opponent);
        if let Some(h) = hide_at {
            let steps = tray
                .t
                .saturating_sub(h)
                .saturating_sub(tray_ball_exit_delay(slot));
            x2 += tray_ball_exit_x2(steps, is_opponent);
        }
        let bx0 = (x + x2 - 4).clamp(0, W as i32);
        let bx1 = (x + x2 + 4).clamp(0, W as i32);
        if bx0 < bx1 {
            min_x = min_x.min(bx0);
            max_x = max_x.max(bx1);
        }
    }
    if min_x >= max_x {
        (0, 0)
    } else {
        (
            (min_x as usize) / 8,
            (((max_x as usize) + 7) / 8).min(30),
        )
    }
}

/// Draw one side's `PartyTray` onto `fb` with unblended (`weight = 16`) opaque pixels so GBA
/// hardware `ST_OAM_OBJ_BLEND` + `REG_BLDALPHA` blends it directly against `BG3` (`M1005`).
fn draw_party_tray_unblended(fb: &mut FrameBuffer, tray: &PartyTray, is_opponent: bool) {
    let side = usize::from(is_opponent);
    if tray.weight(side) == 0 {
        return;
    }
    let hide_at = tray.hide_at[side];
    let bar_x2 = tray_bar_x2(tray.t, hide_at, is_opponent);
    let (bar_x, bar_y) = if is_opponent {
        (8, tray.foe_bar_y)
    } else {
        (232, 96)
    };
    let left = if is_opponent {
        bar_x + bar_x2 - 32
    } else {
        bar_x + bar_x2 - 96
    };
    let art = firered_data::battle_bg::party_summary_bar();
    let w = firered_data::battle_bg::PARTY_SUMMARY_BAR_W as i32;
    let exiting = hide_at.is_some_and(|h| tray.t > h);
    let bar_w = if is_opponent || !exiting {
        w
    } else {
        w * 3 / 2
    };
    let (_, fb_u32, _) = unsafe { fb.data[..PLAYFIELD_BYTES].align_to_mut::<u32>() };
    let px_start = (-left).max(0);
    let px_end = (W as i32 - left).min(bar_w);
    if px_start < px_end {
        for py in 0..firered_data::battle_bg::PARTY_SUMMARY_BAR_H as i32 {
            let y = bar_y + py;
            if !(0..PLAYFIELD_H as i32).contains(&y) {
                continue;
            }
            let dst_row = &mut fb_u32[(y as usize) * W..];
            let src_row_base = (py * w) as usize;
            for px in px_start..px_end {
                let sx = if is_opponent {
                    w - 1 - px
                } else if !exiting || px < 96 {
                    px
                } else if px < 128 {
                    px - 32
                } else {
                    px - 64
                };
                let i = (src_row_base + sx as usize) * 4;
                if art[i + 3] != 0 {
                    dst_row[(left + px) as usize] =
                        u32::from_le_bytes([art[i], art[i + 1], art[i + 2], 255]);
                }
            }
        }
    }
    let balls = if is_opponent {
        &tray.enemy
    } else {
        &tray.player
    };
    let Some(element) = firered_data::battle_bg::element("ball_party_summary") else {
        return;
    };
    for slot in 0..6usize {
        let ball = balls.get(slot).copied().unwrap_or(TrayBall::Empty);
        let sprite = if is_opponent { 5 - slot } else { slot };
        let (x, y) = if is_opponent {
            (30 + 10 * sprite as i32, 36)
        } else {
            (160 + 10 * sprite as i32, 92)
        };
        let mut x2 = tray_ball_x2(tray.t, tray_ball_delay(slot, is_opponent), is_opponent);
        if let Some(h) = hide_at {
            let steps = tray
                .t
                .saturating_sub(h)
                .saturating_sub(tray_ball_exit_delay(slot));
            x2 += tray_ball_exit_x2(steps, is_opponent);
        }
        let bx0 = x + x2 - 4;
        let px0 = (-bx0).max(0);
        let px1 = (W as i32 - bx0).min(8);
        if px0 >= px1 {
            continue;
        }
        let tile = element.tile(ball.tile());
        for py in 0..8i32 {
            let dy = y - 4 + py;
            if !(0..PLAYFIELD_H as i32).contains(&dy) {
                continue;
            }
            let dst_row = &mut fb_u32[(dy as usize) * W..];
            for px in px0..px1 {
                let i = ((py * 8 + px) as usize) * 4;
                if tile[i + 3] != 0 {
                    dst_row[(bx0 + px) as usize] =
                        u32::from_le_bytes([tile[i], tile[i + 1], tile[i + 2], 255]);
                }
            }
        }
    }
}

struct OamBuilder<'a> {
    oam: &'a mut [u16; 512],
    count: usize,
}

impl<'a> OamBuilder<'a> {
    fn new(oam: &'a mut [u16; 512]) -> Self {
        for i in 0..128 {
            oam[i * 4] = 0x0200; // Hide unused sprite slot
            oam[i * 4 + 1] = 0;
            oam[i * 4 + 2] = 0;
            oam[i * 4 + 3] = 0;
        }
        Self { oam, count: 0 }
    }

    fn set_affine(&mut self, mat_idx: usize, m: (i32, i32, i32, i32)) {
        let base = mat_idx * 16;
        self.oam[base + 3] = m.0 as i16 as u16;
        self.oam[base + 7] = m.1 as i16 as u16;
        self.oam[base + 11] = m.2 as i16 as u16;
        self.oam[base + 15] = m.3 as i16 as u16;
    }

    fn push_8bpp(
        &mut self,
        x: i32,
        y: i32,
        w_px: i32,
        h_px: i32,
        attr0_shape: u16,
        attr1_size: u16,
        tile_unit: u16,
        obj_blend: bool,
    ) -> bool {
        if x + w_px <= 0 || x >= W as i32 || y + h_px <= 0 || y >= PLAYFIELD_H as i32 {
            return true;
        }
        if self.count >= 64 {
            return false;
        }
        let blend_bits = if obj_blend { 0x0400u16 } else { 0 };
        let y_u16 = (y & 0xFF) as u16;
        let x_u16 = (x & 0x1FF) as u16;
        // 8bpp (`0x2000`) | OBJ Priority 1 (`1 << 10 = 0x0400` in attr2)
        self.oam[self.count * 4] = y_u16 | 0x2000 | blend_bits | attr0_shape;
        self.oam[self.count * 4 + 1] = x_u16 | attr1_size;
        self.oam[self.count * 4 + 2] = (tile_unit & 0x03FF) | (1 << 10);
        self.count += 1;
        true
    }

    fn push_64x64_affine_double_8bpp(
        &mut self,
        cx: i32,
        cy: i32,
        mat_idx: u16,
        tile_unit: u16,
        obj_blend: bool,
    ) -> bool {
        let oam_x = cx - 64;
        let oam_y = cy - 64;
        if oam_x + 128 <= 0 || oam_x >= W as i32 || oam_y + 128 <= 0 || oam_y >= PLAYFIELD_H as i32
        {
            return true;
        }
        if oam_y < -96 || self.count >= 64 {
            return false;
        }
        let blend_bits = if obj_blend { 0x0400u16 } else { 0 };
        let y_u16 = (oam_y & 0xFF) as u16;
        let x_u16 = (oam_x & 0x1FF) as u16;
        // Double-Size Affine (`0x0300`) | 8bpp (`0x2000`) | Square (`0`)
        self.oam[self.count * 4] = y_u16 | 0x0300 | 0x2000 | blend_bits;
        // Size 3 (`64×64` -> `3 << 14`) | Affine Matrix `mat_idx` (`<< 9`)
        self.oam[self.count * 4 + 1] = x_u16 | (mat_idx << 9) | (3 << 14);
        self.oam[self.count * 4 + 2] = (tile_unit & 0x03FF) | (1 << 10);
        self.count += 1;
        true
    }
}

#[cfg_attr(target_os = "none", instruction_set(arm::a32))]
#[inline(never)]
unsafe fn scan_vfx_tile_occupancy_iwram(
    fb_u32: *mut u32,
    tx0: usize,
    tx1: usize,
    ty0: usize,
    ty1: usize,
    occ_out: *mut u32,
) -> bool {
    let mut any_occ = false;
    let mut ty = ty0;
    while ty < ty1 {
        let mut row_bits = 0u32;
        let py0 = ty * 8;
        let mut tx = tx0;
        while tx < tx1 {
            let px0 = tx * 8;
            let mut acc = 0u32;
            let mut py = 0usize;
            while py < 8 {
                let r = unsafe { fb_u32.add((py0 + py) * W + px0) };
                acc |= unsafe {
                    *r | *r.add(1)
                        | *r.add(2)
                        | *r.add(3)
                        | *r.add(4)
                        | *r.add(5)
                        | *r.add(6)
                        | *r.add(7)
                };
                py += 1;
            }
            if (acc >> 24) != 0 {
                row_bits |= 1u32 << tx;
            } else if acc != 0 {
                let mut py = 0usize;
                while py < 8 {
                    let r = unsafe { fb_u32.add((py0 + py) * W + px0) };
                    let mut k = 0usize;
                    while k < 8 {
                        unsafe {
                            *r.add(k) = 0;
                        }
                        k += 1;
                    }
                    py += 1;
                }
            }
            tx += 1;
        }
        unsafe {
            *occ_out.add(ty) = row_bits;
        }
        any_occ |= row_bits != 0;
        ty += 1;
    }
    any_occ
}

/// Compute the tight `(tx0, tx1, ty0, ty1)` tile bounding box (`0..=30, 0..=14`) of visible
/// `PictureLayer::Sprite` items in `band` matching `want_blend` (plus `drawn_trainer_ball` when
/// `include_trainer_ball`), returning `None` in O(sprites) when nothing will draw in this pass!
fn move_anim_band_tile_bounds(
    ma: &crate::move_anim::MoveAnim<'_>,
    band: AnimBand,
    want_blend: bool,
    include_trainer_ball: bool,
) -> Option<(usize, usize, usize, usize)> {
    const GFX_LESS: &[&str] = &[
        "gSimplePaletteBlendSpriteTemplate",
        "gComplexPaletteBlendSpriteTemplate",
        "gSlideMonToOriginalPosSpriteTemplate",
        "gSlideMonToOffsetSpriteTemplate",
        "gSlideMonToOffsetAndBackSpriteTemplate",
        "gHorizontalLungeSpriteTemplate",
        "gVerticalDipSpriteTemplate",
        "gBowMonSpriteTemplate",
        "gShakeMonOrTerrainSpriteTemplate",
    ];
    let gfx = firered_data::move_anim_gfx::MoveAnimGfx::shared();
    let attacker_is_player = !ma.enemy_is_attacker();
    let has_alpha = ma.alpha_blend().is_some();
    let mut min_x = i32::MAX;
    let mut min_y = i32::MAX;
    let mut max_x = i32::MIN;
    let mut max_y = i32::MIN;
    let mut union_rect = |x0: i32, y0: i32, x1: i32, y1: i32| {
        let cx0 = x0.clamp(0, W as i32);
        let cy0 = y0.clamp(0, PLAYFIELD_H as i32);
        let cx1 = x1.clamp(0, W as i32);
        let cy1 = y1.clamp(0, PLAYFIELD_H as i32);
        if cx0 < cx1 && cy0 < cy1 {
            min_x = min_x.min(cx0);
            min_y = min_y.min(cy0);
            max_x = max_x.max(cx1);
            max_y = max_y.max(cy1);
        }
    };

    for layer in ma.picture_layers(band) {
        let crate::move_anim::PictureLayer::Sprite(sp) = layer else {
            continue;
        };
        if crate::move_anim::MoveAnim::sprite_hidden(sp)
            || matches!(sp.kind, crate::move_anim::SpriteKind::MonMove)
            || GFX_LESS.contains(&sp.template.as_str())
        {
            continue;
        }
        let tg_opt = if sp.template.starts_with("StudioSprite:") {
            None
        } else {
            gfx.template(&sp.template)
        };
        let is_blended = has_alpha && tg_opt.is_some_and(|tg| sp.blends(tg.blend));
        if is_blended != want_blend {
            continue;
        }
        let side = sp.anchor_override.unwrap_or(sp.side);
        let anchor_player = (side as i32 == crate::move_anim::ANIM_TARGET) != attacker_is_player;
        let anchor_side = if anchor_player == attacker_is_player {
            crate::move_anim::ANIM_ATTACKER
        } else {
            crate::move_anim::ANIM_TARGET
        };
        let cx = ma.anchor(anchor_side).coord_x();
        let cy = ma.pic_offset_y_side(anchor_side);
        let (ox, oy) = crate::move_anim::MoveAnim::offset(sp);
        let mut x = cx + sp.x as i32 + ox;
        let mut y = cy + sp.y as i32 + oy;
        let (draw_w, draw_h) = if let Some(tg) = tg_opt {
            let (w, h, _) = crate::move_anim::MoveAnim::sprite_tile_layout(sp)
                .unwrap_or((tg.w as i32, tg.h as i32, 0));
            x += (w - tg.w as i32) / 2;
            y += (h - tg.h as i32) / 2;
            if tg.double_size && crate::move_anim::MoveAnim::sprite_matrix(sp).is_some() {
                (w * 2, h * 2)
            } else {
                (w, h)
            }
        } else {
            (64, 64)
        };
        union_rect(
            x - draw_w / 2 - 2,
            y - draw_h / 2 - 2,
            x + (draw_w + 1) / 2 + 2,
            y + (draw_h + 1) / 2 + 2,
        );
    }

    if include_trainer_ball {
        if let Some((_, x, y)) = ma.drawn_trainer_ball() {
            union_rect(x - 8, y - 8, x + 8, y + 8);
        }
    }

    if min_x < max_x && min_y < max_y {
        Some((
            (min_x as usize) / 8,
            (((max_x as usize) + 7) / 8).min(30),
            (min_y as usize) / 8,
            (((max_y as usize) + 7) / 8).min(14),
        ))
    } else {
        None
    }
}

/// Scan `tx_min..tx_max, ty_min..ty_max` on `fb_u32`, greedily pack occupied `8×8` tiles into
/// hardware OAM rectangles, emit `8bpp` OAM entries + tile bytes, and zero dirty pixels in place.
#[allow(clippy::too_many_arguments)]
fn extract_sparse_vfx_layer(
    fb_u32: &mut [u32],
    tx_min: usize,
    tx_max: usize,
    ty_min: usize,
    ty_max: usize,
    obj_blend: bool,
    q: &mut PalQuantizer<'_>,
    vfx_tiles_buf: &mut [u8],
    vfx_tiles_used: &mut usize,
    oam: &mut OamBuilder<'_>,
) -> bool {
    let tx0 = tx_min.min(30);
    let tx1 = tx_max.min(30);
    let ty0 = ty_min.min(14);
    let ty1 = ty_max.min(14);
    if tx0 >= tx1 || ty0 >= ty1 {
        return true;
    }
    let mut occ = [0u32; 14];
    let any_occ = unsafe {
        scan_vfx_tile_occupancy_iwram(fb_u32.as_mut_ptr(), tx0, tx1, ty0, ty1, occ.as_mut_ptr())
    };
    if !any_occ {
        return true;
    }

    // Candidate GBA OAM shapes: `(tw, th, min_occupied, attr0_shape, attr1_size)`
    const SHAPES: [(usize, usize, u32, u16, u16); 8] = [
        (4, 4, 8, 0 << 14, 2 << 14), // 32x32
        (4, 2, 4, 1 << 14, 2 << 14), // 32x16
        (2, 4, 4, 2 << 14, 2 << 14), // 16x32
        (4, 1, 3, 1 << 14, 1 << 14), // 32x8
        (2, 2, 2, 0 << 14, 1 << 14), // 16x16
        (2, 1, 2, 1 << 14, 0 << 14), // 16x8
        (1, 2, 2, 2 << 14, 0 << 14), // 8x16
        (1, 1, 1, 0 << 14, 0 << 14), // 8x8
    ];

    for ty in ty0..ty1 {
        while occ[ty] != 0 {
            let tx = occ[ty].trailing_zeros() as usize;
            let mut picked = SHAPES[7];
            for &(tw, th, min_occ, sh, sz) in &SHAPES[..7] {
                if tx + tw > 30 || ty + th > 14 {
                    continue;
                }
                let x_mask = ((1u32 << tw) - 1) << tx;
                let mut count = 0u32;
                for dy in 0..th {
                    count += (occ[ty + dy] & x_mask).count_ones();
                }
                if count >= min_occ {
                    picked = (tw, th, min_occ, sh, sz);
                    break;
                }
            }
            let (tw, th, _, attr0_shape, attr1_size) = picked;
            let need_tiles = tw * th;
            let max_vfx_tiles = vfx_tiles_buf.len() / 64;
            if *vfx_tiles_used + need_tiles > max_vfx_tiles {
                return false;
            }
            let base_unit = 640u16 + (*vfx_tiles_used as u16) * 2;
            if !oam.push_8bpp(
                (tx * 8) as i32,
                (ty * 8) as i32,
                (tw * 8) as i32,
                (th * 8) as i32,
                attr0_shape,
                attr1_size,
                base_unit,
                obj_blend,
            ) {
                return false;
            }
            let dst_off = *vfx_tiles_used * 64;
            if !pack_canvas_rect_to_8bpp_oam_and_clear(
                &mut fb_u32[ty * 8 * W..],
                W,
                tx,
                tw,
                th,
                q,
                &mut vfx_tiles_buf[dst_off..dst_off + need_tiles * 64],
            ) {
                return false;
            }
            *vfx_tiles_used += need_tiles;
            let clear_mask = !(((1u32 << tw) - 1) << tx);
            for dy in 0..th {
                occ[ty + dy] &= clear_mask;
            }
        }
    }
    true
}

impl Battle {
    pub(crate) fn can_use_gba_mode0(&self) -> bool {
        if self.native_sendout_rendering()
            || self
                .native_sendout
                .as_ref()
                .is_some_and(|n| n.opening.is_some())
            || self.caught_naming_return.returned()
            || !matches!(
                self.phase,
                BattlePhase::Intro
                    | BattlePhase::Menu
                    | BattlePhase::MoveSelect
                    | BattlePhase::Resolving { .. }
            )
            || self.single_party.is_some()
            || self.single_party_out_fade().is_some()
            || self.caught_naming_enter_fade.is_some()
            || self.pokedude.is_some()
            || self.dex_info.is_some()
            || self.caught_backdrop
            || self.flute_script.is_some()
            || self.safari_selection.is_some()
            || self.has_oak_run_warning()
            || self.single_faint_decision_cursor().is_some()
            || !self.studio_moves.is_empty()
            || crate::studio_ui::hud_enabled()
            || crate::studio_ui::battle_actions().is_some()
        {
            return false;
        }
        if let Some(ma) = self.move_anim.as_ref() {
            let (anim_bg, _) = ma.bg_state();
            if anim_bg.and_then(firered_data::battle_bg::move_anim_bg).is_some()
                || ma.surf_wave().is_some()
                || ma.preview_sprites.is_some()
                || ma.attract_bg_alpha() > 0
                || ma.drawn_castform().is_some_and(|v| v.mosaic > 0)
                || ma.has_extrasensory_scanline()
                || ma.drawn_minimize().is_some()
                || ma.drawn_role_play().is_some()
                // Mode 0 stages a single terrain BG and shares the actor's
                // 8bpp OBJ tiles with its traces. Use the existing software
                // compositor for additional layers and recolored copies.
                || ma.traces().iter().any(|trace| trace.palette.is_some())
                || ma.morning_sun().is_some()
                || ma.curse_window().is_some()
                || ma.sandstorm().is_some()
                || ma.scrolling_fog().is_some()
                || ma.scary_face_alpha() != 0
                || ma.fake_out_inset() != 0
                || ma.spotlight_window
                || ma.field_fade_first_line != 0
                || ma.resetting_falling_lines().is_some()
                || ma.resetting_cure_window().is_some()
                || ma.drawn_double_team.is_some()
                || ma.drawn_mon_bg_copies().any(|copy| {
                    ma.acid_armor(copy.id).is_some()
                        || ma.spite_shadow(copy.id).is_some()
                        || ma.memento_window(copy.id).is_some()
                        || ma.memento_behind_actor(copy.id)
                })
            {
                return false;
            }
        }
        true
    }

    pub(crate) fn try_stage_gba_mode0(
        &self,
        exit_fade: Option<&crate::fade::FastBlackFade>,
        global_fade: Option<([i32; 3], u8)>,
        state: &mut GbaBattleMode0State,
        scratch_fb: &mut FrameBuffer,
        force_reset: bool,
    ) -> bool {
        if !self.can_use_gba_mode0()
            || scratch_fb.width != W as u32
            || scratch_fb.height < SCREEN_H as u32
            || scratch_fb.data.len() < W * SCREEN_H as usize * 4
        {
            return false;
        }
        if force_reset {
            state.reset_caches();
            scratch_fb.data[..PLAYFIELD_BYTES].fill(0);
            state.scratch_head_dirty = false;
        } else if state.scratch_head_dirty {
            scratch_fb.data[..16_384].fill(0);
            state.scratch_head_dirty = false;
        }
        state.bg3_tiles_words = 0;
        state.bg0_tiles_dirty = false;
        state.enemy_pic_dirty = false;
        state.player_pic_dirty = false;
        state.enemy_hb_dirty = false;
        state.player_hb_dirty = false;
        state.vfx_tiles_words = 0;

        let mut frame_blend: Option<(u8, u8)> = None;
        let mut require_blend = |eva: u8, evb: u8| -> bool {
            let pair = (eva.min(16), evb.min(16));
            match frame_blend {
                None => {
                    frame_blend = Some(pair);
                    true
                }
                Some(prev) => prev == pair,
            }
        };

        let tutorial_intro =
            matches!(self.phase, BattlePhase::Intro) && self.has_first_battle_tutorial();
        let box_cleared = intro_box_cleared(self.sendout_t, tutorial_intro);
        let oak_win_swapped = self.oak_page.as_deref().is_some_and(OakPage::swapped);
        let oak_page_keep = self.oak_page.as_ref().map(|p| p.keep());
        let dark_bg_keep = oak_page_keep.unwrap_or_else(|| dark_stage_keep(self.sendout_t, tutorial_intro, 0));
        let dark_obj_keep = oak_page_keep.unwrap_or_else(|| dark_stage_keep(self.sendout_t, tutorial_intro, 1));
        let burst = self.sendout_t.and_then(burst_fade).is_some()
            || self
                .foe_sendout_t
                .is_some_and(|t| (FOE_FLASH..FOE_FLASH + FOE_FLASH_LEN).contains(&t));
        let burst_y = self.sendout_t.and_then(burst_fade).unwrap_or(16);
        let (_, bg_fade) = self
            .move_anim
            .as_ref()
            .map(|ma| ma.bg_state())
            .unwrap_or((None, 0));
        let has_script_fade = self
            .move_anim
            .as_ref()
            .and_then(|ma| ma.script_fade())
            .is_some();
        let bg_mix = |c: Rgba| {
            let c = if has_script_fade {
                c
            } else {
                match exit_fade {
                    Some(f) => f.bg_pixel(c),
                    None => c,
                }
            };
            apply_global_fade(c, global_fade)
        };
        let obj_mix = |c: Rgba| {
            let c = if has_script_fade {
                c
            } else {
                match exit_fade {
                    Some(f) => f.obj_pixel(c),
                    None => c,
                }
            };
            apply_global_fade(c, global_fade)
        };
        let fast_fade_bits = exit_fade.map_or(0u64, |f| {
            0x10000 | (u64::from(f.bg_reduction()) << 8) | u64::from(f.obj_reduction())
        });
        let global_fade_bits = global_fade.map_or(0u64, |(t5, c)| {
            0x100_0000
                | (u64::from(c) << 16)
                | (((t5[0] as u64) & 31) << 10)
                | (((t5[1] as u64) & 31) << 5)
                | ((t5[2] as u64) & 31)
        });

        // ── 1. Stage `BG0` (`y = 112..160`, tiles `1..=180`) FIRST before `119_040..153_600` ──
        let bg0_content_key = {
            let mut bh = 0x8422_2325_cbf2_9ce4u64;
            if let Some(p) = self.oak_page.as_ref().filter(|p| p.swapped()) {
                bh = mix64(bh, 0x0A41_0000 | (p.revealed(self.per_char()) as u64));
                for line in p.lines.iter().take(2) {
                    bh = mix_bytes(bh, line.as_bytes());
                }
            } else if box_cleared {
                let voice_rev = self
                    .sendout_t
                    .map_or(0, |t| crate::battle::voiceover_revealed(t, self.per_char()));
                bh = mix64(bh, 0x0A42_0000 | (voice_rev as u64));
                for line in VOICEOVER_LINES.iter() {
                    bh = mix_bytes(bh, line.as_bytes());
                }
            } else {
                let action_up = matches!(self.phase, BattlePhase::Menu)
                    || self.single_party_leaving_action_menu()
                    || self.escape_keeps_action_menu();
                let move_up = matches!(self.phase, BattlePhase::MoveSelect);
                bh = mix64(
                    bh,
                    (u64::from(action_up) << 16)
                        | (u64::from(move_up) << 15)
                        | (u64::from(self.safari) << 14)
                        | (((self.cursor as u64) & 0xF) << 8)
                        | ((self.move_cursor as u64) & 0xF),
                );
                if move_up {
                    let info = self.active_move_info();
                    for ((name, pp), (max_pp, ty)) in
                        self.player.moves.iter().take(4).zip(info.iter())
                    {
                        bh = mix_bytes(bh, name.as_bytes());
                        bh = mix_bytes(bh, ty.as_bytes());
                        bh = mix64(bh, (u64::from(*pp) << 8) | u64::from(*max_pp));
                    }
                }
                let native_epoch = self.native_text.as_ref().map_or(0, |t| t.visible_epoch());
                bh = mix64(bh, native_epoch);
                let budget = if self.native_text.is_none() && self.message_up() {
                    self.typed_revealed()
                } else {
                    0
                };
                bh = mix64(bh, budget as u64);
                for line in self.message.iter().take(2) {
                    bh = mix_bytes(bh, line.as_bytes());
                }
                let wait_arrow = !self.escape_keeps_action_menu()
                    && self.native_text.is_none()
                    && self.move_selection_page.is_none()
                    && self.message_waits_for_a()
                    && !self.message.is_empty();
                let arrow_code = if wait_arrow {
                    (self.arrow_dy() + 8) as u64
                } else {
                    0
                };
                bh = mix64(bh, arrow_code);
                if let Some(msp) = &self.move_selection_page {
                    bh = mix64(
                        bh,
                        0x4D53_5000
                            | ((msp.printer.typed() as u64) << 2)
                            | u64::from(msp.printer.waiting()),
                    );
                }
                if let Some(up_box) = self.level_box {
                    bh = mix64(bh, 0x1E7E_1B00 | u64::from(up_box.page));
                    for &(delta, val) in &up_box.rows {
                        bh = mix64(bh, ((delta as u16 as u64) << 16) | u64::from(val));
                    }
                }
            }
            bh | 1
        };

        let has_lvlbox = !box_cleared && !oak_win_swapped && self.level_box.is_some();
        if state.bg0_lvlbox_shown != has_lvlbox {
            state.bg0_lvlbox_shown = has_lvlbox;
            state.bg0_sb_init_needed = true;
        }

        if state.last_bg0_content_key != bg0_content_key {
            if !self.rebuild_bg0_tiles(
                state,
                scratch_fb,
                box_cleared,
                oak_win_swapped,
                has_lvlbox,
                bg0_content_key,
            ) {
                return false;
            }
        }

        let bg0_pal_key = mix64(
            bg0_content_key,
            fast_fade_bits ^ global_fade_bits.rotate_left(17) ^ (u64::from(box_cleared) << 40),
        ) | 1;
        if state.last_bg0_pal_key != bg0_pal_key {
            let n = usize::from(state.bg0_pal_len);
            for i in 0..n {
                let mut c = state.unfaded_bg0_pal[i];
                if box_cleared && dark_bg_keep < 8 && c == Rgba::rgb(0x28, 0x50, 0x88) {
                    c = Rgba::new(
                        darken_pixel(c.r, dark_bg_keep),
                        darken_pixel(c.g, dark_bg_keep),
                        darken_pixel(c.b, dark_bg_keep),
                        255,
                    );
                }
                let c = if box_cleared || oak_win_swapped {
                    apply_global_fade(c, global_fade)
                } else {
                    bg_mix(c)
                };
                state.staged_bg_pltt[32 + i] = rgba_to_bgr555(c);
            }
            state.last_bg0_pal_key = bg0_pal_key;
            state.bg_pltt_dirty = true;
        }

        // ── 2. Stage Battler Pictures, Healthboxes & Sparse VFX + Build `OAM` ──
        let icons = self
            .studio_icons
            .as_deref()
            .unwrap_or_else(|| firered_data::icons::IconDb::shared());
        let enemy_pid = self
            .enemy_picture_personality
            .unwrap_or(self.enemy.personality);
        let player_pid = self
            .player_picture_personality
            .unwrap_or(self.player.personality);
        let disp_enemy = self.displayed_enemy();
        let enemy_level = disp_enemy.level;
        let enemy_hp = disp_enemy.hp;
        let enemy_ball_kind = crate::ball_anim::BallKind::from_mon(disp_enemy);

        let (enemy_dash_x, player_dash_x) = self.debug_dash_offsets();
        let (enemy_hit_x, player_hit_x, enemy_hit_y, player_hit_y) = self.debug_hit_offsets();
        let (mut enemy_sprite_x, mut enemy_sprite_y, mut player_sprite_x, mut player_sprite_y) =
            self.debug_mon_sprite_offsets();
        if let Some(anim) = self.single_faint.as_ref().and_then(|f| f.swap.as_deref()) {
            let (x, y) = anim.drawn_battler_offset(0);
            player_sprite_x += x;
            player_sprite_y += y;
            let (x, y) = anim.drawn_battler_offset(1);
            enemy_sprite_x += x;
            enemy_sprite_y += y;
        }
        let enemy_substitute = self.shown_substitute(false);
        let player_substitute = self.shown_substitute(true);
        let enemy_picture_alpha = self
            .picture_animation()
            .map_or(16, |a| a.drawn_picture_alpha(1));
        let player_picture_alpha = self
            .picture_animation()
            .map_or(16, |a| a.drawn_picture_alpha(0));
        let (enemy_sprite_rot, player_sprite_rot) = self.debug_mon_sprite_rotation();

        let ball_frame = self.ball_anim.as_ref().map(|b| b.frame());
        let mon_scale = if self.caught.is_some()
            || self.old_man_caught
            || self.pokedude_caught_ball.is_some()
        {
            0.0
        } else {
            ball_frame.map(|f| f.mon_scale).unwrap_or(1.0)
        };
        let enemy_bg_copy = self
            .move_anim
            .as_ref()
            .and_then(|ma| ma.drawn_mon_bg_copies().find(|c| c.id == 1));
        let player_bg_copy = self
            .move_anim
            .as_ref()
            .and_then(|ma| ma.drawn_mon_bg_copies().find(|c| c.id == 0));
        let (mut foe_hidden, mut player_hidden) = self
            .move_anim
            .as_ref()
            .map(|ma| ma.mon_hidden())
            .unwrap_or((false, false));
        if enemy_bg_copy.is_some() {
            foe_hidden = false;
        }
        if player_bg_copy.is_some() {
            player_hidden = false;
        }
        foe_hidden |= semi_target_move(self, true).is_some()
            || self.forced_switch_picture_offscreen(false)
            || self.future_hit_hidden(false);
        player_hidden |= self.forced_switch_picture_offscreen(true)
            || self.faint_picture_hidden(false)
            || semi_target_move(self, false).is_some()
            || self.future_hit_hidden(true);

        let foe_sendout = self.foe_sendout_t;
        let portrait_name: Option<&str> =
            if self.win_slide.is_some() || matches!(self.phase, BattlePhase::Intro) {
                match self.phase {
                    BattlePhase::Intro if !foe_sendout.is_some_and(|t| t >= FOE_BALL_OPEN) => {
                        self.trainer_pic.as_deref()
                    }
                    BattlePhase::Intro => None,
                    _ => self.trainer_pic.as_deref(),
                }
            } else {
                None
            };
        let portrait_packed = portrait_name.and_then(firered_data::battle_bg::trainer_pic_packed);
        let portrait = if portrait_packed.is_some() {
            None
        } else {
            portrait_name.and_then(firered_data::battle_bg::trainer_pic)
        };
        let has_portrait = portrait_packed.is_some() || portrait.is_some();
        foe_hidden |= self.faint_picture_hidden(true) && !has_portrait;

        let (mut enemy_ox, mut enemy_oy) = self.single_picture_origin(icons, false);
        let (mut player_ox, mut player_oy) = self.single_picture_origin(icons, true);
        if enemy_substitute {
            (enemy_ox, enemy_oy) = Self::substitute_origin(false);
        }
        if player_substitute {
            (player_ox, player_oy) = Self::substitute_origin(true);
        }
        if let Some(f) = &self.single_faint {
            if f.phase == 1 {
                if f.enemy {
                    enemy_oy += f.visual.offset;
                } else {
                    player_oy += f.visual.offset;
                }
            }
        }
        if let Some(copy) = enemy_bg_copy {
            enemy_ox = copy.x + copy.offset[0] - 32;
            enemy_oy = copy.y + copy.offset[1] - 32;
            enemy_sprite_x = 0;
            enemy_sprite_y = 0;
        }
        if let Some(copy) = player_bg_copy {
            player_ox = copy.x + copy.offset[0] - 32;
            player_oy = copy.y + copy.offset[1] - 32;
            player_sprite_x = 0;
            player_sprite_y = 0;
        }
        let player_bob = if player_bg_copy.is_some() {
            0
        } else {
            self.bounce_off(true) + i32::from(player_substitute && self.bounce_t.is_none())
        };

        let pic_window = self.move_anim.as_ref().and_then(|ma| ma.picture_window());
        let enemy_has_pic_win = pic_window.is_some_and(|m| m.actor() == 1);
        let player_has_pic_win = pic_window.is_some_and(|m| m.actor() == 0);

        // Shared dynamic VFX palette (`OBJ_PLTT[168..256]`, 88 entries), rebuilt whenever VFX or
        // PictureWindow overflow runs on this frame.
        let mut vfx_unfaded_pal = [Rgba::TRANSPARENT; 88];
        let mut vfx_pal_len = 0usize;
        let mut vfx_pal_used_by_pic_win = false;

        // Split `scratch_fb.data` into disjoint mutable borrows so we never reallocate:
        // `[0..107_520]` = zero-maintained playfield RGBA canvas (`&mut [u32]`),
        // `[119_040..152_832]` = staged OBJ tiles + OAM.
        let fb_ptr: *mut FrameBuffer = scratch_fb;

        // ── 2a. Enemy `64×64` Picture (`OBJ_VRAM` unit `0`, `OBJ_PLTT[1..48]`) ──
        let enemy_faint_rows: usize = self
            .single_faint
            .as_ref()
            .filter(|f| f.enemy && f.phase == 1 && f.visual.offset > 0)
            .map_or(64, |f| (f.visual.rows.max(0) as usize * 8).min(64));
        let mut has_enemy_trace = false;
        let mut has_player_trace = false;
        if let Some(ma) = self.move_anim.as_ref() {
            for band in [AnimBand::BehindBoth, AnimBand::Between, AnimBand::InFront] {
                for layer in ma.picture_layers(band) {
                    if let crate::move_anim::PictureLayer::Trace(tr) = layer {
                        if tr.actor == 0 {
                            has_player_trace = true;
                        } else {
                            has_enemy_trace = true;
                        }
                    }
                }
            }
        }
        let enemy_visible = !foe_hidden && (has_portrait || mon_scale > 0.0) && enemy_faint_rows > 0;
        let enemy_tiles_needed = enemy_visible || has_enemy_trace;
        let enemy_pic_key = if !enemy_tiles_needed {
            0
        } else if has_portrait {
            mix_bytes(0xE100_0001, portrait_name.unwrap_or("").as_bytes()) | 1
        } else if enemy_has_pic_win {
            0 // always rebuild while stat/metal/cure PictureWindow ripples across sprite
        } else {
            let mut k = mix_bytes(0xE200_0001, self.enemy.species.as_bytes());
            k = mix64(
                k,
                (u64::from(enemy_pid) << 16)
                    | (u64::from(self.enemy.shiny) << 10)
                    | (u64::from(self.ghost_art_visible()) << 9)
                    | (u64::from(enemy_substitute) << 8)
                    | (enemy_faint_rows as u64),
            );
            if self.single_transform_art(false).is_some()
                || self.single_castform_art(icons, false).is_some()
            {
                k = mix64(k, self.frame as u64);
            }
            k | 1
        };

        if enemy_tiles_needed && (enemy_pic_key == 0 || state.last_enemy_pic_key != enemy_pic_key) {
            let transformed_front = self.single_transform_art(false);
            let form_front = self.single_castform_art(icons, false);
            let packed_src = if has_portrait {
                portrait_packed
            } else if !self.ghost_art_visible()
                && !enemy_substitute
                && transformed_front.is_none()
                && form_front.is_none()
            {
                icons.front_packed(&self.enemy.species, enemy_pid)
            } else {
                None
            };
            let fast_4bpp = (!enemy_has_pic_win)
                .then(|| packed_src.and_then(|p| p.mode_4bpp_raw().map(|r| (p, r))))
                .flatten();
            if let Some((_, (src4, pal64))) = fast_4bpp {
                let shiny_sp = (!has_portrait && self.enemy.shiny)
                    .then_some(self.enemy.species.as_str());
                let fb_ref = unsafe { &mut *fb_ptr };
                let dst = &mut fb_ref.data[OFF_ENEMY_PIC..OFF_ENEMY_PIC + 4096];
                state.enemy_pic_pal_len = pack_64x64_4bpp_rom_to_8bpp_oam(
                    src4,
                    pal64,
                    shiny_sp,
                    enemy_faint_rows,
                    1,
                    &mut state.unfaded_enemy_pic_pal,
                    dst,
                ) as u8;
            } else {
                let fb_ref = unsafe { &mut *fb_ptr };
                if let Some(pic) = portrait {
                    super::drawing::blit_rgba_opaque_clipped(fb_ref, pic.pixels, 64, 64, 0, 0, 64);
                } else if let Some(pf) = packed_src {
                    pf.blit_band_with_pal_lut(
                        &mut fb_ref.data,
                        W,
                        64,
                        64,
                        0,
                        0,
                        0,
                        enemy_faint_rows,
                        0,
                        64,
                        false,
                        false,
                        false,
                        |px| {
                            let rgb = if self.enemy.shiny {
                                firered_data::battle_bg::remap_shiny_rgb(
                                    &self.enemy.species,
                                    [px[0], px[1], px[2]],
                                )
                            } else {
                                [px[0], px[1], px[2]]
                            };
                            u32::from_le_bytes([rgb[0], rgb[1], rgb[2], 255])
                        },
                    );
                } else {
                    let normal_front = icons.front_for(&self.enemy.species, enemy_pid);
                    let shiny_owned = if self.enemy.shiny
                        && !self.ghost_art_visible()
                        && !enemy_substitute
                        && transformed_front.is_none()
                        && form_front.is_none()
                    {
                        normal_front
                            .as_deref()
                            .and_then(|b| firered_data::battle_bg::tint_shiny(&self.enemy.species, b))
                    } else {
                        None
                    };
                    let rgba: Option<&[u8]> = if self.ghost_art_visible() {
                        Some(include_bytes!("../../../../assets/battle_ghost.rgba").as_slice())
                    } else if enemy_substitute {
                        Some(Self::substitute_art(false))
                    } else if transformed_front.is_some() {
                        transformed_front.as_deref()
                    } else if let Some(art) = form_front {
                        Some(art)
                    } else if let Some(ref s) = shiny_owned {
                        Some(s.as_slice())
                    } else {
                        normal_front.as_deref()
                    };
                    if let Some(rgba) = rgba {
                        super::drawing::blit_rgba_opaque_clipped(
                            fb_ref,
                            rgba,
                            64,
                            enemy_faint_rows as i32,
                            0,
                            0,
                            enemy_faint_rows as i32,
                        );
                    }
                }
                if enemy_has_pic_win {
                    if let (Some(ma), Some(mask)) = (self.move_anim.as_ref(), pic_window) {
                        let (dx, dy) = ma.drawn_battler_offset(1);
                        apply_picture_window_local_64x64(
                            fb_ref,
                            ma,
                            mask,
                            (enemy_ox + dx, enemy_oy + dy),
                        );
                    }
                    vfx_pal_used_by_pic_win = true;
                }
                let (playfield_bytes, rest) =
                    fb_ref.data.split_at_mut(PLAYFIELD_BYTES);
                let (_, fb_u32, _) = unsafe { playfield_bytes.align_to_mut::<u32>() };
                let dst = &mut rest
                    [OFF_ENEMY_PIC - PLAYFIELD_BYTES..OFF_ENEMY_PIC - PLAYFIELD_BYTES + 4096];
                let mut q = PalQuantizer::new(&mut state.unfaded_enemy_pic_pal, 1).with_overflow(
                    &mut vfx_unfaded_pal,
                    &mut vfx_pal_len,
                    168,
                );
                if !pack_canvas_rect_to_8bpp_oam_and_clear(fb_u32, W, 0, 8, 8, &mut q, dst) {
                    return false;
                }
                state.enemy_pic_pal_len = q.len as u8;
            }
            state.last_enemy_pic_key = enemy_pic_key;
            state.last_enemy_pal_key = 0;
            state.enemy_pic_dirty = true;
        }

        // ── 2b. Player `64×64` Picture (`OBJ_VRAM` unit `128`, `OBJ_PLTT[48..96]`) ──
        let sendout = self.sendout_t;
        let mon_out = !self.safari
            && !self.old_man
            && match sendout {
                Some(t) => t >= SEND_OUT_RELEASE,
                None => !matches!(self.phase, BattlePhase::Intro),
            };
        let show_back_pic =
            self.safari || self.old_man || (matches!(self.phase, BattlePhase::Intro) && !mon_out);
        let back_throw_frame = if show_back_pic {
            let f = if self.old_man {
                self.ball_anim.as_ref().map_or(0, |a| match a.t {
                    0..=23 => 1,
                    24..=32 => 2,
                    33..=56 => 3,
                    _ => 0,
                })
            } else {
                match sendout {
                    Some(0) | None => 0,
                    Some(t) => firered_data::battle_bg::trainer_back_throw_frame(t - 1),
                }
            };
            self.move_anim
                .as_ref()
                .and_then(|a| a.drawn_safari_player_pose())
                .map_or(f, |pose| pose.0)
        } else {
            0
        };
        let player_faint_rows: usize = self
            .single_faint
            .as_ref()
            .filter(|f| !f.enemy && f.phase == 1 && f.visual.offset > 0)
            .map_or(64, |f| (f.visual.rows.max(0) as usize * 8).min(64));
        let player_visible =
            (show_back_pic || (!player_hidden && mon_out)) && player_faint_rows > 0;
        let player_tiles_needed = player_visible || has_player_trace;
        let player_pic_key = if !player_tiles_needed {
            0
        } else if show_back_pic {
            0xE300_0001
                | ((back_throw_frame as u64) << 8)
                | (u64::from(self.old_man) << 2)
                | (u64::from(self.player_female) << 1)
        } else if player_has_pic_win {
            0
        } else {
            let mut k = mix_bytes(0xE400_0001, self.player.species.as_bytes());
            k = mix64(
                k,
                (u64::from(player_pid) << 16)
                    | (u64::from(self.player.shiny) << 10)
                    | (u64::from(player_substitute) << 8)
                    | (player_faint_rows as u64),
            );
            if self.single_transform_art(true).is_some()
                || self.single_castform_art(icons, true).is_some()
            {
                k = mix64(k, self.frame as u64);
            }
            k | 1
        };

        if player_tiles_needed && (player_pic_key == 0 || state.last_player_pic_key != player_pic_key) {
            let transformed_back = self.single_transform_art(true);
            let form_back = self.single_castform_art(icons, true);
            let packed_back = (!show_back_pic
                && !player_substitute
                && transformed_back.is_none()
                && form_back.is_none())
            .then(|| icons.back_packed(&self.player.species, player_pid))
            .flatten();
            let fast_4bpp = (!player_has_pic_win)
                .then(|| packed_back.and_then(|p| p.mode_4bpp_raw().map(|r| (p, r))))
                .flatten();
            if let Some((_, (src4, pal64))) = fast_4bpp {
                let shiny_sp = self.player.shiny.then_some(self.player.species.as_str());
                let fb_ref = unsafe { &mut *fb_ptr };
                let dst = &mut fb_ref.data[OFF_PLAYER_PIC..OFF_PLAYER_PIC + 4096];
                state.player_pic_pal_len = pack_64x64_4bpp_rom_to_8bpp_oam(
                    src4,
                    pal64,
                    shiny_sp,
                    player_faint_rows,
                    48,
                    &mut state.unfaded_player_pic_pal,
                    dst,
                ) as u8;
            } else if show_back_pic && !player_has_pic_win {
                let who = if self.old_man {
                    "old_man"
                } else if self.player_female {
                    "leaf"
                } else {
                    "red"
                };
                let fb_ref = unsafe { &mut *fb_ptr };
                let dst = &mut fb_ref.data[OFF_PLAYER_PIC..OFF_PLAYER_PIC + 4096];
                if let Some(pic) =
                    firered_data::battle_bg::trainer_back_pic_frame(who, back_throw_frame)
                {
                    let Some(plen) = pack_64x64_rgba_rom_to_8bpp_oam(
                        pic,
                        48,
                        &mut state.unfaded_player_pic_pal,
                        dst,
                    ) else {
                        return false;
                    };
                    state.player_pic_pal_len = plen as u8;
                } else {
                    dst.fill(0);
                    state.player_pic_pal_len = 0;
                }
            } else {
                let fb_ref = unsafe { &mut *fb_ptr };
                if show_back_pic {
                    let who = if self.old_man {
                        "old_man"
                    } else if self.player_female {
                        "leaf"
                    } else {
                        "red"
                    };
                    if let Some(pic) =
                        firered_data::battle_bg::trainer_back_pic_frame(who, back_throw_frame)
                    {
                        super::drawing::blit_rgba_opaque_clipped(fb_ref, pic, 64, 64, 0, 0, 64);
                    }
                } else if let Some(pb) = packed_back {
                    pb.blit_band_with_pal_lut(
                        &mut fb_ref.data,
                        W,
                        64,
                        64,
                        0,
                        0,
                        0,
                        player_faint_rows,
                        0,
                        64,
                        false,
                        false,
                        false,
                        |px| {
                            let rgb = if self.player.shiny {
                                firered_data::battle_bg::remap_shiny_rgb(
                                    &self.player.species,
                                    [px[0], px[1], px[2]],
                                )
                            } else {
                                [px[0], px[1], px[2]]
                            };
                            u32::from_le_bytes([rgb[0], rgb[1], rgb[2], 255])
                        },
                    );
                } else {
                    let normal_back = icons.back_for(&self.player.species, player_pid);
                    let shiny_owned = if self.player.shiny
                        && !player_substitute
                        && transformed_back.is_none()
                        && form_back.is_none()
                    {
                        normal_back
                            .and_then(|b| firered_data::battle_bg::tint_shiny(&self.player.species, b))
                    } else {
                        None
                    };
                    let rgba: Option<&[u8]> = if player_substitute {
                        Some(Self::substitute_art(true))
                    } else if transformed_back.is_some() {
                        transformed_back.as_deref()
                    } else if form_back.is_some() {
                        form_back
                    } else if let Some(ref s) = shiny_owned {
                        Some(s.as_slice())
                    } else {
                        normal_back
                    };
                    if let Some(rgba) = rgba {
                        super::drawing::blit_rgba_opaque_clipped(
                            fb_ref,
                            rgba,
                            64,
                            player_faint_rows as i32,
                            0,
                            0,
                            player_faint_rows as i32,
                        );
                    } else if let Some(icon) = icons.icon_for(&self.player.species, player_pid) {
                        super::drawing::blit_rgba_opaque_clipped(fb_ref, icon, 32, 32, 8, 0, 32);
                    }
                }
                if player_has_pic_win {
                    if let (Some(ma), Some(mask)) = (self.move_anim.as_ref(), pic_window) {
                        let (dx, dy) = ma.drawn_battler_offset(0);
                        apply_picture_window_local_64x64(
                            fb_ref,
                            ma,
                            mask,
                            (player_ox + dx, player_oy + player_bob + dy),
                        );
                    }
                    vfx_pal_used_by_pic_win = true;
                }
                let (playfield_bytes, rest) =
                    fb_ref.data.split_at_mut(PLAYFIELD_BYTES);
                let (_, fb_u32, _) = unsafe { playfield_bytes.align_to_mut::<u32>() };
                let dst = &mut rest
                    [OFF_PLAYER_PIC - PLAYFIELD_BYTES..OFF_PLAYER_PIC - PLAYFIELD_BYTES + 4096];
                let mut q = PalQuantizer::new(&mut state.unfaded_player_pic_pal, 48).with_overflow(
                    &mut vfx_unfaded_pal,
                    &mut vfx_pal_len,
                    168,
                );
                if !pack_canvas_rect_to_8bpp_oam_and_clear(fb_u32, W, 0, 8, 8, &mut q, dst) {
                    return false;
                }
                state.player_pic_pal_len = q.len as u8;
            }
            state.last_player_pic_key = player_pic_key;
            state.last_player_pal_key = 0;
            state.player_pic_dirty = true;
        }

        // ── 2c. Enemy Healthbox (`128×32`, units `256` & `320`, `OBJ_PLTT[96..128]`) ──
        let enemy_shown = self
            .hp_anim
            .filter(|(e, _, _)| *e)
            .map(|(_, s, _)| s as u16)
            .or(self.hp_show[1])
            .unwrap_or(enemy_hp);
        let foe_label: &str = if self.ghost_art_visible() {
            "GHOST"
        } else {
            self.healthbox_mon(false).display_name()
        };
        let enemy_status = self.healthbox_status(false);
        let enemy_gender =
            gender_symbol(self.healthbox_mon(false)).filter(|_| !self.ghost_art_visible());
        let enemy_hb_key = if self.faint_hidden[1] {
            0
        } else {
            let mut h = mix_bytes(0xE500_0001, foe_label.as_bytes());
            h = mix64(
                h,
                (u64::from(enemy_gender.unwrap_or(0)) << 48)
                    | (u64::from(enemy_level) << 40)
                    | (u64::from(enemy_shown) << 24)
                    | (u64::from(self.enemy.max_hp) << 8)
                    | status_tag(&enemy_status),
            );
            h = mix64(h, u64::from(self.native_bar_pixels(true).unwrap_or(0xFFFF)));
            h | 1
        };
        if !self.faint_hidden[1] && state.last_enemy_hb_key != enemy_hb_key {
            let fb_ref = unsafe { &mut *fb_ptr };
            let hb_ink =
                firered_data::battle_bg::healthbox_color(firered_data::battle_bg::HEALTHBOX_INK);
            let hb_shadow = firered_data::battle_bg::healthbox_color(
                firered_data::battle_bg::HEALTHBOX_INK_SHADOW,
            );
            let ink = Rgba::new(hb_ink[0], hb_ink[1], hb_ink[2], 255);
            let ink_shadow = Rgba::new(hb_shadow[0], hb_shadow[1], hb_shadow[2], 255);
            super::drawing::blit_rgba_opaque_clipped(
                fb_ref,
                firered_data::battle_bg::healthbox_opponent(),
                128,
                32,
                0,
                0,
                32,
            );
            let ox = OPPONENT_BOX.0;
            let oy = OPPONENT_BOX.1;
            draw_text_small(fb_ref, 20 - ox, 17 - oy, foe_label, ink, ink_shadow);
            if let Some(code) = enemy_gender {
                let w = firered_data::SmallFont::text_width(foe_label);
                draw_glyph_small(
                    fb_ref,
                    20 - ox + w,
                    17 - oy,
                    code,
                    gender_ink(code),
                    ink_shadow,
                );
            }
            let mut num_buf = [0u8; 8];
            let lv_len = {
                let mut c = std::io::Cursor::new(&mut num_buf[..]);
                let _ = std::io::Write::write_fmt(&mut c, format_args!("{enemy_level}"));
                c.position() as usize
            };
            let lv = std::str::from_utf8(&num_buf[..lv_len]).unwrap_or("");
            let lv_x = (76 - ox) + 5 * (3 - lv.len() as i32);
            draw_glyph_small(fb_ref, lv_x, 17 - oy, CHAR_LV_2, ink, ink_shadow);
            draw_text_small(fb_ref, lv_x + 8, 17 - oy, lv, ink, ink_shadow);
            if !enemy_status.is_none() {
                draw_status_badge_faded(fb_ref, 20 - ox, 30 - oy, &enemy_status, |c| c);
            }
            draw_hp_bar_with_pixels(
                fb_ref,
                52 - ox,
                30 - oy,
                48,
                enemy_shown,
                self.enemy.max_hp,
                self.native_bar_pixels(true),
                None,
                |c| c,
            );
            draw_healthbar_label(
                fb_ref,
                36 - ox,
                30 - oy,
                healthbox_has_major_status(&enemy_status),
                None,
                |c| c,
            );

            let (playfield_bytes, rest) = fb_ref.data.split_at_mut(PLAYFIELD_BYTES);
            let (_, fb_u32, _) = unsafe { playfield_bytes.align_to_mut::<u32>() };
            let dst =
                &mut rest[OFF_ENEMY_HB - PLAYFIELD_BYTES..OFF_ENEMY_HB - PLAYFIELD_BYTES + 4096];
            let mut q = PalQuantizer::new(&mut state.unfaded_enemy_hb_pal, 96);
            if !pack_canvas_rect_to_8bpp_oam_and_clear(fb_u32, W, 0, 8, 4, &mut q, &mut dst[..2048])
                || !pack_canvas_rect_to_8bpp_oam_and_clear(
                    fb_u32,
                    W,
                    8,
                    8,
                    4,
                    &mut q,
                    &mut dst[2048..4096],
                )
            {
                return false;
            }
            state.enemy_hb_pal_len = q.len as u8;
            state.last_enemy_hb_key = enemy_hb_key;
            state.last_enemy_hb_pal_key = 0;
            state.enemy_hb_dirty = true;
        }

        // ── 2d. Player Healthbox (`128×64`, units `384` & `512`, `OBJ_PLTT[128..168]`) ──
        let player_shown = if let Some(bar) = &self.exp_bar {
            bar.hp().0
        } else {
            self.hp_anim
                .filter(|(e, _, _)| !*e)
                .map(|(_, s, _)| s as u16)
                .or(self.hp_show[0])
                .unwrap_or(self.player.hp)
        };
        let player_max_shown = self
            .exp_bar
            .as_ref()
            .map(|b| b.max_hp())
            .unwrap_or(self.player.max_hp);
        let level_shown = self
            .exp_bar
            .as_ref()
            .map(|b| b.level())
            .unwrap_or(self.player.level);
        let exp_filled = match &self.exp_bar {
            Some(bar) => bar.filled_pixels(),
            None => exp_bar_rest_pixels(
                &self.growth,
                &self.player.species,
                self.player.level,
                self.player.exp,
            ),
        };
        let player_status = self.healthbox_status(true);
        let player_hb_visible = self.safari || (!self.old_man && !self.faint_hidden[0]);
        let player_hb_key = if !player_hb_visible {
            0
        } else if self.safari {
            0xE600_0001 | ((self.safari_shown_balls() as u64) << 8)
        } else {
            let mut h = mix_bytes(0xE700_0001, self.player.display_name().as_bytes());
            h = mix64(
                h,
                (u64::from(gender_symbol(self.healthbox_mon(true)).unwrap_or(0)) << 48)
                    | (u64::from(level_shown) << 40)
                    | (u64::from(player_shown) << 24)
                    | (u64::from(player_max_shown) << 8)
                    | status_tag(&player_status),
            );
            h = mix64(h, u64::from(self.native_bar_pixels(false).unwrap_or(0xFFFF)));
            ((h & !0xFF) | 0x0100) | (exp_filled as u64 & 0xFF)
        };

        if player_hb_visible && state.last_player_hb_key != player_hb_key {
            let fb_ref = unsafe { &mut *fb_ptr };
            let exp_only_update = !self.safari
                && state.player_hb_ewram_valid
                && !state.bg0_tiles_dirty
                && (state.last_player_hb_key >> 8) == (player_hb_key >> 8)
                && (state.last_player_hb_key >> 8) != 0;
            if exp_only_update {
                // Fast 8-tile (`64×8` = `512` px instead of `8,192` px!) EXP-bar crawl update:
                let sheet = firered_data::battle_bg::healthbox_player();
                for py in 0..8usize {
                    let src_off = ((32 + py) * 128 + 32) * 4;
                    let dst_off = py * W * 4;
                    for px in 0..64usize {
                        let s = src_off + px * 4;
                        let d = dst_off + px * 4;
                        if sheet[s + 3] != 0 {
                            fb_ref.data[d] = sheet[s];
                            fb_ref.data[d + 1] = sheet[s + 1];
                            fb_ref.data[d + 2] = sheet[s + 2];
                            fb_ref.data[d + 3] = 255;
                        } else {
                            fb_ref.data[d..d + 4].fill(0);
                        }
                    }
                }
                draw_exp_bar(fb_ref, 0, 0, EXP_BAR_PIXELS, exp_filled, None, |c| c);
                let (playfield_bytes, rest) = fb_ref.data.split_at_mut(PLAYFIELD_BYTES);
                let (_, fb_u32, _) = unsafe { playfield_bytes.align_to_mut::<u32>() };
                let dst = &mut rest
                    [OFF_PLAYER_HB - PLAYFIELD_BYTES..OFF_PLAYER_HB - PLAYFIELD_BYTES + 8192];
                let old_pal_len = usize::from(state.player_hb_pal_len);
                let mut q =
                    PalQuantizer::with_existing(&mut state.unfaded_player_hb_pal, old_pal_len, 128);
                if !pack_canvas_rect_to_8bpp_oam_and_clear(
                    fb_u32,
                    W,
                    0,
                    4,
                    1,
                    &mut q,
                    &mut dst[36 * 64..40 * 64],
                ) || !pack_canvas_rect_to_8bpp_oam_and_clear(
                    fb_u32,
                    W,
                    4,
                    4,
                    1,
                    &mut q,
                    &mut dst[4096 + 32 * 64..4096 + 36 * 64],
                ) {
                    return false;
                }
                if q.len != old_pal_len {
                    state.player_hb_pal_len = q.len as u8;
                    state.last_player_hb_pal_key = 0;
                }
                state.last_player_hb_key = player_hb_key;
                state.player_hb_dirty = true;
            } else {
                let hb_ink =
                    firered_data::battle_bg::healthbox_color(firered_data::battle_bg::HEALTHBOX_INK);
                let hb_shadow = firered_data::battle_bg::healthbox_color(
                    firered_data::battle_bg::HEALTHBOX_INK_SHADOW,
                );
                let ink = Rgba::new(hb_ink[0], hb_ink[1], hb_ink[2], 255);
                let ink_shadow = Rgba::new(hb_shadow[0], hb_shadow[1], hb_shadow[2], 255);
                if self.safari {
                    super::drawing::blit_rgba_opaque_clipped(
                        fb_ref,
                        firered_data::battle_bg::healthbox_safari(),
                        128,
                        64,
                        0,
                        0,
                        64,
                    );
                    draw_text_small(fb_ref, 142 - 126, 59 - 56, "SAFARI BALLS", ink, ink_shadow);
                    let left = format!("Left: {}", self.safari_shown_balls());
                    let w = firered_data::SmallFont::text_width(&left);
                    draw_text_small(fb_ref, 221 - 126 - w, 75 - 56, &left, ink, ink_shadow);
                } else {
                    let ox = PLAYER_BOX.0;
                    let oy = PLAYER_BOX.1;
                    super::drawing::blit_rgba_opaque_clipped(
                        fb_ref,
                        firered_data::battle_bg::healthbox_player(),
                        128,
                        64,
                        0,
                        0,
                        64,
                    );
                    draw_text_small(
                        fb_ref,
                        142 - ox,
                        76 - oy,
                        self.player.display_name(),
                        ink,
                        ink_shadow,
                    );
                    if let Some(code) = gender_symbol(self.healthbox_mon(true)) {
                        let w = firered_data::SmallFont::text_width(self.player.display_name());
                        draw_glyph_small(
                            fb_ref,
                            142 - ox + w,
                            76 - oy,
                            code,
                            gender_ink(code),
                            ink_shadow,
                        );
                    }
                    let mut num_buf = [0u8; 8];
                    let lv_len = {
                        let mut c = std::io::Cursor::new(&mut num_buf[..]);
                        let _ = std::io::Write::write_fmt(&mut c, format_args!("{level_shown}"));
                        c.position() as usize
                    };
                    let lv = std::str::from_utf8(&num_buf[..lv_len]).unwrap_or("");
                    let lv_x = (198 - ox) + 5 * (3 - lv.len() as i32);
                    draw_glyph_small(fb_ref, lv_x, 76 - oy, CHAR_LV_2, ink, ink_shadow);
                    draw_text_small(fb_ref, lv_x + 8, 76 - oy, lv, ink, ink_shadow);
                    if !player_status.is_none() {
                        draw_status_badge_faded(fb_ref, 16, 24, &player_status, |c| c);
                    }
                    draw_hp_bar_with_pixels(
                        fb_ref,
                        174 - ox,
                        89 - oy,
                        48,
                        player_shown,
                        player_max_shown,
                        self.native_bar_pixels(false),
                        None,
                        |c| c,
                    );
                    blit_element_faded(fb_ref, "hp_bar_hp_text", 158 - ox, 89 - oy, None, |c| c);
                    let mut hp_buf = [0u8; 8];
                    let cur_len = {
                        let mut c = std::io::Cursor::new(&mut hp_buf[..]);
                        let _ =
                            std::io::Write::write_fmt(&mut c, format_args!("{:>3}/", player_shown));
                        c.position() as usize
                    };
                    draw_text_small(
                        fb_ref,
                        186 - ox,
                        94 - oy,
                        std::str::from_utf8(&hp_buf[..cur_len]).unwrap_or(""),
                        ink,
                        ink_shadow,
                    );
                    let max_len = {
                        let mut c = std::io::Cursor::new(&mut hp_buf[..]);
                        let _ = std::io::Write::write_fmt(
                            &mut c,
                            format_args!("{:>3}", player_max_shown),
                        );
                        c.position() as usize
                    };
                    draw_text_small(
                        fb_ref,
                        206 - ox,
                        94 - oy,
                        std::str::from_utf8(&hp_buf[..max_len]).unwrap_or(""),
                        ink,
                        ink_shadow,
                    );
                    draw_exp_bar(
                        fb_ref,
                        158 - ox,
                        105 - oy,
                        EXP_BAR_PIXELS,
                        exp_filled,
                        None,
                        |c| c,
                    );
                }

                let (playfield_bytes, rest) = fb_ref.data.split_at_mut(PLAYFIELD_BYTES);
                let (_, fb_u32, _) = unsafe { playfield_bytes.align_to_mut::<u32>() };
                let dst = &mut rest
                    [OFF_PLAYER_HB - PLAYFIELD_BYTES..OFF_PLAYER_HB - PLAYFIELD_BYTES + 8192];
                let mut q = PalQuantizer::new(&mut state.unfaded_player_hb_pal, 128);
                if !pack_canvas_rect_to_8bpp_oam_and_clear(
                    fb_u32,
                    W,
                    0,
                    8,
                    8,
                    &mut q,
                    &mut dst[..4096],
                ) || !pack_canvas_rect_to_8bpp_oam_and_clear(
                    fb_u32,
                    W,
                    8,
                    8,
                    8,
                    &mut q,
                    &mut dst[4096..8192],
                ) {
                    return false;
                }
                state.player_hb_pal_len = q.len as u8;
                state.last_player_hb_key = player_hb_key;
                state.last_player_hb_pal_key = 0;
                state.player_hb_dirty = true;
                state.player_hb_ewram_valid = true;
            }
        }

        // ── 2e. Assemble Hardware `OAM` Front-to-Back (`0..64`) & Sparse VFX (`640..1024`) ──
        struct LazyVfxQuantizer<'a> {
            unfaded: *mut [Rgba; 88],
            init_len: usize,
            q: Option<PalQuantizer<'a>>,
            _lt: core::marker::PhantomData<&'a mut [Rgba; 88]>,
        }
        impl<'a> LazyVfxQuantizer<'a> {
            #[inline]
            fn get(&mut self) -> &mut PalQuantizer<'a> {
                if self.q.is_none() {
                    let sl = unsafe { core::slice::from_raw_parts_mut(self.unfaded as *mut Rgba, 88) };
                    self.q = Some(
                        PalQuantizer::with_existing(sl, self.init_len, 168).with_nearest_fallback(),
                    );
                }
                self.q.as_mut().unwrap()
            }
        }

        let mut oam_words = [0u16; 512];
        let mut oam = OamBuilder::new(&mut oam_words);
        let mut next_trace_affine = 2usize;
        let mut vfx_tiles_used = 0usize;
        let mut vfx_q = LazyVfxQuantizer {
            unfaded: &mut vfx_unfaded_pal,
            init_len: vfx_pal_len,
            q: None,
            _lt: core::marker::PhantomData,
        };

        let emit_band_traces = |ma: &crate::move_anim::MoveAnim<'_>,
                                band: AnimBand,
                                oam: &mut OamBuilder<'_>,
                                next_aff: &mut usize,
                                req_blend: &mut dyn FnMut(u8, u8) -> bool|
         -> bool {
            let mut traces = [None; 8];
            let mut n_tr = 0usize;
            for layer in ma.picture_layers(band) {
                if let crate::move_anim::PictureLayer::Trace(tr) = layer {
                    if n_tr < traces.len() {
                        traces[n_tr] = Some(tr);
                        n_tr += 1;
                    }
                }
            }
            for i in (0..n_tr).rev() {
                let trace = traces[i].unwrap();
                let is_plr = trace.actor == 0;
                let sub = self.shown_substitute(is_plr);
                let ( mut ox, mut oy ) = if sub {
                    Self::substitute_origin(is_plr)
                } else {
                    self.single_picture_origin(icons, is_plr)
                };
                if is_plr {
                    oy += self.bounce_off(true) + i32::from(sub && self.bounce_t.is_none());
                }
                let _ = &mut ox;
                let cx = ox + 32 + trace.offset[0];
                let cy = oy + 32 + trace.offset[1];
                let matrix = ma.drawn_picture_matrix(trace.actor).unwrap_or_else(|| {
                    let scale = ma.drawn_battler_matrix(trace.actor);
                    ma.drawn_battler_rotation(trace.actor)
                        .map_or((scale, 0, 0, scale), |rot| mon_affine_matrix(256, rot as u16))
                });
                let blend_on = if let Some((eva, evb)) = ma.alpha_blend() {
                    if !req_blend(eva, evb) {
                        return false;
                    }
                    true
                } else {
                    false
                };
                if *next_aff >= 32 {
                    return false;
                }
                let mat_id = *next_aff;
                *next_aff += 1;
                oam.set_affine(mat_id, matrix);
                let tile_unit = if is_plr { 128 } else { 0 };
                if !oam.push_64x64_affine_double_8bpp(cx, cy, mat_id as u16, tile_unit, blend_on) {
                    return false;
                }
            }
            true
        };

        // Helper closure to draw onto `scratch_fb` rows `0..112` and immediately extract OAM + tiles:
        let vfx_tile_cap = if has_lvlbox { MAX_VFX_TILES } else { 180 };
        let emit_vfx_pass = |tx0: usize,
                                 tx1: usize,
                                 ty0: usize,
                                 ty1: usize,
                                 obj_blend: bool,
                                 oam: &mut OamBuilder<'_>,
                                 vfx_q: &mut LazyVfxQuantizer<'_>,
                                 vfx_tiles_used: &mut usize,
                                 draw_fn: &mut dyn FnMut(&mut FrameBuffer)|
         -> bool {
            let q = vfx_q.get();
            let fb_ref = unsafe { &mut *fb_ptr };
            draw_fn(fb_ref);
            let (playfield_bytes, rest) = fb_ref.data.split_at_mut(PLAYFIELD_BYTES);
            let (_, fb_u32, _) = unsafe { playfield_bytes.align_to_mut::<u32>() };
            let vfx_dst = &mut rest[OFF_VFX_TILES - PLAYFIELD_BYTES
                ..OFF_VFX_TILES - PLAYFIELD_BYTES + vfx_tile_cap * 64];
            extract_sparse_vfx_layer(
                fb_u32,
                tx0,
                tx1,
                ty0,
                ty1,
                obj_blend,
                q,
                vfx_dst,
                vfx_tiles_used,
                oam,
            )
        };

        // OAM Pass 1 (Topmost): Thrown Capture Ball (`self.ball_anim` / `old_man_caught_ball`)
        if let Some(ba) = &self.ball_anim {
            let f = ba.frame();
            if let Some((bx, by)) = f.ball {
                let art =
                    firered_data::battle_balls::frame(ba.kind.art_name(), usize::from(f.open));
                let tx0 = ((bx - 8).max(0) as usize) / 8;
                let tx1 = (((bx + 8).clamp(0, W as i32) as usize) + 7) / 8;
                let ty0 = ((by - 8).max(0) as usize) / 8;
                let ty1 = (((by + 8).clamp(0, PLAYFIELD_H as i32) as usize) + 7) / 8;
                if !emit_vfx_pass(
                    tx0,
                    tx1,
                    ty0,
                    ty1,
                    false,
                    &mut oam,
                    &mut vfx_q,
                    &mut vfx_tiles_used,
                    &mut |fb| {
                        super::drawing::blit_rgba_opaque_clipped(
                            fb,
                            art,
                            16,
                            16,
                            bx - 8,
                            by - 8,
                            PLAYFIELD_H as i32,
                        );
                    },
                ) {
                    return false;
                }
            }
        } else if let Some((kind, frame)) = self.old_man_caught_ball {
            if let Some((bx, by)) = frame.ball {
                let art =
                    firered_data::battle_balls::frame(kind.art_name(), usize::from(frame.open));
                let tx0 = ((bx - 8).max(0) as usize) / 8;
                let tx1 = (((bx + 8).clamp(0, W as i32) as usize) + 7) / 8;
                let ty0 = ((by - 8).max(0) as usize) / 8;
                let ty1 = (((by + 8).clamp(0, PLAYFIELD_H as i32) as usize) + 7) / 8;
                if !emit_vfx_pass(
                    tx0,
                    tx1,
                    ty0,
                    ty1,
                    false,
                    &mut oam,
                    &mut vfx_q,
                    &mut vfx_tiles_used,
                    &mut |fb| {
                        super::drawing::blit_rgba_opaque_clipped(
                            fb,
                            art,
                            16,
                            16,
                            bx - 8,
                            by - 8,
                            PLAYFIELD_H as i32,
                        );
                    },
                ) {
                    return false;
                }
            }
        }

        // OAM Pass 2: Enemy Healthbox (`2 × 64×32` Horizontal `8bpp`, units `256` & `320`)
        if !self.faint_hidden[1] {
            let opp_hb_x = OPPONENT_BOX.0 + self.box_slide_dx(true) + enemy_hit_x + enemy_dash_x;
            let opp_hb_y = OPPONENT_BOX.1 + enemy_hit_y + self.future_healthbox_y(false);
            if !oam.push_8bpp(opp_hb_x, opp_hb_y, 64, 32, 1 << 14, 3 << 14, 256, false)
                || !oam.push_8bpp(opp_hb_x + 64, opp_hb_y, 64, 32, 1 << 14, 3 << 14, 320, false)
            {
                return false;
            }
        }

        // OAM Pass 3: Player Healthbox (`2 × 64×64` Square `8bpp`, units `384` & `512`)
        if player_hb_visible {
            let (plr_hb_x, plr_hb_y) = if self.safari {
                (
                    126 + self.box_slide_dx(false) + player_hit_x + player_dash_x,
                    56 + self.bounce_off(false) + player_hit_y,
                )
            } else {
                (
                    PLAYER_BOX.0 + self.box_slide_dx(false) + player_hit_x + player_dash_x,
                    PLAYER_BOX.1
                        + self.bounce_off(false)
                        + player_hit_y
                        + self.future_healthbox_y(true),
                )
            };
            if !oam.push_8bpp(plr_hb_x, plr_hb_y, 64, 64, 0 << 14, 3 << 14, 384, false)
                || !oam.push_8bpp(plr_hb_x + 64, plr_hb_y, 64, 64, 0 << 14, 3 << 14, 512, false)
            {
                return false;
            }
        }

        // OAM Pass 4: Party Tray (`side 0` player at `y = 88..104`, `side 1` enemy at `y = 32..48`)
        let mut saved_tray_vfx_key = 0u64;
        let mut pinned_tray_tiles = 0usize;
        let mut tray_cache_populated = false;
        if let Some(tray) = self.party_tray.as_ref().filter(|t| !t.finished()) {
            const DIRECT_TRAY_VFX_KEY: u64 = 0x5A74_0000_0000_0001;
            let w0 = tray.weight(0) as u8;
            let w1 = tray.weight(1) as u8;
            let (_, enemy_elev_pre) = firered_data::battle_bg::mon_coords(
                icons.graphics_source(&self.single_animation_species(1)),
            );
            let shadow_will_show = !self.ghost_art_visible()
                && !enemy_substitute
                && !has_portrait
                && mon_scale > 0.0
                && enemy_elev_pre != 0
                && !self.faint_picture_hidden(true)
                && !self.forced_switch_picture_offscreen(false);
            let other_needs_hw_blend = (player_visible
                && !show_back_pic
                && player_picture_alpha > 0
                && player_picture_alpha < 16)
                || (enemy_visible
                    && !has_portrait
                    && enemy_picture_alpha > 0
                    && enemy_picture_alpha < 16)
                || self.move_anim.as_ref().and_then(|ma| ma.alpha_blend()).is_some();

            // Check if every active tray (`w > 0`) can use Direct Hardware 1D `OAM` (`w == 16` or `REG_BLDALPHA`):
            let direct_blend_ok = !other_needs_hw_blend
                && ((w1 == 0 || w1 >= 16) || (w0 == 0 || w0 >= 16 || w0 == w1));
            let ball_elem = firered_data::battle_bg::element("ball_party_summary");
            let use_direct_tray_oam = (w0 | w1) != 0
                && ball_elem.is_some()
                && ((w1 == 0 || w1 >= 16) && (w0 == 0 || w0 >= 16)
                    || (direct_blend_ok && {
                        let bw = if w1 > 0 && w1 < 16 { w1 } else { w0 };
                        require_blend(bw, 16 - bw)
                    }))
                && vfx_tiles_used + 20 <= vfx_tile_cap;

            if use_direct_tray_oam {
                let ball_elem = ball_elem.unwrap();
                let can_pin_direct = vfx_tiles_used == 0
                    && !vfx_pal_used_by_pic_win
                    && self.ball_anim.is_none()
                    && self.old_man_caught_ball.is_none()
                    && !shadow_will_show;
                let base_tile = vfx_tiles_used;
                let base_unit = 640u16 + (base_tile as u16) * 2;
                if can_pin_direct
                    && state.last_vfx_key == DIRECT_TRAY_VFX_KEY
                    && state.cached_tray_tiles == 20
                {
                    let n_pal = usize::from(state.cached_tray_pal_len).min(88);
                    unsafe {
                        (&mut *vfx_q.unfaded)[..n_pal]
                            .copy_from_slice(&state.unfaded_tray_pal[..n_pal]);
                    }
                    vfx_q.init_len = n_pal;
                    vfx_pal_len = n_pal;
                    pinned_tray_tiles = 20;
                    vfx_tiles_used = 20;
                    saved_tray_vfx_key = DIRECT_TRAY_VFX_KEY;
                } else {
                    let q = vfx_q.get();
                    let fb_local = fb_ptr;
                    let fb_ref = unsafe { &mut *fb_local };
                    let vfx_dst =
                        &mut fb_ref.data[OFF_VFX_TILES + base_tile * 64..OFF_VFX_TILES + (base_tile + 20) * 64];
                    let bar_art = firered_data::battle_bg::party_summary_bar();
                    let mut mru = MruPal4::new();
                    // Pack 16 `8×8` bar tiles (`128×8` -> 4 `32×8` segments):
                    for t_idx in 0..16usize {
                        let dst_u32 = unsafe { (vfx_dst.as_mut_ptr() as *mut u32).add(t_idx * 16) };
                        for py in 0..8usize {
                            let row_off = (py * 128 + t_idx * 8) * 4;
                            let mut w_lo = 0u32;
                            let mut w_hi = 0u32;
                            for px in 0..8usize {
                                let o = row_off + px * 4;
                                if bar_art[o + 3] != 0 {
                                    let c = u32::from_le_bytes([
                                        bar_art[o],
                                        bar_art[o + 1],
                                        bar_art[o + 2],
                                        255,
                                    ]);
                                    let idx = if mru.valid >= 1 && c == mru.c[0] {
                                        mru.i[0]
                                    } else if mru.valid >= 2 && c == mru.c[1] {
                                        mru.i[1]
                                    } else if mru.valid >= 3 && c == mru.c[2] {
                                        mru.i[2]
                                    } else if mru.valid >= 4 && c == mru.c[3] {
                                        mru.i[3]
                                    } else {
                                        let Some(mapped) = q.map_rgba_u32(c) else {
                                            return false;
                                        };
                                        mru.push(c, mapped);
                                        mapped
                                    };
                                    if px < 4 {
                                        w_lo |= u32::from(idx) << (px * 8);
                                    } else {
                                        w_hi |= u32::from(idx) << ((px - 4) * 8);
                                    }
                                }
                            }
                            unsafe {
                                *dst_u32.add(py * 2) = w_lo;
                                *dst_u32.add(py * 2 + 1) = w_hi;
                            }
                        }
                    }
                    // Pack 4 `8×8` ball icon tiles (`Plain`, `Empty`, `Status`, `Fainted`):
                    for b_idx in 0..4usize {
                        let tile_art = ball_elem.tile(b_idx);
                        let dst_u32 =
                            unsafe { (vfx_dst.as_mut_ptr() as *mut u32).add((16 + b_idx) * 16) };
                        for py in 0..8usize {
                            let mut w_lo = 0u32;
                            let mut w_hi = 0u32;
                            for px in 0..8usize {
                                let o = (py * 8 + px) * 4;
                                if tile_art[o + 3] != 0 {
                                    let c = u32::from_le_bytes([
                                        tile_art[o],
                                        tile_art[o + 1],
                                        tile_art[o + 2],
                                        255,
                                    ]);
                                    let idx = if mru.valid >= 1 && c == mru.c[0] {
                                        mru.i[0]
                                    } else if mru.valid >= 2 && c == mru.c[1] {
                                        mru.i[1]
                                    } else if mru.valid >= 3 && c == mru.c[2] {
                                        mru.i[2]
                                    } else if mru.valid >= 4 && c == mru.c[3] {
                                        mru.i[3]
                                    } else {
                                        let Some(mapped) = q.map_rgba_u32(c) else {
                                            return false;
                                        };
                                        mru.push(c, mapped);
                                        mapped
                                    };
                                    if px < 4 {
                                        w_lo |= u32::from(idx) << (px * 8);
                                    } else {
                                        w_hi |= u32::from(idx) << ((px - 4) * 8);
                                    }
                                }
                            }
                            unsafe {
                                *dst_u32.add(py * 2) = w_lo;
                                *dst_u32.add(py * 2 + 1) = w_hi;
                            }
                        }
                    }
                    vfx_tiles_used += 20;
                    if can_pin_direct {
                        let n_pal = q.len.min(state.unfaded_tray_pal.len());
                        state.unfaded_tray_pal[..n_pal].copy_from_slice(&q.unfaded[..n_pal]);
                        state.cached_tray_pal_len = n_pal as u8;
                        state.cached_tray_tiles = 20;
                        saved_tray_vfx_key = DIRECT_TRAY_VFX_KEY;
                        tray_cache_populated = true;
                    }
                }

                // Emit OAM front-to-back (6 `8×8` balls in front of `32×8` bar pieces) for each active side:
                for (side, is_opp) in [(1usize, true), (0usize, false)] {
                    let w = if is_opp { w1 } else { w0 };
                    if w == 0 {
                        continue;
                    }
                    let obj_blend = w < 16;
                    let hide_at = tray.hide_at[side];
                    let balls = if is_opp { &tray.enemy } else { &tray.player };
                    for slot in 0..6usize {
                        let ball = balls.get(slot).copied().unwrap_or(TrayBall::Empty);
                        let sprite = if is_opp { 5 - slot } else { slot };
                        let (x, y) = if is_opp {
                            (30 + 10 * sprite as i32, 36)
                        } else {
                            (160 + 10 * sprite as i32, 92)
                        };
                        let mut x2 =
                            tray_ball_x2(tray.t, tray_ball_delay(slot, is_opp), is_opp);
                        if let Some(ha) = hide_at {
                            let steps = tray
                                .t
                                .saturating_sub(ha)
                                .saturating_sub(tray_ball_exit_delay(slot));
                            x2 += tray_ball_exit_x2(steps, is_opp);
                        }
                        let b_unit = base_unit + 32 + (ball.tile().min(3) as u16) * 2;
                        if !oam.push_8bpp(x + x2 - 4, y - 4, 8, 8, 0, 0, b_unit, obj_blend) {
                            return false;
                        }
                    }
                    let bar_x2 = tray_bar_x2(tray.t, hide_at, is_opp);
                    let (bar_x, bar_y) = if is_opp {
                        (8, tray.foe_bar_y)
                    } else {
                        (232, 96)
                    };
                    let left = if is_opp {
                        bar_x + bar_x2 - 32
                    } else {
                        bar_x + bar_x2 - 96
                    };
                    let exiting = hide_at.is_some_and(|ha| tray.t > ha);
                    if is_opp {
                        const OPP_SEGS: [(i32, u16); 4] = [(0, 24), (32, 16), (64, 8), (96, 0)];
                        for &(dx, seg_off) in &OPP_SEGS {
                            if !oam.push_8bpp(
                                left + dx,
                                bar_y,
                                32,
                                8,
                                1 << 14,
                                (1 << 14) | 0x1000,
                                base_unit + seg_off,
                                obj_blend,
                            ) {
                                return false;
                            }
                        }
                    } else if !exiting {
                        const PLR_SEGS: [(i32, u16); 4] = [(0, 0), (32, 8), (64, 16), (96, 24)];
                        for &(dx, seg_off) in &PLR_SEGS {
                            if !oam.push_8bpp(
                                left + dx,
                                bar_y,
                                32,
                                8,
                                1 << 14,
                                1 << 14,
                                base_unit + seg_off,
                                obj_blend,
                            ) {
                                return false;
                            }
                        }
                    } else {
                        const PLR_EXIT_SEGS: [(i32, u16); 6] = [
                            (0, 0),
                            (32, 8),
                            (64, 16),
                            (96, 16),
                            (128, 16),
                            (160, 24),
                        ];
                        for &(dx, seg_off) in &PLR_EXIT_SEGS {
                            if !oam.push_8bpp(
                                left + dx,
                                bar_y,
                                32,
                                8,
                                1 << 14,
                                1 << 14,
                                base_unit + seg_off,
                                obj_blend,
                            ) {
                                return false;
                            }
                        }
                    }
                }
            } else {
            let can_cache_tray = (w0 == 0 || w0 == 16)
                && (w1 == 0 || w1 == 16)
                && (w0 | w1) != 0
                && !vfx_pal_used_by_pic_win
                && self.ball_anim.is_none()
                && self.old_man_caught_ball.is_none()
                && !shadow_will_show;
            let tray_vfx_key = if can_cache_tray {
                let mut h = mix64(
                    0x5A72_0000_0000_0001,
                    (u64::from(w0) << 40)
                        | (u64::from(w1) << 32)
                        | ((tray.foe_bar_y as u32 as u64) & 0xFFFF),
                );
                for (side, is_opp) in [(1usize, true), (0usize, false)] {
                    if (if is_opp { w1 } else { w0 }) == 0 {
                        continue;
                    }
                    let hide_at = tray.hide_at[side];
                    let exiting = hide_at.is_some_and(|ha| tray.t > ha);
                    let bar_x2 = tray_bar_x2(tray.t, hide_at, is_opp);
                    let balls = if is_opp { &tray.enemy } else { &tray.player };
                    h = mix64(
                        h,
                        ((bar_x2 as u32 as u64) << 1) | u64::from(exiting),
                    );
                    for slot in 0..6usize {
                        let ball = balls.get(slot).copied().unwrap_or(TrayBall::Empty);
                        let mut x2 =
                            tray_ball_x2(tray.t, tray_ball_delay(slot, is_opp), is_opp);
                        if let Some(ha) = hide_at {
                            let steps = tray
                                .t
                                .saturating_sub(ha)
                                .saturating_sub(tray_ball_exit_delay(slot));
                            x2 += tray_ball_exit_x2(steps, is_opp);
                        }
                        h = mix64(
                            h,
                            ((x2 as u32 as u64) << 8) | ((ball.tile() as u64) & 0xFF),
                        );
                    }
                }
                (h & 0x0000_FFFF_FFFF_FFFF) | 0x5A72_0000_0000_0001
            } else {
                0
            };

            if tray_vfx_key != 0
                && state.last_vfx_key == tray_vfx_key
                && state.cached_tray_tiles > 0
            {
                let n_cached = usize::from(state.cached_tray_oam_len);
                if oam.count + n_cached > 64 {
                    return false;
                }
                for entry in &state.cached_tray_oam[..n_cached] {
                    let idx = oam.count * 4;
                    oam.oam[idx] = entry[0];
                    oam.oam[idx + 1] = entry[1];
                    oam.oam[idx + 2] = entry[2];
                    oam.count += 1;
                }
                let n_pal = usize::from(state.cached_tray_pal_len).min(88);
                unsafe {
                    (&mut *vfx_q.unfaded)[..n_pal].copy_from_slice(&state.unfaded_tray_pal[..n_pal]);
                }
                vfx_q.init_len = n_pal;
                vfx_pal_len = n_pal;
                pinned_tray_tiles = usize::from(state.cached_tray_tiles);
                vfx_tiles_used = pinned_tray_tiles;
                saved_tray_vfx_key = tray_vfx_key;
            } else {
                let oam_before = oam.count;
                let other_needs_hw_blend = (player_visible
                    && !show_back_pic
                    && player_picture_alpha > 0
                    && player_picture_alpha < 16)
                    || (enemy_visible
                        && !has_portrait
                        && enemy_picture_alpha > 0
                        && enemy_picture_alpha < 16)
                    || self.move_anim.as_ref().and_then(|ma| ma.alpha_blend()).is_some();
                let terrain_packed =
                    firered_data::BattleTerrain::from_id(self.terrain).packed_image();
                for (side, is_opp, ty0, ty1) in [(1usize, true, 4usize, 7usize), (0usize, false, 11usize, 14usize)] {
                    let w = tray.weight(side) as u8;
                    if w == 0 {
                        continue;
                    }
                    let (tx0, tx1) = party_tray_tile_x_bounds(tray, is_opp);
                    if tx0 >= tx1 {
                        continue;
                    }
                    let want_blend = w < 16;
                    let use_hw_blend =
                        want_blend && !other_needs_hw_blend && require_blend(w, 16 - w);
                    if want_blend && !use_hw_blend && terrain_packed.is_none() {
                        return false;
                    }
                    if !emit_vfx_pass(
                        tx0,
                        tx1,
                        ty0,
                        ty1,
                        use_hw_blend,
                        &mut oam,
                        &mut vfx_q,
                        &mut vfx_tiles_used,
                        &mut |fb| {
                            draw_party_tray_unblended(fb, tray, is_opp);
                            if want_blend && !use_hw_blend {
                                if let Some((_, tw, th, bg_packed)) = terrain_packed {
                                    let mx = (tw.saturating_sub(W)) / 2;
                                    let my = (th.saturating_sub(SCREEN_H as usize)) / 2;
                                    let eva = u32::from(w.min(16));
                                    let evb = 16u32.saturating_sub(eva);
                                    let (_, fb_u32, _) =
                                        unsafe { fb.data[..PLAYFIELD_BYTES].align_to_mut::<u32>() };
                                    for py in (ty0 * 8)..(ty1 * 8).min(PLAYFIELD_H) {
                                        let row = &mut fb_u32[py * W..];
                                        let bg_row = (py + my) * tw + mx;
                                        for px in (tx0 * 8)..(tx1 * 8).min(W) {
                                            let fg = row[px];
                                            if (fg >> 24) == 0 {
                                                continue;
                                            }
                                            let bg = bg_packed.pixel_rgba_u32(bg_row + px);
                                            let r = ((((fg & 0xFF) * eva + (bg & 0xFF) * evb) >> 4)
                                                .min(255))
                                                as u8;
                                            let g = (((((fg >> 8) & 0xFF) * eva
                                                + ((bg >> 8) & 0xFF) * evb)
                                                >> 4)
                                                .min(255))
                                                as u8;
                                            let b = (((((fg >> 16) & 0xFF) * eva
                                                + ((bg >> 16) & 0xFF) * evb)
                                                >> 4)
                                                .min(255))
                                                as u8;
                                            row[px] = u32::from_le_bytes([r, g, b, 255]);
                                        }
                                    }
                                }
                            }
                        },
                    ) {
                        return false;
                    }
                }
                let emitted_tray = oam.count.saturating_sub(oam_before);
                if tray_vfx_key != 0
                    && emitted_tray <= state.cached_tray_oam.len()
                    && vfx_tiles_used > 0
                    && vfx_tiles_used <= 128
                {
                    for k in 0..emitted_tray {
                        let idx = (oam_before + k) * 4;
                        state.cached_tray_oam[k] = [oam.oam[idx], oam.oam[idx + 1], oam.oam[idx + 2]];
                    }
                    state.cached_tray_oam_len = emitted_tray as u8;
                    state.cached_tray_tiles = vfx_tiles_used as u8;
                    let n_pal = vfx_q
                        .q
                        .as_ref()
                        .map_or(vfx_pal_len, |q| q.len)
                        .min(state.unfaded_tray_pal.len());
                    state.unfaded_tray_pal[..n_pal].copy_from_slice(&vfx_unfaded_pal[..n_pal]);
                    state.cached_tray_pal_len = n_pal as u8;
                    saved_tray_vfx_key = tray_vfx_key;
                    tray_cache_populated = true;
                }
            }
            }
        }

        // OAM Pass 5: `MoveAnim::InFront` + `drawn_trainer_ball` + Sendout Balls & Open Particles
        if let Some(ma) = self.move_anim.as_ref() {
            if !emit_band_traces(
                ma,
                AnimBand::InFront,
                &mut oam,
                &mut next_trace_affine,
                &mut require_blend,
            ) {
                return false;
            }
            if let Some((eva, evb)) = ma.alpha_blend() {
                if let Some((tx0, tx1, ty0, ty1)) =
                    move_anim_band_tile_bounds(ma, AnimBand::InFront, true, false)
                {
                    let before = vfx_tiles_used;
                    if !emit_vfx_pass(
                        tx0,
                        tx1,
                        ty0,
                        ty1,
                        true,
                        &mut oam,
                        &mut vfx_q,
                        &mut vfx_tiles_used,
                        &mut |fb| {
                            Self::draw_anim_sprite_band_filtered(
                                self,
                                fb,
                                ma,
                                !ma.enemy_is_attacker(),
                                AnimBand::InFront,
                                None,
                                PLAYFIELD_H as i32,
                                Some(true),
                                |c| c,
                            );
                        },
                    ) {
                        return false;
                    }
                    if vfx_tiles_used > before && !require_blend(eva, evb) {
                        return false;
                    }
                }
            }
            if let Some((tx0, tx1, ty0, ty1)) =
                move_anim_band_tile_bounds(ma, AnimBand::InFront, false, true)
            {
                if !emit_vfx_pass(
                    tx0,
                    tx1,
                    ty0,
                    ty1,
                    false,
                    &mut oam,
                    &mut vfx_q,
                    &mut vfx_tiles_used,
                    &mut |fb| {
                        Self::draw_anim_sprite_band_filtered(
                            self,
                            fb,
                            ma,
                            !ma.enemy_is_attacker(),
                            AnimBand::InFront,
                            None,
                            PLAYFIELD_H as i32,
                            Some(false),
                            |c| c,
                        );
                        if let Some((kind, x, y)) = ma.drawn_trainer_ball() {
                            super::drawing::blit_rgba_opaque_clipped(
                                fb,
                                firered_data::battle_balls::frame(kind.art_name(), 0),
                                16,
                                16,
                                x - 8,
                                y - 8,
                                PLAYFIELD_H as i32,
                            );
                        }
                    },
                ) {
                    return false;
                }
            }
        }
        {
            let mut emit_hw_particles_oam = |cx: i32,
                                             cy: i32,
                                             kind: crate::ball_anim::BallKind,
                                             t: u32,
                                             release: u32,
                                             oam: &mut OamBuilder<'_>,
                                             vfx_q: &mut LazyVfxQuantizer<'_>,
                                             vfx_tiles_used: &mut usize|
             -> bool {
                let Some(since) = t.checked_sub(release) else {
                    return true;
                };
                let mut frame_units = [u16::MAX; 8];
                let q = vfx_q.get();
                let fb_ref = unsafe { &mut *fb_ptr };
                let vfx_dst = &mut fb_ref.data[OFF_VFX_TILES..OFF_VFX_TILES + vfx_tile_cap * 64];
                for i in (0..16u32).rev() {
                    if i > since || since - i >= 25 {
                        continue;
                    }
                    let (px, py) = crate::ball_anim::particle_centre(cx, cy, i, t, release);
                    let x0 = px - 4;
                    let y0 = py - 4;
                    if x0 + 8 <= 0 || x0 >= W as i32 || y0 + 8 <= 0 || y0 >= PLAYFIELD_H as i32 {
                        continue;
                    }
                    let (frame, mirrored) = kind.particle_at(since - i);
                    let f_idx = frame.min(7);
                    let unit = if frame_units[f_idx] != u16::MAX {
                        frame_units[f_idx]
                    } else {
                        if *vfx_tiles_used >= vfx_tile_cap {
                            return false;
                        }
                        let art = firered_data::battle_balls::particle_frame(frame);
                        let dst = &mut vfx_dst[*vfx_tiles_used * 64..(*vfx_tiles_used + 1) * 64];
                        let dst_u32 = dst.as_mut_ptr() as *mut u32;
                        let mut mru = MruPal4::new();
                        for py in 0..8usize {
                            let mut w0 = 0u32;
                            let mut w1 = 0u32;
                            for px in 0..8usize {
                                let o = (py * 8 + px) * 4;
                                if art[o + 3] != 0 {
                                    let c = u32::from_le_bytes([art[o], art[o + 1], art[o + 2], 255]);
                                    let idx = if mru.valid >= 1 && c == mru.c[0] {
                                        mru.i[0]
                                    } else if mru.valid >= 2 && c == mru.c[1] {
                                        mru.i[1]
                                    } else if mru.valid >= 3 && c == mru.c[2] {
                                        mru.i[2]
                                    } else if mru.valid >= 4 && c == mru.c[3] {
                                        mru.i[3]
                                    } else {
                                        let Some(mapped) = q.map_rgba_u32(c) else {
                                            return false;
                                        };
                                        mru.push(c, mapped);
                                        mapped
                                    };
                                    if px < 4 {
                                        w0 |= u32::from(idx) << (px * 8);
                                    } else {
                                        w1 |= u32::from(idx) << ((px - 4) * 8);
                                    }
                                }
                            }
                            unsafe {
                                *dst_u32.add(py * 2) = w0;
                                *dst_u32.add(py * 2 + 1) = w1;
                            }
                        }
                        let u = 640u16 + (*vfx_tiles_used as u16) * 2;
                        *vfx_tiles_used += 1;
                        frame_units[f_idx] = u;
                        u
                    };
                    let flip_bits = if mirrored { 0x1000u16 } else { 0 };
                    if !oam.push_8bpp(x0, y0, 8, 8, 0, flip_bits, unit, false) {
                        return false;
                    }
                }
                true
            };

            let emit_hw_ball_16x16_oam = |cx: i32,
                                          cy: i32,
                                          kind: crate::ball_anim::BallKind,
                                          frame: usize,
                                          oam: &mut OamBuilder<'_>,
                                          vfx_q: &mut LazyVfxQuantizer<'_>,
                                          vfx_tiles_used: &mut usize|
             -> Option<bool> {
                let x0 = cx - 8;
                let y0 = cy - 8;
                if y0 < 0 || y0 + 16 > PLAYFIELD_H as i32 || x0 + 16 <= 0 || x0 >= W as i32 {
                    return None;
                }
                if *vfx_tiles_used + 4 > 192 {
                    return Some(false);
                }
                let art = firered_data::battle_balls::frame(kind.art_name(), frame);
                let q = vfx_q.get();
                let fb_ref = unsafe { &mut *fb_ptr };
                let unit = 640u16 + (*vfx_tiles_used as u16) * 2;
                let base_off = OFF_VFX_TILES + *vfx_tiles_used * 64;
                let mut mru = MruPal4::new();
                for sub_y in 0..2usize {
                    for sub_x in 0..2usize {
                        let t_idx = sub_y * 2 + sub_x;
                        let dst = &mut fb_ref.data[base_off + t_idx * 64..base_off + (t_idx + 1) * 64];
                        let dst_u32 = dst.as_mut_ptr() as *mut u32;
                        for py in 0..8usize {
                            let row_off = ((sub_y * 8 + py) * 16 + sub_x * 8) * 4;
                            let mut w0 = 0u32;
                            let mut w1 = 0u32;
                            for px in 0..8usize {
                                let o = row_off + px * 4;
                                if art[o + 3] != 0 {
                                    let c = u32::from_le_bytes([art[o], art[o + 1], art[o + 2], 255]);
                                    let idx = if mru.valid >= 1 && c == mru.c[0] {
                                        mru.i[0]
                                    } else if mru.valid >= 2 && c == mru.c[1] {
                                        mru.i[1]
                                    } else if mru.valid >= 3 && c == mru.c[2] {
                                        mru.i[2]
                                    } else if mru.valid >= 4 && c == mru.c[3] {
                                        mru.i[3]
                                    } else {
                                        let Some(mapped) = q.map_rgba_u32(c) else {
                                            return Some(false);
                                        };
                                        mru.push(c, mapped);
                                        mapped
                                    };
                                    if px < 4 {
                                        w0 |= u32::from(idx) << (px * 8);
                                    } else {
                                        w1 |= u32::from(idx) << ((px - 4) * 8);
                                    }
                                }
                            }
                            unsafe {
                                *dst_u32.add(py * 2) = w0;
                                *dst_u32.add(py * 2 + 1) = w1;
                            }
                        }
                    }
                }
                *vfx_tiles_used += 4;
                Some(oam.push_8bpp(x0, y0, 16, 16, 0, 1 << 14, unit, false))
            };

            let foe_ball_on = self
                .foe_sendout_t
                .is_some_and(|t| (FOE_BALL_APPEAR..FOE_BALL_GONE).contains(&t));
            let foe_part_on = self
                .foe_sendout_t
                .is_some_and(|t| (FOE_BALL_OPEN + 1..FOE_BALL_OPEN + 42).contains(&t));
            if foe_part_on {
                if !emit_hw_particles_oam(
                    firered_data::battle_bg::OPPONENT_LEFT_CENTER.0,
                    firered_data::battle_bg::OPPONENT_LEFT_CENTER.1 + 19,
                    enemy_ball_kind,
                    self.foe_sendout_t.unwrap_or(0),
                    FOE_BALL_OPEN + 1,
                    &mut oam,
                    &mut vfx_q,
                    &mut vfx_tiles_used,
                ) {
                    return false;
                }
            }
            if foe_ball_on {
                let cx = firered_data::battle_bg::OPPONENT_LEFT_CENTER.0;
                let cy = firered_data::battle_bg::OPPONENT_LEFT_CENTER.1 + 24;
                let t = self.foe_sendout_t.unwrap_or(0);
                let frame = if t < FOE_BALL_OPEN {
                    0
                } else if t < FOE_BALL_OPEN + 5 {
                    1
                } else {
                    2
                };
                if let Some(ok) = emit_hw_ball_16x16_oam(
                    cx,
                    cy,
                    enemy_ball_kind,
                    frame,
                    &mut oam,
                    &mut vfx_q,
                    &mut vfx_tiles_used,
                ) {
                    if !ok {
                        return false;
                    }
                } else {
                    let sx_min = (cx - 10).clamp(0, W as i32) as usize;
                    let sx_max = (cx + 10).clamp(0, W as i32) as usize;
                    let sy_min = (cy - 10).clamp(0, PLAYFIELD_H as i32) as usize;
                    let sy_max = (cy + 10).clamp(0, PLAYFIELD_H as i32) as usize;
                    if sx_min < sx_max && sy_min < sy_max {
                        let tx0 = sx_min / 8;
                        let tx1 = ((sx_max + 7) / 8).min(30);
                        let ty0 = sy_min / 8;
                        let ty1 = ((sy_max + 7) / 8).min(14);
                        if !emit_vfx_pass(
                            tx0,
                            tx1,
                            ty0,
                            ty1,
                            false,
                            &mut oam,
                            &mut vfx_q,
                            &mut vfx_tiles_used,
                            &mut |fb| {
                                crate::ball_anim::draw_ball_frame(fb, cx, cy, enemy_ball_kind, frame);
                            },
                        ) {
                            return false;
                        }
                    }
                }
            }

            let plr_ball_on = self
                .sendout_t
                .is_some_and(|t| (SEND_OUT_BALL_START..SEND_OUT_RELEASE + 11).contains(&t));
            let plr_part_on = self.sendout_t.is_some_and(|t| {
                let sc = sendout_sprite_clock(t);
                (SEND_OUT_RELEASE..SEND_OUT_RELEASE + 41).contains(&sc)
            });
            if plr_ball_on {
                let t = self.sendout_t.unwrap();
                let walk = (t - SEND_OUT_BALL_START).min(SEND_OUT_BALL_END - SEND_OUT_BALL_START);
                let ((bx, by), turns) = ball_throw_pose(
                    SEND_OUT_BALL_FROM,
                    sendout_ball_dest(icons.graphics_source(&self.player.species)),
                    SEND_OUT_BALL_SPEED,
                    walk,
                );
                let frame = if t < SEND_OUT_RELEASE {
                    0
                } else if t < SEND_OUT_RELEASE + 5 {
                    1
                } else {
                    2
                };
                let plr_kind = crate::ball_anim::BallKind::from_mon(&self.player);
                let hw_done = if turns == 0 {
                    emit_hw_ball_16x16_oam(
                        bx,
                        by,
                        plr_kind,
                        frame,
                        &mut oam,
                        &mut vfx_q,
                        &mut vfx_tiles_used,
                    )
                } else {
                    None
                };
                if let Some(ok) = hw_done {
                    if !ok {
                        return false;
                    }
                } else {
                    let sx_min = (bx - 12).clamp(0, W as i32) as usize;
                    let sx_max = (bx + 12).clamp(0, W as i32) as usize;
                    let sy_min = (by - 12).clamp(0, PLAYFIELD_H as i32) as usize;
                    let sy_max = (by + 12).clamp(0, PLAYFIELD_H as i32) as usize;
                    if sx_min < sx_max && sy_min < sy_max {
                        let tx0 = sx_min / 8;
                        let tx1 = ((sx_max + 7) / 8).min(30);
                        let ty0 = sy_min / 8;
                        let ty1 = ((sy_max + 7) / 8).min(14);
                        if !emit_vfx_pass(
                            tx0,
                            tx1,
                            ty0,
                            ty1,
                            false,
                            &mut oam,
                            &mut vfx_q,
                            &mut vfx_tiles_used,
                            &mut |fb| {
                                draw_rolling_ball(
                                    fb,
                                    bx,
                                    by,
                                    plr_kind,
                                    frame,
                                    turns,
                                    PLAYFIELD_H as i32,
                                );
                            },
                        ) {
                            return false;
                        }
                    }
                }
            }
            if plr_part_on {
                let ((px, py), _) = ball_throw_pose(
                    SEND_OUT_BALL_FROM,
                    sendout_ball_dest(icons.graphics_source(&self.player.species)),
                    SEND_OUT_BALL_SPEED,
                    SEND_OUT_BALL_END - SEND_OUT_BALL_START,
                );
                if !emit_hw_particles_oam(
                    px,
                    py - 5,
                    crate::ball_anim::BallKind::from_mon(&self.player),
                    sendout_sprite_clock(self.sendout_t.unwrap_or(0)),
                    SEND_OUT_RELEASE,
                    &mut oam,
                    &mut vfx_q,
                    &mut vfx_tiles_used,
                ) {
                    return false;
                }
            }
        }

        // OAM Pass 6: Player `64×64` Picture (`OBJ_VRAM` unit `128`, optional Affine Matrix `1`)
        if player_visible {
            if show_back_pic {
                let safari_pose = self
                    .move_anim
                    .as_ref()
                    .and_then(|a| a.drawn_safari_player_pose());
                let x2 = match sendout {
                    Some(t) => {
                        -(SEND_OUT_TRAINER_WALK * t.min(SEND_OUT_TRAINER_OUT) as i32
                            / SEND_OUT_TRAINER_OUT as i32)
                    }
                    None if self.native_sendout_completed() => 0,
                    None => (240 - 2 * self.frame as i32).max(0),
                };
                let tx = firered_data::battle_bg::TRAINER_BACK_PIC_X
                    + x2
                    + safari_pose.map_or(0, |pose| pose.1);
                let ty = firered_data::battle_bg::TRAINER_BACK_PIC_Y;
                if !oam.push_8bpp(tx, ty, 64, 64, 0, 3 << 14, 128, false) {
                    return false;
                }
            } else if player_picture_alpha > 0 {
                let blend_on = player_picture_alpha < 16;
                if blend_on {
                    let (eva, evb) = self
                        .picture_animation()
                        .and_then(|a| a.alpha_blend())
                        .unwrap_or((player_picture_alpha, 16 - player_picture_alpha));
                    if !require_blend(eva, evb) {
                        return false;
                    }
                }
                let (m, rise) = match sendout {
                    Some(t) => (
                        sendout_emerge_scale(t + SEND_OUT_EMERGE_LEAD, SEND_OUT_BALL_OPEN)
                            .unwrap_or(0x100),
                        sendout_emergence(t, SEND_OUT_BALL_OPEN)
                            .map(|(_, r)| r)
                            .unwrap_or(0),
                    ),
                    None => (0x100, 0),
                };
                let pic_mat = self
                    .picture_animation()
                    .and_then(|a| a.drawn_picture_matrix(0));
                let affine_mat = if let Some(mat) = pic_mat {
                    Some(mat)
                } else if m != 0x100 || player_sprite_rot.is_some() {
                    let pa = 65_536 / m.max(1);
                    Some(
                        player_sprite_rot
                            .map_or((pa, 0, 0, pa), |r| mon_affine_matrix(m, r as u16)),
                    )
                } else {
                    None
                };
                if let Some(mat) = affine_mat {
                    oam.set_affine(1, mat);
                    let cx = player_ox + 32 + player_sprite_x;
                    let cy = player_oy + 32 + rise + player_bob + player_sprite_y;
                    if !oam.push_64x64_affine_double_8bpp(cx, cy, 1, 128, blend_on) {
                        return false;
                    }
                } else {
                    let bx = player_ox + player_sprite_x;
                    let by = player_oy + rise + player_bob + player_sprite_y;
                    if !oam.push_8bpp(bx, by, 64, 64, 0, 3 << 14, 128, blend_on) {
                        return false;
                    }
                }
            }
        }

        // OAM Pass 7: `MoveAnim::Between`
        if let Some(ma) = self.move_anim.as_ref() {
            if !emit_band_traces(
                ma,
                AnimBand::Between,
                &mut oam,
                &mut next_trace_affine,
                &mut require_blend,
            ) {
                return false;
            }
            if let Some((eva, evb)) = ma.alpha_blend() {
                if let Some((tx0, tx1, ty0, ty1)) =
                    move_anim_band_tile_bounds(ma, AnimBand::Between, true, false)
                {
                    let before = vfx_tiles_used;
                    if !emit_vfx_pass(
                        tx0,
                        tx1,
                        ty0,
                        ty1,
                        true,
                        &mut oam,
                        &mut vfx_q,
                        &mut vfx_tiles_used,
                        &mut |fb| {
                            Self::draw_anim_sprite_band_filtered(
                                self,
                                fb,
                                ma,
                                !ma.enemy_is_attacker(),
                                AnimBand::Between,
                                None,
                                PLAYFIELD_H as i32,
                                Some(true),
                                |c| c,
                            );
                        },
                    ) {
                        return false;
                    }
                    if vfx_tiles_used > before && !require_blend(eva, evb) {
                        return false;
                    }
                }
            }
            if let Some((tx0, tx1, ty0, ty1)) =
                move_anim_band_tile_bounds(ma, AnimBand::Between, false, false)
            {
                if !emit_vfx_pass(
                    tx0,
                    tx1,
                    ty0,
                    ty1,
                    false,
                    &mut oam,
                    &mut vfx_q,
                    &mut vfx_tiles_used,
                    &mut |fb| {
                        Self::draw_anim_sprite_band_filtered(
                            self,
                            fb,
                            ma,
                            !ma.enemy_is_attacker(),
                            AnimBand::Between,
                            None,
                            PLAYFIELD_H as i32,
                            Some(false),
                            |c| c,
                        );
                    },
                ) {
                    return false;
                }
            }
        }

        // OAM Pass 8: Enemy `64×64` Picture (`OBJ_VRAM` unit `0`, optional Affine Matrix `0`)
        if enemy_visible {
            if has_portrait {
                let x2 = match self.win_slide {
                    Some(elapsed) => (96 - 2 * elapsed as i32).max(0),
                    None => match foe_sendout {
                        Some(t) => (2 * t.min(SEND_OUT_TRAINER_OUT) as i32).min(240),
                        None => (-240 + 2 * self.frame as i32).min(0),
                    },
                };
                let px0 = firered_data::battle_bg::TRAINER_PIC_X + x2 + enemy_sprite_x;
                let py0 = firered_data::battle_bg::TRAINER_PIC_Y + enemy_sprite_y;
                if !oam.push_8bpp(px0, py0, 64, 64, 0, 3 << 14, 0, false) {
                    return false;
                }
            } else if enemy_picture_alpha > 0 {
                let blend_on = enemy_picture_alpha < 16;
                if blend_on {
                    let (eva, evb) = self
                        .picture_animation()
                        .and_then(|a| a.alpha_blend())
                        .unwrap_or((enemy_picture_alpha, 16 - enemy_picture_alpha));
                    if !require_blend(eva, evb) {
                        return false;
                    }
                }
                let pic_mat = self
                    .picture_animation()
                    .and_then(|a| a.drawn_picture_matrix(1));
                let affine_spec: Option<((i32, i32, i32, i32), i32, i32)> =
                    match (pic_mat, foe_sendout.filter(|&t| t >= FOE_BALL_OPEN)) {
                        (Some(mat), _) => Some((
                            mat,
                            enemy_ox + 32 + enemy_sprite_x,
                            enemy_oy + 32 + enemy_sprite_y,
                        )),
                        (None, Some(t)) if t < 60 => {
                            let m = sendout_emerge_scale(t, FOE_BALL_OPEN).unwrap_or(0x100);
                            let rise = sendout_emergence(t, FOE_BALL_OPEN).map_or(0, |(_, r)| r);
                            let pa = 65_536 / m.max(1);
                            let mat = enemy_sprite_rot
                                .map_or((pa, 0, 0, pa), |r| mon_affine_matrix(m, r as u16));
                            Some((
                                mat,
                                enemy_ox + 32 + enemy_sprite_x,
                                enemy_oy + 32 + rise + enemy_sprite_y,
                            ))
                        }
                        (None, _) if enemy_sprite_rot.is_some() => {
                            let mat = enemy_sprite_rot
                                .map_or((256, 0, 0, 256), |r| mon_affine_matrix(0x100, r as u16));
                            Some((
                                mat,
                                enemy_ox + 32 + enemy_sprite_x,
                                enemy_oy + 32 + enemy_sprite_y,
                            ))
                        }
                        (None, _) if mon_scale < 1.0 => {
                            let size = ((64.0 * mon_scale) as i32).max(1);
                            let ex = enemy_ox + (64 - size) / 2 + enemy_sprite_x;
                            let ey = enemy_oy
                                + (64 - size)
                                + (64.0 * (1.0 - mon_scale)) as i32
                                + enemy_sprite_y;
                            let pa = ((256.0 / mon_scale.max(0.02)) as i32).clamp(1, 0x7FFF);
                            Some(((pa, 0, 0, pa), ex + size / 2, ey + size / 2))
                        }
                        _ => None,
                    };
                if let Some((mat, cx, cy)) = affine_spec {
                    oam.set_affine(0, mat);
                    if !oam.push_64x64_affine_double_8bpp(cx, cy, 0, 0, blend_on) {
                        return false;
                    }
                } else {
                    let ex = enemy_ox + enemy_sprite_x;
                    let ey = enemy_oy + enemy_sprite_y;
                    if !oam.push_8bpp(ex, ey, 64, 64, 0, 3 << 14, 0, blend_on) {
                        return false;
                    }
                }
            }
        }

        // OAM Pass 9: `MoveAnim::BehindBoth` + Enemy Ground Shadow (farthest above `BG3`)
        if let Some(ma) = self.move_anim.as_ref() {
            if !emit_band_traces(
                ma,
                AnimBand::BehindBoth,
                &mut oam,
                &mut next_trace_affine,
                &mut require_blend,
            ) {
                return false;
            }
            if let Some((eva, evb)) = ma.alpha_blend() {
                if let Some((tx0, tx1, ty0, ty1)) =
                    move_anim_band_tile_bounds(ma, AnimBand::BehindBoth, true, false)
                {
                    let before = vfx_tiles_used;
                    if !emit_vfx_pass(
                        tx0,
                        tx1,
                        ty0,
                        ty1,
                        true,
                        &mut oam,
                        &mut vfx_q,
                        &mut vfx_tiles_used,
                        &mut |fb| {
                            Self::draw_anim_sprite_band_filtered(
                                self,
                                fb,
                                ma,
                                !ma.enemy_is_attacker(),
                                AnimBand::BehindBoth,
                                None,
                                PLAYFIELD_H as i32,
                                Some(true),
                                |c| c,
                            );
                        },
                    ) {
                        return false;
                    }
                    if vfx_tiles_used > before && !require_blend(eva, evb) {
                        return false;
                    }
                }
            }
            if let Some((tx0, tx1, ty0, ty1)) =
                move_anim_band_tile_bounds(ma, AnimBand::BehindBoth, false, false)
            {
                if !emit_vfx_pass(
                    tx0,
                    tx1,
                    ty0,
                    ty1,
                    false,
                    &mut oam,
                    &mut vfx_q,
                    &mut vfx_tiles_used,
                    &mut |fb| {
                        Self::draw_anim_sprite_band_filtered(
                            self,
                            fb,
                            ma,
                            !ma.enemy_is_attacker(),
                            AnimBand::BehindBoth,
                            None,
                            PLAYFIELD_H as i32,
                            Some(false),
                            |c| c,
                        );
                    },
                ) {
                    return false;
                }
            }
        }
        let dynamic_vfx_ran = vfx_q.q.is_some();
        if dynamic_vfx_ran || vfx_pal_used_by_pic_win {
            state.last_vfx_key = saved_tray_vfx_key;
            state.last_vfx_pal_key = 0;
        }
        let (_, enemy_elevation) = firered_data::battle_bg::mon_coords(
            icons.graphics_source(&self.single_animation_species(1)),
        );
        let shadow_visible = !self.ghost_art_visible()
            && !enemy_substitute
            && !has_portrait
            && mon_scale > 0.0
            && enemy_elevation != 0
            && !self.faint_picture_hidden(true)
            && !self.forced_switch_picture_offscreen(false);
        if shadow_visible {
            let sx0 = firered_data::battle_bg::OPPONENT_LEFT_CENTER.0
                - firered_data::battle_bg::ENEMY_SHADOW_W / 2
                + enemy_sprite_x;
            let sy0 = firered_data::battle_bg::OPPONENT_LEFT_CENTER.1
                + firered_data::battle_bg::ENEMY_SHADOW_CENTER_Y_OFFSET
                - firered_data::battle_bg::ENEMY_SHADOW_H / 2;
            if dynamic_vfx_ran || vfx_pal_used_by_pic_win {
                let tx0 = (sx0.max(0) as usize) / 8;
                let tx1 = (((sx0 + 32).clamp(0, W as i32) as usize) + 7) / 8;
                let ty0 = (sy0.max(0) as usize) / 8;
                let ty1 = (((sy0 + 8).clamp(0, PLAYFIELD_H as i32) as usize) + 7) / 8;
                if !emit_vfx_pass(
                    tx0,
                    tx1,
                    ty0,
                    ty1,
                    false,
                    &mut oam,
                    &mut vfx_q,
                    &mut vfx_tiles_used,
                    &mut |fb| {
                        super::drawing::blit_rgba_opaque_clipped(
                            fb,
                            firered_data::battle_bg::enemy_mon_shadow(),
                            32,
                            8,
                            sx0,
                            sy0,
                            PLAYFIELD_H as i32,
                        );
                    },
                ) {
                    return false;
                }
            } else {
                // Static `32×8` Enemy Shadow fast-path at `OBJ_VRAM` unit `640` (`0` scratch zeroing!):
                if state.last_vfx_key != 0x5A00_0001 {
                    let fb_ref = unsafe { &mut *fb_ptr };
                    let dst = &mut fb_ref.data[OFF_VFX_TILES..OFF_VFX_TILES + 256];
                    let art = firered_data::battle_bg::enemy_mon_shadow();
                    let mut sq = PalQuantizer::new(&mut state.unfaded_shadow_pal, 168);
                    for tx in 0..4usize {
                        for py in 0..8usize {
                            for px in 0..8usize {
                                let o = (py * 32 + tx * 8 + px) * 4;
                                let idx = if art[o + 3] == 0 {
                                    0
                                } else {
                                    let c_u32 = u32::from_le_bytes([art[o], art[o + 1], art[o + 2], 255]);
                                    sq.map_rgba_u32(c_u32).unwrap_or(168)
                                };
                                dst[tx * 64 + py * 8 + px] = idx;
                            }
                        }
                    }
                    state.shadow_pal_len = sq.len as u8;
                    state.last_vfx_key = 0x5A00_0001;
                    state.last_vfx_pal_key = 0;
                    vfx_tiles_used = 4;
                }
                if !oam.push_8bpp(sx0, sy0, 32, 8, 1 << 14, 1 << 14, 640, false) {
                    return false;
                }
            }
        }

        let final_vfx_pal_len = vfx_q.q.as_ref().map_or(vfx_pal_len, |q| q.len);
        drop(vfx_q);
        if !dynamic_vfx_ran && pinned_tray_tiles > 0 && vfx_tiles_used == pinned_tray_tiles {
            vfx_tiles_used = 0;
        }
        let emitted_oam_count = oam.count;
        state.vfx_tiles_words = (vfx_tiles_used * 16) as u16;

        // Stage `OAM` into `scratch_fb.data[OFF_STAGED_OAM..OFF_STAGED_OAM + 1024]` if changed:
        let mut oam_hash = 0xcbf2_9ce4_8422_2325u64;
        for &w in &oam_words[..emitted_oam_count * 4] {
            oam_hash = (oam_hash ^ u64::from(w)).wrapping_mul(0x1000_0000_01b3);
        }
        for m in 0..next_trace_affine {
            for k in [3usize, 7, 11, 15] {
                oam_hash =
                    (oam_hash ^ u64::from(oam_words[m * 16 + k])).wrapping_mul(0x1000_0000_01b3);
            }
        }
        oam_hash |= 1;
        if state.last_oam_key != oam_hash || vfx_tiles_used > 0 {
            let oam_bytes =
                &mut scratch_fb.data[OFF_STAGED_OAM..OFF_STAGED_OAM + 1024];
            let (_, dst_u16, _) = unsafe { oam_bytes.align_to_mut::<u16>() };
            dst_u16.copy_from_slice(&oam_words);
            state.last_oam_key = oam_hash;
            state.oam_dirty = true;
        }

        // ── 3. Update `OBJ_PLTT[0..256]` Sub-Ranges (Only When Each Sub-Range's Fade Changes!) ──
        let darken_obj = |mut c: Rgba| -> Rgba {
            if dark_obj_keep < 8 {
                c.r = darken_pixel(c.r, dark_obj_keep);
                c.g = darken_pixel(c.g, dark_obj_keep);
                c.b = darken_pixel(c.b, dark_obj_keep);
            }
            c
        };
        let picture_anim = self
            .single_faint
            .as_ref()
            .and_then(|f| f.swap.as_deref())
            .or(self.move_anim.as_deref());
        let foe_blend: Option<u32> = match foe_sendout {
            Some(t) if !has_portrait && t >= FOE_MATERIALIZE => {
                Some(((t - FOE_MATERIALIZE) * 16 / SEND_OUT_MATERIALIZE_LEN).min(16))
            }
            Some(_) if !has_portrait => Some(0),
            _ => None,
        };
        let player_materialize: Option<u32> = match sendout {
            Some(t) if !show_back_pic && t >= SEND_OUT_MATERIALIZE => {
                Some(((t - SEND_OUT_MATERIALIZE) * 16 / SEND_OUT_MATERIALIZE_LEN).min(16))
            }
            Some(_) if !show_back_pic => Some(0),
            _ => None,
        };

        // Check if `picture_anim` currently alters mon palette pixels (`mon_palette_pixel`):
        let anim_tints_mon = picture_anim.is_some();
        let common_obj_fade_key =
            fast_fade_bits ^ global_fade_bits.rotate_left(13) ^ (u64::from(dark_obj_keep) << 32);

        let enemy_pal_key = if anim_tints_mon {
            0
        } else {
            mix64(
                state.last_enemy_pic_key,
                common_obj_fade_key ^ ((foe_blend.unwrap_or(0xFF) as u64) << 40),
            ) | 1
        };
        if enemy_tiles_needed && (enemy_pal_key == 0 || state.last_enemy_pal_key != enemy_pal_key) {
            let n = usize::from(state.enemy_pic_pal_len);
            for i in 0..n {
                let raw = state.unfaded_enemy_pic_pal[i];
                let c = match foe_blend {
                    Some(a) => mix_silhouette(&[raw.r, raw.g, raw.b, 255], a),
                    None => raw,
                };
                let c = if has_portrait {
                    c
                } else if let (Some(ma), Some(copy)) = (self.move_anim.as_ref(), enemy_bg_copy) {
                    obj_mix(ma.mon_bg_pixel(c, copy))
                } else {
                    let c = picture_anim.map_or(c, |anim| anim.mon_palette_pixel(c, 1));
                    obj_mix(c)
                };
                state.staged_obj_pltt[1 + i] = rgba_to_bgr555(darken_obj(c));
            }
            state.last_enemy_pal_key = enemy_pal_key;
            state.obj_pltt_dirty = true;
        }

        let player_pal_key = if anim_tints_mon {
            0
        } else {
            mix64(
                state.last_player_pic_key,
                common_obj_fade_key ^ ((player_materialize.unwrap_or(0xFF) as u64) << 40),
            ) | 1
        };
        if player_tiles_needed && (player_pal_key == 0 || state.last_player_pal_key != player_pal_key) {
            let n = usize::from(state.player_pic_pal_len);
            for i in 0..n {
                let raw = state.unfaded_player_pic_pal[i];
                let c = match player_materialize {
                    Some(a) => mix_silhouette(&[raw.r, raw.g, raw.b, 255], a),
                    None => raw,
                };
                let c = if show_back_pic {
                    obj_mix(c)
                } else if let (Some(ma), Some(copy)) = (self.move_anim.as_ref(), player_bg_copy) {
                    obj_mix(ma.mon_bg_pixel(c, copy))
                } else {
                    let c = picture_anim.map_or(c, |anim| anim.mon_palette_pixel(c, 0));
                    obj_mix(c)
                };
                state.staged_obj_pltt[48 + i] = rgba_to_bgr555(darken_obj(c));
            }
            state.last_player_pal_key = player_pal_key;
            state.obj_pltt_dirty = true;
        }

        let hb_flash = self.level_flash.map(|f| f.coeff());
        let hb_flash_bits = u64::from(hb_flash.unwrap_or(0xFF)) << 48;
        let enemy_hb_pal_key =
            mix64(state.last_enemy_hb_key, common_obj_fade_key ^ hb_flash_bits) | 1;
        if !self.faint_hidden[1] && state.last_enemy_hb_pal_key != enemy_hb_pal_key {
            let n = usize::from(state.enemy_hb_pal_len);
            for i in 0..n {
                let c = crate::studio_ui::hud_color(state.unfaded_enemy_hb_pal[i], hb_flash);
                state.staged_obj_pltt[96 + i] = rgba_to_bgr555(darken_obj(obj_mix(c)));
            }
            state.last_enemy_hb_pal_key = enemy_hb_pal_key;
            state.obj_pltt_dirty = true;
        }

        let player_hb_pal_key =
            mix64(state.last_player_hb_key, common_obj_fade_key ^ hb_flash_bits) | 1;
        if player_hb_visible && state.last_player_hb_pal_key != player_hb_pal_key {
            let n = usize::from(state.player_hb_pal_len);
            for i in 0..n {
                let c = crate::studio_ui::hud_color(state.unfaded_player_hb_pal[i], hb_flash);
                state.staged_obj_pltt[128 + i] = rgba_to_bgr555(darken_obj(obj_mix(c)));
            }
            state.last_player_hb_pal_key = player_hb_pal_key;
            state.obj_pltt_dirty = true;
        }

        if dynamic_vfx_ran || vfx_pal_used_by_pic_win {
            let tray_pal_key = if tray_cache_populated
                && saved_tray_vfx_key != 0
                && final_vfx_pal_len == usize::from(state.cached_tray_pal_len)
            {
                mix64(saved_tray_vfx_key, common_obj_fade_key) | 1
            } else {
                0
            };
            for i in 0..final_vfx_pal_len {
                let c = darken_obj(obj_mix(vfx_unfaded_pal[i]));
                state.staged_obj_pltt[168 + i] = rgba_to_bgr555(c);
            }
            state.last_vfx_pal_key = tray_pal_key;
            state.obj_pltt_dirty = true;
        } else if saved_tray_vfx_key != 0 && state.cached_tray_pal_len > 0 {
            let tray_pal_key = mix64(saved_tray_vfx_key, common_obj_fade_key) | 1;
            if state.last_vfx_pal_key != tray_pal_key {
                let n = usize::from(state.cached_tray_pal_len);
                for i in 0..n {
                    let c = darken_obj(obj_mix(state.unfaded_tray_pal[i]));
                    state.staged_obj_pltt[168 + i] = rgba_to_bgr555(c);
                }
                state.last_vfx_pal_key = tray_pal_key;
                state.obj_pltt_dirty = true;
            }
        } else if shadow_visible && state.shadow_pal_len > 0 {
            let shadow_pal_key = mix64(0x5A00_0001, common_obj_fade_key) | 1;
            if state.last_vfx_pal_key != shadow_pal_key {
                let n = usize::from(state.shadow_pal_len);
                for i in 0..n {
                    let c = darken_obj(obj_mix(state.unfaded_shadow_pal[i]));
                    state.staged_obj_pltt[168 + i] = rgba_to_bgr555(c);
                }
                state.last_vfx_pal_key = shadow_pal_key;
                state.obj_pltt_dirty = true;
            }
        }

        // ── 4. Stage `BG3` (`BattleTerrain` `8bpp` Tiles + `32×32` Screenblock) & `BG_PLTT[0..32]` ──
        let terrain = firered_data::BattleTerrain::from_id(self.terrain);
        let terrain_key = 0xE800_0001 | u64::from(self.terrain);
        if state.last_terrain_key != terrain_key {
            if !self.stage_bg3_terrain(state, scratch_fb, terrain, terrain_key) {
                return false;
            }
        }

        let terrain_scroll = self.move_anim.as_ref().map_or(0, |ma| ma.terrain_x());
        let terrain_scroll_y = self.move_anim.as_ref().map_or(0, |ma| ma.terrain_y());
        state.bg3_hofs = ((8 + terrain_scroll) & 0xFF) as u16;
        state.bg3_vofs = (terrain_scroll_y & 0xFF) as u16;

        let anim_tints_field = self.move_anim.is_some();
        let bg3_pal_key = if anim_tints_field {
            0
        } else {
            mix64(
                terrain_key,
                fast_fade_bits
                    ^ global_fade_bits.rotate_left(9)
                    ^ (u64::from(burst) << 44)
                    ^ (u64::from(burst_y) << 36)
                    ^ (u64::from(bg_fade) << 28)
                    ^ (u64::from(dark_bg_keep) << 20),
            ) | 1
        };
        if bg3_pal_key == 0 || state.last_bg3_pal_key != bg3_pal_key {
            let n = usize::from(state.bg3_pal_len);
            for i in 0..n {
                let raw = state.unfaded_bg3_pal[i];
                let mut m = if i == 0 {
                    if exit_fade.is_some() {
                        bg_mix(raw)
                    } else {
                        apply_global_fade(raw, global_fade)
                    }
                } else {
                    let c = self
                        .move_anim
                        .as_ref()
                        .map_or(raw, |a| a.field_palette_pixel(raw));
                    bg_mix(c)
                };
                if burst {
                    m = Rgba::new(
                        burst_pixel(m.r, burst_y),
                        burst_pixel(m.g, burst_y),
                        burst_pixel(m.b, burst_y),
                        255,
                    );
                }
                if bg_fade > 0 {
                    m = crate::fade::darken_rgb555(m, bg_fade);
                }
                if dark_bg_keep < 8 {
                    m = Rgba::new(
                        darken_pixel(m.r, dark_bg_keep),
                        darken_pixel(m.g, dark_bg_keep),
                        darken_pixel(m.b, dark_bg_keep),
                        255,
                    );
                }
                state.staged_bg_pltt[i] = rgba_to_bgr555(m);
            }
            state.last_bg3_pal_key = bg3_pal_key;
            state.bg_pltt_dirty = true;
        }

        state.bld = frame_blend.map(|(eva, evb)| {
            // `BLDCNT_TGT2_BG0 (0x0100) | BLDCNT_TGT2_BG3 (0x0800) | BLDCNT_EFFECT_BLEND (0x0040)`
            (0x0940u16, u16::from(eva) | (u16::from(evb) << 8), 0u16)
        });
        true
    }

    fn bg0_typewriter_spec(
        &self,
        box_cleared: bool,
        oak_win_swapped: bool,
        has_lvlbox: bool,
    ) -> Option<(u64, [&str; 2], i32, i32, i32, Rgba, Rgba, bool, usize, u8)> {
        if oak_win_swapped {
            let p = self.oak_page.as_ref().filter(|p| p.swapped())?;
            let l0 = p.lines.first().map_or("", String::as_str);
            let l1 = p.lines.get(1).map_or("", String::as_str);
            let base_key = mix_bytes(mix_bytes(0x0A41_0001, l0.as_bytes()), l1.as_bytes()) | 1;
            let ink_c =
                firered_data::text_codes::text_color_rgb(firered_data::text_codes::color::DARK_GRAY);
            let shadow_c = firered_data::text_codes::text_color_rgb(
                firered_data::text_codes::color::LIGHT_GRAY,
            );
            return Some((
                base_key,
                [l0, l1],
                crate::battle::OAK_PAGE_PEN.0,
                crate::battle::OAK_PAGE_PEN.1,
                crate::battle::OAK_PAGE_LINE_ADVANCE,
                Rgba::new(ink_c[0], ink_c[1], ink_c[2], 255),
                Rgba::new(shadow_c[0], shadow_c[1], shadow_c[2], 255),
                true,
                p.revealed(self.per_char()),
                0,
            ));
        }
        if box_cleared {
            if !self.has_first_battle_tutorial() {
                return None;
            }
            let l0 = VOICEOVER_LINES.first().copied().unwrap_or("");
            let l1 = VOICEOVER_LINES.get(1).copied().unwrap_or("");
            let base_key = mix_bytes(mix_bytes(0x0A42_0001, l0.as_bytes()), l1.as_bytes()) | 1;
            let ink_c =
                firered_data::text_codes::text_color_rgb(firered_data::text_codes::color::DARK_GRAY);
            let shadow_c = firered_data::text_codes::text_color_rgb(
                firered_data::text_codes::color::LIGHT_GRAY,
            );
            let rev = self
                .sendout_t
                .map_or(0, |t| crate::battle::voiceover_revealed(t, self.per_char()));
            return Some((
                base_key,
                [l0, l1],
                crate::battle::OAK_PAGE_PEN.0,
                crate::battle::OAK_PAGE_PEN.1,
                crate::battle::OAK_PAGE_LINE_ADVANCE,
                Rgba::new(ink_c[0], ink_c[1], ink_c[2], 255),
                Rgba::new(shadow_c[0], shadow_c[1], shadow_c[2], 255),
                true,
                rev,
                0,
            ));
        }
        let action_up = matches!(self.phase, BattlePhase::Menu)
            || self.single_party_leaving_action_menu()
            || self.escape_keeps_action_menu();
        let move_up = matches!(self.phase, BattlePhase::MoveSelect);
        if has_lvlbox
            || action_up
            || move_up
            || self.native_text.is_some()
            || self.move_selection_page.is_some()
            || !self.message_up()
        {
            return None;
        }
        let l0 = self.message.first().map_or("", String::as_str);
        let l1 = self.message.get(1).map_or("", String::as_str);
        let base_key = mix_bytes(mix_bytes(0x0A43_0001, l0.as_bytes()), l1.as_bytes()) | 1;
        let msg_ink_c =
            firered_data::battle_bg::textbox_color(firered_data::battle_bg::TEXTBOX_INK);
        let msg_shadow_c =
            firered_data::battle_bg::textbox_color(firered_data::battle_bg::TEXTBOX_INK_SHADOW);
        let wait_arrow = !self.escape_keeps_action_menu()
            && self.message_waits_for_a()
            && !self.message.is_empty();
        let cur_arrow = if wait_arrow {
            (self.arrow_dy() + 8) as u8
        } else {
            0
        };
        Some((
            base_key,
            [l0, l1],
            10,
            122,
            16,
            Rgba::new(msg_ink_c[0], msg_ink_c[1], msg_ink_c[2], 255),
            Rgba::new(msg_shadow_c[0], msg_shadow_c[1], msg_shadow_c[2], 255),
            false,
            self.typed_revealed(),
            cur_arrow,
        ))
    }

    /// Fast incremental `BG0` typewriter & red bounce-arrow updater:
    /// draws ONLY into `scratch_fb.data[0..46_080]` (`y_rel = 8..48`, preserving `player_hb_ewram_valid`!)
    /// and re-quantizes ONLY the `2..6` newly dirty `8×8` tiles directly into `OFF_BG0_TILES`.
    #[inline(never)]
    fn try_update_bg0_typewriter_incremental(
        &self,
        state: &mut GbaBattleMode0State,
        scratch_fb: &mut FrameBuffer,
        spec: (u64, [&str; 2], i32, i32, i32, Rgba, Rgba, bool, usize, u8),
        bg0_content_key: u64,
    ) -> bool {
        let (base_key, lines, pen_x0, pen_y0, line_adv, ink, shadow, white_box, cur_rev, cur_arrow) =
            spec;
        if !state.bg0_ewram_valid
            || state.last_bg0_base_key != base_key
            || cur_rev < usize::from(state.last_bg0_revealed)
        {
            return false;
        }
        let prev_rev = usize::from(state.last_bg0_revealed);
        let prev_arrow = state.last_bg0_arrow;
        if cur_rev == prev_rev && cur_arrow == prev_arrow {
            state.last_bg0_content_key = bg0_content_key;
            return true;
        }

        fn shown_px_width(s: &str) -> i32 {
            let mut w = 0i32;
            LatinFont::for_each_code(s, |code| {
                w += LatinFont::width(code) as i32;
            });
            w
        }

        let (min_box_x, max_box_x, max_ty): (i32, i32, usize) = if white_box {
            (16, 224, 5)
        } else {
            (8, 232, 6)
        };
        let len0 = lines[0].chars().count();
        let len1 = lines[1].chars().count();
        let has_brace = lines[0].contains('{') || lines[1].contains('{');

        let mut x_dirty0 = max_box_x;
        let mut x_dirty1 = min_box_x;
        let mut ty_min = max_ty;
        let mut ty_max = 1usize;

        if cur_rev > prev_rev {
            if prev_rev < len0 {
                let p0 = prev_rev;
                let c0 = cur_rev.min(len0);
                let s_prev = if p0 == 0 {
                    ""
                } else if p0 >= len0 {
                    lines[0]
                } else {
                    &lines[0][..lines[0].char_indices().nth(p0).map_or(lines[0].len(), |(i, _)| i)]
                };
                let s_cur = if c0 >= len0 {
                    lines[0]
                } else {
                    &lines[0][..lines[0].char_indices().nth(c0).map_or(lines[0].len(), |(i, _)| i)]
                };
                let x0 = if has_brace {
                    min_box_x
                } else {
                    (pen_x0 + shown_px_width(s_prev)).clamp(min_box_x, max_box_x)
                };
                let x1 = if has_brace {
                    max_box_x
                } else {
                    (pen_x0 + shown_px_width(s_cur) + 16).clamp(min_box_x, max_box_x)
                };
                x_dirty0 = x_dirty0.min(x0);
                x_dirty1 = x_dirty1.max(x1);
                ty_min = ty_min.min(1);
                ty_max = ty_max.max(4);
            }
            if cur_rev > len0 {
                let p1 = prev_rev.saturating_sub(len0).min(len1);
                let c1 = (cur_rev - len0).min(len1);
                if c1 > p1 {
                    let s_prev = if p1 == 0 {
                        ""
                    } else if p1 >= len1 {
                        lines[1]
                    } else {
                        &lines[1][..lines[1].char_indices().nth(p1).map_or(lines[1].len(), |(i, _)| i)]
                    };
                    let s_cur = if c1 >= len1 {
                        lines[1]
                    } else {
                        &lines[1][..lines[1].char_indices().nth(c1).map_or(lines[1].len(), |(i, _)| i)]
                    };
                    let x0 = if has_brace {
                        min_box_x
                    } else {
                        (pen_x0 + shown_px_width(s_prev)).clamp(min_box_x, max_box_x)
                    };
                    let x1 = if has_brace {
                        max_box_x
                    } else {
                        (pen_x0 + shown_px_width(s_cur) + 16).clamp(min_box_x, max_box_x)
                    };
                    x_dirty0 = x_dirty0.min(x0);
                    x_dirty1 = x_dirty1.max(x1);
                    ty_min = ty_min.min(3);
                    ty_max = ty_max.max(max_ty);
                }
            }
        }
        if !white_box && cur_arrow != prev_arrow {
            let line_idx = self.message.len().saturating_sub(1).min(1);
            let line = lines[line_idx];
            let mut arrow_x = 10i32;
            for ch in line.chars() {
                if let Some(code) = LatinFont::code_char(ch) {
                    arrow_x += LatinFont::width(code) as i32;
                } else {
                    arrow_x += 8;
                }
            }
            x_dirty0 = x_dirty0.min(arrow_x.clamp(min_box_x, max_box_x));
            x_dirty1 = x_dirty1.max((arrow_x + 12).clamp(min_box_x, max_box_x));
            if line_idx == 0 {
                ty_min = ty_min.min(1);
                ty_max = ty_max.max(4);
            } else {
                ty_min = ty_min.min(3);
                ty_max = ty_max.max(6);
            }
        }

        if x_dirty0 >= x_dirty1 || ty_min >= ty_max {
            state.last_bg0_content_key = bg0_content_key;
            state.last_bg0_revealed = cur_rev.min(0xFFFF) as u16;
            state.last_bg0_arrow = cur_arrow;
            return true;
        }

        let tx_min = ((x_dirty0 as usize) / 8).max(if white_box { 2 } else { 1 });
        let tx_max = (((x_dirty1 as usize) + 7) / 8).min(if white_box { 28 } else { 29 });
        if tx_min >= tx_max {
            state.last_bg0_content_key = bg0_content_key;
            state.last_bg0_revealed = cur_rev.min(0xFFFF) as u16;
            state.last_bg0_arrow = cur_arrow;
            return true;
        }
        let x_start = tx_min * 8;
        let x_end = tx_max * 8;
        let y_start = ty_min * 8;
        let y_end = ty_max * 8;

        // 1. Paint background strictly inside `[x_start..x_end, y_start..y_end)` in `scratch_fb.data[0..46_080]`:
        if white_box {
            let (_, fb_u32, _) = unsafe { scratch_fb.data[..48 * W * 4].align_to_mut::<u32>() };
            for sy in y_start..y_end {
                fb_u32[sy * W + x_start..sy * W + x_end].fill(0xFFFF_FFFF);
            }
        } else {
            let backdrop_u32 = u32::from_le_bytes([0x28, 0x50, 0x88, 255]);
            {
                let (_, fb_u32, _) = unsafe { scratch_fb.data[..48 * W * 4].align_to_mut::<u32>() };
                for sy in y_start..y_end {
                    fb_u32[sy * W + x_start..sy * W + x_end].fill(backdrop_u32);
                }
            }
            let frame = firered_data::battle_bg::textbox_frame_packed();
            frame.blit_band_with_pal_lut(
                &mut scratch_fb.data[..48 * W * 4],
                W,
                W,
                SCREEN_H as usize,
                0,
                112,
                y_start,
                y_end,
                x_start,
                x_end,
                false,
                false,
                false,
                |c_px| u32::from_le_bytes([c_px[0], c_px[1], c_px[2], 255]),
            );
        }

        // 2. Draw revealed characters + optional bounce arrow strictly clipped to `[x_start..x_end, y_start..y_end)`:
        let ink_u32 = u32::from_le_bytes([ink.r, ink.g, ink.b, 255]);
        let sh_u32 = u32::from_le_bytes([shadow.r, shadow.g, shadow.b, 255]);
        {
            let (_, fb_u32, _) = unsafe { scratch_fb.data[..48 * W * 4].align_to_mut::<u32>() };
            let mut budget = cur_rev;
            for (i, &line) in lines.iter().enumerate() {
                if budget == 0 {
                    break;
                }
                let chars = line.chars().count();
                let shown: &str = if budget >= chars {
                    line
                } else {
                    let end = line
                        .char_indices()
                        .nth(budget)
                        .map_or(line.len(), |(idx, _)| idx);
                    &line[..end]
                };
                budget = budget.saturating_sub(chars);
                let line_y = (pen_y0 + i as i32 * line_adv) - 112;
                if line_y + 16 <= y_start as i32 || line_y >= y_end as i32 {
                    continue;
                }
                let gy0 = (y_start as i32 - line_y).max(0) as usize;
                let gy1 = (y_end as i32 - line_y).min(16) as usize;
                let mut pen_x = pen_x0;
                LatinFont::for_each_code(shown, |code| {
                    let adv = LatinFont::width(code) as i32;
                    if pen_x + 16 > x_start as i32 && pen_x < x_end as i32 {
                        if let Some(glyph) = LatinFont::glyph_bytes(code) {
                            let gx0 = (x_start as i32 - pen_x).max(0) as usize;
                            let gx1 = (x_end as i32 - pen_x).min(16) as usize;
                            for gy in gy0..gy1 {
                                let r = gy * 4;
                                if (glyph[r] | glyph[r + 1] | glyph[r + 2] | glyph[r + 3]) == 0 {
                                    continue;
                                }
                                let dst_row = &mut fb_u32[(line_y + gy as i32) as usize * W..];
                                for gx in gx0..gx1 {
                                    let b = glyph[r + (gx >> 2)];
                                    match (b >> ((3 - (gx & 3)) * 2)) & 3 {
                                        1 => dst_row[(pen_x + gx as i32) as usize] = ink_u32,
                                        2 => dst_row[(pen_x + gx as i32) as usize] = sh_u32,
                                        _ => {}
                                    }
                                }
                            }
                        }
                    }
                    pen_x += adv;
                });
            }

            if !white_box && cur_arrow != 0 {
                let line_idx = self.message.len().saturating_sub(1).min(1);
                let line = lines[line_idx];
                let mut pen_x = 10i32;
                for ch in line.chars() {
                    if let Some(code) = LatinFont::code_char(ch) {
                        pen_x += LatinFont::width(code) as i32;
                    } else {
                        pen_x += 8;
                    }
                }
                let arrow_dy = i32::from(cur_arrow) - 8;
                let top = (122 + line_idx as i32 * 16 + 3 + arrow_dy) - 112;
                let red_u32 = u32::from_le_bytes([255, 0, 0, 255]);
                let dark_u32 = u32::from_le_bytes([41, 49, 49, 255]);
                let mut put = |dx: i32, dy: i32, is_ink: bool| {
                    let px = pen_x + dx;
                    let py = top + dy;
                    if px >= x_start as i32
                        && px < x_end as i32
                        && py >= y_start as i32
                        && py < y_end as i32
                    {
                        fb_u32[(py as usize) * W + (px as usize)] =
                            if is_ink { red_u32 } else { dark_u32 };
                    }
                };
                for r in 0..6i32 {
                    if r <= 4 {
                        for dx in r..=(8 - r) {
                            put(dx, r, true);
                        }
                    }
                    if r >= 1 {
                        put(r - 1, r, false);
                    }
                    put(9 - r, r, false);
                    if r >= 1 {
                        put(10 - r, r, false);
                    }
                }
            }
        }

        // 3. Quantize ONLY `ty_min..ty_max, tx_min..tx_max` directly into `OFF_BG0_TILES`, zeroing `scratch_fb`:
        let old_pal_len = usize::from(state.bg0_pal_len);
        let mut q = PalQuantizer::with_existing(&mut state.unfaded_bg0_pal, old_pal_len, 32);
        let mut mru = MruPal4::new();
        {
            let (canvas_bytes, bg0_and_rest) = scratch_fb.data.split_at_mut(OFF_BG0_TILES);
            let (_, canvas_u32, _) = unsafe { canvas_bytes[..48 * W * 4].align_to_mut::<u32>() };
            let bg0_tiles_out = &mut bg0_and_rest[..11_520];
            for ty in ty_min..ty_max {
                for tx in tx_min..tx_max {
                    let dst = &mut bg0_tiles_out[(ty * 30 + tx) * 64..(ty * 30 + tx + 1) * 64];
                    if !quantize_tile_8bpp_fast(
                        canvas_u32,
                        W,
                        tx * 8,
                        ty * 8,
                        true, // clear drawn pixels back to 0 in `scratch_fb.data[0..46_080]`!
                        &mut q,
                        &mut mru,
                        dst,
                    ) {
                        for sy in y_start..y_end {
                            canvas_u32[sy * W + x_start..sy * W + x_end].fill(0);
                        }
                        state.bg0_ewram_valid = false;
                        return false;
                    }
                }
            }
        }
        if q.len != old_pal_len {
            state.bg0_pal_len = q.len as u8;
            state.last_bg0_pal_key = 0;
        }
        state.last_bg0_content_key = bg0_content_key;
        state.last_bg0_revealed = cur_rev.min(0xFFFF) as u16;
        state.last_bg0_arrow = cur_arrow;
        state.bg0_tiles_dirty = true;
        true
    }

    const BG0_NATIVE_TEXT_BASE_KEY: u64 = 0x4E41_5456_5458_5401;

    /// Direct `4bpp TextWindow` (`224×32` at `(8, 120)` = `BG0` `tx = 1..29, ty = 1..5`) -> `8bpp`
    /// `OFF_BG0_TILES` converter: maps the 16 `textbox_color` entries ONCE into `hw_lut: [u8; 16]`
    /// and writes all `112` interior tiles without touching `scratch_fb[0..107_520]` or `119_040..`!
    #[inline(never)]
    fn try_update_bg0_native_text_direct(
        &self,
        state: &mut GbaBattleMode0State,
        scratch_fb: &mut FrameBuffer,
        box_cleared: bool,
        oak_win_swapped: bool,
        has_lvlbox: bool,
        bg0_content_key: u64,
    ) -> bool {
        if !state.bg0_ewram_valid
            || state.last_bg0_base_key != Self::BG0_NATIVE_TEXT_BASE_KEY
            || box_cleared
            || oak_win_swapped
            || has_lvlbox
            || matches!(self.phase, BattlePhase::Menu | BattlePhase::MoveSelect)
            || self.single_party_leaving_action_menu()
            || self.escape_keeps_action_menu()
            || self.move_selection_page.is_some()
        {
            return false;
        }
        let Some(text) = &self.native_text else {
            return false;
        };
        let Some(pixels) = text.visible_window() else {
            return false;
        };
        if pixels.width() != 224 || pixels.height() != 32 {
            return false;
        }
        let old_pal_len = usize::from(state.bg0_pal_len);
        let mut q = PalQuantizer::with_existing(&mut state.unfaded_bg0_pal, old_pal_len, 32);
        let mut hw_lut = [0u8; 16];
        for (i, dst_idx) in hw_lut.iter_mut().enumerate() {
            let rgb = firered_data::battle_bg::textbox_color(i);
            let word = u32::from_le_bytes([rgb[0], rgb[1], rgb[2], 255]);
            let Some(mapped) = q.map_rgba_u32(word) else {
                state.bg0_ewram_valid = false;
                return false;
            };
            *dst_idx = mapped;
        }
        let src4 = pixels.packed_4bpp();
        if src4.len() < 32 * 112 {
            return false;
        }
        let bg1_rep = u32::from(hw_lut[1]) * 0x0101_0101;
        let bg0_tiles_out = &mut scratch_fb.data[OFF_BG0_TILES..OFF_BG0_TILES + 11_520];
        for wy in 0..4usize {
            let ty = 1 + wy;
            let base_y = wy * 8;
            for wx in 0..28usize {
                let tx = 1 + wx;
                let tile_dst = &mut bg0_tiles_out[(ty * 30 + tx) * 64..(ty * 30 + tx + 1) * 64];
                let dst_u32 = tile_dst.as_mut_ptr() as *mut u32;
                for py in 0..8usize {
                    let off = (base_y + py) * 112 + wx * 4;
                    let raw_w =
                        u32::from_le_bytes([src4[off], src4[off + 1], src4[off + 2], src4[off + 3]]);
                    if raw_w == 0x1111_1111 {
                        unsafe {
                            *dst_u32.add(py * 2) = bg1_rep;
                            *dst_u32.add(py * 2 + 1) = bg1_rep;
                        }
                    } else {
                        let b0 = (raw_w & 0xFF) as usize;
                        let b1 = ((raw_w >> 8) & 0xFF) as usize;
                        let b2 = ((raw_w >> 16) & 0xFF) as usize;
                        let b3 = (raw_w >> 24) as usize;
                        let w_lo = u32::from_le_bytes([
                            hw_lut[b0 & 15],
                            hw_lut[b0 >> 4],
                            hw_lut[b1 & 15],
                            hw_lut[b1 >> 4],
                        ]);
                        let w_hi = u32::from_le_bytes([
                            hw_lut[b2 & 15],
                            hw_lut[b2 >> 4],
                            hw_lut[b3 & 15],
                            hw_lut[b3 >> 4],
                        ]);
                        unsafe {
                            *dst_u32.add(py * 2) = w_lo;
                            *dst_u32.add(py * 2 + 1) = w_hi;
                        }
                    }
                }
            }
        }
        if q.len != old_pal_len {
            state.bg0_pal_len = q.len as u8;
            state.last_bg0_pal_key = 0;
        }
        state.last_bg0_content_key = bg0_content_key;
        state.bg0_tiles_dirty = true;
        true
    }

    #[inline(never)]
    fn rebuild_bg0_tiles(
        &self,
        state: &mut GbaBattleMode0State,
        scratch_fb: &mut FrameBuffer,
        box_cleared: bool,
        oak_win_swapped: bool,
        has_lvlbox: bool,
        bg0_content_key: u64,
    ) -> bool {
        if self.try_update_bg0_native_text_direct(
            state,
            scratch_fb,
            box_cleared,
            oak_win_swapped,
            has_lvlbox,
            bg0_content_key,
        ) {
            return true;
        }
        let tw_spec = self.bg0_typewriter_spec(box_cleared, oak_win_swapped, has_lvlbox);
        if let Some(spec) = tw_spec {
            if self.try_update_bg0_typewriter_incremental(
                state,
                scratch_fb,
                spec,
                bg0_content_key,
            ) {
                return true;
            }
        }
        // Drawing `y = 112..160` overwrites `bytes 107_520..153_600` (`OFF_ENEMY_PIC..OFF_STAGED_OAM`):
        state.player_hb_ewram_valid = false;
        state.bg0_ewram_valid = false;
        let total_bytes = W * (SCREEN_H as usize) * 4;
        if box_cleared || oak_win_swapped {
            scratch_fb.data[PLAYFIELD_BYTES..total_bytes].fill(0);
            crate::game::draw_field_message_frame(scratch_fb, false);
            for y in 120..152usize {
                let row = y * W + 16;
                scratch_fb.data[row * 4..(row + 208) * 4].fill(255);
            }
            let ink_c =
                firered_data::text_codes::text_color_rgb(firered_data::text_codes::color::DARK_GRAY);
            let shadow_c = firered_data::text_codes::text_color_rgb(
                firered_data::text_codes::color::LIGHT_GRAY,
            );
            let ink = Rgba::new(ink_c[0], ink_c[1], ink_c[2], 255);
            let shadow = Rgba::new(shadow_c[0], shadow_c[1], shadow_c[2], 255);
            if let Some(p) = self.oak_page.as_ref().filter(|p| p.swapped()) {
                let mut budget = p.revealed(self.per_char());
                for (i, line) in p.lines.iter().enumerate().take(2) {
                    let chars = line.chars().count();
                    let shown: &str = if budget >= chars {
                        line.as_str()
                    } else {
                        let end = line
                            .char_indices()
                            .nth(budget)
                            .map_or(line.len(), |(idx, _)| idx);
                        &line[..end]
                    };
                    draw_text_shadow_ls(
                        scratch_fb,
                        crate::battle::OAK_PAGE_PEN.0,
                        crate::battle::OAK_PAGE_PEN.1
                            + i as i32 * crate::battle::OAK_PAGE_LINE_ADVANCE,
                        shown,
                        ink,
                        shadow,
                        0,
                    );
                    budget = budget.saturating_sub(chars);
                }
            } else if self.has_first_battle_tutorial() {
                let mut budget = self
                    .sendout_t
                    .map_or(0, |t| crate::battle::voiceover_revealed(t, self.per_char()));
                for (i, line) in VOICEOVER_LINES.iter().enumerate().take(2) {
                    let chars = line.chars().count();
                    let shown: &str = if budget >= chars {
                        line
                    } else {
                        let end = line
                            .char_indices()
                            .nth(budget)
                            .map_or(line.len(), |(idx, _)| idx);
                        &line[..end]
                    };
                    draw_text_shadow_ls(
                        scratch_fb,
                        crate::battle::OAK_PAGE_PEN.0,
                        crate::battle::OAK_PAGE_PEN.1
                            + i as i32 * crate::battle::OAK_PAGE_LINE_ADVANCE,
                        shown,
                        ink,
                        shadow,
                        0,
                    );
                    budget = budget.saturating_sub(chars);
                }
            }
        } else {
            let backdrop_u32 = u32::from_le_bytes([0x28, 0x50, 0x88, 255]);
            {
                let (_, dst_u32, _) =
                    unsafe { scratch_fb.data[PLAYFIELD_BYTES..total_bytes].align_to_mut::<u32>() };
                dst_u32.fill(backdrop_u32);
            }
            let frame = firered_data::battle_bg::textbox_frame_packed();
            frame.blit_band_with_pal_lut(
                &mut scratch_fb.data,
                W,
                W,
                SCREEN_H as usize,
                0,
                0,
                112,
                SCREEN_H as usize,
                0,
                W,
                false,
                false,
                false,
                |c_px| u32::from_le_bytes([c_px[0], c_px[1], c_px[2], 255]),
            );
            let msg_ink_c =
                firered_data::battle_bg::textbox_color(firered_data::battle_bg::TEXTBOX_INK);
            let msg_shadow_c = firered_data::battle_bg::textbox_color(
                firered_data::battle_bg::TEXTBOX_INK_SHADOW,
            );
            let msg_ink = Rgba::new(msg_ink_c[0], msg_ink_c[1], msg_ink_c[2], 255);
            let msg_shadow = Rgba::new(msg_shadow_c[0], msg_shadow_c[1], msg_shadow_c[2], 255);
            let mut budget = if self.native_text.is_none()
                && self.message_up()
                && self.move_selection_page.is_none()
            {
                self.typed_revealed()
            } else {
                0
            };
            for (i, line) in self.message.iter().take(2).enumerate() {
                if budget == 0 {
                    break;
                }
                let chars = line.chars().count();
                let shown: &str = if budget >= chars {
                    line.as_str()
                } else {
                    let end = line
                        .char_indices()
                        .nth(budget)
                        .map_or(line.len(), |(idx, _)| idx);
                    &line[..end]
                };
                draw_text_shadow_ls(
                    scratch_fb,
                    10,
                    122 + i as i32 * 16,
                    shown,
                    msg_ink,
                    msg_shadow,
                    0,
                );
                budget = budget.saturating_sub(chars);
            }
            if !self.escape_keeps_action_menu()
                && self.native_text.is_none()
                && self.move_selection_page.is_none()
                && self.message_waits_for_a()
                && !self.message.is_empty()
            {
                let line_idx = self.message.len().saturating_sub(1).min(1);
                let line = self
                    .message
                    .get(line_idx)
                    .map(|s| s.as_str())
                    .unwrap_or("");
                let mut pen_x = 10;
                for ch in line.chars() {
                    if let Some(code) = LatinFont::code_char(ch) {
                        pen_x += LatinFont::width(code) as i32;
                    } else {
                        pen_x += 8;
                    }
                }
                let top = 122 + line_idx as i32 * 16 + 3 + self.arrow_dy();
                let mut put = |dx: i32, dy: i32, ink: bool| {
                    let px = pen_x + dx;
                    let py = top + dy;
                    if (0..SCREEN_W).contains(&px) && (112..SCREEN_H).contains(&py) {
                        let c = if ink {
                            Rgba::new(255, 0, 0, 255)
                        } else {
                            Rgba::new(41, 49, 49, 255)
                        };
                        scratch_fb.set_pixel(px as u32, py as u32, c);
                    }
                };
                for r in 0..6i32 {
                    if r <= 4 {
                        for dx in r..=(8 - r) {
                            put(dx, r, true);
                        }
                    }
                    if r >= 1 {
                        put(r - 1, r, false);
                    }
                    put(9 - r, r, false);
                    if r >= 1 {
                        put(10 - r, r, false);
                    }
                }
            }
            if let Some(text) = &self.native_text {
                text.draw(scratch_fb, &|c| c);
            }
            if let Some(page) = &self.move_selection_page {
                page.printer.draw_message(scratch_fb);
            }
            if has_lvlbox {
                if let Some(up_box) = self.level_box {
                    draw_level_up_box(scratch_fb, up_box);
                }
            }
            if (matches!(self.phase, BattlePhase::Menu)
                || self.single_party_leaving_action_menu()
                || self.escape_keeps_action_menu())
                && self.move_selection_page.is_none()
            {
                let labels: [&str; 4] = if self.safari {
                    ["BALL", "BAIT", "ROCK", "RUN"]
                } else {
                    ["FIGHT", "BAG", "POKéMON", "RUN"]
                };
                draw_battle_actions(scratch_fb, self.cursor, &labels, self.safari);
            }
            if matches!(self.phase, BattlePhase::MoveSelect) && self.move_selection_page.is_none() {
                let move_info = self.active_move_info();
                crate::battle::draw_move_list(
                    scratch_fb,
                    &self.player.moves,
                    &move_info,
                    self.move_cursor,
                );
            }
        }

        // Quantize `BG0` (`y = 112..160`, `180` tiles) into `scratch_fb.data[0..11_520]` and
        // optional `LevelUpBox` upper half (`x = 144..240, y = 56..112`, `84` tiles) into
        // `scratch_fb.data[11_520..16_896]` so source and destination never overlap!
        const TEMP_BG0_END: usize = 16_896; // 264 * 64 B (`y = 0..17.6`, disjoint from `y = 56..160`)
        let mut q = PalQuantizer::new(&mut state.unfaded_bg0_pal, 32);
        let mut mru = MruPal4::new();
        {
            let (temp_out, canvas_rest) = scratch_fb.data[..total_bytes].split_at_mut(TEMP_BG0_END);
            let (_, canvas_u32, _) = unsafe { canvas_rest.align_to_mut::<u32>() };
            const SKIP_WORDS: usize = TEMP_BG0_END / 4; // 4,224 u32 words (`17.6` rows)
            for ty in 0..6usize {
                for tx in 0..30usize {
                    let dst = &mut temp_out[(ty * 30 + tx) * 64..(ty * 30 + tx + 1) * 64];
                    // `(112 + ty * 8) * W + tx * 8 - SKIP_WORDS` using `py0 = 0` on sliced `canvas_u32`:
                    let base_word = (112 + ty * 8) * W - SKIP_WORDS;
                    if !quantize_tile_8bpp_fast(
                        &mut canvas_u32[base_word..],
                        W,
                        tx * 8,
                        0,
                        false,
                        &mut q,
                        &mut mru,
                        dst,
                    ) {
                        temp_out.fill(0);
                        if has_lvlbox {
                            scratch_fb.data[56 * W * 4..PLAYFIELD_BYTES].fill(0);
                        }
                        return false;
                    }
                }
            }
            if has_lvlbox {
                let lvl_out = &mut temp_out[11_520..16_896];
                for dy in 0..7usize {
                    for dx in 0..12usize {
                        let dst = &mut lvl_out[(dy * 12 + dx) * 64..(dy * 12 + dx + 1) * 64];
                        let base_word = (56 + dy * 8) * W - SKIP_WORDS;
                        if !quantize_tile_8bpp_fast(
                            &mut canvas_u32[base_word..],
                            W,
                            (18 + dx) * 8,
                            0,
                            true, // zero `y = 56..112` playfield pixels in place!
                            &mut q,
                            &mut mru,
                            dst,
                        ) {
                            temp_out.fill(0);
                            scratch_fb.data[56 * W * 4..PLAYFIELD_BYTES].fill(0);
                            return false;
                        }
                    }
                }
            }
        }
        scratch_fb.data.copy_within(0..11_520, OFF_BG0_TILES);
        if has_lvlbox {
            scratch_fb
                .data
                .copy_within(11_520..16_896, OFF_BG0_LVLBOX_TILES);
            scratch_fb.data[..16_896].fill(0);
        } else {
            scratch_fb.data[..11_520].fill(0);
        }

        state.bg0_pal_len = q.len as u8;
        state.last_bg0_content_key = bg0_content_key;
        state.last_bg0_pal_key = 0;
        state.bg0_tiles_dirty = true;
        state.bg0_lvlbox_tiles_dirty = has_lvlbox;
        state.bg0_ewram_valid = true;
        if let Some(spec) = tw_spec {
            state.last_bg0_base_key = spec.0;
            state.last_bg0_revealed = spec.8.min(0xFFFF) as u16;
            state.last_bg0_arrow = spec.9;
        } else if !box_cleared
            && !oak_win_swapped
            && !has_lvlbox
            && !matches!(self.phase, BattlePhase::Menu | BattlePhase::MoveSelect)
            && !self.single_party_leaving_action_menu()
            && !self.escape_keeps_action_menu()
            && self.move_selection_page.is_none()
            && self.native_text.is_some()
        {
            state.last_bg0_base_key = Self::BG0_NATIVE_TEXT_BASE_KEY;
            state.last_bg0_revealed = 0;
            state.last_bg0_arrow = 0;
        } else {
            state.last_bg0_base_key = 0;
            state.last_bg0_revealed = 0;
            state.last_bg0_arrow = 0;
        }
        true
    }

    #[inline(never)]
    fn stage_bg3_terrain(
        &self,
        state: &mut GbaBattleMode0State,
        scratch_fb: &mut FrameBuffer,
        terrain: firered_data::BattleTerrain,
        terrain_key: u64,
    ) -> bool {
        let Some((_, width, height, packed)) = terrain.packed_image() else {
            return false;
        };
        if width < 256 || height < SCREEN_H as usize {
            return false;
        }
        let x_base = (width - 256) / 2; // 8 px for 272-px terrain (`margin 16 - 8 = 8`)
        let rows_tiles = (height / 8).min(24);
        if scratch_fb.data.len() < 36_864 || (scratch_fb.data.as_ptr() as usize & 3) != 0 {
            return false;
        }
        state.unfaded_bg3_pal[0] = Rgba::rgb(0x28, 0x50, 0x88);
        let mut bg3_q = PalQuantizer::new(&mut state.unfaded_bg3_pal[1..], 1);

        // Open-addressed 32-bit hash table over `8×8` `8bpp` tiles (`<= 224` unique tiles, max ~116),
        // stored directly in `scratch_fb.data` (`0 B` IWRAM stack!):
        let (sb_bytes, rest_a) = scratch_fb.data.split_at_mut(2048);
        let (tiles_part, hash_part) = rest_a.split_at_mut(30_720);
        let tiles_buf = &mut tiles_part[..224 * 64];
        let (hk_bytes, rest_h) = hash_part.split_at_mut(2048);
        let hi_bytes = &mut rest_h[..1024];
        let (_, sb_u16, _) = unsafe { sb_bytes.align_to_mut::<u16>() };
        let (_, tile_hash_keys, _) = unsafe { hk_bytes.align_to_mut::<u32>() };
        let (_, tile_hash_ids, _) = unsafe { hi_bytes.align_to_mut::<u16>() };
        sb_u16.fill(0);
        tile_hash_keys.fill(0);
        tile_hash_ids.fill(0);
        let mut num_tiles = 0usize;
        let raw_4bpp = ((width & 1) == 0 && (x_base & 1) == 0)
            .then(|| packed.mode_4bpp_raw())
            .flatten();
        let raw_8bpp = if raw_4bpp.is_none() {
            packed.mode_8bpp_raw()
        } else {
            None
        };
        let mut pal4_lut = [0u8; 16];
        if let Some((_, pal64)) = raw_4bpp {
            for i in 0..16 {
                let p = i * 4;
                let c_u32 =
                    u32::from_le_bytes([pal64[p], pal64[p + 1], pal64[p + 2], pal64[p + 3]]);
                let Some(ci) = bg3_q.map_rgba_u32(c_u32) else {
                    return false;
                };
                pal4_lut[i] = ci;
            }
        }
        let mut pal8_lut = [0xFFu8; 256];

        for ty in 0..rows_tiles {
            for tx in 0..32usize {
                let mut tile_px = [0u8; 64];
                if let Some((src4, _)) = raw_4bpp {
                    for py in 0..8usize {
                        let row_byte = ((ty * 8 + py) * width + x_base + tx * 8) >> 1;
                        for bx in 0..4usize {
                            let b = src4[row_byte + bx];
                            tile_px[py * 8 + bx * 2] = pal4_lut[(b >> 4) as usize];
                            tile_px[py * 8 + bx * 2 + 1] = pal4_lut[(b & 0xF) as usize];
                        }
                    }
                } else if let Some((src8, pal_bytes)) = raw_8bpp {
                    for py in 0..8usize {
                        let row_off = (ty * 8 + py) * width + x_base + tx * 8;
                        for px in 0..8usize {
                            let raw_idx = src8[row_off + px] as usize;
                            let mut ci = pal8_lut[raw_idx];
                            if ci == 0xFF {
                                let p = raw_idx * 4;
                                let c_u32 = if p + 3 < pal_bytes.len() {
                                    u32::from_le_bytes([
                                        pal_bytes[p],
                                        pal_bytes[p + 1],
                                        pal_bytes[p + 2],
                                        pal_bytes[p + 3],
                                    ])
                                } else {
                                    0
                                };
                                let Some(mapped) = bg3_q.map_rgba_u32(c_u32) else {
                                    return false;
                                };
                                pal8_lut[raw_idx] = mapped;
                                ci = mapped;
                            }
                            tile_px[py * 8 + px] = ci;
                        }
                    }
                } else {
                    for py in 0..8usize {
                        let row_idx = (ty * 8 + py) * width + x_base + tx * 8;
                        for px in 0..8usize {
                            let c_u32 = packed.rgba_u32_at(row_idx + px);
                            let Some(ci) = bg3_q.map_rgba_u32(c_u32) else {
                                return false;
                            };
                            tile_px[py * 8 + px] = ci;
                        }
                    }
                }

                // Fast 32-bit word tile hash (`16` u32 words instead of `64` u64 FNV multiplies!):
                let mut th = 0x9E37_79B9u32;
                for w_idx in 0..16usize {
                    let o = w_idx * 4;
                    let w = u32::from_le_bytes([
                        tile_px[o],
                        tile_px[o + 1],
                        tile_px[o + 2],
                        tile_px[o + 3],
                    ]);
                    th = th.rotate_left(5).wrapping_add(w).wrapping_mul(0x85EB_CA6B);
                }
                th |= 1;
                let mut slot = ((th ^ (th >> 17)) as usize) & 511;
                let tile_id = loop {
                    let k = tile_hash_keys[slot];
                    if k == th {
                        let cand = usize::from(tile_hash_ids[slot]);
                        if tiles_buf[cand * 64..(cand + 1) * 64] == tile_px {
                            break cand as u16;
                        }
                    } else if k == 0 {
                        if num_tiles >= 224 {
                            return false;
                        }
                        let id = num_tiles;
                        tiles_buf[id * 64..(id + 1) * 64].copy_from_slice(&tile_px);
                        tile_hash_keys[slot] = th;
                        tile_hash_ids[slot] = id as u16;
                        num_tiles += 1;
                        break id as u16;
                    }
                    slot = (slot + 1) & 511;
                };
                sb_u16[ty * 32 + tx] = tile_id;
                if ty == 0 {
                    // Duplicate top row into row 31 so negative vertical shakes clamp cleanly!
                    sb_u16[31 * 32 + tx] = tile_id;
                }
            }
        }
        state.bg3_pal_len = (bg3_q.len + 1) as u8;
        state.bg3_tiles_words = (num_tiles * 16) as u16;
        state.scratch_head_dirty = true;
        state.last_terrain_key = terrain_key;
        state.last_bg3_pal_key = 0;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dotzuki_engine::render_config::RenderConfig;
    use dotzuki_renderer::input::{GbButton, InputState};

    #[test]
    fn unsupported_layers_use_the_same_compositor_as_the_hosted_battle() {
        let dex = firered_data::Pokedex::shared();
        let player = firered_data::Mon::new(dex, "CHARMANDER", 5, &["SCRATCH"]);
        let enemy = firered_data::Mon::new(dex, "SQUIRTLE", 5, &["TACKLE"]);
        let mut battle = Battle::new_trainer(dex, vec![player], vec![enemy], "RIVAL BLUE".into(), 41);
        battle.phase = BattlePhase::Menu;
        assert!(battle.can_use_gba_mode0());
        for name in [
            "MORNING_SUN", "SANDSTORM", "HAZE", "SCARY_FACE", "FAKE_OUT",
            "FLATTER", "SHADOW_PUNCH", "MACH_PUNCH", "DOUBLE_TEAM", "ACID_ARMOR",
        ] {
            let mut anim = crate::move_anim::MoveAnim::new(
                firered_data::move_anims::MoveAnimsDb::shared(), name, true, false, 0,
            ).unwrap();
            anim.species = ["CHARMANDER".into(), "SQUIRTLE".into()];
            battle.move_anim = Some(Box::new(anim));
            let mut composited = 0;
            for _ in 0..400 {
                if !battle.move_anim.as_mut().unwrap().tick() { break; }
                if !battle.can_use_gba_mode0() { composited += 1; }
            }
            assert!(composited > 0, "{name}");
            battle.move_anim = None;
            assert!(battle.can_use_gba_mode0(), "{name}");
        }
    }

    #[test]
    fn gba_battle_mode0_stages_early_rival_and_wild_battles_without_fallback() {
        let dex = firered_data::Pokedex::load();
        let chart = firered_data::TypeChart::load();
        let player = firered_data::Mon::new(&dex, "SQUIRTLE", 5, &["TACKLE", "TAIL_WHIP"]);
        let enemy = firered_data::Mon::new(&dex, "BULBASAUR", 5, &["TACKLE", "GROWL"]);
        let mut battle = Battle::new_trainer(
            &dex,
            vec![player],
            vec![enemy],
            "RIVAL BLUE".into(),
            0x1234_5678,
        );
        battle.trainer_pic = Some("TRAINER_PIC_BLUE".to_string());
        battle.configure_early_rival(3);
        battle.text_speed = 1;

        let mut state = GbaBattleMode0State::default();
        let mut scratch = FrameBuffer::new(RenderConfig::new(240, 160), Rgba::BLACK);
        let mut terrain_uploads = 0usize;
        let mut bg0_uploads = 0usize;
        let mut zero_tile_frames = 0usize;

        for frame in 0..1450u32 {
            let mut input = InputState::new();
            input.begin_frame();
            if frame > 130 && frame % 30 == 0 {
                input.press(GbButton::A);
            }
            let _ = battle.update(&dex, &chart, &input);
            // On hosted targets, `Battle::update` routes post-strike `single_replacement`
            // phases through `native_sendout` (`#[cfg(target_os = "none")]` disables it on GBA).
            if battle.native_sendout_rendering() {
                continue;
            }
            assert!(
                battle.try_stage_gba_mode0(None, None, &mut state, &mut scratch, frame == 0),
                "Mode0Battle unexpectedly fell back at frame {frame} (can_use={}, phase={:?}, msg={:?}, sendout={:?}, lvlbox={:?}, anim_bg={:?})",
                battle.can_use_gba_mode0(),
                battle.phase,
                battle.message,
                battle.sendout_t,
                battle.level_box,
                battle.move_anim.as_ref().map(|m| m.bg_state()),
            );
            if state.bg3_tiles_words > 0 {
                terrain_uploads += 1;
            }
            if state.bg0_tiles_dirty {
                bg0_uploads += 1;
            }
            if state.bg3_tiles_words == 0
                && !state.bg0_tiles_dirty
                && !state.enemy_pic_dirty
                && !state.player_pic_dirty
                && !state.enemy_hb_dirty
                && !state.player_hb_dirty
                && state.vfx_tiles_words == 0
            {
                zero_tile_frames += 1;
            }
        }
        assert_eq!(terrain_uploads, 1, "BG3 terrain must upload once per battle");
        assert!(
            zero_tile_frames > 600,
            "expected majority of battle frames ({zero_tile_frames}/1450) to upload 0 tiles"
        );
        assert!(
            bg0_uploads < 300,
            "expected BG0 to rebuild only on typewriter/cursor changes (got {bg0_uploads})"
        );
    }
}
