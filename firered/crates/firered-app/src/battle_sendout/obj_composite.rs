//! Published OAM/BG compositor for native battle resources. There is exactly
//! one selected OBJ pixel at each screen coordinate: semi-transparent OBJ is
//! blended with the next BG plane, never recursively with lower OBJ pixels.
use super::{backgrounds::Backgrounds, palettes::Palettes, sprites::Pool};
#[cfg(test)]
#[path = "obj_composite_tests.rs"]
mod tests;
use dotzuki_engine::render::{FrameBuffer, Rgba};

#[repr(C)]
#[derive(Clone, Copy)]
struct FastBgRow {
    enabled: bool,
    native_id: u8,
    plane_bit: u8,
    screen_size: u8,
    prio_rank_bits: u16,
    hofs: i16,
    map_row_off: usize,
    sy_block_512x256: bool,
    char_row_norm: usize,
    char_row_flip: usize,
}

const RANK_TO_LAYER: [u8; 6] = [4, 0, 1, 2, 3, 5];

/// Rasterizes one 240-pixel BG + OAM scanline using 8-pixel (`u32`) 4bpp tile-row
/// loads (`word == 0` skips an entire 8-pixel transparent tile in a single check).
/// Note: `native_sendout` is host-only (disabled on `target_os = "none"`), so we do
/// not place this function in `.iwram` on GBA.
#[inline(never)]
unsafe fn composite_scanline_tile_fast(
    vram_ptr: *const u8,
    vram_aligned4: bool,
    rows_ptr: *const FastBgRow,
    line_oam_ptr: *const u16,
    mask_ptr: *const u8,
    pal_u32_ptr: *const u32,
    fb_row_ptr: *mut u32,
    plane3_on: bool,
    need_second: bool,
    bldcnt: u16,
    mode: u16,
    alpha_a: u16,
    alpha_b: u16,
    bldy_c: u16,
) {
    // Candidate u16 packing (smaller value of `cand >> 10` wins!):
    //   bits 13..16: priority (0..=7)
    //   bits 10..13: rank (0=OBJ, 1=BG0, 2=BG1, 3=BG2, 4=BG3/fb_backdrop, 5=pal0_backdrop)
    //   bit  9:      semi_transparent (OBJ only)
    //   bits 0..9:   color_idx (0..255=BG pal, 256=fb_row sentinel, 257..511=OBJ pal)
    const BACKDROP_PAL0: u16 = (4u16 << 13) | (5u16 << 10);
    const BACKDROP_FB: u16 = (3u16 << 13) | (4u16 << 10) | 256u16;

    let width = core::hint::black_box(240usize);
    let mut top_line = [BACKDROP_PAL0; 240];
    let mut sec_line = [BACKDROP_PAL0; 240];
    let top_ptr = top_line.as_mut_ptr();
    let sec_ptr = sec_line.as_mut_ptr();

    if !plane3_on {
        let mut x = 0usize;
        while x < width {
            let c = if (*mask_ptr.add(x) & 8) != 0 {
                BACKDROP_FB
            } else {
                BACKDROP_PAL0
            };
            *top_ptr.add(x) = c;
            if need_second {
                *sec_ptr.add(x) = c;
            }
            x += 1;
        }
    }

    let mut p = 0usize;
    while p < 4 {
        let r = *rows_ptr.add(p);
        p += 1;
        if !r.enabled {
            continue;
        }
        let width_mask: usize = if (r.screen_size & 1) != 0 { 511 } else { 255 };
        let mut sx = (r.hofs as i32 as usize) & width_mask;
        let mut x = 0usize;
        while x < width {
            let in_tile = sx & 7;
            let rem = width - x;
            let step = (8 - in_tile).min(rem);
            let x_block = if r.sy_block_512x256 && sx >= 256 {
                2048usize
            } else {
                0usize
            };
            let map_idx = r.map_row_off + x_block + ((sx & 255) >> 3) * 2;
            let entry = (*vram_ptr.add(map_idx) as u16) | ((*vram_ptr.add(map_idx + 1) as u16) << 8);
            let tile_off = (usize::from(entry & 0x03FF) << 5)
                + if (entry & 0x0800) != 0 {
                    r.char_row_flip
                } else {
                    r.char_row_norm
                };
            let word = if vram_aligned4 {
                *(vram_ptr.add(tile_off) as *const u32)
            } else {
                u32::from_le_bytes([
                    *vram_ptr.add(tile_off),
                    *vram_ptr.add(tile_off + 1),
                    *vram_ptr.add(tile_off + 2),
                    *vram_ptr.add(tile_off + 3),
                ])
            };
            if word != 0 {
                let pal_hi = ((entry >> 12) << 4) & 0x00F0;
                let base_cand = r.prio_rank_bits | pal_hi;
                let hflip = (entry & 0x0400) != 0;
                let mut k = 0usize;
                while k < step {
                    let tx = in_tile + k;
                    let nib_idx = if hflip { 7 - tx } else { tx };
                    let q = ((word >> (nib_idx << 2)) & 0xF) as u16;
                    if q != 0 {
                        let px = x + k;
                        if (*mask_ptr.add(px) & r.plane_bit) != 0 {
                            let cand = base_cand | q;
                            let cur_top = *top_ptr.add(px);
                            if (cand >> 10) < (cur_top >> 10) {
                                if need_second {
                                    *sec_ptr.add(px) = cur_top;
                                }
                                *top_ptr.add(px) = cand;
                            } else if need_second {
                                let cur_sec = *sec_ptr.add(px);
                                if (cand >> 10) < (cur_sec >> 10) {
                                    *sec_ptr.add(px) = cand;
                                }
                            }
                        }
                    }
                    k += 1;
                }
            }
            x += step;
            sx = (sx + step) & width_mask;
        }
    }

    // Merge OAM scanline (`rank = 0`):
    let mut x = 0usize;
    while x < width {
        let entry = *line_oam_ptr.add(x);
        if (entry & 0x4000) != 0 && (*mask_ptr.add(x) & 16) != 0 {
            let prio_bits = ((entry >> 10) & 7) << 13;
            let semi_bit = (entry & 0x2000) >> 4; // 0x2000 -> 0x0200 (bit 9)
            let pal_idx = entry & 0x01FF; // 257..=511
            let cand = prio_bits | semi_bit | pal_idx;
            let cur_top = *top_ptr.add(x);
            if (cand >> 10) < (cur_top >> 10) {
                if need_second {
                    *sec_ptr.add(x) = cur_top;
                }
                *top_ptr.add(x) = cand;
            } else if need_second {
                let cur_sec = *sec_ptr.add(x);
                if (cand >> 10) < (cur_sec >> 10) {
                    *sec_ptr.add(x) = cand;
                }
            }
        }
        x += 1;
    }

    // Fast output path when no blend/brighten/darken is active and BG3 owns backdrop:
    if !need_second && mode == 0 && plane3_on {
        let mut x = 0usize;
        while x < width {
            let idx = (*top_ptr.add(x) & 0x01FF) as usize;
            *fb_row_ptr.add(x) = *pal_u32_ptr.add(idx);
            x += 1;
        }
        return;
    }

    let rank_ptr = RANK_TO_LAYER.as_ptr();
    let mut x = 0usize;
    while x < width {
        let top = *top_ptr.add(x);
        let top_idx = (top & 0x01FF) as usize;
        let top_u32 = if top_idx == 256 {
            *fb_row_ptr.add(x)
        } else {
            *pal_u32_ptr.add(top_idx)
        };
        let mask = *mask_ptr.add(x);
        if (mask & 32) == 0 {
            *fb_row_ptr.add(x) = top_u32;
            x += 1;
            continue;
        }
        let top_rank = ((top >> 10) & 7) as usize;
        let top_layer = *rank_ptr.add(top_rank);
        let top_semi = (top & 0x0200) != 0;
        let first_target = (bldcnt & (1u16 << top_layer)) != 0;
        let mut out_u32 = top_u32;
        let mut did_alpha = false;
        if need_second && (top_semi || (mode == 1 && first_target)) {
            let sec = *sec_ptr.add(x);
            let sec_rank = ((sec >> 10) & 7) as usize;
            let sec_layer = *rank_ptr.add(sec_rank);
            if (bldcnt & (1u16 << (sec_layer + 8))) != 0 {
                did_alpha = true;
                let sec_idx = (sec & 0x01FF) as usize;
                let sec_u32 = if sec_idx == 256 {
                    *fb_row_ptr.add(x)
                } else {
                    *pal_u32_ptr.add(sec_idx)
                };
                let tr = ((top_u32 & 0xFF) >> 3) as u16;
                let tg = (((top_u32 >> 8) & 0xFF) >> 3) as u16;
                let tb = (((top_u32 >> 16) & 0xFF) >> 3) as u16;
                let sr = ((sec_u32 & 0xFF) >> 3) as u16;
                let sg = (((sec_u32 >> 8) & 0xFF) >> 3) as u16;
                let sb = (((sec_u32 >> 16) & 0xFF) >> 3) as u16;
                let nr = ((tr * alpha_a + sr * alpha_b) >> 4).min(31);
                let ng = ((tg * alpha_a + sg * alpha_b) >> 4).min(31);
                let nb = ((tb * alpha_a + sb * alpha_b) >> 4).min(31);
                let r8 = ((nr << 3) | (nr >> 2)) as u32;
                let g8 = ((ng << 3) | (ng >> 2)) as u32;
                let b8 = ((nb << 3) | (nb >> 2)) as u32;
                out_u32 = 0xFF00_0000 | (b8 << 16) | (g8 << 8) | r8;
            }
        }
        if !did_alpha && first_target && (mode == 2 || mode == 3) {
            let tr = ((top_u32 & 0xFF) >> 3) as u16;
            let tg = (((top_u32 >> 8) & 0xFF) >> 3) as u16;
            let tb = (((top_u32 >> 16) & 0xFF) >> 3) as u16;
            let (nr, ng, nb) = if mode == 2 {
                (
                    tr + (((31 - tr) * bldy_c) >> 4),
                    tg + (((31 - tg) * bldy_c) >> 4),
                    tb + (((31 - tb) * bldy_c) >> 4),
                )
            } else {
                (
                    tr - ((tr * bldy_c) >> 4),
                    tg - ((tg * bldy_c) >> 4),
                    tb - ((tb * bldy_c) >> 4),
                )
            };
            let r8 = ((nr << 3) | (nr >> 2)) as u32;
            let g8 = ((ng << 3) | (ng >> 2)) as u32;
            let b8 = ((nb << 3) | (nb >> 2)) as u32;
            out_u32 = 0xFF00_0000 | (b8 << 16) | (g8 << 8) | r8;
        }
        *fb_row_ptr.add(x) = out_u32;
        x += 1;
    }
}

