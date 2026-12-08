//! GBA Hardware Acceleration for `BootScreens`:
//! - **Tier 1 (`GbaIntroMovieView` — Hardware `Mode 0` PPU)** for Opening Movie `Scene2` & `Scene3`:
//!   Deduplicates `S2_BG` (`69` 8bpp tiles) / `S3_BG` (`87` 8bpp tiles) into `CB0`,
//!   `S2_PLANTS` + `S2_GENGAR_CLOSE` + `S2_NIDORINO_CLOSE` (`302` 4bpp tiles) / `S3_GENGAR` (`349` 4bpp tiles)
//!   into `CB1`, packs `SB27..SB31` + 1D `OBJ_VRAM` sprites ONCE per scene into `SHARED_MODE3_FB`,
//!   and drives all scrolling, letterbox clipping (`WIN0`/`WIN1`), palette fades, and 2x affine-double
//!   OAM zooms directly on GBA hardware at full `59.73 FPS` (`0 B` heap, `0 B` `.iwram`)!
//! - **Tier 2 (`try_draw_boot_bgr555` — Direct `16-bit BGR555` + `DMA3`)** for `GameFreak` & `Scene1`.

use dotzuki_engine::render::Rgba;
use firered_data::PackedRgba;
use firered_data::boot as art;

use super::{
    BootPhase, BootScreens, GBA_SCREEN_HEIGHT, GBA_SCREEN_WIDTH, GF_BAND_BOTTOM, GF_BAND_TOP,
    GF_LOGO_AT, GF_TEXT_AT, GF_WIN_X, GF_WIN_Y, GameFreakScene, SCENE2_GENGAR_AT,
    SCENE2_NIDORINO_AT, SCENE3_GENGAR_BACK, SCENE3_GENGAR_BACK_ORDER, SCENE3_GENGAR_Y_BASE,
    SCENE3_GENGAR_Y_STEP, SCENE3_GRASS_Y, SCENE3_SWIPE_SHEET_H, SCENE3_WIN0_H, SCENE3_ZOOM_START,
    Scene1, Scene2, Scene3, Sprite, anchor_offset, black_blend, white_blend,
};
use crate::gba_ppu::{
    GbaIntroMovieView, INTRO_S2_MODE0_IDENTITY, INTRO_S3_MODE0_IDENTITY, rgba_to_bgr555,
};

const SCREEN_W: usize = GBA_SCREEN_WIDTH as usize; // 240
const SCREEN_H: usize = GBA_SCREEN_HEIGHT as usize; // 160
const FB_BGR_BYTES: usize = SCREEN_W * SCREEN_H * 2; // 76,800 B
const TRANSPARENT_BGR: u16 = 0x8000;
const TRANSPARENT_PAIR: u32 = 0x8000_8000;

// ═══════════════════════════════════════════════════════════════════════════
// Tier 1: Hardware `Mode 0` PPU View for Opening Movie `Scene2` & `Scene3`
// ═══════════════════════════════════════════════════════════════════════════

const S2_OBJ_VRAM_WORDS: usize = 128 * 8; // 128 4bpp tiles = 4,096 B (`1,024` u32 words)
const S3_OBJ_VRAM_WORDS: usize = 672 * 8; // 672 4bpp tiles = 21,504 B (`5,376` u32 words)

pub(crate) fn gba_intro_movie_view(boot: &BootScreens) -> Option<GbaIntroMovieView<'_>> {
    if boot.inherited_frame {
        return None;
    }
    let win_v: u16 = ((GF_BAND_TOP as u16) << 8) | (GF_BAND_BOTTOM as u16); // (32 << 8) | 128
    match &boot.phase {
        BootPhase::Scene2(s2) => {
            let bg3_hofs = ((s2.bg_x >> 8).rem_euclid(256)) as u16;
            let bg3_vofs = ((s2.bg_y >> 8).rem_euclid(512)) as u16;
            // BG3: 256x512 (`screenSize = 2`), `SB30..31`, 8bpp (`0x0080`), `CB0`, prio `3` -> `0x9E83`
            let bg3_cnt: u16 = 0x9E83;
            let (bg1_cnt, bg2_cnt, bg1_hofs, bg1_vofs, bg2_vofs, dispcnt, oam_key) = if !s2.close_up
            {
                // Wide shot: BG1 = Plants (`SB27`, `CB1` 4bpp, prio 1), OBJ ON (prio 2), BG3 = Forest (prio 3)
                let p_hofs = ((s2.plants_x >> 8).rem_euclid(256)) as u16;
                // Mode 0 | 1D OBJ (`0x0040`) | BG1 (`0x0200`) | BG3 (`0x0800`) | OBJ (`0x1000`) | WIN0 (`0x2000`)
                (0x1B05u16, 0x1D06u16, p_hofs, 0u16, 0u16, 0x3A40u16, 0x5201u64)
            } else {
                // Close-up: BG1 = Nidorino (`SB28`, prio 1), BG2 = Gengar (`SB29`, prio 2), BG3 = Forest (prio 3), OBJ OFF
                let n_vofs = ((s2.nidorino_y >> 8).rem_euclid(256)) as u16;
                let g_vofs = ((s2.gengar_y >> 8).rem_euclid(256)) as u16;
                // Mode 0 | 1D OBJ (`0x0040`) | BG1 (`0x0200`) | BG2 (`0x0400`) | BG3 (`0x0800`) | WIN0 (`0x2000`)
                (0x1C05u16, 0x1D06u16, 0u16, n_vofs, g_vofs, 0x2E40u16, 0x5202u64)
            };
            let pal_key = 0x5200_0000u64
                | ((s2.white.clamp(0, 16) as u64) << 8)
                | (s2.white_obj.clamp(0, 16) as u64);
            Some(GbaIntroMovieView {
                vram_identity: INTRO_S2_MODE0_IDENTITY,
                obj_vram_words: S2_OBJ_VRAM_WORDS,
                pal_key,
                oam_key,
                dispcnt,
                bg1_cnt,
                bg2_cnt,
                bg3_cnt,
                bg1_hofs,
                bg1_vofs,
                bg2_hofs: 0,
                bg2_vofs,
                bg3_hofs,
                bg3_vofs,
                win0h: SCREEN_W as u16, // (0 << 8) | 240
                win0v: win_v,
                win1h: 0,
                win1v: 0,
                winin: 0x001F,
                winout: 0x0000,
                boot,
            })
        }
        BootPhase::Scene3(s3) => {
            // BG3: 256x256 (`screenSize = 0`), `SB30`, 8bpp (`0x0080`), `CB0`, prio `3` -> `0x1E83`
            let bg3_cnt: u16 = 0x1E83;
            let bg3_hofs = ((s3.bg_x >> 8).rem_euclid(256)) as u16;
            // BG1: Giant Gengar 256x512 (`screenSize = 2`), `SB28..29`, 4bpp, `CB1`, prio `1` -> `0x9C05`
            let bg1_cnt: u16 = 0x9C05;
            let (gx, gy) = scene3_gengar_bg_coords(s3);
            let bg1_hofs = (gx.rem_euclid(256)) as u16;
            let bg1_vofs = (gy.rem_euclid(512)) as u16;

            let white_wipe = s3.white >= 16;
            let gengar_bg_on = !white_wipe && !s3.layer_hidden;
            let obj_on = !white_wipe;
            let split_win = gengar_bg_on && s3.win0;

            let mut dispcnt: u16 = 0x0840; // Mode 0 | 1D OBJ (`0x0040`) | BG3 (`0x0800`)
            if gengar_bg_on {
                dispcnt |= 0x0200; // BG1
            }
            if obj_on {
                dispcnt |= 0x1000; // OBJ
            }
            let (win0h, win1h, win1v, winin) = if split_win {
                dispcnt |= 0x6000; // WIN0_ON | WIN1_ON
                let mid = (SCENE3_WIN0_H.clamp(0, SCREEN_W as i32)) as u16; // 120
                (
                    (mid << 8) | (SCREEN_W as u16), // WIN0: x = 120..240 (BG1 visible)
                    mid,                            // WIN1: x = 0..120   (BG1 hidden!)
                    win_v,
                    0x1D1F, // WIN0 = 0x1F (all), WIN1 = 0x1D (all except BG1 bit 1!)
                )
            } else {
                dispcnt |= 0x2000; // WIN0_ON
                (SCREEN_W as u16, 0, 0, 0x001F)
            };

            let pal_key = 0x5300_0000u64
                | (u64::from(white_wipe) << 20)
                | (u64::from(s3.fade_from_white) << 16)
                | ((s3.fade.level_bg.clamp(0, 16) as u64) << 8)
                | (s3.fade.level_obj.clamp(0, 16) as u64);

            // Fast lossless hash of all active OAM attributes in `Scene3`:
            let mut oam_h = 0xCBF2_9CE4_8422_2325u64;
            let mut mix = |v: i32| {
                oam_h = (oam_h ^ (v as u32 as u64)).wrapping_mul(0x0000_0100_0000_01B3);
            };
            mix(i32::from(white_wipe));
            mix(s3.nidorino_x);
            mix(s3.nidorino_y);
            mix(s3.x2);
            mix(s3.y2);
            mix(s3.anim as i32);
            mix(i32::from(s3.back));
            mix(i32::from(s3.zooming));
            mix(s3.zoom);
            if let Some(g) = &s3.grass {
                mix(0x7000 + (g.x16 >> 5));
            }
            for (si, slot) in s3.swipe.iter().enumerate() {
                if let Some((age, frame)) = *slot {
                    if age >= 3 && age % 2 != 0 {
                        mix(0x5000 + ((si as i32) << 8) + frame as i32);
                    }
                }
            }
            for d in &s3.dust {
                if !d.invisible {
                    mix(0x3000 + (d.x << 12) + (d.y << 4) + Scene3::dust_frame(d.age) as i32);
                }
            }

            Some(GbaIntroMovieView {
                vram_identity: INTRO_S3_MODE0_IDENTITY,
                obj_vram_words: S3_OBJ_VRAM_WORDS,
                pal_key,
                oam_key: oam_h,
                dispcnt,
                bg1_cnt,
                bg2_cnt: 0x1D06,
                bg3_cnt,
                bg1_hofs,
                bg1_vofs,
                bg2_hofs: 0,
                bg2_vofs: 0,
                bg3_hofs,
                bg3_vofs: 0,
                win0h,
                win0v: win_v,
                win1h,
                win1v,
                winin,
                winout: 0x0000,
                boot,
            })
        }
        _ => None,
    }
}

