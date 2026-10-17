//! The egg-hatch cutscene's graphics (src/daycare.c's CB2_EggHatch_0/1):
//! the four-frame cracking-egg sprite, its 8x8 shell shards, and the
//! shrouded trade-cable backdrop the scene borrows (gTradeGba_Gfx plus
//! gTradeOrHatchMonShadowTilemap).
//!
//! Every `.bin` here keeps one byte per pixel — the palette index, so the
//! scene resolves colours through `egg_colour` / `trade_colour` rather than
//! having them baked in.

fn studio_sheet(slot:&str)->Option<&'static [u8]>{
    static SHEETS:std::sync::OnceLock<std::collections::HashMap<&'static str,Vec<u8>>>=std::sync::OnceLock::new();
    SHEETS.get_or_init(||{
        let mut result=std::collections::HashMap::new();
        for (slot,w,h,n) in [("hatch_egg",32,32,4),("hatch_shards",8,8,4)]{
            if let Some((packed,_))=crate::studio_ui_art::indexed(slot){
                let pixels:Vec<u8>=packed.iter().flat_map(|b|[b>>4,b&15]).collect();
                let mut tiles=Vec::with_capacity(w*h*n);
                for f in 0..n{for ty in 0..h/8{for tx in 0..w/8{for y in 0..8{for x in 0..8{
                    tiles.push(pixels[f*w*h+(ty*8+y)*w+tx*8+x]);
                }}}}}result.insert(slot,tiles);
            }
        }result
    }).get(slot).map(Vec::as_slice)
}

/// Frames the cracking egg's sheet holds, 32x32 each and stacked: the sprite
/// shows one per tile offset 0/16/32/48.
pub const EGG_FRAMES: usize = 4;

/// One egg frame's edge, in pixels.
pub const EGG_ROW: usize = 32;

/// Bytes one egg frame covers (one palette index per pixel).
pub const EGG_FRAME_BYTES: usize = EGG_ROW * EGG_ROW;

/// Tiles the shell-shard sheet holds, 8x8 each.
pub const SHARD_TILES: usize = 4;

/// Tiles `gTradeGba_Gfx` contributes: `LoadBgTiles(1, gTradeGba_Gfx, 0x1420, 0)`
/// copies 0x1420 bytes, the sheet's first 160 of 161 tiles.
pub const TRADE_TILES: usize = 160;

/// Background palette 0 belongs to the copied backdrop when authored; native scenes use textbox colors.
pub fn backdrop_colour(bank:usize,index:usize)->[u8;3]{
    if bank==0 {
        if let Some(p)=crate::studio_ui_tiles::palette("hatch_trade"){let o=(index%16)*4;return [p[o],p[o+1],p[o+2]]}
        return crate::battle_bg::textbox_color(index);
    }
    trade_colour(bank,index).unwrap_or([0,0,0])
}

/// `gTradeOrHatchMonShadowTilemap`'s picture size, in tiles. The dump is the
/// raw screen-block memory of a 512x256 BG (`BGCNT` size 1 — the hatch scene's
/// BG1 template and the trade screen's BG2), so its two 32x32 blocks sit one
/// after the other: block 0 holds columns 0..31 of the picture, block 1
/// columns 32..63.
pub const TRADE_MAP_W: usize = 64;
pub const TRADE_MAP_H: usize = 32;

/// Tile columns one screen block holds (the dump's u16 stride).
pub const TRADE_MAP_BLOCK: usize = 32;

/// Banks `gba_pal2.pal` is loaded into — BG_PLTT banks 1..3. Bank 0 holds the
/// message box's own palette and is not part of the file.
pub const TRADE_PAL_BANKS: usize = 3;

/// One 8x8 4bpp tile's expanded bytes.
const TILE_BYTES: usize = 64;

/// The `frame`-th 32x32 frame of the cracking egg, one palette index per pixel
/// (1024 bytes). Panics past `EGG_FRAMES` — a caller draws frame 0..3 only.
pub fn egg_frame(frame: usize) -> &'static [u8] {
    assert!(frame < EGG_FRAMES, "egg frame {frame} out of range");
    let sheet = studio_sheet("hatch_egg").unwrap_or(include_bytes!("../../../assets/hatch/egg.bin"));
    let o = frame * EGG_FRAME_BYTES;
    &sheet[o..o + EGG_FRAME_BYTES]
}

/// `normal.pal` — the egg's 16 colours as RGBA. Indices outside 0..15 wrap
/// into the bank; index 0 is the sheet's transparent backdrop.
pub fn egg_colour(index: usize) -> [u8; 3] {
    if let Some((_,palette))=crate::studio_ui_art::indexed("hatch_egg"){return palette[index%16]}
    let p: &'static [u8] = include_bytes!("../../../assets/hatch/egg_pal.bin");
    let o = (index % 16) * 4;
    [p[o], p[o + 1], p[o + 2]]
}

