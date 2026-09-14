//! The party screen (src/party_menu.c, PARTY_LAYOUT_SINGLE): the ROM's own
//! background sheet and tilemap, then the six slot boxes — each blitted from
//! its `sSlotTilemap_*` and carrying the mon's icon, nickname, level and HP.

use dotzuki_engine::render::{FrameBuffer, Rgba};
use firered_data::party_menu as pm;
use firered_data::pokedex::Mon;
use firered_data::IconDb;

const SCREEN_W: i32 = 240;
const SCREEN_H: i32 = 160;
const TILE: i32 = 8;
/// A mon icon is a 32x32 sprite: its coordinate is the centre, so the art
/// starts half a sprite earlier (`sCenterToCornerVecTable`).
const ICON_HALF: i32 = 16;

/// One party screen's own data: the party as the screen needs it (the app's
/// `Mon` carries everything) and the cursor slot.
pub struct PartyScreen<'a> {
    pub party: &'a [Mon],
    /// `gPartyMenu.slotId`: the box the cursor sits on.
    pub slot_id: usize,
    /// Message printed in the bottom window (`B_WIN_MSG`'s place).
    pub message: &'a str,
}

fn put(fb: &mut FrameBuffer, x: i32, y: i32, c: [u8; 3]) {
    if (0..SCREEN_W).contains(&x) && (0..SCREEN_H).contains(&y) {
        fb.set_pixel(x as u32, y as u32, Rgba::new(c[0], c[1], c[2], 255));
    }
}

/// The windows clip what is printed into them (`PutWindowTilemap`'s rect);
/// sprites (the mon icons) are a separate layer and are not clipped.
#[derive(Clone, Copy)]
struct Clip(i32, i32, i32, i32);

impl Clip {
    fn has(self, x: i32, y: i32) -> bool {
        (self.0..self.2).contains(&x) && (self.1..self.3).contains(&y)
    }
}

/// FONT_SMALL text clipped to a window rect (the party boxes clip their
/// nicknames and numbers at the box edge).
fn text_small_clipped(
    fb: &mut FrameBuffer,
    clip: Clip,
    x: i32,
    y: i32,
    s: &str,
    ink: Rgba,
    shadow: Rgba,
) {
    use firered_data::{SmallFont, SMALL_GLYPH_H, SMALL_GLYPH_W};
    let mut pen_x = x;
    for ch in s.chars() {
        let Some(code) = SmallFont::code_char(ch) else {
            pen_x += 6;
            continue;
        };
        for gy in 0..SMALL_GLYPH_H {
            for gx in 0..SMALL_GLYPH_W {
                let c = match SmallFont::shade(code, gx, gy) {
                    1 => ink,
                    2 => shadow,
                    _ => continue,
                };
                let (px, py) = (pen_x + gx as i32, y + gy as i32);
                if clip.has(px, py) {
                    fb.set_pixel(px as u32, py as u32, c);
                }
            }
        }
        pen_x += SmallFont::width(code) as i32;
    }
}

/// The party background: the sheet's 32x32 u16 tilemap shown from its top-left
/// 30x20 tiles, each entry picking the bank the tile's nibbles read from.
fn draw_background(fb: &mut FrameBuffer) {
    let map = pm::bg_map();
    let tiles = pm::bg_tiles();
    for ty in 0..SCREEN_H / TILE {
        for tx in 0..SCREEN_W / TILE {
            let e = ((ty * 32 + tx) * 2) as usize;
            let entry = u16::from_le_bytes([map[e], map[e + 1]]);
            let (idx, bank) = ((entry & 0x3FF) as usize, ((entry >> 12) & 0xF) as u8);
            for y in 0..TILE {
                for x in 0..TILE {
                    let gx = if entry & 0x400 != 0 { TILE - 1 - x } else { x };
                    let gy = if entry & 0x800 != 0 { TILE - 1 - y } else { y };
                    let nibble = tiles[idx * 64 + (gy * TILE + gx) as usize];
                    put(
                        fb,
                        tx * TILE + x,
                        ty * TILE + y,
                        pm::colour(bank as usize * 16 + nibble as usize),
                    );
                }
            }
        }
    }
}

