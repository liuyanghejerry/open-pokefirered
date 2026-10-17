//! MOVE ITEMS palette entries are faded before the GBA's OBJ_BLEND(7,11)
//! operation. A finished-frame uniform fade changes RGB5 rounding and loses
//! the independently updated BG/OBJ palette banks.
use dotzuki_engine::render::{FrameBuffer, Rgba};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct StorageItemPalette {
    pub bg: u8,
    pub obj: u8,
}

fn widen(value: u8) -> u8 {
    (value << 3) | (value >> 2)
}
fn fade_channel(value: u8, coefficient: u8) -> u8 {
    let source = i32::from(value >> 3);
    // Original BlendPalette is signed arithmetic: black minus source is
    // shifted arithmetically, so negative products round down.
    widen((source + ((-source * i32::from(coefficient.min(16))) >> 4)) as u8)
}
fn fade(color: Rgba, coefficient: u8) -> Rgba {
    Rgba::new(
        fade_channel(color.r, coefficient),
        fade_channel(color.g, coefficient),
        fade_channel(color.b, coefficient),
        color.a,
    )
}

/// Both colours are already transformed by their own palette bank. This is
/// the RGB555 mColorMix5Bit / BLDALPHA saturation, followed by RGB5 expansion.
pub(crate) fn blend_faded_obj(obj: Rgba, bg: Rgba) -> Rgba {
    let channel =
        |a: u8, b: u8| widen(((u16::from(a >> 3) * 7 + u16::from(b >> 3) * 11) >> 4).min(31) as u8);
    Rgba::rgb(
        channel(obj.r, bg.r),
        channel(obj.g, bg.g),
        channel(obj.b, bg.b),
    )
}

impl StorageItemPalette {
    pub fn fade_bg(self, color: Rgba) -> Rgba {
        fade(color, self.bg)
    }
    pub fn fade_obj(self, color: Rgba) -> Rgba {
        fade(color, self.obj)
    }
    /// `lower_bg` is a snapshot containing faded BG/backdrop planes only.
    /// It must not contain a previously drawn OBJ or be faded a second time.
    pub fn object_pixel(
        self,
        source_obj: Rgba,
        lower_bg: Rgba,
        semi_transparent: bool,
    ) -> Option<Rgba> {
        if source_obj.a == 0 {
            return None;
        }
        let obj = self.fade_obj(source_obj);
        Some(if semi_transparent {
            blend_faded_obj(obj, lower_bg)
        } else {
            obj
        })
    }
    /// Use exactly once for the initial BG3/BG2/backdrop pass, before OBJs.
    /// Higher BG planes are separately rendered on transparent scratch planes
    /// and copied with paint_bg_layer; existing faded planes remain untouched.
    pub fn fade_bg_in_place(self, frame: &mut FrameBuffer) {
        for pixel in frame.data.chunks_exact_mut(4) {
            if pixel[3] != 0 {
                let faded = self.fade_bg(Rgba::new(pixel[0], pixel[1], pixel[2], pixel[3]));
                pixel.copy_from_slice(&faded.to_array());
            }
        }
    }
    pub fn paint_bg_layer(self, target: &mut FrameBuffer, source: &FrameBuffer) {
        for y in 0..source.height.min(target.height) {
            for x in 0..source.width.min(target.width) {
                let color = source.get_pixel(x, y).unwrap();
                if color.a != 0 {
                    target.set_pixel(x, y, self.fade_bg(color));
                }
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn blit_obj(
        self,
        target: &mut FrameBuffer,
        art: &[u8],
        width: usize,
        height: usize,
        left: i32,
        top: i32,
        yflip: bool,
        semi_transparent: bool,
        lower_bg: &FrameBuffer,
    ) {
        for y in 0..height {
            for x in 0..width {
                let (px, py) = (left + x as i32, top + y as i32);
                if px < 0 || py < 0 || px >= target.width as i32 || py >= target.height as i32 {
                    continue;
                }
                let sy = if yflip { height - 1 - y } else { y };
                let at = (sy * width + x) * 4;
                let Some(c) = art.get(at..at + 4) else {
                    continue;
                };
                let Some(bg) = lower_bg.get_pixel(px as u32, py as u32) else {
                    continue;
                };
                if let Some(color) =
                    self.object_pixel(Rgba::new(c[0], c[1], c[2], c[3]), bg, semi_transparent)
                {
                    target.set_pixel(px as u32, py as u32, color);
                }
            }
        }
    }
    /// Existing normal32 affine/item samplers keep all source matrix and
    /// transparent-index semantics; this only supplies the palette operation.
    pub fn blit_obj_sampled(
        self,
        target: &mut FrameBuffer,
        center: (i32, i32),
        mut sample: impl FnMut(i32, i32) -> Option<Rgba>,
        semi_transparent: bool,
        lower_bg: &FrameBuffer,
    ) {
        for dy in -16..16 {
            for dx in -16..16 {
                let (x, y) = (center.0 + dx, center.1 + dy);
                if x < 0 || y < 0 || x >= target.width as i32 || y >= target.height as i32 {
                    continue;
                }
                if let (Some(src), Some(bg)) =
                    (sample(dx, dy), lower_bg.get_pixel(x as u32, y as u32))
                {
                    if let Some(c) = self.object_pixel(src, bg, semi_transparent) {
                        target.set_pixel(x as u32, y as u32, c);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-storage-items/integration/palette-tests.rs"]
mod storage_items_palette_tests;