#[inline]
fn scene3_gengar_bg_coords(s3: &Scene3) -> (i32, i32) {
    if s3.atk_running {
        let (x_sub, y_sub) = s3.gengar_arc();
        (
            (s3.atk_base_x - (x_sub << 8)) >> 8,
            ((s3.atk_frame << 15) + SCENE3_GENGAR_Y_BASE - (y_sub << 8)) >> 8,
        )
    } else {
        (
            s3.gengar_x >> 8,
            (s3.bounce_state * SCENE3_GENGAR_Y_STEP + SCENE3_GENGAR_Y_BASE) >> 8,
        )
    }
}

#[cfg_attr(
    all(target_os = "none", target_arch = "arm"),
    instruction_set(arm::a32)
)]
#[inline(never)]
fn pack_intro_8bpp_tile_row(
    row_bytes: &[u8],
    tx: usize,
    r: usize,
) -> (u32, u32) {
    let off = r * 256 + tx * 8;
    let w0 = u32::from_le_bytes([
        row_bytes[off].wrapping_add(1),
        row_bytes[off + 1].wrapping_add(1),
        row_bytes[off + 2].wrapping_add(1),
        row_bytes[off + 3].wrapping_add(1),
    ]);
    let w1 = u32::from_le_bytes([
        row_bytes[off + 4].wrapping_add(1),
        row_bytes[off + 5].wrapping_add(1),
        row_bytes[off + 6].wrapping_add(1),
        row_bytes[off + 7].wrapping_add(1),
    ]);
    (w0, w1)
}

fn pack_intro_8bpp_bg3(
    px: &PackedRgba,
    h_px: usize,
    cb0: &mut [u32],
    sbs_u16: &mut [u16],
    temp_rle: &mut [u8],
) {
    cb0[0..16].fill(0);
    let mut ht = [0u16; 256];
    let mut next_id = 1usize;
    let h_tiles = h_px / 8;
    let raw_opt = px.mode_8bpp_raw().map(|(s, _)| s);

    for ty in 0..h_tiles {
        let strip: &[u8] = if let Some(src8) = raw_opt {
            &src8[ty * 2048..(ty + 1) * 2048]
        } else if let Some((dec, _)) = px.decode_8bpp_slice_into(ty * 2048, &mut temp_rle[..2048]) {
            dec
        } else {
            return;
        };
        let sb_base = if ty < 32 {
            3 * 1024 + ty * 32 // SB30
        } else {
            4 * 1024 + (ty - 32) * 32 // SB31
        };
        for tx in 0..32usize {
            let mut tile = [0u32; 16];
            let mut h = 0x811C_9DC5u32;
            for r in 0..8usize {
                let (w0, w1) = pack_intro_8bpp_tile_row(strip, tx, r);
                tile[r * 2] = w0;
                tile[r * 2 + 1] = w1;
                h = (h ^ w0).wrapping_mul(0x0100_0193);
                h = (h ^ w1).wrapping_mul(0x0100_0193);
            }
            let mut slot = (h as usize) & 255;
            let id = loop {
                let entry = ht[slot] as usize;
                if entry == 0 {
                    let id = next_id.min(255);
                    if next_id < 256 {
                        cb0[id * 16..(id + 1) * 16].copy_from_slice(&tile);
                        ht[slot] = id as u16;
                        next_id += 1;
                    }
                    break id;
                }
                if cb0[entry * 16..(entry + 1) * 16] == tile {
                    break entry;
                }
                slot = (slot + 1) & 255;
            };
            sbs_u16[sb_base + tx] = id as u16;
        }
    }
}

fn pack_intro_4bpp_bg(
    px: &PackedRgba,
    h_px: usize,
    pal_bank: u16,
    base_sb_slot: usize,
    cb1: &mut [u32],
    sbs_u16: &mut [u16],
    ht: &mut [u16; 1024],
    next_id: &mut usize,
    temp_rle: &mut [u8],
) {
    let src4: &[u8] = if let Some((s, _)) = px.mode_4bpp_raw() {
        s
    } else {
        let need = (px.pixel_count() + 1) >> 1;
        if let Some((s, _)) = px.decode_4bpp_into(&mut temp_rle[..need]) {
            s
        } else {
            return;
        }
    };
    let pal_bits = pal_bank << 12;
    let h_tiles = h_px / 8;
    for ty in 0..h_tiles {
        let sb_base = (base_sb_slot + (ty >> 5)) * 1024 + (ty & 31) * 32;
        for tx in 0..32usize {
            let mut tile = [0u32; 8];
            let mut nz = 0u32;
            let mut h = 0x811C_9DC5u32;
            for r in 0..8usize {
                let off = (ty * 8 + r) * 128 + tx * 4;
                let raw_w =
                    u32::from_le_bytes([src4[off], src4[off + 1], src4[off + 2], src4[off + 3]]);
                let hw_w = ((raw_w >> 4) & 0x0F0F_0F0F) | ((raw_w & 0x0F0F_0F0F) << 4);
                tile[r] = hw_w;
                nz |= hw_w;
                h = (h ^ hw_w).wrapping_mul(0x0100_0193);
            }
            if nz == 0 {
                sbs_u16[sb_base + tx] = 0;
                continue;
            }
            let mut slot = (h as usize) & 1023;
            let id = loop {
                let entry = ht[slot] as usize;
                if entry == 0 {
                    let id = (*next_id).min(511);
                    if *next_id < 512 {
                        cb1[id * 8..(id + 1) * 8].copy_from_slice(&tile);
                        ht[slot] = id as u16;
                        *next_id += 1;
                    }
                    break id;
                }
                if cb1[entry * 8..(entry + 1) * 8] == tile {
                    break entry;
                }
                slot = (slot + 1) & 1023;
            };
            sbs_u16[sb_base + tx] = pal_bits | (id as u16);
        }
    }
}