/// Blit a slot tilemap into its box, the tiles coloured from `bank`.
fn blit_slot(fb: &mut FrameBuffer, kind: pm::SlotTilemap, ox: i32, oy: i32, bank: u8) {
    let (w, h) = kind.size();
    let map = kind.tiles();
    let tiles = pm::bg_tiles();
    for ty in 0..h {
        for tx in 0..w {
            let idx = map[(ty * w + tx) as usize] as usize;
            for y in 0..TILE {
                for x in 0..TILE {
                    let nibble = tiles[idx * 64 + (y * TILE + x) as usize];
                    put(
                        fb,
                        ox + tx * TILE + x,
                        oy + ty * TILE + y,
                        pm::colour(bank as usize * 16 + nibble as usize),
                    );
                }
            }
        }
    }
}

fn blit_icon(fb: &mut FrameBuffer, art: &[u8], ox: i32, oy: i32) {
    for y in 0..firered_data::ICON_H as i32 {
        for x in 0..firered_data::ICON_W as i32 {
            let i = ((y * firered_data::ICON_W as i32 + x) * 4) as usize;
            if art[i + 3] == 0 {
                continue;
            }
            put(fb, ox + x, oy + y, [art[i], art[i + 1], art[i + 2]]);
        }
    }
}

/// Draw the whole screen: background, the six boxes, then the per-box content.
pub fn draw(fb: &mut FrameBuffer, screen: &PartyScreen) {
    draw_background(fb);
    let (ink, shadow) = pm::box_ink();
    let ink = Rgba::new(ink[0], ink[1], ink[2], 255);
    let shadow = Rgba::new(shadow[0], shadow[1], shadow[2], 255);
    let icons = IconDb::shared();
    // The mon icons are sprites: drawn last, on top of the windows.
    let mut sprite_layer: Vec<(&str, u32, i32, i32)> = Vec::new();
    for slot in 0..6 {
        let (ox, oy) = pm::window_origin(slot);
        let Some(mon) = screen.party.get(slot) else {
            // An empty slot blits the wide "empty" tilemap into the box.
            blit_slot(fb, pm::SlotTilemap::WideEmpty, ox, oy, pm::BOX_BANK);
            continue;
        };
        let kind = if slot == 0 {
            pm::SlotTilemap::Main
        } else {
            pm::SlotTilemap::Wide
        };
        blit_slot(fb, kind, ox, oy, pm::BOX_BANK);
        let rects = pm::info_rects(slot);
        let coords = pm::SPRITE_COORDS[slot];
        sprite_layer.push((&mon.species, mon.personality, coords[0], coords[1]));
        let (_, _, w, h) = pm::WINDOWS[slot];
        let clip = Clip(ox, oy, ox + w * TILE, oy + h * TILE);
        text_small_clipped(
            fb,
            clip,
            ox + rects[0].0,
            oy + rects[0].1,
            &mon.species,
            ink,
            shadow,
        );
        text_small_clipped(
            fb,
            clip,
            ox + rects[1].0,
            oy + rects[1].1,
            &format!("Lv{}", mon.level),
            ink,
            shadow,
        );
        // HP and max HP are the ROM's two right-aligned 3-digit fields, each
        // carrying its own slash — "  8/" at the HP rect and "/ 24" at the
        // max-HP rect, which overlap by the slash's width
        // (DisplayPartyPokemonHP / DisplayPartyPokemonMaxHP).
        text_small_clipped(
            fb,
            clip,
            ox + rects[3].0,
            oy + rects[3].1,
            &format!("{:>3}/", mon.hp.min(999)),
            ink,
            shadow,
        );
        text_small_clipped(
            fb,
            clip,
            ox + rects[4].0,
            oy + rects[4].1,
            &format!("/{:>3}", mon.max_hp.min(999)),
            ink,
            shadow,
        );
        // The 48-px, three-row HP bar (DisplayPartyPokemonHPBar): half of it
        // sits on the bar rect's first row, the other two rows below.
        let (bar_x, bar_y, bar_w, _) = rects[5];
        let width = bar_w.max(1) as u32;
        let frac = ((mon.hp as u32 * width) / mon.max_hp.max(1) as u32).min(width);
        let (fill_lo, fill_hi, empty_top, empty_lo) =
            pm::hp_bar_colours(mon.hp, mon.max_hp.max(1));
        for dx in 0..width as i32 {
            let filled = (dx as u32) < frac;
            let (top, lo) = if filled {
                (fill_lo, fill_hi)
            } else {
                (empty_top, empty_lo)
            };
            put(fb, ox + bar_x + dx, oy + bar_y, top);
            put(fb, ox + bar_x + dx, oy + bar_y + 1, lo);
            put(fb, ox + bar_x + dx, oy + bar_y + 2, lo);
        }
    }
    for (species, personality, x, y) in sprite_layer {
        if let Some(art) = icons.icon_for(species, personality) {
            // Sprites carry their *centre*; a 32x32 icon spans centre-16.
            blit_icon(fb, art, x - ICON_HALF, y - ICON_HALF);
        }
    }
    // The bottom window's own message (the ROM prints it at the window's
    // (2, 2) with the message-box palette).
    let wx = pm::window_origin(6).0;
    let wy = pm::window_origin(6).1;
    text_small_clipped(fb, Clip(wx, wy, wx + 224, wy + 32), wx + 8, wy + 8, screen.message, ink, shadow);
    let _ = screen.slot_id;
}

