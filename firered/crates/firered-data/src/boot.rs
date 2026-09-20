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

/// The opening movie's first shot: the grass strip (`scene_1/grass.png`
/// through its tilemap), the tilemap's rows 0..415 — three animation frames
/// 128 px apart (`Scene1_Task_AnimateGrass`'s `tFrame << 15`), so a 160-tall
/// window reaches into the next one.
pub const S1_STRIP_W: usize = 240;
pub const S1_STRIP_H: usize = 416;
/// 8.8 fixed point: the animation frames sit 128 px apart.
pub const S1_FRAME_STEP: i32 = 128;
pub static S1_GRASS_RGBA: &[u8] = include_bytes!("../../../assets/boot/gf_s1_grass.bin");
/// The white light behind the grass (the "zoom", `Scene1_Task_BgZoom`).
pub static S1_BG_RGBA: &[u8] = include_bytes!("../../../assets/boot/gf_s1_bg.bin");

/// The opening movie's second shot (src/intro.c's `IntroCB_Scene2`): the
/// forest panorama (`scene_2/bg.png` through `bg.bin`'s 32x64 tilemap). Its
/// upper half is the wide shot and the lower half the close-up's backdrop
/// (`ChangeBgY(BG_SCENE2_BACKGROUND, 0x10000, SET)`), and it pans by 0xE0 per
/// frame.
pub const S2_BG_W: usize = 256;
pub const S2_BG_H: usize = 512;
pub static S2_BG_RGBA: &[u8] = include_bytes!("../../../assets/boot/gf_s2_bg.bin");
/// The wide shot's foreground plants (`plants.bin`, 32x20) — the other half of
/// that pan, +0x110 per frame.
pub static S2_PLANTS_RGBA: &[u8] = include_bytes!("../../../assets/boot/gf_s2_plants.bin");
/// Gengar's close-up (`gengar_close.bin`, 256 tall): `ChangeBgY(…, 0x1CE00,
/// SET)` and +0x20 per frame while the close-up pans.
pub static S2_GENGAR_CLOSE_RGBA: &[u8] =
    include_bytes!("../../../assets/boot/gf_s2_gengar_close.bin");
/// Nidorino's close-up (`nidorino_close.bin`): `ChangeBgY(…, 0x2800, SET)` and
/// -0x24 per frame.
pub static S2_NIDORINO_CLOSE_RGBA: &[u8] =
    include_bytes!("../../../assets/boot/gf_s2_nidorino_close.bin");
/// The wide shot's two sprites (64x64, one OAM tile each) in their own
/// palettes (`gengar.pal` / `nidorino.pal`).
pub const S2_MON_W: usize = 64;
pub const S2_MON_H: usize = 64;
pub static S2_GENGAR_RGBA: &[u8] = include_bytes!("../../../assets/boot/gf_s2_gengar.bin");
pub static S2_NIDORINO_RGBA: &[u8] = include_bytes!("../../../assets/boot/gf_s2_nidorino.bin");

/// The opening movie's third shot (`IntroCB_Scene3_Entrance` / `_Fight`): the
/// fight scene's forest (`scene_3/bg.png` through its 32x20 tilemap), panned by
/// `Scene3_Task_BgScroll` — 0x400 a frame while the two slide on, 0x20 after.
pub const S3_BG_W: usize = 256;
pub const S3_BG_H: usize = 160;
pub static S3_BG_RGBA: &[u8] = include_bytes!("../../../assets/boot/gf_s3_bg.bin");
/// The animated Gengar layer (`BG_SCENE3_GENGAR`, which the enum puts on BG0),
/// 256x512: its X runs from 0x1800 up and `Scene3_Task_GengarBounce` flips its
/// Y between 0x1F000 and 0x1F000 + 0x8000 every thirty frames.
pub const S3_GENGAR_H: usize = 512;
pub static S3_GENGAR_RGBA: &[u8] = include_bytes!("../../../assets/boot/gf_s3_gengar.bin");
/// Nidorino's five 64x64 animation frames (normal / cry / crouch / hop /
/// attack), stacked.
pub const S3_MON_W: usize = 64;
pub const S3_MON_H: usize = 64;
pub const S3_NIDORINO_FRAMES: usize = 5;
pub static S3_NIDORINO_RGBA: &[u8] = include_bytes!("../../../assets/boot/gf_s3_nidorino.bin");
/// The two 64x32 frames of the foreground grass clump.
pub const S3_GRASS_H: usize = 32;
pub static S3_GRASS_RGBA: &[u8] = include_bytes!("../../../assets/boot/gf_s3_grass.bin");
/// The three 64x64 frames the fight's four Gengar back sprites are cut from.
pub static S3_GENGAR_BACK_RGBA: &[u8] =
    include_bytes!("../../../assets/boot/gf_s3_gengar_back.bin");
/// The five 32x32 frames of the claw swipe and the four 16x16 of its dust.
pub const S3_SWIPE_W: usize = 32;
pub const S3_RECOIL_W: usize = 16;
pub static S3_SWIPE_RGBA: &[u8] = include_bytes!("../../../assets/boot/gf_s3_swipe.bin");
pub static S3_RECOIL_RGBA: &[u8] = include_bytes!("../../../assets/boot/gf_s3_recoil.bin");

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
