//! Window sheets in GBA BG tile order. The shared image assets store a
//! 24×24 raster, high nibble first; hardware needs nine 8×8 tiles, low nibble
//! first. Convert at compile time so native DMA and legacy raster drawing
//! can share the same extracted art without another asset copy.

const fn frame_tiles(raster: &[u8], start: usize) -> [u8; 288] {
    let mut tiles = [0; 288];
    let mut tile = 0;
    while tile < 9 {
        let mut row = 0;
        while row < 8 {
            let mut pair = 0;
            while pair < 4 {
                let source = start + (tile / 3 * 8 + row) * 12 + tile % 3 * 4 + pair;
                tiles[tile * 32 + row * 4 + pair] = raster[source].rotate_left(4);
                pair += 1;
            }
            row += 1;
        }
        tile += 1;
    }
    tiles
}

pub static STANDARD_FRAME: [u8; 288] = frame_tiles(crate::text_window_gen::STD_TILES, 0);

/// The dialogue sheet is six tiles wide; native battle voiceovers use the
/// same extracted raster as field messages, at BG tile 0x30.
pub static MESSAGE_FRAME: [u8; 576] = {
    let raster = crate::text_window_gen::MENU_MESSAGE_TILES;
    let mut out = [0; 576];
    let mut tile = 0;
    while tile < 18 {
        let mut row = 0;
        while row < 8 {
            let mut pair = 0;
            while pair < 4 {
                let at = (tile / 6 * 8 + row) * 24 + tile % 6 * 4 + pair;
                out[tile * 32 + row * 4 + pair] = raster[at].rotate_left(4);
                pair += 1;
            }
            row += 1;
        }
        tile += 1;
    }
    out
};

static USER_FRAMES: [[u8; 288]; 10] = {
    let mut frames = [[0; 288]; 10];
    let mut index = 0;
    while index < 10 {
        frames[index] = frame_tiles(crate::text_window_gen::USER_FRAME_TILES, index * 288);
        index += 1;
    }
    frames
};

pub fn user_frame(index: u8) -> &'static [u8; 288] {
    &USER_FRAMES[usize::from(index)]
}