#[cfg(test)]
mod tests {
    use super::*;
    use dotzuki_engine::render_config::RenderConfig;

    fn party() -> Vec<Mon> {
        let dex = firered_data::Pokedex::load();
        let mut a = Mon::new(&dex, "CHARMANDER", 12, &["SCRATCH", "GROWL"]);
        a.hp = 20;
        let mut b = Mon::new(&dex, "PIDGEY", 8, &["TACKLE"]);
        b.hp = b.max_hp / 4;
        vec![a, b]
    }

    fn frame() -> FrameBuffer {
        FrameBuffer::new(RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32), Rgba::BLACK)
    }

    fn px(fb: &FrameBuffer, x: i32, y: i32) -> [u8; 3] {
        let o = (y * SCREEN_W as i32 + x) as usize * 4;
        [fb.data[o], fb.data[o + 1], fb.data[o + 2]]
    }

    /// M438: the screen draws the ROM's background sheet and the six boxes:
    /// the current mon's 10x7 box on the left, five 18x3 rows on the right,
    /// each blitted from its slot tilemap with the box bank's colours.
    #[test]
    fn the_screen_draws_the_background_and_the_boxes() {
        let party = party();
        let mut fb = frame();
        draw(
            &mut fb,
            &PartyScreen { party: &party, slot_id: 0, message: "Choose a POKéMON." },
        );
        // The background shows through outside the boxes: compare a field
        // pixel with the sheet's own colour for that tile.
        let map = pm::bg_map();
        let entry = u16::from_le_bytes([map[0], map[1]]);
        let idx = (entry & 0x3FF) as usize;
        let nibble = pm::bg_tiles()[idx * 64] as usize;
        assert_eq!(
            px(&fb, 2, 2),
            pm::colour((((entry >> 12) & 0xF) as usize) * 16 + nibble),
            "the background's first tile"
        );
        // The left box is the current mon's: its frame's white (bank 3 slot 3)
        // fills a good part of its 80x56 rect.
        let white = pm::colour(pm::BOX_BANK as usize * 16 + 3);
        let box_white = (24..80)
            .flat_map(|y| (8..88).map(move |x| (x, y)))
            .filter(|(x, y)| px(&fb, *x, *y) == white)
            .count();
        assert!(box_white > 100, "the left box's frame ({box_white} px)");
        // The first list row starts at (96,8) with the same frame colour.
        let row_white = (8..32)
            .flat_map(|y| (96..240).map(move |x| (x, y)))
            .filter(|(x, y)| px(&fb, *x, *y) == white)
            .count();
        assert!(row_white > 50, "the first row's frame ({row_white} px)");
        // Only two mons: slots 2..5 blit the empty tilemap and must not carry
        // the icon of a mon.
        let empty_white = (56..80)
            .flat_map(|y| (96..240).map(move |x| (x, y)))
            .filter(|(x, y)| px(&fb, *x, *y) == white)
            .count();
        assert_eq!(empty_white, 0, "the third row is an empty slot");
    }

    /// M438: each box carries its mon — icon, nickname, level, HP numbers and
    /// the 48-px HG bar in the state's colour.
    #[test]
    fn the_boxes_carry_their_mons() {
        let party = party();
        let mut fb = frame();
        draw(
            &mut fb,
            &PartyScreen { party: &party, slot_id: 0, message: "Choose a POKéMON." },
        );
        let (ink, shadow) = pm::box_ink();
        let ink = ink;
        // The current mon's icon sits at (16,40), the row's at (104,18):
        // count the icon's opaque pixels there.
        let icon_px = |x0: i32, y0: i32| {
            (0..32)
                .flat_map(|y| (0..32).map(move |x| (x0 + x, y0 + y)))
                .filter(|(x, y)| {
                    let c = px(&fb, *x, *y);
                    c != pm::colour(0) && c != [0, 0, 0]
                })
                .count()
        };
        assert!(icon_px(16, 40) > 200, "the current mon's icon");
        assert!(icon_px(104, 18) > 200, "the first row's icon");
        // The white ink draws the nickname and level (FONT_SMALL glyphs).
        let ink_px = |x0: i32, y0: i32, w: i32, h: i32| {
            (y0..y0 + h)
                .flat_map(|y| (x0..x0 + w).map(move |x| (x, y)))
                .filter(|(x, y)| px(&fb, *x, *y) == ink)
                .count()
        };
        assert!(ink_px(32, 35, 48, 14) > 20, "the nickname");
        assert!(ink_px(40, 44, 48, 10) > 20, "the level");
        let _ = shadow;
        // The HP bar: (24,35) in the left box is the green fill's top row —
        // probed past the mon's icon, which as a sprite covers the bar's head
        // (the icon sits at (16,40)..(48,72) over the bar's row at y 59).
        let (fill_lo, _, empty_top, _) = pm::hp_bar_colours(party[0].hp, party[0].max_hp);
        assert_eq!(px(&fb, 8 + 24 + 20, 24 + 35), fill_lo, "the bar's filled part");
        assert_eq!(px(&fb, 8 + 24 + 47, 24 + 35), empty_top, "the bar's last pixel");
        // The quarter-health second mon takes the red bar.
        let (red, _, _, _) = pm::hp_bar_colours(party[1].hp, party[1].max_hp);
        assert_eq!(px(&fb, 96 + 88, 8 + 10), red, "the row's red bar");
    }

    /// Capture the party screen to a PNG (inspection aid). Run with:
    ///   cargo test -p firered-app -- --ignored capture_party_screen
    /// (writes /tmp/party-menu/).
    #[test]
    #[ignore]
    fn capture_party_screen() {
        let dir = std::path::Path::new("/tmp/party-menu");
        std::fs::create_dir_all(dir).unwrap();
        let mut party = party();
        let dex = firered_data::Pokedex::load();
        for name in ["RATTATA", "PIKACHU", "ODDISH", "EEVEE"] {
            let mut m = Mon::new(&dex, name, 20, &["TACKLE"]);
            m.hp = m.max_hp;
            party.push(m);
        }
        let mut fb = frame();
        draw(
            &mut fb,
            &PartyScreen { party: &party, slot_id: 0, message: "Choose a POKéMON." },
        );
        fb.save_png(&dir.join("party.png")).unwrap();
    }
}