impl Pool {
    pub fn draw_composited(&self, fb: &mut FrameBuffer, palettes: &Palettes, bg: &Backgrounds) {
        self.draw_composited_with_mix(fb, palettes, bg, |c| c, |c| c);
    }
    pub fn draw_composited_with_mix(
        &self,
        fb: &mut FrameBuffer,
        palettes: &Palettes,
        bg: &Backgrounds,
        bg_mix: impl Fn(Rgba) -> Rgba,
        obj_mix: impl Fn(Rgba) -> Rgba,
    ) {
        let mut bg_pal_lut = [[0u8; 3]; 256];
        let mut obj_pal_lut = [[0u8; 3]; 256];
        let mut pal_u32 = [0u32; 512];
        for idx in 0..256usize {
            let b = palettes.rgb(idx);
            let bc = bg_mix(Rgba::new(b[0], b[1], b[2], 255));
            bg_pal_lut[idx] = [bc.r, bc.g, bc.b];
            pal_u32[idx] = u32::from_le_bytes([bc.r, bc.g, bc.b, 255]);
            let o = palettes.rgb(256 + idx);
            let oc = obj_mix(Rgba::new(o[0], o[1], o[2], 255));
            obj_pal_lut[idx] = [oc.r, oc.g, oc.b];
            pal_u32[256 + idx] = u32::from_le_bytes([oc.r, oc.g, oc.b, 255]);
        }
        let plane3_on = bg.plane_enabled(3);
        let enabled_planes = [
            bg.plane_enabled(0),
            bg.plane_enabled(1),
            bg.plane_enabled(2),
            plane3_on,
        ];
        let gpus = std::array::from_fn::<_, 4, _>(|i| {
            bg.published.as_ref().map_or(bg.planes[i].gpu, |p| p.planes[i])
        });
        let any_mosaic = (0..4).any(|i| enabled_planes[i] && gpus[i].mosaic);
        let (dispcnt, winin, winout, windows) = bg.published.as_ref().map_or(
            (bg.dispcnt, bg.winin, bg.winout, bg.window_registers),
            |p| (p.dispcnt, p.winin, p.winout, p.windows),
        );
        let windows_trivial =
            (dispcnt & 0xE000) == 0 || ((winin & 0x3F3F) == 0x3F3F && (winout & 0x3F3F) == 0x3F3F);
        let backdrop_pal0 = (bg_pal_lut[0], 4u8, 5usize, false);
        let [bldcnt, bldalpha, bldy] = bg.blend_registers();
        let mode = (bldcnt >> 6) & 3;
        let alpha_a = (bldalpha & 31).min(16);
        let alpha_b = ((bldalpha >> 8) & 31).min(16);
        let bldy_c = bldy.min(16);
        let fast_fb = fb.width == 240
            && fb.height >= 160
            && (fb.data.as_ptr() as usize & 3) == 0
            && fb.data.len() >= 240 * 160 * 4;
        let vram_aligned4 = (bg.vram.as_ptr() as usize & 3) == 0;
        // Scanline-buffered OAM compositor (`480 B` on stack, `0 B` heap!):
        //   bit 15 (0x8000): `obj_win`
        //   bit 14 (0x4000): `has_object`
        //   bit 13 (0x2000): `semi_transparent`
        //   bits 10..=12:    `priority` (0..=7)
        //   bits 0..=9:      `palette_index` (256..=511)
        let mut line_packed = [0u16; 240];
        let mut mask_line = [0x3Fu8; 240];
        for y in 0..160usize {
            line_packed.fill(0);
            let mut line_has_semi = false;
            let mut line_has_objwin = false;
            let yi = y as i32;
            // Published OAM order is already the native priority/subpriority/Y
            // sort. At OBJ/OBJ overlap the lower OAM entry wins, not priority bits.
            for o in &self.published_oam {
                let w = i32::from(o.width);
                let h = i32::from(o.height);
                let bw = if o.affine_double { w * 2 } else { w };
                let bh = if o.affine_double { h * 2 } else { h };
                let sy = if o.y >= 160 {
                    i32::from(o.y) - 256
                } else {
                    i32::from(o.y)
                };
                let yy = yi - sy;
                if yy < 0 || yy >= bh {
                    continue;
                }
                let sx = if o.x >= 256 {
                    i32::from(o.x) - 512
                } else {
                    i32::from(o.x)
                };
                let xx_min = (-sx).max(0);
                let xx_max = (240 - sx).min(bw);
                if xx_min >= xx_max {
                    continue;
                }
                if let Some(matrix) = o.matrix {
                    let [a, b, c, d] = self.published_matrices[usize::from(matrix)];
                    let ry = yy - bh / 2;
                    let by = i32::from(b) * ry;
                    let dy = i32::from(d) * ry;
                    for xx in xx_min..xx_max {
                        let x = (sx + xx) as usize;
                        let cur = line_packed[x];
                        if o.obj_window {
                            if cur & 0x8000 != 0 {
                                continue;
                            }
                        } else if cur & 0x4000 != 0 {
                            continue;
                        }
                        let rx = xx - bw / 2;
                        let u = ((i32::from(a) * rx + by) >> 8) + w / 2;
                        let v = ((i32::from(c) * rx + dy) >> 8) + h / 2;
                        if !(0..w).contains(&u) || !(0..h).contains(&v) {
                            continue;
                        }
                        let tile = usize::from(o.tile)
                            + (v as usize / 8) * (w as usize / 8)
                            + u as usize / 8;
                        let at = tile * 32 + (v as usize % 8) * 4 + (u as usize % 8) / 2;
                        let q = (self.obj_vram[at] >> ((u as usize & 1) * 4)) & 15;
                        if q == 0 {
                            continue;
                        }
                        if o.obj_window {
                            line_packed[x] = cur | 0x8000;
                            line_has_objwin = true;
                        } else {
                            let pal_idx = (256 + u16::from(o.palette) * 16 + u16::from(q)) & 0x03FF;
                            let prio_bits = (u16::from(o.priority) & 7) << 10;
                            let semi_bit = if o.semi_transparent {
                                line_has_semi = true;
                                0x2000
                            } else {
                                0
                            };
                            line_packed[x] =
                                (cur & 0x8000) | 0x4000 | semi_bit | prio_bits | pal_idx;
                        }
                    }
                } else {
                    let v = if o.vflip { h - 1 - yy } else { yy } as usize;
                    let row_tile_base = usize::from(o.tile) + (v / 8) * (w as usize / 8);
                    let row_byte_off = (v % 8) * 4;
                    let pal_base = 256 + u16::from(o.palette) * 16;
                    let prio_semi = ((u16::from(o.priority) & 7) << 10)
                        | if o.semi_transparent { 0x2000 } else { 0 };
                    for xx in xx_min..xx_max {
                        let x = (sx + xx) as usize;
                        let cur = line_packed[x];
                        if o.obj_window {
                            if cur & 0x8000 != 0 {
                                continue;
                            }
                        } else if cur & 0x4000 != 0 {
                            continue;
                        }
                        let u = (if o.hflip { w - 1 - xx } else { xx }) as usize;
                        let tile = row_tile_base + (u >> 3);
                        let at = (tile << 5) + row_byte_off + ((u & 7) >> 1);
                        let q = (self.obj_vram[at] >> ((u & 1) << 2)) & 15;
                        if q == 0 {
                            continue;
                        }
                        if o.obj_window {
                            line_packed[x] = cur | 0x8000;
                            line_has_objwin = true;
                        } else {
                            if o.semi_transparent {
                                line_has_semi = true;
                            }
                            let pal_idx = (pal_base + u16::from(q)) & 0x03FF;
                            line_packed[x] = (cur & 0x8000) | 0x4000 | prio_semi | pal_idx;
                        }
                    }
                }
            }

            if fast_fb && !any_mosaic {
                if !windows_trivial {
                    let inside = |val: usize, range: u16| -> bool {
                        let start = usize::from(range >> 8);
                        let end = usize::from(range & 255);
                        if start <= end {
                            val >= start && val < end
                        } else {
                            val >= start || val < end
                        }
                    };
                    let win0_y = (dispcnt & 0x2000) != 0 && inside(y, windows[1]);
                    let win1_y = (dispcnt & 0x4000) != 0 && inside(y, windows[3]);
                    let objw_on = (dispcnt & 0x8000) != 0 && line_has_objwin;
                    let m_win0 = (winin & 0x3F) as u8;
                    let m_win1 = ((winin >> 8) & 0x3F) as u8;
                    let m_objw = ((winout >> 8) & 0x3F) as u8;
                    let m_out = (winout & 0x3F) as u8;
                    for x in 0..240usize {
                        mask_line[x] = if win0_y && inside(x, windows[0]) {
                            m_win0
                        } else if win1_y && inside(x, windows[2]) {
                            m_win1
                        } else if objw_on && (line_packed[x] & 0x8000) != 0 {
                            m_objw
                        } else {
                            m_out
                        };
                    }
                }
                if !plane3_on {
                    let row_base = y * 240 * 4;
                    for x in 0..240usize {
                        if (mask_line[x] & 8) != 0 {
                            let at = row_base + x * 4;
                            let c = bg_mix(Rgba::new(
                                fb.data[at],
                                fb.data[at + 1],
                                fb.data[at + 2],
                                255,
                            ));
                            fb.data[at] = c.r;
                            fb.data[at + 1] = c.g;
                            fb.data[at + 2] = c.b;
                            fb.data[at + 3] = 255;
                        }
                    }
                }
                let plane_order = [(3usize, 3u8), (1, 2), (0, 1), (2, 0)];
                let fast_rows: [FastBgRow; 4] = std::array::from_fn(|idx| {
                    let (id, native_id) = plane_order[idx];
                    if !enabled_planes[id] {
                        return FastBgRow {
                            enabled: false,
                            native_id,
                            plane_bit: 0,
                            screen_size: 0,
                            prio_rank_bits: 0,
                            hofs: 0,
                            map_row_off: 0,
                            sy_block_512x256: false,
                            char_row_norm: 0,
                            char_row_flip: 0,
                        };
                    }
                    let gpu = gpus[id];
                    let height = if (gpu.screen_size & 2) != 0 { 512 } else { 256 };
                    let hofs = bg
                        .scanline
                        .as_ref()
                        .filter(|s| s.plane == id)
                        .and_then(|s| s.live.as_ref())
                        .map_or(bg.planes[id].live_scroll[0], |rows| rows[y]);
                    let sy = (yi + i32::from(bg.planes[id].live_scroll[1])).rem_euclid(height)
                        as usize;
                    let y_block = if gpu.screen_size == 2 {
                        (sy >> 8) * 1024
                    } else {
                        (sy >> 8) * 2048
                    };
                    let map_row_off =
                        usize::from(gpu.map_base) * 0x800 + (y_block + ((sy & 255) >> 3) * 32) * 2;
                    let char_base_off = usize::from(gpu.char_base) * 0x4000;
                    let yy = sy & 7;
                    let rank = u16::from(native_id) + 1;
                    FastBgRow {
                        enabled: true,
                        native_id,
                        plane_bit: 1u8 << native_id,
                        screen_size: gpu.screen_size,
                        prio_rank_bits: ((u16::from(gpu.priority) & 7) << 13) | (rank << 10),
                        hofs,
                        map_row_off,
                        sy_block_512x256: gpu.screen_size != 2 && (gpu.screen_size & 1) != 0,
                        char_row_norm: char_base_off + yy * 4,
                        char_row_flip: char_base_off + (7 - yy) * 4,
                    }
                });
                let need_second = line_has_semi || mode == 1;
                unsafe {
                    composite_scanline_tile_fast(
                        bg.vram.as_ptr(),
                        vram_aligned4,
                        fast_rows.as_ptr(),
                        line_packed.as_ptr(),
                        mask_line.as_ptr(),
                        pal_u32.as_ptr(),
                        (fb.data.as_mut_ptr() as *mut u32).add(y * 240),
                        plane3_on,
                        need_second,
                        bldcnt,
                        mode,
                        alpha_a,
                        alpha_b,
                        bldy_c,
                    );
                }
                continue;
            }

            for x in 0..240usize {
                let px_idx = y * 240 + x;
                let entry = line_packed[x];
                let at = px_idx * 4;
                let mask = bg.window_mask_with_objwin(x, y, entry & 0x8000 != 0);
                let backdrop = if plane3_on || mask & 8 == 0 {
                    backdrop_pal0
                } else {
                    let c = bg_mix(Rgba::new(fb.data[at], fb.data[at + 1], fb.data[at + 2], 255));
                    ([c.r, c.g, c.b], 3, 3, false)
                };
                let mut top = backdrop;
                let mut second = backdrop;
                let key =
                    |priority: u8, layer: usize| (priority, if layer == 4 { 0 } else { layer + 1 });
                let mut insert = |pixel: ([u8; 3], u8, usize, bool)| {
                    if key(pixel.1, pixel.2) < key(top.1, top.2) {
                        second = top;
                        top = pixel;
                    } else if key(pixel.1, pixel.2) < key(second.1, second.2) {
                        second = pixel;
                    }
                };
                for (id, native_id) in [(3usize, 3usize), (1, 2), (0, 1), (2, 0)] {
                    if enabled_planes[id] && mask & (1 << native_id) != 0 {
                        if let Some((priority, index)) = bg.pixel(id, x, y) {
                            insert((bg_pal_lut[index & 0xFF], priority, native_id, false));
                        }
                    }
                }
                if mask & 16 != 0 && entry & 0x4000 != 0 {
                    let priority = ((entry >> 10) & 7) as u8;
                    let index = ((entry & 0x03FF) as usize).saturating_sub(256) & 0xFF;
                    let semi = entry & 0x2000 != 0;
                    insert((obj_pal_lut[index], priority, 4, semi));
                }
                let mut rgb = top.0;
                let effects = mask & 32 != 0;
                let first_target = bldcnt & (1 << top.2) != 0;
                let alpha = effects
                    && (top.3 || (mode == 1 && first_target))
                    && bldcnt & (1 << (second.2 + 8)) != 0;
                if alpha {
                    rgb = std::array::from_fn(|i| {
                        let value = ((u16::from(top.0[i] >> 3) * alpha_a
                            + u16::from(second.0[i] >> 3) * alpha_b)
                            >> 4)
                            .min(31) as u8;
                        (value << 3) | (value >> 2)
                    });
                } else if effects && first_target && (mode == 2 || mode == 3) {
                    rgb = rgb.map(|v| {
                        let q = u16::from(v >> 3);
                        let n = if mode == 2 {
                            q + (((31 - q) * bldy_c) >> 4)
                        } else {
                            q - ((q * bldy_c) >> 4)
                        } as u8;
                        (n << 3) | (n >> 2)
                    });
                }
                if fast_fb {
                    unsafe {
                        *(fb.data.as_mut_ptr() as *mut u32).add(px_idx) =
                            u32::from_le_bytes([rgb[0], rgb[1], rgb[2], 255]);
                    }
                } else {
                    fb.set_pixel(x as u32, y as u32, Rgba::new(rgb[0], rgb[1], rgb[2], 255));
                }
            }
        }
    }
}
