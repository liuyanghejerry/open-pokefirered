//! The boot chain's own art (src/intro.c): the screens that come up before
//! the title. Extracted by `tools/firered-asset-converter` (`--boot-only`).

/// `SetUpCopyrightScreen`'s picture: the © notice, 240x160 RGBA — the ROM's
/// `copyright.png` composed through its own 32x32 tilemap and cropped to the
/// screen (`assets/boot/copyright.bin`).
pub const COPYRIGHT_W: usize = 240;
pub const COPYRIGHT_H: usize = 160;
pub static COPYRIGHT_RGBA: &[u8] = include_bytes!("../../../assets/boot/copyright.bin");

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