fn pack_intro_4bpp_1d_obj(
    px: &PackedRgba,
    w_px: usize,
    h_px: usize,
    dst_words: &mut [u32],
    temp_rle: &mut [u8],
) {
    let src4: &[u8] = if let Some((s, _)) = px.mode_4bpp_raw() {
        s
    } else {
        let need = (px.pixel_count() + 1) >> 1;
        if let Some((s, _)) = px.decode_4bpp_into(&mut temp_rle[..need]) {
            s
        } else {
            return;
        }
    };
    let w_tiles = w_px / 8;
    let h_tiles = h_px / 8;
    let stride = w_px / 2;
    for ty in 0..h_tiles {
        for tx in 0..w_tiles {
            let tid = ty * w_tiles + tx;
            for r in 0..8usize {
                let off = (ty * 8 + r) * stride + tx * 4;
                let raw_w =
                    u32::from_le_bytes([src4[off], src4[off + 1], src4[off + 2], src4[off + 3]]);
                dst_words[tid * 8 + r] =
                    ((raw_w >> 4) & 0x0F0F_0F0F) | ((raw_w & 0x0F0F_0F0F) << 4);
            }
        }
    }
}

pub(crate) fn build_gba_intro_movie_static_vram(boot: &BootScreens, scratch_bytes: &mut [u8]) {
    if scratch_bytes.len() < 131_072 || (scratch_bytes.as_ptr() as usize & 3) != 0 {
        return;
    }
    let (vram_bytes, temp_rle) = scratch_bytes.split_at_mut(64_512);
    let words: &mut [u32; 16_128] = unsafe { &mut *(vram_bytes.as_mut_ptr() as *mut [u32; 16_128]) };
    let (cb0, rest) = words.split_at_mut(4096);
    let (cb1, rest) = rest.split_at_mut(4096);
    let (sbs_words, obj_words) = rest.split_at_mut(2560);
    let sbs_u16: &mut [u16; 5 * 1024] =
        unsafe { &mut *(sbs_words.as_mut_ptr() as *mut [u16; 5 * 1024]) };
    cb1[0..8].fill(0);
    sbs_u16.fill(0);

    match &boot.phase {
        BootPhase::Scene2(_) => {
            pack_intro_8bpp_bg3(&art::S2_BG_RGBA, art::S2_BG_H, cb0, sbs_u16, temp_rle);
            let mut ht4 = [0u16; 1024];
            let mut next_id4 = 1usize;
            // SB27 (slot 0) = Plants (bank 2)
            pack_intro_4bpp_bg(
                &art::S2_PLANTS_RGBA,
                art::S2_BG_W,
                2,
                0,
                cb1,
                sbs_u16,
                &mut ht4,
                &mut next_id4,
                temp_rle,
            );
            // SB28 (slot 1) = Nidorino close-up (bank 4)
            pack_intro_4bpp_bg(
                &art::S2_NIDORINO_CLOSE_RGBA,
                art::S2_BG_W,
                4,
                1,
                cb1,
                sbs_u16,
                &mut ht4,
                &mut next_id4,
                temp_rle,
            );
            // SB29 (slot 2) = Gengar close-up (bank 3)
            pack_intro_4bpp_bg(
                &art::S2_GENGAR_CLOSE_RGBA,
                art::S2_BG_W,
                3,
                2,
                cb1,
                sbs_u16,
                &mut ht4,
                &mut next_id4,
                temp_rle,
            );
            // OBJ tiles 0..64 = Gengar (64x64), 64..128 = Nidorino (64x64)
            pack_intro_4bpp_1d_obj(
                &art::S2_GENGAR_RGBA,
                art::S2_MON_W,
                art::S2_MON_H,
                &mut obj_words[0..512],
                temp_rle,
            );
            pack_intro_4bpp_1d_obj(
                &art::S2_NIDORINO_RGBA,
                art::S2_MON_W,
                art::S2_MON_H,
                &mut obj_words[512..1024],
                temp_rle,
            );
        }
        BootPhase::Scene3(_) => {
            pack_intro_8bpp_bg3(&art::S3_BG_RGBA, art::S3_BG_H, cb0, sbs_u16, temp_rle);
            let mut ht4 = [0u16; 1024];
            let mut next_id4 = 1usize;
            // SB28..29 (slots 1..=2) = Giant Gengar 256x512 (bank 2)
            pack_intro_4bpp_bg(
                &art::S3_GENGAR_RGBA,
                art::S3_GENGAR_H,
                2,
                1,
                cb1,
                sbs_u16,
                &mut ht4,
                &mut next_id4,
                temp_rle,
            );
            // OBJ tiles:
            // 0..320 (words 0..2560): Nidorino (64x320)
            pack_intro_4bpp_1d_obj(
                &art::S3_NIDORINO_RGBA,
                art::S3_MON_W,
                art::S3_MON_H * art::S3_NIDORINO_FRAMES,
                &mut obj_words[0..2560],
                temp_rle,
            );
            // 320..512 (words 2560..4096): Gengar Back (64x192)
            pack_intro_4bpp_1d_obj(
                &art::S3_GENGAR_BACK_RGBA,
                64,
                192,
                &mut obj_words[2560..4096],
                temp_rle,
            );
            // 512..592 (words 4096..4736): Swipe (32x160)
            pack_intro_4bpp_1d_obj(
                &art::S3_SWIPE_RGBA,
                art::S3_SWIPE_W,
                SCENE3_SWIPE_SHEET_H,
                &mut obj_words[4096..4736],
                temp_rle,
            );
            // 592..656 (words 4736..5248): Grass (64x64)
            pack_intro_4bpp_1d_obj(
                &art::S3_GRASS_RGBA,
                art::S3_MON_W,
                art::S3_GRASS_H * 2,
                &mut obj_words[4736..5248],
                temp_rle,
            );
            // 656..672 (words 5248..5376): Recoil Dust (16x64)
            pack_intro_4bpp_1d_obj(
                &art::S3_RECOIL_RGBA,
                art::S3_RECOIL_W,
                art::S3_RECOIL_W * 4,
                &mut obj_words[5248..5376],
                temp_rle,
            );
        }
        _ => {}
    }
}

#[inline]
fn fill_4bpp_pal_bank_white(px: &PackedRgba, white: i32, out: &mut [u16; 16]) {
    out[0] = 0;
    let Some(pal64) = px.palette_64() else { return };
    for i in 1..16 {
        let p = i * 4;
        out[i] = if pal64[p + 3] == 0 {
            0
        } else {
            rgba_to_bgr555(white_blend(
                Rgba::new(pal64[p], pal64[p + 1], pal64[p + 2], 255),
                white,
            ))
        };
    }
}

#[inline]
fn fill_4bpp_pal_bank_black(px: &PackedRgba, black: i32, out: &mut [u16; 16]) {
    out[0] = 0;
    let Some(pal64) = px.palette_64() else { return };
    for i in 1..16 {
        let p = i * 4;
        out[i] = if pal64[p + 3] == 0 {
            0
        } else {
            rgba_to_bgr555(black_blend(
                Rgba::new(pal64[p], pal64[p + 1], pal64[p + 2], 255),
                black,
            ))
        };
    }
}

#[inline]
fn get_8bpp_pal(px: &PackedRgba) -> Option<&'static [u8]> {
    if let Some((_, pal)) = px.mode_8bpp_raw() {
        Some(pal)
    } else {
        let mut one = [0u8; 1];
        px.decode_8bpp_slice_into(0, &mut one).map(|(_, pal)| pal)
    }
}

