//! The boot chain's own art (src/intro.c): the screens that come up before
//! the title. Extracted by `tools/firered-asset-converter` (`--boot-only`).

/// `SetUpCopyrightScreen`'s picture: the © notice, 240x160 RGBA — the ROM's
/// `copyright.png` composed through its own 32x32 tilemap and cropped to the
/// screen (`assets/boot/copyright.bin`).
pub const COPYRIGHT_W: usize = 240;
pub const COPYRIGHT_H: usize = 160;
pub static COPYRIGHT_RGBA: &[u8] = include_bytes!("../../../assets/boot/copyright.bin");

/// The GAME FREAK scene's backdrop (letterboxed): `bg.png` through
/// `bg.bin`'s 32x20 tilemap, cropped to the visible 240x160.
pub const GF_BG_W: usize = 240;
pub const GF_BG_H: usize = 160;
pub static GF_BG_RGBA: &[u8] = include_bytes!("../../../assets/boot/gf_bg.bin");
/// "GAME FREAK inc." (144x16) in the scene's shared palette.
pub const GF_TEXT_W: usize = 144;
pub const GF_TEXT_H: usize = 16;
pub static GF_TEXT_RGBA: &[u8] = include_bytes!("../../../assets/boot/gf_text.bin");
/// The bird logo art (32x64) — the window blit and the fading OBJ sprite are
/// the same picture.
pub const GF_LOGO_W: usize = 32;
pub const GF_LOGO_H: usize = 64;
pub static GF_LOGO_RGBA: &[u8] = include_bytes!("../../../assets/boot/gf_logo.bin");
/// "PRESENTS" (64x8): two 32x8 halves at (88,104) and (120,104).
pub static GF_PRESENTS_RGBA: &[u8] = include_bytes!("../../../assets/boot/gf_presents.bin");
/// The flying star (16x16).
pub const GF_STAR_W: usize = 16;
pub const GF_STAR_H: usize = 16;
pub static GF_STAR_RGBA: &[u8] = include_bytes!("../../../assets/boot/gf_star.bin");
/// The small sparkles' four 8x8 frames, laid out in the ROM's own 2x2 sheet.
pub static GF_SPARKLES_SMALL_RGBA: &[u8] =
    include_bytes!("../../../assets/boot/gf_sparkles_small.bin");
/// The big sparkles' four 32x32 frames, stacked (32x128).
pub static GF_SPARKLES_BIG_RGBA: &[u8] =
    include_bytes!("../../../assets/boot/gf_sparkles_big.bin");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_copyright_picture_is_the_roms_own() {
        assert_eq!(
            COPYRIGHT_RGBA.len(),
            COPYRIGHT_W * COPYRIGHT_H * 4,
            "240x160 RGBA"
        );
        let lit = COPYRIGHT_RGBA
            .chunks_exact(4)
            .filter(|p| p[0] > 0)
            .count();
        // The four © lines: a bit over a thousand pixels.
        assert!((1200..1500).contains(&lit), "the notice's pixels: {lit}");
    }
}