/// The `tile`-th 8x8 shell shard (64 palette indices). Panics past
/// `SHARD_TILES`.
pub fn shard_tile(tile: usize) -> &'static [u8] {
    assert!(tile < SHARD_TILES, "shard tile {tile} out of range");
    let sheet = studio_sheet("hatch_shards").unwrap_or(include_bytes!("../../../assets/hatch/shard.bin"));
    let o = tile * TILE_BYTES;
    &sheet[o..o + TILE_BYTES]
}

/// The shard sprite's separately authored palette, with the native egg palette fallback.
pub fn shard_colour(index:usize)->[u8;3]{
    if let Some((_,palette))=crate::studio_ui_art::indexed("hatch_shards"){return palette[index%16]}
    let p=include_bytes!("../../../assets/hatch/egg_pal.bin");let o=(index%16)*4;[p[o],p[o+1],p[o+2]]
}

/// The `tile`-th 8x8 tile of `gTradeGba_Gfx` (64 palette indices), or None
/// past the 160 tiles the scene loads.
pub fn trade_tile(tile: usize) -> Option<&'static [u8]> {
    let sheet = crate::studio_ui_tiles::tiles("hatch_trade").unwrap_or(include_bytes!("../../../assets/hatch/trade_tiles.bin"));
    let o = tile.checked_mul(TILE_BYTES)?;
    sheet.get(o..o + TILE_BYTES)
}

/// A colour of `gba_pal2.pal`: `bank` 1..=3 (the BG_PLTT banks the file is
/// loaded into) and `nibble` 0..15, or None for bank 0 / a nibble outside the
/// palette.
pub fn trade_colour(bank: usize, nibble: usize) -> Option<[u8; 3]> {
    if bank == 0 || bank > TRADE_PAL_BANKS || nibble >= 16 {
        return None;
    }
    let authored=crate::studio_ui_tiles::palette("hatch_trade");
    let p = authored.unwrap_or(include_bytes!("../../../assets/hatch/trade_pal.bin"));
    let o = ((if authored.is_some(){bank}else{bank-1}) * 16 + nibble) * 4;
    Some([p[o], p[o + 1], p[o + 2]])
}

