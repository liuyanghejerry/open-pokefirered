//! Published OAM/BG compositor for native battle resources. There is exactly
//! one selected OBJ pixel at each screen coordinate: semi-transparent OBJ is
//! blended with the next BG plane, never recursively with lower OBJ pixels.
use super::{backgrounds::Backgrounds, palettes::Palettes, sprites::Pool};
#[cfg(test)]
#[path = "obj_composite_tests.rs"]
mod tests;
use dotzuki_engine::render::{FrameBuffer, Rgba};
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
        let mix = |rgb: [u8; 3], object: bool| {
            let color = Rgba::new(rgb[0], rgb[1], rgb[2], 255);
            let color = if object {
                obj_mix(color)
            } else {
                bg_mix(color)
            };
            [color.r, color.g, color.b]
        };
        let [bldcnt, bldalpha, bldy] = bg.blend_registers();
        // Packed per-pixel state (`u16` instead of 16-byte `Option<(u8, usize, bool)>` + `bool`):
        //   bit 15 (0x8000): `obj_win`
        //   bit 14 (0x4000): `has_object`
        //   bit 13 (0x2000): `semi_transparent`
        //   bits 10..=12:    `priority` (0..=7)
        //   bits 0..=9:      `palette_index` (256..=511)
        std::thread_local! {
            static SCRATCH: std::cell::RefCell<Option<Box<[u16]>>> =
                const { std::cell::RefCell::new(None) };
        }
        let mut packed = SCRATCH
            .with(|cell| cell.borrow_mut().take())
            .unwrap_or_else(|| vec![0u16; 240 * 160].into_boxed_slice());
        packed.fill(0);
        // Published OAM order is already the native priority/subpriority/Y
        // sort. At OBJ/OBJ overlap the lower OAM entry wins, not priority bits.
        for o in &self.published_oam {
            let w = i32::from(o.width);
            let h = i32::from(o.height);
            let bw = if o.affine_double { w * 2 } else { w };
            let bh = if o.affine_double { h * 2 } else { h };
            let sx = if o.x >= 256 {
                i32::from(o.x) - 512
            } else {
                i32::from(o.x)
            };
            let sy = if o.y >= 160 {
                i32::from(o.y) - 256
            } else {
                i32::from(o.y)
            };
            for yy in 0..bh {
                for xx in 0..bw {
                    let (u, v) = if let Some(matrix) = o.matrix {
                        let [a, b, c, d] = self.published_matrices[usize::from(matrix)];
                        let (rx, ry) = (xx - bw / 2, yy - bh / 2);
                        (
                            ((i32::from(a) * rx + i32::from(b) * ry) >> 8) + w / 2,
                            ((i32::from(c) * rx + i32::from(d) * ry) >> 8) + h / 2,
                        )
                    } else {
                        (
                            if o.hflip { w - 1 - xx } else { xx },
                            if o.vflip { h - 1 - yy } else { yy },
                        )
                    };
                    let (x, y) = (sx + xx, sy + yy);
                    if !(0..w).contains(&u)
                        || !(0..h).contains(&v)
                        || !(0..240).contains(&x)
                        || !(0..160).contains(&y)
                    {
                        continue;
                    }
                    let pixel = y as usize * 240 + x as usize;
                    let cur = packed[pixel];
                    if o.obj_window {
                        if cur & 0x8000 != 0 {
                            continue;
                        }
                    } else if cur & 0x4000 != 0 {
                        continue;
                    }
                    let tile =
                        usize::from(o.tile) + (v as usize / 8) * (w as usize / 8) + u as usize / 8;
                    let at = tile * 32 + (v as usize % 8) * 4 + (u as usize % 8) / 2;
                    let q = (self.obj_vram[at] >> ((u as usize & 1) * 4)) & 15;
                    if q == 0 {
                        continue;
                    }
                    if o.obj_window {
                        packed[pixel] = cur | 0x8000;
                    } else {
                        let pal_idx = (256 + u16::from(o.palette) * 16 + u16::from(q)) & 0x03FF;
                        let prio_bits = (u16::from(o.priority) & 7) << 10;
                        let semi_bit = if o.semi_transparent { 0x2000 } else { 0 };
                        packed[pixel] = (cur & 0x8000) | 0x4000 | semi_bit | prio_bits | pal_idx;
                    }
                }
            }
        }
        for y in 0..160 {
            for x in 0..240 {
                let px_idx = y * 240 + x;
                let entry = packed[px_idx];
                let at = px_idx * 4;
                let mask = bg.window_mask_with_objwin(x, y, entry & 0x8000 != 0);
                // Each pixel keeps the closest two visible layers, including OBJ.
                // Alpha blending uses the immediate second layer, not the next
                // layer that happens to be enabled as a blending target.
                let backdrop = if bg.plane_enabled(3) || mask & 8 == 0 {
                    (mix(palettes.rgb(0), false), 4u8, 5usize, false)
                } else {
                    (
                        mix([fb.data[at], fb.data[at + 1], fb.data[at + 2]], false),
                        3,
                        3,
                        false,
                    )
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
                for (id, native_id) in [(3, 3), (1, 2), (0, 1), (2, 0)] {
                    if mask & (1 << native_id) != 0 {
                        if let Some((priority, index)) = bg.pixel(id, x, y) {
                            insert((mix(palettes.rgb(index), false), priority, native_id, false));
                        }
                    }
                }
                if mask & 16 != 0 && entry & 0x4000 != 0 {
                    let priority = ((entry >> 10) & 7) as u8;
                    let index = (entry & 0x03FF) as usize;
                    let semi = entry & 0x2000 != 0;
                    insert((mix(palettes.rgb(index), true), priority, 4, semi));
                }
                let mut rgb = top.0;
                let mode = (bldcnt >> 6) & 3;
                let effects = mask & 32 != 0;
                let first_target = bldcnt & (1 << top.2) != 0;
                let alpha = effects
                    && (top.3 || (mode == 1 && first_target))
                    && bldcnt & (1 << (second.2 + 8)) != 0;
                if alpha {
                    let a = (bldalpha & 31).min(16);
                    let b = ((bldalpha >> 8) & 31).min(16);
                    rgb = std::array::from_fn(|i| {
                        let value =
                            ((u16::from(top.0[i] >> 3) * a + u16::from(second.0[i] >> 3) * b) >> 4)
                                .min(31) as u8;
                        (value << 3) | (value >> 2)
                    });
                } else if effects && first_target && (mode == 2 || mode == 3) {
                    let coefficient = bldy.min(16);
                    rgb = rgb.map(|v| {
                        let q = u16::from(v >> 3);
                        let n = if mode == 2 {
                            q + (((31 - q) * coefficient) >> 4)
                        } else {
                            q - ((q * coefficient) >> 4)
                        } as u8;
                        (n << 3) | (n >> 2)
                    });
                }
                fb.set_pixel(x as u32, y as u32, Rgba::new(rgb[0], rgb[1], rgb[2], 255));
            }
        }
        SCRATCH.with(|cell| *cell.borrow_mut() = Some(packed));
    }
}
