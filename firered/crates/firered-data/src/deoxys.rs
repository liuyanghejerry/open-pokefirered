//! Birth Island's original rock route and field-effect art.
pub const COORDS: [(i32, i32); 11] = [
    (15, 12), (11, 14), (15, 8), (19, 14), (12, 11), (18, 11),
    (15, 14), (11, 14), (19, 14), (15, 15), (15, 10),
];
pub const STEP_CAPS: [u16; 10] = [4, 8, 8, 8, 4, 4, 4, 6, 3, 3];
pub const ROCK: &[u8; 1024] = include_bytes!("../../../assets/deoxys/rock.bin");
pub const FRAGMENTS: &[u8; 256] = include_bytes!("../../../assets/deoxys/fragments.bin");
pub const PALETTES: &[u8; 704] = include_bytes!("../../../assets/deoxys/palettes.bin");

pub fn color(stage: usize, index: u8) -> dotzuki_engine::render::Rgba {
    let p = stage.min(10) * 64 + index as usize * 4;
    dotzuki_engine::render::Rgba { r: PALETTES[p], g: PALETTES[p + 1], b: PALETTES[p + 2], a: PALETTES[p + 3] }
}
