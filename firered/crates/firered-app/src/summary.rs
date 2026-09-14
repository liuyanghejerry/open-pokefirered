//! The summary screen (src/pokemon_summary_screen.c). The page's own BG
//! tilemap carries its panels and their printed labels; this module draws
//! that screen and, on top of it, the values the ROM prints at runtime.

use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::summary as sm;

const SCREEN_W: i32 = 240;
const SCREEN_H: i32 = 160;
const TILE: i32 = 8;

fn put(fb: &mut FrameBuffer, x: i32, y: i32, c: [u8; 3]) {
    if (0..SCREEN_W).contains(&x) && (0..SCREEN_H).contains(&y) {
        fb.set_pixel(x as u32, y as u32, Rgba::new(c[0], c[1], c[2], 255));
    }
}

/// The INFO page's tilemap screen: every cell of the 30x20 window, its
/// 4bpp tile from the sheet and the palette bank the map's entry names.
pub fn draw_background(fb: &mut FrameBuffer) {
    let map = sm::page_info_map();
    let tiles = sm::bg_tiles();
    let pal = sm::bg_pal();
    for ty in 0..sm::SCREEN_TILES_H {
        for tx in 0..sm::SCREEN_TILES_W {
            let (index, hflip, vflip, bank) = sm::entry(map, tx, ty);
            for y in 0..TILE {
                for x in 0..TILE {
                    let (sx, sy) = (
                        if hflip { TILE - 1 - x } else { x },
                        if vflip { TILE - 1 - y } else { y },
                    );
                    let off = index * 64 + (sy * TILE + sx) as usize;
                    let Some(&nib) = tiles.get(off) else { continue };
                    let c = (bank * 16 + nib as usize) * 4;
                    if c + 3 >= pal.len() {
                        continue;
                    }
                    let (r, g, b) = (pal[c], pal[c + 1], pal[c + 2]);
                    put(fb, tx as i32 * TILE + x, ty as i32 * TILE + y, [r, g, b]);
                }
            }
        }
    }
}

/// The whole INFO page as it stands: the tilemap screen only — the mon's
/// picture, its values and the health/exp bars are the next slice
/// (docs/regression-m453).
pub fn draw(fb: &mut FrameBuffer) {
    draw_background(fb);
}
