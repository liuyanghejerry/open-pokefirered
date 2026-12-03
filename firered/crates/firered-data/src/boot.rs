//! The boot chain's own art (src/intro.c): the screens that come up before
//! the title. Extracted by `tools/firered-asset-converter` (`--boot-only`).

/// `SetUpCopyrightScreen`'s picture: the © notice, 240x160 RGBA — the ROM's
/// `copyright.png` composed through its own 32x32 tilemap and cropped to the
/// screen (`assets/boot/copyright.bin`).
pub const COPYRIGHT_W: usize = 240;
pub const COPYRIGHT_H: usize = 160;
pub use crate::packed_rgba::BOOT_COPYRIGHT_RGBA as COPYRIGHT_RGBA;

pub const GF_BG_W: usize = 240;
pub const GF_BG_H: usize = 160;
pub use crate::packed_rgba::BOOT_GF_BG_RGBA as GF_BG_RGBA;
pub const GF_TEXT_W: usize = 144;
pub const GF_TEXT_H: usize = 16;
pub use crate::packed_rgba::BOOT_GF_TEXT_RGBA as GF_TEXT_RGBA;
pub const GF_LOGO_W: usize = 32;
pub const GF_LOGO_H: usize = 64;
pub use crate::packed_rgba::BOOT_GF_LOGO_RGBA as GF_LOGO_RGBA;
pub use crate::packed_rgba::BOOT_GF_PRESENTS_RGBA as GF_PRESENTS_RGBA;
pub const GF_STAR_W: usize = 16;
pub const GF_STAR_H: usize = 16;
pub use crate::packed_rgba::BOOT_GF_STAR_RGBA as GF_STAR_RGBA;
pub use crate::packed_rgba::BOOT_GF_SPARKLES_SMALL_RGBA as GF_SPARKLES_SMALL_RGBA;
pub use crate::packed_rgba::BOOT_GF_SPARKLES_BIG_RGBA as GF_SPARKLES_BIG_RGBA;

pub const S1_STRIP_W: usize = 240;
pub const S1_STRIP_H: usize = 416;
pub const S1_FRAME_STEP: i32 = 128;
pub use crate::packed_rgba::BOOT_S1_GRASS_RGBA as S1_GRASS_RGBA;
pub use crate::packed_rgba::BOOT_S1_BG_RGBA as S1_BG_RGBA;

pub const S2_BG_W: usize = 256;
pub const S2_BG_H: usize = 512;
pub use crate::packed_rgba::BOOT_S2_BG_RGBA as S2_BG_RGBA;
pub use crate::packed_rgba::BOOT_S2_PLANTS_RGBA as S2_PLANTS_RGBA;
pub use crate::packed_rgba::BOOT_S2_GENGAR_CLOSE_RGBA as S2_GENGAR_CLOSE_RGBA;
pub use crate::packed_rgba::BOOT_S2_NIDORINO_CLOSE_RGBA as S2_NIDORINO_CLOSE_RGBA;
pub const S2_MON_W: usize = 64;
pub const S2_MON_H: usize = 64;
pub use crate::packed_rgba::BOOT_S2_GENGAR_RGBA as S2_GENGAR_RGBA;
pub use crate::packed_rgba::BOOT_S2_NIDORINO_RGBA as S2_NIDORINO_RGBA;

pub const S3_BG_W: usize = 256;
pub const S3_BG_H: usize = 160;
pub use crate::packed_rgba::BOOT_S3_BG_RGBA as S3_BG_RGBA;
pub const S3_GENGAR_H: usize = 512;
pub use crate::packed_rgba::BOOT_S3_GENGAR_RGBA as S3_GENGAR_RGBA;
pub const S3_MON_W: usize = 64;
pub const S3_MON_H: usize = 64;
pub const S3_NIDORINO_FRAMES: usize = 5;
pub use crate::packed_rgba::BOOT_S3_NIDORINO_RGBA as S3_NIDORINO_RGBA;
pub const S3_GRASS_H: usize = 32;
pub use crate::packed_rgba::BOOT_S3_GRASS_RGBA as S3_GRASS_RGBA;
pub use crate::packed_rgba::BOOT_S3_GENGAR_BACK_RGBA as S3_GENGAR_BACK_RGBA;
pub const S3_SWIPE_W: usize = 32;
pub const S3_RECOIL_W: usize = 16;
pub use crate::packed_rgba::BOOT_S3_SWIPE_RGBA as S3_SWIPE_RGBA;
pub use crate::packed_rgba::BOOT_S3_RECOIL_RGBA as S3_RECOIL_RGBA;

/// The backdrop behind the boot chain's pictures: BG palette 0's own entry,
/// which `CB2_SetUpIntro` loaded from the logo scene's `bg.pal` and scene 1
/// never replaces — the gaps in its layered grass show this colour.
pub fn backdrop_rgba() -> (u8, u8, u8) {
    (24, 41, 74)
}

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