/// `gTradeOrHatchMonShadowTilemap`'s picture-space entry at (tx, ty) — a
/// little-endian u16: tile index in the low 10 bits, h/v flip at 0x400/0x800,
/// palette bank in bits 12..15. `tx` runs 0..TRADE_MAP_W and `ty`
/// 0..TRADE_MAP_H; the entry's address follows the screen-block layout (the
/// picture's right half starts at the dump's byte 2048).
pub fn trade_map_entry(tx: usize, ty: usize) -> u16 {
    assert!(
        tx < TRADE_MAP_W && ty < TRADE_MAP_H,
        "({tx}, {ty}) is off the map"
    );
    if let Some(map)=crate::studio_ui_tiles::layout("hatch_trade","shadow"){
        let k=(ty*TRADE_MAP_W+tx)*2;return u16::from_le_bytes([map[k],map[k+1]]);
    }
    let m: &'static [u8] = include_bytes!("../../../assets/hatch/trade_map.bin");
    let k = (tx / TRADE_MAP_BLOCK) * TRADE_MAP_BLOCK * TRADE_MAP_BLOCK
        + ty * TRADE_MAP_BLOCK
        + tx % TRADE_MAP_BLOCK;
    u16::from_le_bytes([m[k * 2], m[k * 2 + 1]])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sheets_are_the_roms_sizes() {
        for frame in 0..EGG_FRAMES {
            assert_eq!(egg_frame(frame).len(), EGG_FRAME_BYTES);
        }
        for tile in 0..SHARD_TILES {
            assert_eq!(shard_tile(tile).len(), TILE_BYTES);
        }
        for tile in 0..TRADE_TILES {
            assert_eq!(trade_tile(tile).map(<[u8]>::len), Some(TILE_BYTES));
        }
        assert_eq!(trade_tile(TRADE_TILES), None);
        // The tilemap's entries all point inside the sheet, and the scene's
        // own copy only ever names bank 0 (the message box's palette) or
        // bank 3 (gba_pal2's last bank).
        for ty in 0..TRADE_MAP_H {
            for tx in 0..TRADE_MAP_W {
                let e = trade_map_entry(tx, ty);
                assert!((e as usize & 0x3FF) < TRADE_TILES, "({tx}, {ty})");
                let bank = (e >> 12) & 0xF;
                assert!(bank == 0 || bank == 3, "({tx}, {ty}): bank {bank}");
            }
        }
    }

    #[test]
    fn the_pixels_are_egg_hatch_pngs() {
        // Spot checks against the source sheet's pixels (x, y): (0, 0) starts
        // the sheet's blank corner, (14, 4) is the egg's (148, 156, 156) rim
        // and (16, 8) its (246, 246, 213) highlight — the offset of the last
        // two (tile 1 and 6, i.e. the sheet's second tile row) would move if
        // the tile expansion lost its row-major order.
        assert_eq!(egg_frame(0)[0], 0, "egg_hatch.png (0, 0)");
        assert_eq!(egg_frame(0)[TILE_BYTES + 4 * 8 + 6], 2, "egg_hatch.png (14, 4)");
        assert_eq!(egg_colour(2), [148, 156, 156]);
        assert_eq!(egg_frame(0)[6 * TILE_BYTES], 3, "egg_hatch.png (16, 8)");
        assert_eq!(egg_colour(3), [246, 246, 213]);
        assert_eq!(egg_colour(0), [164, 255, 148], "normal.pal's backdrop");
        // Frame 1 is the same 1024 bytes further down the sheet (its own 32
        // rows), so its (14, 4) and (16, 8) pixels are the sheet's (14, 36)
        // and (16, 40) — a different value where the two frames differ.
        assert_eq!(egg_frame(1)[TILE_BYTES + 4 * 8 + 6], 2, "egg_hatch.png (14, 36)");
        assert_eq!(egg_frame(1)[6 * TILE_BYTES], 2, "egg_hatch.png (16, 40)");
    }

    #[test]
    fn the_shards_and_the_backdrop_match_their_sources() {
        // egg_shard.png (3, 0), (11, 0) and (27, 1).
        assert_eq!(shard_tile(0)[3], 2);
        assert_eq!(shard_tile(1)[3], 2);
        assert_eq!(shard_tile(3)[8 + 3], 1);
        // gba.png (16, 8) is tile 18's first pixel, (127, 79) tile 159's last.
        assert_eq!(trade_tile(18).unwrap()[0], 7);
        assert_eq!(trade_tile(159).unwrap()[TILE_BYTES - 1], 8);
        // gba_pal2.pal: (255, 57, 8) is bank 1's second colour, (255, 255, 255)
        // bank 3's second — the 48 colours load into BG_PLTT banks 1..3.
        assert_eq!(trade_colour(1, 1), Some([255, 57, 8]));
        assert_eq!(trade_colour(3, 1), Some([255, 255, 255]));
        assert_eq!(trade_colour(0, 0), None, "bank 0 is the textbox palette");
        assert_eq!(trade_colour(TRADE_PAL_BANKS + 1, 0), None);
        assert_eq!(trade_colour(1, 16), None);
    }

    #[test]
    fn the_tilemap_entries_are_little_endian() {
        let raw: &'static [u8] = include_bytes!("../../../assets/hatch/trade_map.bin");
        // 64x32 picture tiles = two 32x32 screen blocks of u16 entries.
        assert_eq!(raw.len(), TRADE_MAP_W * TRADE_MAP_H * 2);
        assert_eq!(trade_map_entry(0, 0), u16::from_le_bytes([raw[0], raw[1]]));
        // The scene's own first entry: tile 0 through bank 3.
        assert_eq!(trade_map_entry(0, 0), 0x3000);
        // The dump keeps the screen blocks back to back, so the picture's
        // right half starts 2048 bytes in.
        assert_eq!(trade_map_entry(32, 0), u16::from_le_bytes([raw[2048], raw[2049]]));
        assert_eq!(
            trade_map_entry(TRADE_MAP_W - 1, TRADE_MAP_H - 1),
            u16::from_le_bytes([raw[raw.len() - 2], raw[raw.len() - 1]])
        );
        // The mon's shadow: a 14x4-tile ellipse at picture tiles 8..21 x 9..12,
        // the sheet's tiles 128..150 through bank 3, mirrored about its own
        // middle (H-flip on the right half, V-flip on the lower rows).
        assert_eq!(trade_map_entry(8, 9), 0x3080);
        assert_eq!(trade_map_entry(14, 9), 0x3086, "the left half's last tile");
        assert_eq!(trade_map_entry(15, 9), 0x3486, "the right half mirrors it");
        assert_eq!(trade_map_entry(21, 9), 0x3480);
        assert_eq!(trade_map_entry(8, 11), 0x3890, "the lower rows flip too");
        assert_eq!(trade_map_entry(21, 12), 0x3c80);
        assert_eq!(trade_map_entry(7, 9), 0x3000, "blank left of the shadow");
        assert_eq!(trade_map_entry(8, 13), 0x3000, "blank below it");
        // A stride-64 row-major read would see the shadow at (45, 4) — the
        // screen-block layout must keep that cell blank.
        assert_eq!(trade_map_entry(45, 4), 0x3000);
        assert_eq!(trade_map_entry(33, 20), 0x0, "the off-screen rows are zeroed");
    }
}