pub(crate) fn fill_gba_intro_movie_palettes(
    boot: &BootScreens,
    bg_pltt: &mut [[u16; 16]; 16],
    obj_pltt: &mut [[u16; 16]; 16],
) {
    *bg_pltt = [[0u16; 16]; 16];
    *obj_pltt = [[0u16; 16]; 16];
    let (br, bg, bb) = art::backdrop_rgba();
    let backdrop = Rgba::new(br, bg, bb, 255);
    let backdrop_bgr = rgba_to_bgr555(backdrop);

    match &boot.phase {
        BootPhase::Scene2(s2) => {
            // `BG_PLTT[0] = 0x0000` (black letterbox via `WINOUT = 0`); `1..=25` = 8bpp `S2_BG_RGBA`
            let flat_bg: &mut [u16; 256] =
                unsafe { &mut *(bg_pltt.as_mut_ptr() as *mut [u16; 256]) };
            flat_bg[0] = 0;
            flat_bg[1] = backdrop_bgr;
            if let Some(pal) = get_8bpp_pal(&art::S2_BG_RGBA) {
                let n = (pal.len() / 4).min(24);
                for i in 1..n {
                    let p = i * 4;
                    flat_bg[i + 1] = if pal[p + 3] == 0 {
                        backdrop_bgr
                    } else {
                        rgba_to_bgr555(white_blend(
                            Rgba::new(pal[p], pal[p + 1], pal[p + 2], 255),
                            s2.white,
                        ))
                    };
                }
            }
            fill_4bpp_pal_bank_white(&art::S2_PLANTS_RGBA, s2.white, &mut bg_pltt[2]);
            fill_4bpp_pal_bank_white(&art::S2_GENGAR_CLOSE_RGBA, s2.white, &mut bg_pltt[3]);
            fill_4bpp_pal_bank_white(&art::S2_NIDORINO_CLOSE_RGBA, s2.white, &mut bg_pltt[4]);

            fill_4bpp_pal_bank_white(&art::S2_GENGAR_RGBA, s2.white_obj, &mut obj_pltt[0]);
            fill_4bpp_pal_bank_white(&art::S2_NIDORINO_RGBA, s2.white_obj, &mut obj_pltt[1]);
        }
        BootPhase::Scene3(s3) => {
            let flat_bg: &mut [u16; 256] =
                unsafe { &mut *(bg_pltt.as_mut_ptr() as *mut [u16; 256]) };
            flat_bg[0] = 0;
            if s3.white >= 16 {
                for slot in &mut flat_bg[1..32] {
                    *slot = 0x7FFF;
                }
                return;
            }
            if s3.fade_from_white {
                let solid = rgba_to_bgr555(black_blend(Rgba::WHITE, s3.fade.level_bg));
                for slot in &mut flat_bg[1..32] {
                    *slot = solid;
                }
            } else {
                flat_bg[1] = backdrop_bgr;
                if let Some(pal) = get_8bpp_pal(&art::S3_BG_RGBA) {
                    let n = (pal.len() / 4).min(24);
                    for i in 1..n {
                        let p = i * 4;
                        flat_bg[i + 1] = if pal[p + 3] == 0 {
                            backdrop_bgr
                        } else {
                            rgba_to_bgr555(white_blend(
                                Rgba::new(pal[p], pal[p + 1], pal[p + 2], 255),
                                s3.fade.level_bg,
                            ))
                        };
                    }
                }
            }
            fill_4bpp_pal_bank_white(&art::S3_GENGAR_RGBA, 0, &mut bg_pltt[2]);

            let obj_black = s3.fade.level_obj;
            fill_4bpp_pal_bank_black(&art::S3_NIDORINO_RGBA, obj_black, &mut obj_pltt[0]);
            fill_4bpp_pal_bank_black(&art::S3_GENGAR_BACK_RGBA, obj_black, &mut obj_pltt[1]);
            fill_4bpp_pal_bank_black(&art::S3_SWIPE_RGBA, obj_black, &mut obj_pltt[2]);
            fill_4bpp_pal_bank_black(&art::S3_GRASS_RGBA, obj_black, &mut obj_pltt[3]);
            fill_4bpp_pal_bank_black(&art::S3_RECOIL_RGBA, obj_black, &mut obj_pltt[4]);
        }
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
#[inline]
fn emit_oam_entry(
    oam: &mut [u16; 512],
    slot: &mut usize,
    ox: i32,
    oy: i32,
    w: i32,
    h: i32,
    shape_bits: u16,
    size_bits: u16,
    base_tile: u16,
    prio: u16,
    pal_bank: u16,
    affine_double: bool,
) {
    if *slot >= 128 {
        return;
    }
    let disp_w = if affine_double { w * 2 } else { w };
    let disp_h = if affine_double { h * 2 } else { h };
    if ox + disp_w <= 0 || ox >= SCREEN_W as i32 || oy + disp_h <= 0 || oy >= SCREEN_H as i32 {
        return;
    }
    let idx = *slot * 4;
    let mode_bits = if affine_double { 0x0300u16 } else { 0x0000u16 };
    oam[idx] = ((oy & 0xFF) as u16) | mode_bits | shape_bits;
    oam[idx + 1] = ((ox & 0x1FF) as u16) | size_bits; // affine matrix 0 (`0 << 9`) when affine_double
    oam[idx + 2] = base_tile | ((prio & 3) << 10) | ((pal_bank & 15) << 12);
    *slot += 1;
}

pub(crate) fn fill_gba_intro_movie_oam(boot: &BootScreens, oam: &mut [u16; 512]) {
    for i in 0..128usize {
        oam[i * 4] = 0x0200; // Hide all sprites by default
        oam[i * 4 + 1] = 0;
        oam[i * 4 + 2] = 0;
        oam[i * 4 + 3] = 0;
    }
    let mut slot = 0usize;
    match &boot.phase {
        BootPhase::Scene2(s2) if !s2.close_up => {
            // Two 64x64 (`shape = 0, size = 3 -> 0xC000`) sprites at prio 2 (behind BG1 Plants, in front of BG3 Forest)
            emit_oam_entry(
                oam,
                &mut slot,
                SCENE2_GENGAR_AT.0 - 32,
                SCENE2_GENGAR_AT.1 - 32,
                64,
                64,
                0x0000,
                0xC000,
                0,
                2,
                0,
                false,
            );
            emit_oam_entry(
                oam,
                &mut slot,
                SCENE2_NIDORINO_AT.0 - 32,
                SCENE2_NIDORINO_AT.1 - 32,
                64,
                64,
                0x0000,
                0xC000,
                64,
                2,
                1,
                false,
            );
        }
        BootPhase::Scene3(s3) if s3.white < 16 => {
            if s3.zooming {
                let pa = (65_536 / s3.zoom).max(1) as i16 as u16;
                oam[3] = pa;
                oam[7] = 0;
                oam[11] = 0;
                oam[15] = pa;
            }

            // Emit front-to-back in OAM slots `0..N`:
            // 1. Grass clump (OBJ prio 0 — in front of BG1 Giant Gengar!)
            if let Some(g) = &s3.grass {
                emit_oam_entry(
                    oam,
                    &mut slot,
                    (g.x16 >> 5) - 32,
                    SCENE3_GRASS_Y - 16,
                    64,
                    32,
                    0x4000, // Wide
                    0xC000, // 64x32
                    592,
                    0,
                    3,
                    false,
                );
            }

            // 2. Swipe slashes (OBJ prio 2 — behind BG1 Giant Gengar, in front of Gengar Back & Nidorino)
            for i in (0..2usize).rev() {
                let Some((age, frame)) = s3.swipe[i] else {
                    continue;
                };
                if age < 3 || age % 2 == 0 {
                    continue;
                }
                let f = (frame as u16).min(1);
                if i == 0 {
                    // Top 32x64 Tall (`shape = 2 -> 0x8000, size = 3 -> 0xC000`)
                    emit_oam_entry(
                        oam,
                        &mut slot,
                        132 - 16,
                        78 - 32,
                        32,
                        64,
                        0x8000,
                        0xC000,
                        512 + f * 32,
                        2,
                        2,
                        false,
                    );
                } else {
                    // Bottom 32x16 Wide (`shape = 1 -> 0x4000, size = 1 -> 0x4000`)
                    emit_oam_entry(
                        oam,
                        &mut slot,
                        132 - 16,
                        118 - 8,
                        32,
                        16,
                        0x4000,
                        0x4000,
                        576 + f * 8,
                        2,
                        2,
                        false,
                    );
                }
            }

            // 3. Gengar Back 4 pieces (front-to-back = reverse of `SCENE3_GENGAR_BACK_ORDER`, OBJ prio 2)
            if s3.back {
                const BACK_BASE_TILES: [u16; 4] = [320, 384, 416, 480];
                for &i in SCENE3_GENGAR_BACK_ORDER.iter().rev() {
                    let (_tile, w, h, x, y, ax, ay) = SCENE3_GENGAR_BACK[i];
                    let wi = w as i32;
                    let hi = h as i32;
                    let (cx, cy, ox, oy) = if s3.zooming {
                        let (x2, y2) = anchor_offset(s3.zoom, wi, hi, ax, ay);
                        let (cx, cy) = (x + x2, y + y2);
                        (cx, cy, cx - wi, cy - hi)
                    } else {
                        (x, y, x - wi / 2, y - hi / 2)
                    };
                    let _ = (cx, cy);
                    let shape_bits = if w == 32 { 0x8000u16 } else { 0x0000u16 }; // 32x64 Tall vs 64x64 Square
                    emit_oam_entry(
                        oam,
                        &mut slot,
                        ox,
                        oy,
                        wi,
                        hi,
                        shape_bits,
                        0xC000,
                        BACK_BASE_TILES[i],
                        2,
                        1,
                        s3.zooming,
                    );
                }
            }

            // 4. Nidorino (OBJ prio 2 — behind Gengar Back, in front of Recoil Dust)
            if s3.nidorino_x > -32 {
                let (x2, y2) = if s3.zooming {
                    anchor_offset(s3.zoom, 64, 64, 0, 42)
                } else {
                    (s3.x2, s3.y2)
                };
                let (cx, cy) = (s3.nidorino_x + x2, s3.nidorino_y + y2);
                let (ox, oy) = if s3.zooming {
                    (cx - 64, cy - 64)
                } else {
                    (cx - 32, cy - 32)
                };
                emit_oam_entry(
                    oam,
                    &mut slot,
                    ox,
                    oy,
                    64,
                    64,
                    0x0000,
                    0xC000,
                    (s3.anim.min(4) * 64) as u16,
                    2,
                    0,
                    s3.zooming,
                );
            }

            // 5. Recoil Dust puffs (reverse of draw order = front-to-back, 16x16 Square `shape = 0, size = 1`, OBJ prio 2)
            for d in s3.dust.iter().rev() {
                if !d.invisible {
                    let df = Scene3::dust_frame(d.age).min(3) as u16;
                    emit_oam_entry(
                        oam,
                        &mut slot,
                        d.x - 8,
                        d.y - 8,
                        16,
                        16,
                        0x0000,
                        0x4000,
                        656 + df * 4,
                        2,
                        4,
                        false,
                    );
                }
            }
        }
        _ => {}
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// Tier 2: Direct `16-bit BGR555` Mode 3 Blitter for `GameFreak` & `Scene1`
// ═══════════════════════════════════════════════════════════════════════════

const BOOT_CACHE_MAGIC: u32 = 0xB007_5557;

const OFF_GF_TEXT: usize = 16; // 1,152 B (144x16)
const LEN_GF_TEXT: usize = 1152;
const OFF_GF_LOGO: usize = OFF_GF_TEXT + LEN_GF_TEXT; // 1,024 B (32x64)
const LEN_GF_LOGO: usize = 1024;
const OFF_GF_STAR: usize = OFF_GF_LOGO + LEN_GF_LOGO; // 128 B (16x16)
const LEN_GF_STAR: usize = 128;
const OFF_GF_SP_SMALL: usize = OFF_GF_STAR + LEN_GF_STAR; // 128 B (16x16)
const LEN_GF_SP_SMALL: usize = 128;
const OFF_GF_SP_BIG: usize = OFF_GF_SP_SMALL + LEN_GF_SP_SMALL; // 2,048 B (32x128)
const LEN_GF_SP_BIG: usize = 2048;
const OFF_TEMP_SCRATCH: usize = OFF_GF_SP_BIG + LEN_GF_SP_BIG; // 4,496 (`72,304 B` remaining >= `49,920 B`!)

#[derive(Clone, Copy)]
enum CachedSpriteSlot {
    None,
    GfText,
    GfLogo,
    GfStar,
    GfSparklesSmall,
    GfSparklesBig,
}

impl CachedSpriteSlot {
    #[inline]
    const fn range(self) -> Option<(usize, usize)> {
        match self {
            Self::None => None,
            Self::GfText => Some((OFF_GF_TEXT, LEN_GF_TEXT)),
            Self::GfLogo => Some((OFF_GF_LOGO, LEN_GF_LOGO)),
            Self::GfStar => Some((OFF_GF_STAR, LEN_GF_STAR)),
            Self::GfSparklesSmall => Some((OFF_GF_SP_SMALL, LEN_GF_SP_SMALL)),
            Self::GfSparklesBig => Some((OFF_GF_SP_BIG, LEN_GF_SP_BIG)),
        }
    }
}

fn ensure_gf_sprite_cache(scratch: &mut [u8]) {
    let magic = u32::from_le_bytes([scratch[0], scratch[1], scratch[2], scratch[3]]);
    if magic == BOOT_CACHE_MAGIC {
        return;
    }
    let _ = art::GF_TEXT_RGBA.decode_4bpp_into(&mut scratch[OFF_GF_TEXT..OFF_GF_TEXT + LEN_GF_TEXT]);
    let _ = art::GF_LOGO_RGBA.decode_4bpp_into(&mut scratch[OFF_GF_LOGO..OFF_GF_LOGO + LEN_GF_LOGO]);
    let _ = art::GF_STAR_RGBA.decode_4bpp_into(&mut scratch[OFF_GF_STAR..OFF_GF_STAR + LEN_GF_STAR]);
    let _ = art::GF_SPARKLES_SMALL_RGBA
        .decode_4bpp_into(&mut scratch[OFF_GF_SP_SMALL..OFF_GF_SP_SMALL + LEN_GF_SP_SMALL]);
    let _ = art::GF_SPARKLES_BIG_RGBA
        .decode_4bpp_into(&mut scratch[OFF_GF_SP_BIG..OFF_GF_SP_BIG + LEN_GF_SP_BIG]);
    scratch[4] = GF_BAND_TOP as u8;
    scratch[5] = GF_BAND_TOP as u8;
    scratch[6] = 0;
    scratch[0..4].copy_from_slice(&BOOT_CACHE_MAGIC.to_le_bytes());
}

pub(crate) fn try_draw_boot_bgr555(
    boot: &BootScreens,
    fb_bytes: &mut [u8],
    force_full_clear: bool,
) -> Option<(u8, u8)> {
    if boot.inherited_frame
        || fb_bytes.len() < FB_BGR_BYTES + OFF_TEMP_SCRATCH + 49_920
        || (fb_bytes.as_ptr() as usize & 3) != 0
    {
        return None;
    }
    let (bgr_bytes, scratch) = fb_bytes.split_at_mut(FB_BGR_BYTES);
    let bgr_buf: &mut [u16; SCREEN_W * SCREEN_H] =
        unsafe { &mut *(bgr_bytes.as_mut_ptr() as *mut [u16; SCREEN_W * SCREEN_H]) };

    match &boot.phase {
        BootPhase::GameFreak(gf) if gf.band > 0 => {
            if force_full_clear {
                scratch[0..4].fill(0);
            }
            ensure_gf_sprite_cache(scratch);
            if force_full_clear {
                scratch[4] = GF_BAND_TOP as u8;
                scratch[5] = GF_BAND_TOP as u8;
                scratch[6] = 0;
            }
            let (y0, y1) = draw_game_freak_bgr555(gf, bgr_buf, scratch, force_full_clear);
            Some((y0, y1))
        }
        BootPhase::Scene1(s1) if s1.state >= 2 => {
            if force_full_clear {
                clear_letterbox_bars_bgr555(bgr_buf, GF_BAND_TOP as usize, GF_BAND_BOTTOM as usize);
            }
            draw_scene1_bgr555(s1, bgr_buf, scratch);
            Some(if force_full_clear {
                (0, SCREEN_H as u8)
            } else {
                (GF_BAND_TOP as u8, GF_BAND_BOTTOM as u8)
            })
        }
        _ => None,
    }
}

#[inline]
fn fill_rows_bgr555(bgr_buf: &mut [u16; SCREEN_W * SCREEN_H], y_start: usize, y_end: usize, bgr: u16) {
    if y_start >= y_end {
        return;
    }
    let pair = (bgr as u32) | ((bgr as u32) << 16);
    let words = unsafe {
        core::slice::from_raw_parts_mut(
            bgr_buf.as_mut_ptr().add(y_start * SCREEN_W) as *mut u32,
            (y_end - y_start) * (SCREEN_W / 2),
        )
    };
    words.fill(pair);
}

#[inline]
fn clear_letterbox_bars_bgr555(
    bgr_buf: &mut [u16; SCREEN_W * SCREEN_H],
    top: usize,
    bot: usize,
) {
    let top = top.min(SCREEN_H);
    let bot = bot.min(SCREEN_H);
    if top > 0 {
        fill_rows_bgr555(bgr_buf, 0, top, 0);
    }
    if bot < SCREEN_H {
        fill_rows_bgr555(bgr_buf, bot, SCREEN_H, 0);
    }
}

#[inline]
fn build_pair_lut_4bpp(lut16: &[u16; 16], out_pairs: &mut [u32; 256]) {
    for hi in 0..16usize {
        let c0 = lut16[hi] as u32;
        let row = hi << 4;
        for lo in 0..16usize {
            out_pairs[row | lo] = c0 | ((lut16[lo] as u32) << 16);
        }
    }
}

#[inline]
fn get_4bpp_bytes<'a>(
    px: &PackedRgba,
    slot: CachedSpriteSlot,
    scratch: &'a mut [u8],
) -> Option<(&'a [u8], &'static [u8; 64])> {
    if let Some((off, len)) = slot.range() {
        let pal = px.palette_64()?;
        return Some((&scratch[off..off + len], pal));
    }
    if let Some((src4, pal64)) = px.mode_4bpp_raw() {
        Some((src4, pal64))
    } else {
        px.decode_4bpp_into(&mut scratch[OFF_TEMP_SCRATCH..])
    }
}

fn game_freak_active_y_bounds(gf: &GameFreakScene, top: i32, bot: i32) -> (usize, usize) {
    let mut y0 = bot;
    let mut y1 = top;
    if gf.text_shown && gf.bg2_alpha > 0 {
        let sy = GF_WIN_Y + GF_TEXT_AT.1;
        y0 = y0.min(sy);
        y1 = y1.max(sy + art::GF_TEXT_H as i32);
    }
    if (gf.logo_in_window && gf.bg2_alpha > 0) || gf.obj_alpha > 0 {
        let sy = GF_WIN_Y + GF_LOGO_AT.1;
        y0 = y0.min(sy);
        y1 = y1.max(sy + art::GF_LOGO_H as i32);
    }
    for s in &gf.sprites {
        match s {
            Sprite::Star { y, y2, .. } => {
                let sy = y + y2 - art::GF_STAR_H as i32 / 2;
                y0 = y0.min(sy);
                y1 = y1.max(sy + art::GF_STAR_H as i32);
            }
            Sprite::StarSparkle { y, invisible, .. } => {
                if !*invisible {
                    y0 = y0.min(y - 4);
                    y1 = y1.max(y + 4);
                }
            }
            Sprite::NameSparkle { y, .. } => {
                y0 = y0.min(y - 4);
                y1 = y1.max(y + 4);
            }
            Sprite::BigSparkle { x, y, .. } => {
                if *x > -100 {
                    y0 = y0.min(y - 16);
                    y1 = y1.max(y + 16);
                }
            }
        }
    }
    let cy0 = y0.clamp(top, bot) as usize;
    let cy1 = y1.clamp(top, bot) as usize;
    if cy0 >= cy1 {
        (top as usize, top as usize)
    } else {
        (cy0, cy1)
    }
}

fn draw_game_freak_bgr555(
    gf: &GameFreakScene,
    bgr_buf: &mut [u16; SCREEN_W * SCREEN_H],
    scratch: &mut [u8],
    force_full_clear: bool,
) -> (u8, u8) {
    let top = (GBA_SCREEN_HEIGHT as i32 / 2 - gf.band).clamp(0, GBA_SCREEN_HEIGHT as i32) as usize;
    let bot = (GBA_SCREEN_HEIGHT as i32 / 2 + gf.band).clamp(0, GBA_SCREEN_HEIGHT as i32) as usize;
    let full_band_open = top == GF_BAND_TOP as usize && bot == GF_BAND_BOTTOM as usize;

    let (draw_y0, draw_y1) = if force_full_clear || !full_band_open || scratch[6] == 0 {
        if force_full_clear {
            clear_letterbox_bars_bgr555(bgr_buf, top, bot);
        } else {
            let t0 = top.saturating_sub(8);
            let b1 = (bot + 8).min(SCREEN_H);
            if t0 < top {
                fill_rows_bgr555(bgr_buf, t0, top, 0);
            }
            if bot < b1 {
                fill_rows_bgr555(bgr_buf, bot, b1, 0);
            }
        }
        if full_band_open {
            let (cur_y0, cur_y1) = game_freak_active_y_bounds(gf, top as i32, bot as i32);
            scratch[4] = cur_y0 as u8;
            scratch[5] = cur_y1 as u8;
            scratch[6] = 1;
        } else {
            scratch[6] = 0;
        }
        (top, bot)
    } else {
        let prev_y0 = (scratch[4] as usize).clamp(top, bot);
        let prev_y1 = (scratch[5] as usize).clamp(top, bot);
        let (cur_y0, cur_y1) = game_freak_active_y_bounds(gf, top as i32, bot as i32);
        scratch[4] = cur_y0 as u8;
        scratch[5] = cur_y1 as u8;
        if prev_y0 < prev_y1 && cur_y0 < cur_y1 {
            (prev_y0.min(cur_y0), prev_y1.max(cur_y1))
        } else if prev_y0 < prev_y1 {
            (prev_y0, prev_y1)
        } else {
            (cur_y0, cur_y1)
        }
    };

    if draw_y0 < draw_y1 {
        if let Some((src4, pal64)) = get_4bpp_bytes(&art::GF_BG_RGBA, CachedSpriteSlot::None, scratch) {
            let mut lut16 = [0u16; 16];
            for i in 0..16 {
                let p = i * 4;
                lut16[i] = if pal64[p + 3] == 0 {
                    0
                } else {
                    rgba_to_bgr555(Rgba::new(pal64[p], pal64[p + 1], pal64[p + 2], 255))
                };
            }
            let mut pairs = [0u32; 256];
            build_pair_lut_4bpp(&lut16, &mut pairs);
            unsafe {
                unpack_4bpp_opaque_rows_bgr555_iwram(
                    src4.as_ptr(),
                    pairs.as_ptr(),
                    bgr_buf.as_mut_ptr(),
                    draw_y0,
                    draw_y1,
                );
            }
        }

        let clip_top = draw_y0 as i32;
        let clip_bot = draw_y1 as i32;

        if gf.text_shown {
            let a = gf.bg2_alpha.clamp(0, 16) as u8;
            blit_alpha_4bpp_bgr555(
                bgr_buf,
                scratch,
                &art::GF_TEXT_RGBA,
                CachedSpriteSlot::GfText,
                art::GF_TEXT_W,
                art::GF_TEXT_H,
                GF_WIN_X + GF_TEXT_AT.0,
                GF_WIN_Y + GF_TEXT_AT.1,
                a,
                clip_top,
                clip_bot,
            );
        }
        if gf.logo_in_window || gf.obj_alpha > 0 {
            let a = if gf.logo_in_window {
                gf.bg2_alpha.clamp(0, 16) as u8
            } else {
                gf.obj_alpha.clamp(0, 16) as u8
            };
            blit_alpha_4bpp_bgr555(
                bgr_buf,
                scratch,
                &art::GF_LOGO_RGBA,
                CachedSpriteSlot::GfLogo,
                art::GF_LOGO_W,
                art::GF_LOGO_H,
                GF_WIN_X + GF_LOGO_AT.0,
                GF_WIN_Y + GF_LOGO_AT.1,
                a,
                clip_top,
                clip_bot,
            );
        }

        for s in &gf.sprites {
            match s {
                Sprite::Star { x, y, y2, .. } => blit_small_sprite_4bpp_bgr555(
                    bgr_buf,
                    scratch,
                    &art::GF_STAR_RGBA,
                    CachedSpriteSlot::GfStar,
                    art::GF_STAR_W,
                    art::GF_STAR_H,
                    art::GF_STAR_W,
                    art::GF_STAR_H,
                    0,
                    x - art::GF_STAR_W as i32 / 2,
                    y + y2 - art::GF_STAR_H as i32 / 2,
                    clip_top,
                    clip_bot,
                    0,
                ),
                Sprite::StarSparkle {
                    x,
                    y,
                    invisible,
                    timer,
                    ..
                } => {
                    if !*invisible {
                        let frame = ((*timer / 4) % 4) as usize;
                        blit_small_sprite_4bpp_bgr555(
                            bgr_buf,
                            scratch,
                            &art::GF_SPARKLES_SMALL_RGBA,
                            CachedSpriteSlot::GfSparklesSmall,
                            16,
                            16,
                            8,
                            8,
                            frame,
                            x - 4,
                            y - 4,
                            clip_top,
                            clip_bot,
                            0,
                        );
                    }
                }
                Sprite::NameSparkle { x, y, anim_t, .. } => {
                    let frame = ((*anim_t / 4) % 4) as usize;
                    blit_small_sprite_4bpp_bgr555(
                        bgr_buf,
                        scratch,
                        &art::GF_SPARKLES_SMALL_RGBA,
                        CachedSpriteSlot::GfSparklesSmall,
                        16,
                        16,
                        8,
                        8,
                        frame,
                        x - 4,
                        y - 4,
                        clip_top,
                        clip_bot,
                        0,
                    );
                }
                Sprite::BigSparkle { x, y, anim_t } => {
                    if *x > -100 {
                        let frame = (*anim_t / 8).min(3) as usize;
                        blit_small_sprite_4bpp_bgr555(
                            bgr_buf,
                            scratch,
                            &art::GF_SPARKLES_BIG_RGBA,
                            CachedSpriteSlot::GfSparklesBig,
                            32,
                            128,
                            32,
                            32,
                            frame,
                            x - 16,
                            y - 16,
                            clip_top,
                            clip_bot,
                            0,
                        );
                    }
                }
            }
        }
    }

    if force_full_clear {
        (0, SCREEN_H as u8)
    } else {
        (draw_y0 as u8, draw_y1 as u8)
    }
}

fn draw_scene1_bgr555(
    s1: &Scene1,
    bgr_buf: &mut [u16; SCREEN_W * SCREEN_H],
    scratch: &mut [u8],
) {
    let y_start = GF_BAND_TOP as usize;
    let y_end = GF_BAND_BOTTOM as usize;
    if s1.white >= 16 {
        fill_rows_bgr555(bgr_buf, y_start, y_end, 0x7FFF);
        return;
    }
    let (br, bg, bb) = art::backdrop_rgba();
    let band_bg = rgba_to_bgr555(white_blend(Rgba::new(br, bg, bb, 255), s1.white));

    let bg_y = s1.bg_frame * art::S1_FRAME_STEP;
    if let Some((src4, pal64)) = get_4bpp_bytes(&art::S1_BG_RGBA, CachedSpriteSlot::None, scratch) {
        let mut lut16 = [0u16; 16];
        for i in 0..16 {
            let p = i * 4;
            lut16[i] = if pal64[p + 3] == 0 {
                band_bg
            } else {
                rgba_to_bgr555(white_blend(
                    Rgba::new(pal64[p], pal64[p + 1], pal64[p + 2], 255),
                    s1.white,
                ))
            };
        }
        let mut pairs = [0u32; 256];
        build_pair_lut_4bpp(&lut16, &mut pairs);
        let start_src_y = (bg_y + y_start as i32) as usize;
        if start_src_y + (y_end - y_start) <= art::S1_STRIP_H {
            unsafe {
                unpack_4bpp_opaque_rows_bgr555_iwram(
                    src4.as_ptr().add((start_src_y * SCREEN_W) >> 1),
                    pairs.as_ptr(),
                    bgr_buf.as_mut_ptr().add(y_start * SCREEN_W),
                    0,
                    y_end - y_start,
                );
            }
        }
    }

    let grass_y = s1.grass_reg >> 8;
    if let Some((src4, pal64)) = get_4bpp_bytes(&art::S1_GRASS_RGBA, CachedSpriteSlot::None, scratch)
    {
        let mut lut16 = [TRANSPARENT_BGR; 16];
        for i in 0..16 {
            let p = i * 4;
            if pal64[p + 3] != 0 {
                lut16[i] = rgba_to_bgr555(white_blend(
                    Rgba::new(pal64[p], pal64[p + 1], pal64[p + 2], 255),
                    s1.white,
                ));
            }
        }
        let mut pairs = [TRANSPARENT_PAIR; 256];
        build_pair_lut_4bpp(&lut16, &mut pairs);
        let sh_i = art::S1_STRIP_H as i32;
        for sy in y_start..y_end {
            let raw_y = grass_y + sy as i32;
            if raw_y >= 0 && raw_y < sh_i {
                unsafe {
                    blit_4bpp_aligned_240px_keyed_row_bgr555_iwram(
                        src4.as_ptr().add((raw_y as usize * SCREEN_W) >> 1),
                        pairs.as_ptr(),
                        bgr_buf.as_mut_ptr().add(sy * SCREEN_W) as *mut u32,
                    );
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn blit_small_sprite_4bpp_bgr555(
    bgr_buf: &mut [u16; SCREEN_W * SCREEN_H],
    scratch: &mut [u8],
    px: &PackedRgba,
    slot: CachedSpriteSlot,
    sheet_w: usize,
    sheet_h: usize,
    fw: usize,
    fh: usize,
    frame: usize,
    ox: i32,
    oy: i32,
    top: i32,
    bottom: i32,
    white: i32,
) {
    let rows_per_frame = sheet_h / fh;
    let cols_per_frame = sheet_w / fw;
    let (cx, cy) = (frame % cols_per_frame, frame / cols_per_frame);
    if cy >= rows_per_frame {
        return;
    }
    let y0 = top.max(0).max(oy).min(SCREEN_H as i32) as usize;
    let y1 = bottom.min(SCREEN_H as i32).min(oy + fh as i32).max(0) as usize;
    let x0 = ox.clamp(0, SCREEN_W as i32) as usize;
    let x1 = (ox + fw as i32).clamp(0, SCREEN_W as i32) as usize;
    if y0 >= y1 || x0 >= x1 {
        return;
    }
    let Some((src4, pal64)) = get_4bpp_bytes(px, slot, scratch) else {
        return;
    };
    let mut lut16 = [TRANSPARENT_BGR; 16];
    for i in 0..16 {
        let p = i * 4;
        if pal64[p + 3] != 0 {
            let c = white_blend(Rgba::new(pal64[p], pal64[p + 1], pal64[p + 2], 255), white);
            lut16[i] = rgba_to_bgr555(c);
        }
    }
    let sx0 = ((cx * fw) as i32 - ox + x0 as i32) as usize;
    let sy0 = ((cy * fh) as i32 - oy + y0 as i32) as usize;
    unsafe {
        blit_4bpp_small_rect_bgr555_iwram(
            src4.as_ptr(),
            lut16.as_ptr(),
            bgr_buf.as_mut_ptr(),
            sheet_w,
            sx0,
            sy0,
            x0,
            y0,
            x1 - x0,
            y1 - y0,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn blit_alpha_4bpp_bgr555(
    bgr_buf: &mut [u16; SCREEN_W * SCREEN_H],
    scratch: &mut [u8],
    px: &PackedRgba,
    slot: CachedSpriteSlot,
    w: usize,
    h: usize,
    ox: i32,
    oy: i32,
    alpha: u8,
    top: i32,
    bottom: i32,
) {
    if alpha == 0 {
        return;
    }
    if alpha >= 16 {
        blit_small_sprite_4bpp_bgr555(
            bgr_buf, scratch, px, slot, w, h, w, h, 0, ox, oy, top, bottom, 0,
        );
        return;
    }
    let y0 = top.max(0).max(oy).min(SCREEN_H as i32) as usize;
    let y1 = bottom.min(SCREEN_H as i32).min(oy + h as i32).max(0) as usize;
    let x0 = ox.clamp(0, SCREEN_W as i32) as usize;
    let x1 = (ox + w as i32).clamp(0, SCREEN_W as i32) as usize;
    if y0 >= y1 || x0 >= x1 {
        return;
    }
    let Some((src4, pal64)) = get_4bpp_bytes(px, slot, scratch) else {
        return;
    };
    let a = (255u32 * u32::from(alpha)) >> 4;
    if a == 0 {
        return;
    }
    let inv = 255 - a;
    let sx0 = (-ox + x0 as i32) as usize;
    let sy0 = (-oy + y0 as i32) as usize;
    let rw = x1 - x0;
    let rh = y1 - y0;
    for ry in 0..rh {
        let srow = (sy0 + ry) * w + sx0;
        let drow = (y0 + ry) * SCREEN_W + x0;
        for rx in 0..rw {
            let idx = srow + rx;
            let b = src4[idx >> 1];
            let ci = if (idx & 1) == 0 { (b >> 4) as usize } else { (b & 0xF) as usize };
            let p = ci * 4;
            if pal64[p + 3] != 0 {
                let dbgr = bgr_buf[drow + rx] as u32;
                let dr5 = dbgr & 31;
                let dg5 = (dbgr >> 5) & 31;
                let db5 = (dbgr >> 10) & 31;
                let dr = (dr5 << 3) | (dr5 >> 2);
                let dg = (dg5 << 3) | (dg5 >> 2);
                let db = (db5 << 3) | (db5 >> 2);
                let vr = (pal64[p] as u32) * a + dr * inv;
                let vg = (pal64[p + 1] as u32) * a + dg * inv;
                let vb = (pal64[p + 2] as u32) * a + db * inv;
                let r = (((vr + 1 + (vr >> 8)) >> 11) & 31) as u16;
                let g = (((vg + 1 + (vg >> 8)) >> 11) & 31) as u16;
                let bv = (((vb + 1 + (vb >> 8)) >> 11) & 31) as u16;
                bgr_buf[drow + rx] = r | (g << 5) | (bv << 10);
            }
        }
    }
}

// ── Compact 32-bit Zero-Waitstate `.iwram` Kernels for `GameFreak` & `Scene1` (`~640 B` total!) ──

#[cfg_attr(all(target_os = "none", target_arch = "arm"), instruction_set(arm::a32))]
#[cfg_attr(target_os = "none", link_section = ".iwram")]
#[cfg_attr(target_os = "none", optimize(size))]
#[inline(never)]
unsafe fn unpack_4bpp_opaque_rows_bgr555_iwram(
    src_base: *const u8,
    pairs: *const u32,
    dst_base: *mut u16,
    y_start: usize,
    y_end: usize,
) {
    if y_start >= y_end {
        return;
    }
    let mut sp = unsafe { src_base.add((y_start * SCREEN_W) >> 1) };
    let mut dp = unsafe { dst_base.add(y_start * SCREEN_W) as *mut u32 };
    let mut rem_bytes = ((y_end - y_start) * SCREEN_W) >> 1;

    while rem_bytes > 0 && ((sp as usize) & 3) != 0 {
        unsafe {
            *dp = *pairs.add(*sp as usize);
            sp = sp.add(1);
            dp = dp.add(1);
        }
        rem_bytes -= 1;
    }
    while rem_bytes >= 4 {
        let w = unsafe { *(sp as *const u32) };
        unsafe {
            *dp = *pairs.add((w & 0xFF) as usize);
            *dp.add(1) = *pairs.add(((w >> 8) & 0xFF) as usize);
            *dp.add(2) = *pairs.add(((w >> 16) & 0xFF) as usize);
            *dp.add(3) = *pairs.add((w >> 24) as usize);
            sp = sp.add(4);
            dp = dp.add(4);
        }
        rem_bytes -= 4;
    }
    while rem_bytes > 0 {
        unsafe {
            *dp = *pairs.add(*sp as usize);
            sp = sp.add(1);
            dp = dp.add(1);
        }
        rem_bytes -= 1;
    }
}

#[cfg_attr(all(target_os = "none", target_arch = "arm"), instruction_set(arm::a32))]
#[cfg_attr(target_os = "none", link_section = ".iwram")]
#[cfg_attr(target_os = "none", optimize(size))]
#[inline(never)]
unsafe fn blit_4bpp_aligned_240px_keyed_row_bgr555_iwram(
    mut sp: *const u8,
    pairs: *const u32,
    mut dp: *mut u32,
) {
    let mut rem = SCREEN_W / 2; // 120 pairs = 120 bytes
    while rem > 0 {
        let b = unsafe { *sp };
        sp = unsafe { sp.add(1) };
        let p = unsafe { *pairs.add(b as usize) };
        if p != TRANSPARENT_PAIR {
            if (p & TRANSPARENT_PAIR) == 0 {
                unsafe {
                    *dp = p;
                }
            } else {
                let d16 = dp as *mut u16;
                let c0 = p as u16;
                if (c0 & TRANSPARENT_BGR) == 0 {
                    unsafe {
                        *d16 = c0;
                    }
                } else {
                    unsafe {
                        *d16.add(1) = (p >> 16) as u16;
                    }
                }
            }
        }
        dp = unsafe { dp.add(1) };
        rem -= 1;
    }
}

#[allow(clippy::too_many_arguments)]
#[cfg_attr(all(target_os = "none", target_arch = "arm"), instruction_set(arm::a32))]
#[cfg_attr(target_os = "none", link_section = ".iwram")]
#[cfg_attr(target_os = "none", optimize(size))]
#[inline(never)]
unsafe fn blit_4bpp_small_rect_bgr555_iwram(
    src4: *const u8,
    lut16: *const u16,
    dst_base: *mut u16,
    src_w: usize,
    sx0: usize,
    sy0: usize,
    dx0: usize,
    dy0: usize,
    w: usize,
    h: usize,
) {
    let mut ry = 0usize;
    while ry < h {
        let mut s_px = (sy0 + ry) * src_w + sx0;
        let mut d = unsafe { dst_base.add((dy0 + ry) * SCREEN_W + dx0) };
        let mut rem = w;
        if (s_px & 1) != 0 && rem > 0 {
            let b = unsafe { *src4.add(s_px >> 1) };
            let c = unsafe { *lut16.add((b & 0xF) as usize) };
            if (c & TRANSPARENT_BGR) == 0 {
                unsafe {
                    *d = c;
                }
            }
            s_px += 1;
            d = unsafe { d.add(1) };
            rem -= 1;
        }
        let mut sp = unsafe { src4.add(s_px >> 1) };
        while rem >= 2 {
            let b = unsafe { *sp };
            sp = unsafe { sp.add(1) };
            let c0 = unsafe { *lut16.add((b >> 4) as usize) };
            if (c0 & TRANSPARENT_BGR) == 0 {
                unsafe {
                    *d = c0;
                }
            }
            let c1 = unsafe { *lut16.add((b & 0xF) as usize) };
            if (c1 & TRANSPARENT_BGR) == 0 {
                unsafe {
                    *d.add(1) = c1;
                }
            }
            d = unsafe { d.add(2) };
            rem -= 2;
        }
        if rem == 1 {
            let c0 = unsafe { *lut16.add((*sp >> 4) as usize) };
            if (c0 & TRANSPARENT_BGR) == 0 {
                unsafe {
                    *d = c0;
                }
            }
        }
        ry += 1;
    }
}
