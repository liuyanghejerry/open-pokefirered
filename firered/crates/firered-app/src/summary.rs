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

/// The mon's picture pane (`POKESUM_WIN_*`): the ROM frames it with the
/// header palette — two dark rows, two lilac ones and a white field, the
/// outer box measured off the ROM's own frame at (0, 16)..(120, 99)
/// (docs/regression-m453).
fn draw_left_pane(fb: &mut FrameBuffer) {
    const DARK: [u8; 3] = [99, 107, 123];
    const LILAC: [u8; 3] = [206, 173, 239];
    const FILL: [u8; 3] = [255, 255, 255];
    let (x0, y0, x1, y1) = (0, 16, 120, 99);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let d = (x - x0).min(x1 - x).min(y - y0).min(y1 - y);
            let c = if d <= 1 {
                DARK
            } else if d <= 3 {
                LILAC
            } else {
                FILL
            };
            put(fb, x, y, c);
        }
    }
}

/// The mon's front picture, centred in the pane (`PokeSum_CreateMonPicSprite`
/// places its 64x64 art on the pane's centre).
fn draw_mon_pic(fb: &mut FrameBuffer, species: &str, personality: u32) {
    let icons = firered_data::IconDb::shared();
    let Some(art) = icons.front_for(species, personality) else { return };
    let (ox, oy) = (60 - 32, 58 - 32);
    for y in 0..64i32 {
        for x in 0..64i32 {
            let i = ((y * 64 + x) as usize) * 4;
            let px = &art[i..i + 4];
            if px[3] == 0 {
                continue;
            }
            put(fb, ox + x, oy + y, [px[0], px[1], px[2]]);
        }
    }
}

/// The whole INFO page as it stands: the tilemap screen, the mon's picture
/// pane and its art — the values, the header and the bars are the next slice
/// (docs/regression-m453).
pub fn draw(fb: &mut FrameBuffer, species: &str, personality: u32) {
    draw_background(fb);
    draw_left_pane(fb);
    draw_mon_pic(fb, species, personality);
}
