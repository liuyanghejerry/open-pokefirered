//! RELEASE's normal-size affine OBJ, drawn in the caller's existing OBJ order.
//!
//! `InitSpriteAffineAnim` retains the32x32 center-to-corner vector; release
//! uses ST_OAM_AFFINE_NORMAL, so the destination bounds remain32x32. The
//! original sprite interpreter supplies reciprocal signed8.8 pa/pd, not the
//! visible scale. Only the selected box/party/held icon uses this path.

use dotzuki_engine::render::{FrameBuffer, Rgba};

/// Draw one32x32 icon with the zero-rotation RELEASE matrix. Pixel sampling
/// uses signed fixed-point arithmetic and clips outside the source, retaining
/// palette-index-zero transparency. The caller handles invisibility and the
/// source icon's normal OBJ priority/subpriority; this creates no overlay.
pub(crate) fn draw_affine_icon(
    fb: &mut FrameBuffer,
    art: &[u8],
    center: (i32, i32),
    pa: i16,
    pd: i16,
) {
    if art.len() < 32 * 32 * 4 {
        return;
    }
    for dy in -16..16 {
        let sy = (i32::from(pd) * dy + (32 << 7)) >> 8;
        if !(0..32).contains(&sy) {
            continue;
        }
        let y = center.1 + dy;
        if y < 0 || y >= fb.height as i32 {
            continue;
        }
        for dx in -16..16 {
            let sx = (i32::from(pa) * dx + (32 << 7)) >> 8;
            if !(0..32).contains(&sx) {
                continue;
            }
            let x = center.0 + dx;
            if x < 0 || x >= fb.width as i32 {
                continue;
            }
            let offset = (sy as usize * 32 + sx as usize) * 4;
            if art[offset + 3] != 0 {
                fb.set_pixel(x as u32, y as u32,
                    Rgba::rgb(art[offset], art[offset + 1], art[offset + 2]));
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-storage-release/effects/graphics/tests.rs"]
mod tests;
