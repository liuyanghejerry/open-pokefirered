//! `script_menu.c` picture tasks (`ScriptMenu_ShowPokemonPic`,
//! `OpenMuseumFossilPic`), native 4bpp BG0 window/tilemap & 4bpp OBJ tile +
//! RGB555 palette allocation, and VBlank-decoupled field publication.
//!
//! Task state belongs to the shared priority list (priority 80); sprites use
//! the field's shared 64 slots plus a 16-slot OBJ palette bank (`FOSSIL_PIC_PAL_NUM`
//! = 13 fixed for museum fossils, dynamic species tag for `CreateMonSprite_PicBox`).
//! Windows allocate BG0 tilemap rectangles (`CreateWindowFromRect` +
//! `SetStdWindowBorderStyle`, `STD_WINDOW_BASE_TILE_NUM = 0x214` on BG palette
//! 14 and `PIXEL_FILL(1)` interior tiles on BG palette 15) and publish via
//! `ScheduleBgCopyTilemapToVram(0)` at VBlank. Drawing is strictly read-only
//! and separates BG windows from priority-0 OBJ sprites so independent BG/OBJ
//! palette fades blend each layer with its own hardware bank.

use super::*;
use crate::field_tasks::Function;
use std::sync::Arc;

pub(super) const STD_WINDOW_BASE_TILE_NUM: u16 = 0x214;
pub(super) const STD_WINDOW_PALETTE_NUM: u8 = 14;
pub(super) const PIC_WINDOW_PALETTE_NUM: u8 = 15;
pub(super) const PIC_WINDOW_BASE_BLOCK: u16 = 0x038;
pub(super) const FOSSIL_PIC_PAL_NUM: u8 = 13;
const RGB555_WHITE: u16 = 0x7FFF;

#[inline]
fn rgb_to_rgb555(rgb: [u8; 3]) -> u16 {
    u16::from(rgb[0] >> 3) | (u16::from(rgb[1] >> 3) << 5) | (u16::from(rgb[2] >> 3) << 10)
}

#[inline]
fn expand_gba5(v5: u16) -> u8 {
    ((v5 * 255 + 15) / 31) as u8
}

#[inline]
fn rgb555_to_rgba(word: u16) -> Rgba {
    Rgba::new(
        expand_gba5(word & 31),
        expand_gba5((word >> 5) & 31),
        expand_gba5((word >> 10) & 31),
        255,
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Mon,
    Fossil,
}

impl Kind {
    fn function(self) -> Function {
        match self {
            Self::Mon => Function::ScriptShowMonPic,
            Self::Fossil => Function::WaitMuseumFossilPic,
        }
    }

    pub(super) fn index(self) -> usize {
        match self {
            Self::Mon => 0,
            Self::Fossil => 1,
        }
    }
}

#[derive(Clone)]
pub(super) struct Sprite {
    pub(super) id: u8,
    pub(super) center: (i32, i32),
    pub(super) palette_num: u8,
    pub(super) palette_tag: Option<u16>,
    /// 64 8×8 4bpp GBA OBJ tiles (`2048` bytes, low nibble left pixel).
    pub(super) tiles_4bpp: Arc<[u8]>,
    pub(super) palette_rgb555: [u16; 16],
    /// Retained only when a custom Studio PNG uses more than 15 opaque colors.
    studio_rgba_fallback: Option<Arc<[u8]>>,
}

static PIC_INTERIOR_TILES_4BPP: [[u8; 32]; 64] = [[0x11u8; 32]; 64];

#[derive(Clone)]
pub(super) struct Window {
    pub(super) window_id: u8,
    pub(super) description: (String, i32, i32),
    pub(super) origin: (i32, i32),
    pub(super) tilemap_left: u8,
    pub(super) tilemap_top: u8,
    pub(super) base_block: u16,
    /// 9 8×8 4bpp GBA border tiles (`STD_WINDOW_BASE_TILE_NUM..+9`).
    pub(super) border_tiles_4bpp: [u8; 288],
    /// 64 8×8 4bpp GBA interior tiles (`PIXEL_FILL(1)` = `0x11`).
    pub(super) interior_tiles_4bpp: &'static [[u8; 32]; 64],
    /// 10×10 BG0 screenblock entries (`(pal << 12) | tile_num`).
    pub(super) tilemap_entries: [u16; 100],
    pub(super) border_palette_rgb555: [u16; 16],
    pub(super) interior_palette_rgb555: [u16; 16],
}

#[derive(Default)]
pub(super) struct Picture {
    pub(super) sprite: Option<Arc<Sprite>>,
    pub(super) window: Option<Arc<Window>>,
    // BuildOamBuffer and ScheduleBgCopyTilemapToVram(0) are separate sources.
    // Some(None) queues removal while None means no new publication.
    oam_pending: Option<Option<Arc<Sprite>>>,
    map_pending: Option<Option<Arc<Window>>>,
    pub(super) visible_sprite: Option<Arc<Sprite>>,
    pub(super) visible_window: Option<Arc<Window>>,
}

pub(super) struct FieldPicturePalettes {
    pub(super) cpu_obj_pltt: [[u16; 16]; 16],
    pub(super) published_obj_pltt: [[u16; 16]; 16],
    pub(super) cpu_bg_pltt_14: [u16; 16],
    pub(super) cpu_bg_pltt_15: [u16; 16],
    pub(super) published_bg_pltt_14: [u16; 16],
    pub(super) published_bg_pltt_15: [u16; 16],
}

impl Default for FieldPicturePalettes {
    fn default() -> Self {
        Self {
            cpu_obj_pltt: [[0; 16]; 16],
            published_obj_pltt: [[0; 16]; 16],
            cpu_bg_pltt_14: [0; 16],
            cpu_bg_pltt_15: [0; 16],
            published_bg_pltt_14: [0; 16],
            published_bg_pltt_15: [0; 16],
        }
    }
}

pub(super) struct FieldPictures {
    pub(super) pictures: [Picture; 2],
    /// Shared 16-slot OBJ palette tag table (`None` = free or fixed-slot).
    pub(super) obj_palette_tags: [Option<u16>; 16],
    pub(super) pltt: Option<Box<FieldPicturePalettes>>,
    /// Shared BG0 screenblock (`32×32` entries) + VBlank-published mirror (test oracle only).
    #[cfg(test)]
    pub(super) cpu_bg0_map: [u16; 1024],
    #[cfg(test)]
    pub(super) vram_bg0_map: [u16; 1024],
    bg0_copy_scheduled: bool,
    #[cfg(test)]
    pub(super) events: Vec<&'static str>,
}

impl Default for FieldPictures {
    fn default() -> Self {
        Self {
            pictures: Default::default(),
            obj_palette_tags: [None; 16],
            pltt: None,
            #[cfg(test)]
            cpu_bg0_map: [0; 1024],
            #[cfg(test)]
            vram_bg0_map: [0; 1024],
            bg0_copy_scheduled: false,
            #[cfg(test)]
            events: Vec::new(),
        }
    }
}

impl FieldPictures {
    pub(super) fn has_pending_publication(&self) -> bool {
        self.bg0_copy_scheduled
            || self.pictures.iter().any(|p| p.oam_pending.is_some() || p.map_pending.is_some())
    }

    pub(super) fn has_active_overlay(&self) -> bool {
        self.pictures.iter().any(|p| {
            p.window.is_some()
                || p.visible_window.is_some()
                || p.sprite.is_some()
                || p.visible_sprite.is_some()
                || p.oam_pending.as_ref().is_some_and(Option::is_some)
                || p.map_pending.as_ref().is_some_and(Option::is_some)
        })
    }

    /// Returns `true` only when a custom Studio >15-color RGBA fallback sprite is open.
    /// Retail 4bpp `showmonpic` and `OpenMuseumFossilPic` overlays render natively in Mode 0!
    pub(super) fn has_studio_fallback(&self) -> bool {
        self.pictures.iter().any(|p| {
            p.visible_sprite
                .as_ref()
                .is_some_and(|s| s.studio_rgba_fallback.is_some())
        })
    }

    pub(super) fn has_visible_window(&self) -> bool {
        self.pictures.iter().any(|p| p.visible_window.is_some())
    }

    pub(super) fn has_visible_sprite(&self) -> bool {
        self.pictures.iter().any(|p| p.visible_sprite.is_some())
    }

    /// Pack published `showmonpic` / fossil `10×10` window(s) into Mode 0 `BG0` (`bank 12` border
    /// + `bank 15` white interior), returning `true` if `bg_palettes[12]` was updated.
    pub(super) fn pack_mode0_bg0(
        &self,
        bg0_sb: &mut [u16; 1024],
        bg0_tiles_cb2: &mut [u16],
        next_tile: &mut usize,
        bank12_pal: &mut [u16; 16],
        fade_bgr555: &impl Fn(Rgba) -> u16,
    ) -> bool {
        let max_tiles = bg0_tiles_cb2.len() / 16;
        let mut touched_pal = false;
        let mut white_tile: Option<u16> = None;

        for p in &self.pictures {
            let Some(window) = &p.visible_window else {
                continue;
            };
            if *next_tile + 10 > max_tiles {
                break;
            }
            if !touched_pal {
                bank12_pal[0] = 0;
                for idx in 1..16 {
                    bank12_pal[idx] = fade_bgr555(rgb555_to_rgba(window.border_palette_rgb555[idx]));
                }
                touched_pal = true;
            }
            let base_border = *next_tile;
            for ti in 0..9usize {
                let dst = &mut bg0_tiles_cb2[(base_border + ti) * 16..(base_border + ti + 1) * 16];
                for hw in 0..16usize {
                    let off = ti * 32 + hw * 2;
                    dst[hw] = u16::from_le_bytes([
                        window.border_tiles_4bpp[off],
                        window.border_tiles_4bpp[off + 1],
                    ]);
                }
            }
            *next_tile += 9;

            let interior_tid = match white_tile {
                Some(t) => t,
                None => {
                    let t = *next_tile;
                    bg0_tiles_cb2[t * 16..(t + 1) * 16].fill(0x1111);
                    *next_tile += 1;
                    white_tile = Some(t as u16);
                    t as u16
                }
            };

            let left = (window.origin.0 / 8).clamp(0, 31) as usize;
            let top = (window.origin.1 / 8).clamp(0, 31) as usize;
            for r in 0..10usize {
                let sb_r = top + r;
                if sb_r >= 20 {
                    break;
                }
                for c in 0..10usize {
                    let sb_c = left + c;
                    if sb_c >= 30 {
                        break;
                    }
                    let entry = window.tilemap_entries[r * 10 + c];
                    let tile_num = entry & 0x03FF;
                    if (STD_WINDOW_BASE_TILE_NUM..STD_WINDOW_BASE_TILE_NUM + 9).contains(&tile_num)
                    {
                        let idx = usize::from(tile_num - STD_WINDOW_BASE_TILE_NUM);
                        bg0_sb[sb_r * 32 + sb_c] = (12u16 << 12) | ((base_border + idx) as u16);
                    } else if (window.base_block..window.base_block + 64).contains(&tile_num) {
                        bg0_sb[sb_r * 32 + sb_c] = (15u16 << 12) | interior_tid;
                    }
                }
            }
        }
        touched_pal
    }

    /// Emit published `64×64` priority-0 `showmonpic` / fossil sprites into Mode 0 OAM (`lower ID` in front).
    pub(super) fn collect_mode0_sprites(
        &self,
        out: &mut Vec<crate::gba_ppu::GbaHwSprite>,
        next_obj_tile: &mut u16,
        mut lookup_cached: impl FnMut(u16, u64) -> Option<[u16; 16]>,
        fade_obj_bgr555: impl Fn(Rgba) -> u16,
        key_salt: u64,
    ) {
        let mut sprites = [
            (0u16, self.pictures[0].visible_sprite.as_ref()),
            (1u16, self.pictures[1].visible_sprite.as_ref()),
        ];
        // Hardware OAM puts LOWER slot index in FRONT (`a.id < b.id` comes first in `out`):
        if sprites[0]
            .1
            .zip(sprites[1].1)
            .is_some_and(|(a, b)| a.id > b.id)
        {
            sprites.swap(0, 1);
        }
        for (slot_idx, maybe_sprite) in sprites {
            let Some(sprite) = maybe_sprite else {
                continue;
            };
            if sprite.studio_rgba_fallback.is_some() {
                continue;
            }
            let need_tiles = crate::gba_ppu::GbaSpriteDim::S64x64.tile_count_4bpp() as u16;
            if out.len() >= 60 || *next_obj_tile + need_tiles > 1024 {
                break;
            }
            let sx = (sprite.center.0 - 32) as i16;
            let sy = (sprite.center.1 - 32) as i16;
            let owner_id = 0xFFF0 | slot_idx;
            let key = 0x7000_0000_0000_0000u64
                ^ ((Arc::as_ptr(&sprite.tiles_4bpp) as *const u8 as usize as u64) << 12)
                ^ key_salt;
            if let Some(unfaded_palette) = lookup_cached(need_tiles, key) {
                let mut palette = [0u16; 16];
                for idx in 1..16 {
                    palette[idx] = fade_obj_bgr555(crate::gba_ppu::bgr555_to_rgba(unfaded_palette[idx]));
                }
                out.push(crate::gba_ppu::GbaHwSprite {
                    x: sx,
                    y: sy,
                    priority: 0,
                    dim: crate::gba_ppu::GbaSpriteDim::S64x64,
                    cache_key: key,
                    owner_id,
                    palette,
                    unfaded_palette,
                    tiles_4bpp: Vec::new(),
                    affine: None,
                });
                *next_obj_tile += need_tiles;
                continue;
            }
            let mut unfaded_palette = [0u16; 16];
            let mut palette = [0u16; 16];
            for idx in 1..16 {
                let rgba = rgb555_to_rgba(sprite.palette_rgb555[idx]);
                unfaded_palette[idx] = crate::gba_ppu::rgba_to_bgr555(rgba);
                palette[idx] = fade_obj_bgr555(rgba);
            }
            let mut tiles_4bpp = Vec::with_capacity(1024);
            for chunk in sprite.tiles_4bpp.chunks_exact(2) {
                tiles_4bpp.push(u16::from_le_bytes([chunk[0], chunk[1]]));
            }
            out.push(crate::gba_ppu::GbaHwSprite {
                x: sx,
                y: sy,
                priority: 0,
                dim: crate::gba_ppu::GbaSpriteDim::S64x64,
                cache_key: key,
                owner_id,
                palette,
                unfaded_palette,
                tiles_4bpp,
                affine: None,
            });
            *next_obj_tile += need_tiles;
        }
    }

    pub(super) fn visible_sprite_screen_pos(&self, slot: usize) -> Option<(i32, i32)> {
        let sp = self.pictures.get(slot)?.visible_sprite.as_ref()?;
        if sp.studio_rgba_fallback.is_some() {
            return None;
        }
        Some((sp.center.0 - 32, sp.center.1 - 32))
    }

    pub(super) fn gba_static_key(&self) -> u64 {
        let mut h = 0u64;
        for (i, p) in self.pictures.iter().enumerate() {
            let sp = p.visible_sprite.as_ref().map_or(0usize, |s| Arc::as_ptr(s) as usize);
            let wn = p.visible_window.as_ref().map_or(0usize, |w| Arc::as_ptr(w) as usize);
            h = h.rotate_left(13) ^ ((sp as u64).wrapping_mul(0x517C_C1B7)) ^ (wn as u64) ^ (i as u64);
        }
        h
    }
}

/// Pack linear high-nibble-first 64×64 4bpp raster (`script_menu_gen::*_FOSSIL_TILES`)
/// into 64 GBA 8×8 4bpp OBJ tiles (low nibble = left pixel) directly on the heap (`0 B` 2 KiB stack arrays).
#[inline(never)]
fn pack_fossil_4bpp_tiles_arc(linear: &[u8]) -> Arc<[u8]> {
    let mut out = vec![0u8; 2048];
    for ty in 0..8usize {
        for tx in 0..8usize {
            let tile_idx = ty * 8 + tx;
            for row in 0..8usize {
                let y = ty * 8 + row;
                for pair in 0..4usize {
                    let src = y * 32 + tx * 4 + pair;
                    out[tile_idx * 32 + row * 4 + pair] = linear[src].rotate_left(4);
                }
            }
        }
    }
    Arc::from(out)
}

#[inline]
fn write_4bpp_64x64_pixel(tiles: &mut [u8], px_idx: usize, idx: u8) {
    let x = px_idx & 63;
    let y = px_idx >> 6;
    let tile_idx = ((y >> 3) << 3) | (x >> 3);
    let dst = (tile_idx << 5) | ((y & 7) << 2) | ((x & 7) >> 1);
    let nib = idx & 0x0F;
    if (x & 1) == 0 {
        tiles[dst] = (tiles[dst] & 0xF0) | nib;
    } else {
        tiles[dst] = (tiles[dst] & 0x0F) | (nib << 4);
    }
}

/// Pack a 64×64 RGBA front sprite into 64 GBA 8×8 4bpp OBJ tiles + 16-entry
/// RGB555 palette (index 0 transparent) directly into a heap `Arc<[u8]>` (`2048` bytes)
/// without multi-KiB stack temporaries.
#[inline(never)]
fn pack_rgba_64x64_to_4bpp_arc(
    rgba: &[u8],
    preserve_exact_8bit: bool,
) -> (Arc<[u8]>, [u16; 16], Option<Arc<[u8]>>) {
    let mut palette = [0u16; 16];
    let mut used = 1usize; // 0 reserved for transparent key
    let mut tiles = vec![0u8; 2048];
    let mut overflow = false;

    for (px_idx, px) in rgba.chunks_exact(4).take(64 * 64).enumerate() {
        if px[3] == 0 {
            continue;
        }
        let c5 = rgb_to_rgb555([px[0], px[1], px[2]]);
        if preserve_exact_8bit {
            let expanded = rgb555_to_rgba(c5);
            if [expanded.r, expanded.g, expanded.b] != [px[0], px[1], px[2]] {
                overflow = true;
                break;
            }
        }
        let idx = if let Some(pos) = palette[1..used].iter().position(|&w| w == c5) {
            (pos + 1) as u8
        } else if used < 16 {
            let slot = used as u8;
            palette[used] = c5;
            used += 1;
            slot
        } else {
            overflow = true;
            break;
        };
        write_4bpp_64x64_pixel(&mut tiles, px_idx, idx);
    }

    if overflow {
        tiles.fill(0);
    }
    let tiles_arc: Arc<[u8]> = Arc::from(tiles);
    let fallback = overflow.then(|| Arc::from(rgba));
    (tiles_arc, palette, fallback)
}

/// Single-pass streaming `PackedRgba` -> heap `Arc<[u8]>` (`2048` bytes) 64 GBA 8×8 4bpp OBJ tiles +
/// 16-entry RGB555 palette (`0 B` multi-KiB stack buffers!).
#[inline(never)]
fn pack_packed_rgba_64x64_to_4bpp_arc(
    packed: &firered_data::packed_rgba::PackedRgba,
) -> Option<(Arc<[u8]>, [u16; 16])> {
    if let Some((src4, pal64)) = packed.mode_4bpp_raw() {
        if src4.len() >= 2048 {
            let mut palette = [0u16; 16];
            let mut used = 1usize;
            let mut slot_map = [0u8; 16];
            for ci in 0..16usize {
                let po = ci * 4;
                if pal64[po + 3] == 0 {
                    slot_map[ci] = 0;
                    continue;
                }
                let c5 = rgb_to_rgb555([pal64[po], pal64[po + 1], pal64[po + 2]]);
                if let Some(pos) = palette[1..used].iter().position(|&w| w == c5) {
                    slot_map[ci] = (pos + 1) as u8;
                } else if used < 16 {
                    let slot = used as u8;
                    palette[used] = c5;
                    used += 1;
                    slot_map[ci] = slot;
                } else {
                    return None;
                }
            }
            let mut tiles = vec![0u8; 2048];
            for ty in 0..8usize {
                for tx in 0..8usize {
                    let dst_tile = (ty * 8 + tx) * 32;
                    for row in 0..8usize {
                        let src_row = (ty * 8 + row) * 32 + tx * 4;
                        let dst_row = dst_tile + row * 4;
                        for pair in 0..4usize {
                            let b = src4[src_row + pair];
                            let left = slot_map[(b >> 4) as usize];
                            let right = slot_map[(b & 0x0F) as usize];
                            tiles[dst_row + pair] = left | (right << 4);
                        }
                    }
                }
            }
            return Some((Arc::from(tiles), palette));
        }
    }
    let mut palette = [0u16; 16];
    let mut used = 1usize;
    let mut tiles = vec![0u8; 2048];
    let mut overflow = false;
    packed.for_each_rgba(|px_idx, px| {
        if overflow || px_idx >= 64 * 64 || px[3] == 0 {
            return;
        }
        let c5 = rgb_to_rgb555([px[0], px[1], px[2]]);
        let idx = if let Some(pos) = palette[1..used].iter().position(|&w| w == c5) {
            (pos + 1) as u8
        } else if used < 16 {
            let slot = used as u8;
            palette[used] = c5;
            used += 1;
            slot
        } else {
            overflow = true;
            return;
        };
        write_4bpp_64x64_pixel(&mut tiles, px_idx, idx);
    });
    if overflow {
        return None;
    }
    Some((Arc::from(tiles), palette))
}

#[inline(never)]
fn build_native_window_arc(
    window_id: u8,
    species: String,
    x: u16,
    y: u16,
    frame_type: u8,
) -> Arc<Window> {
    Arc::new(build_native_window(window_id, species, x, y, frame_type))
}

fn build_native_window(
    window_id: u8,
    species: String,
    x: u16,
    y: u16,
    frame_type: u8,
) -> Window {
    let frame = (frame_type % 10) as usize;
    let border_tiles_4bpp = *firered_data::text_window_native::user_frame(frame as u8);
    let raw_pal = &firered_data::text_window_gen::USER_FRAME_PALETTES[frame];
    let mut border_palette_rgb555 = [0u16; 16];
    for (i, rgb) in raw_pal.iter().enumerate() {
        border_palette_rgb555[i] = rgb_to_rgb555(*rgb);
    }
    let mut interior_palette_rgb555 = [0u16; 16];
    interior_palette_rgb555[1] = RGB555_WHITE;

    let interior_tiles_4bpp = &PIC_INTERIOR_TILES_4BPP;
    let base_block = PIC_WINDOW_BASE_BLOCK + u16::from(window_id) * 64;
    let border_pal_bits = u16::from(STD_WINDOW_PALETTE_NUM) << 12;
    let interior_pal_bits = u16::from(PIC_WINDOW_PALETTE_NUM) << 12;

    let mut tilemap_entries = [0u16; 100];
    for row in 0..10usize {
        for col in 0..10usize {
            let entry = match (row, col) {
                (0, 0) => border_pal_bits | (STD_WINDOW_BASE_TILE_NUM + 0),
                (0, 9) => border_pal_bits | (STD_WINDOW_BASE_TILE_NUM + 2),
                (9, 0) => border_pal_bits | (STD_WINDOW_BASE_TILE_NUM + 6),
                (9, 9) => border_pal_bits | (STD_WINDOW_BASE_TILE_NUM + 8),
                (0, _) => border_pal_bits | (STD_WINDOW_BASE_TILE_NUM + 1),
                (9, _) => border_pal_bits | (STD_WINDOW_BASE_TILE_NUM + 7),
                (_, 0) => border_pal_bits | (STD_WINDOW_BASE_TILE_NUM + 3),
                (_, 9) => border_pal_bits | (STD_WINDOW_BASE_TILE_NUM + 5),
                (r, c) => {
                    let idx = ((r - 1) * 8 + (c - 1)) as u16;
                    interior_pal_bits | (base_block + idx)
                }
            };
            tilemap_entries[row * 10 + col] = entry;
        }
    }

    let left = (x as u8).wrapping_add(1);
    let top = (y as u8).wrapping_add(1);
    Window {
        window_id,
        description: (species, i32::from(x), i32::from(y)),
        origin: (i32::from(left) * 8 - 8, i32::from(top) * 8 - 8),
        tilemap_left: left,
        tilemap_top: top,
        base_block,
        border_tiles_4bpp,
        interior_tiles_4bpp,
        tilemap_entries,
        border_palette_rgb555,
        interior_palette_rgb555,
    }
}

impl FieldPictures {
    #[cfg(test)]
    pub(super) fn mon(&self) -> Option<&(String, i32, i32)> {
        self.pictures[0].window.as_ref().map(|w| &w.description)
    }

    #[cfg(test)]
    pub(super) fn visible_mon(&self) -> Option<&(String, i32, i32)> {
        self.pictures[0].visible_sprite.as_ref()?;
        self.pictures[0]
            .visible_window
            .as_ref()
            .map(|w| &w.description)
    }

    #[cfg(test)]
    pub(super) fn fossil(&self) -> Option<(&str, i32, i32)> {
        self.pictures[1]
            .window
            .as_ref()
            .map(|w| (w.description.0.as_str(), w.description.1, w.description.2))
    }

    fn allocate_obj_palette(&mut self, tag: Option<u16>, palette: &[u16; 16]) -> u8 {
        let slot = match tag {
            None => usize::from(FOSSIL_PIC_PAL_NUM),
            Some(t) => {
                if let Some(existing) = self.obj_palette_tags.iter().position(|&s| s == Some(t)) {
                    existing
                } else {
                    let pos = (0..16usize)
                        .find(|&i| i != usize::from(FOSSIL_PIC_PAL_NUM) && self.obj_palette_tags[i].is_none())
                        .unwrap_or(0);
                    self.obj_palette_tags[pos] = Some(t);
                    pos
                }
            }
        };
        let pltt = self
            .pltt
            .get_or_insert_with(|| Box::new(FieldPicturePalettes::default()));
        pltt.cpu_obj_pltt[slot] = *palette;
        slot as u8
    }

    fn free_obj_palette(&mut self, tag: Option<u16>) {
        let Some(t) = tag else {
            return;
        };
        for slot in &mut self.obj_palette_tags {
            if *slot == Some(t) {
                *slot = None;
            }
        }
    }

    fn write_window_to_bg0(&mut self, w: &Window) {
        let pltt = self
            .pltt
            .get_or_insert_with(|| Box::new(FieldPicturePalettes::default()));
        pltt.cpu_bg_pltt_14 = w.border_palette_rgb555;
        pltt.cpu_bg_pltt_15 = w.interior_palette_rgb555;
        #[cfg(test)]
        {
            let x0 = w.tilemap_left.wrapping_sub(1);
            let y0 = w.tilemap_top.wrapping_sub(1);
            for r in 0..10u8 {
                let ty = usize::from(y0.wrapping_add(r) & 31);
                for c in 0..10u8 {
                    let tx = usize::from(x0.wrapping_add(c) & 31);
                    self.cpu_bg0_map[ty * 32 + tx] =
                        w.tilemap_entries[usize::from(r) * 10 + usize::from(c)];
                }
            }
        }
        self.bg0_copy_scheduled = true;
    }

    fn clear_window_from_bg0(&mut self, _w: &Window) {
        #[cfg(test)]
        {
            let x0 = _w.tilemap_left.wrapping_sub(1);
            let y0 = _w.tilemap_top.wrapping_sub(1);
            for r in 0..10u8 {
                let ty = usize::from(y0.wrapping_add(r) & 31);
                for c in 0..10u8 {
                    let tx = usize::from(x0.wrapping_add(c) & 31);
                    self.cpu_bg0_map[ty * 32 + tx] = 0;
                }
            }
        }
        self.bg0_copy_scheduled = true;
    }

    pub(super) fn build_oam(&mut self) {
        for pic in &mut self.pictures {
            pic.oam_pending = Some(pic.sprite.clone());
        }
    }

    pub(super) fn vblank(&mut self) {
        if let Some(pltt) = self.pltt.as_mut() {
            pltt.published_obj_pltt = pltt.cpu_obj_pltt;
        }
        if self.bg0_copy_scheduled {
            #[cfg(test)]
            {
                self.vram_bg0_map = self.cpu_bg0_map;
            }
            if let Some(pltt) = self.pltt.as_mut() {
                pltt.published_bg_pltt_14 = pltt.cpu_bg_pltt_14;
                pltt.published_bg_pltt_15 = pltt.cpu_bg_pltt_15;
            }
            self.bg0_copy_scheduled = false;
        }
        for pic in &mut self.pictures {
            if let Some(oam) = pic.oam_pending.take() {
                pic.visible_sprite = oam;
            }
            if let Some(map) = pic.map_pending.take() {
                pic.visible_window = map;
            }
        }
    }

    #[allow(dead_code)]
    pub(super) fn draw(&self, fb: &mut FrameBuffer) {
        self.draw_bg(fb);
        self.draw_obj(fb);
    }

    /// Composite published 4bpp BG0 window tiles and RGB555 palettes 14/15.
    pub(super) fn draw_bg(&self, fb: &mut FrameBuffer) {
        for pic in &self.pictures {
            let Some(window) = &pic.visible_window else {
                continue;
            };
            for r in 0..10usize {
                for c in 0..10usize {
                    let entry = window.tilemap_entries[r * 10 + c];
                    let tile_num = entry & 0x03FF;
                    let pal_num = (entry >> 12) as u8;
                    let (tile_bytes, pal): (&[u8; 32], &[u16; 16]) =
                        if (STD_WINDOW_BASE_TILE_NUM..STD_WINDOW_BASE_TILE_NUM + 9)
                            .contains(&tile_num)
                        {
                            let idx = usize::from(tile_num - STD_WINDOW_BASE_TILE_NUM);
                            let slice: &[u8; 32] = window.border_tiles_4bpp[idx * 32..idx * 32 + 32]
                                .try_into()
                                .unwrap();
                            let p = if pal_num == STD_WINDOW_PALETTE_NUM {
                                &window.border_palette_rgb555
                            } else {
                                &window.interior_palette_rgb555
                            };
                            (slice, p)
                        } else if (window.base_block..window.base_block + 64).contains(&tile_num) {
                            let idx = usize::from(tile_num - window.base_block);
                            (&window.interior_tiles_4bpp[idx], &window.interior_palette_rgb555)
                        } else {
                            continue;
                        };
                    let base_x = window.origin.0 + (c as i32) * 8;
                    let base_y = window.origin.1 + (r as i32) * 8;
                    for dy in 0..8usize {
                        let py = base_y + dy as i32;
                        if !(0..SCREEN_H).contains(&py) {
                            continue;
                        }
                        for dx in 0..8usize {
                            let px = base_x + dx as i32;
                            if !(0..SCREEN_W).contains(&px) {
                                continue;
                            }
                            let byte = tile_bytes[dy * 4 + dx / 2];
                            let ci = if dx & 1 == 0 { byte & 0x0F } else { byte >> 4 };
                            if ci == 0 {
                                continue;
                            }
                            fb.set_pixel(px as u32, py as u32, rgb555_to_rgba(pal[usize::from(ci)]));
                        }
                    }
                }
            }
        }
    }

    pub(super) fn draw_obj(&self, fb: &mut FrameBuffer) {
        self.draw_obj_faded(fb, |c| c);
    }

    /// Composite published 4bpp 64×64 priority-0 OBJ sprites and RGB555 OBJ
    /// palettes (`Lower sprite IDs win ties` -> paint higher ID first).
    pub(super) fn draw_obj_faded(&self, fb: &mut FrameBuffer, mut map_color: impl FnMut(Rgba) -> Rgba) {
        let mut sprites = self.pictures.each_ref().map(|p| p.visible_sprite.as_ref());
        if sprites[0].zip(sprites[1]).is_some_and(|(a, b)| a.id < b.id) {
            sprites.swap(0, 1);
        }
        for sprite in sprites.into_iter().flatten() {
            let x0 = sprite.center.0 - 32;
            let y0 = sprite.center.1 - 32;
            if let Some(rgba) = &sprite.studio_rgba_fallback {
                for dy in 0..64i32 {
                    let py = y0 + dy;
                    if !(0..SCREEN_H).contains(&py) {
                        continue;
                    }
                    for dx in 0..64i32 {
                        let px = x0 + dx;
                        if !(0..SCREEN_W).contains(&px) {
                            continue;
                        }
                        let o = (dy as usize * 64 + dx as usize) * 4;
                        if rgba[o + 3] == 0 {
                            continue;
                        }
                        let color = map_color(Rgba::new(rgba[o], rgba[o + 1], rgba[o + 2], 255));
                        fb.set_pixel(px as u32, py as u32, color);
                    }
                }
                continue;
            }
            let pal = &sprite.palette_rgb555;
            for ty in 0..8usize {
                for tx in 0..8usize {
                    let tile = &sprite.tiles_4bpp[(ty * 8 + tx) * 32..(ty * 8 + tx + 1) * 32];
                    for row in 0..8usize {
                        let py = y0 + (ty * 8 + row) as i32;
                        if !(0..SCREEN_H).contains(&py) {
                            continue;
                        }
                        for col in 0..8usize {
                            let px = x0 + (tx * 8 + col) as i32;
                            if !(0..SCREEN_W).contains(&px) {
                                continue;
                            }
                            let byte = tile[row * 4 + col / 2];
                            let ci = if col & 1 == 0 { byte & 0x0F } else { byte >> 4 };
                            if ci == 0 {
                                continue;
                            }
                            let color = map_color(rgb555_to_rgba(pal[usize::from(ci)]));
                            fb.set_pixel(px as u32, py as u32, color);
                        }
                    }
                }
            }
        }
    }
}

impl FireRedGame {
    pub(super) fn field_picture_task(&self, kind: Kind) -> Option<u8> {
        self.native_field_tasks
            .pool
            .slots
            .iter()
            .position(|t| t.active && t.function == kind.function())
            .map(|i| i as u8)
    }

    /// ScriptMenu_ShowPokemonPic is silent. ScrCmd_showmonpic owns the cry
    /// even when this service returns FALSE for an already open picture.
    pub(super) fn show_field_mon_picture(&mut self, species: String, x: u8, y: u8) -> bool {
        if self.quest_log_avoid_display() {
            return true;
        }
        if self.field_picture_task(Kind::Mon).is_some() {
            return false;
        }
        let is_studio = self.pokedex.preview_icons_ref().is_some()
            || self
                .pokedex
                .species(&species)
                .and_then(|s| s.front_sprite.as_deref())
                .is_some();
        let tag = self.pokedex.native_species_id(&species).unwrap_or(0xFFFE);
        // CreateMonSprite_PicBox uses otId=0, personality=0x8000, front=TRUE.
        let (tiles, palette, fallback) = if !is_studio {
            if let Some(packed) = self.icons.front_packed(&species, 0x8000) {
                if let Some((t, p)) = pack_packed_rgba_64x64_to_4bpp_arc(packed) {
                    (t, p, None)
                } else {
                    let Some(pixels) = self.icons.front_for(&species, 0x8000) else {
                        self.script_field_runtime_fault(format!(
                            "missing picture sprite for {species}"
                        ));
                        return false;
                    };
                    pack_rgba_64x64_to_4bpp_arc(pixels.as_ref(), false)
                }
            } else {
                let Some(pixels) = self.icons.front_for(&species, 0x8000) else {
                    self.script_field_runtime_fault(format!(
                        "missing picture sprite for {species}"
                    ));
                    return false;
                };
                pack_rgba_64x64_to_4bpp_arc(pixels.as_ref(), false)
            }
        } else {
            let Some(pixels) = self
                .pokedex
                .preview_icons_ref()
                .unwrap_or(&self.icons)
                .front_for(&species, 0x8000)
            else {
                self.script_field_runtime_fault(format!("missing picture sprite for {species}"));
                return false;
            };
            pack_rgba_64x64_to_4bpp_arc(pixels.as_ref(), true)
        };
        self.create_field_picture(
            Kind::Mon,
            species,
            u16::from(x),
            u16::from(y),
            Some(tag),
            tiles,
            palette,
            fallback,
        )
    }

    pub(super) fn open_museum_fossil_picture(&mut self) -> bool {
        if self.quest_log_avoid_display() {
            return true;
        }
        if self.field_picture_task(Kind::Fossil).is_some() {
            return false;
        }
        let species = self.species_token("VAR_0x8004");
        let (raw_tiles, pal_idx) = match species.as_str() {
            "AERODACTYL" => (firered_data::script_menu_gen::AERODACTYL_FOSSIL_TILES, 0),
            "KABUTOPS" => (firered_data::script_menu_gen::KABUTOPS_FOSSIL_TILES, 1),
            _ => return false,
        };
        let raw_pal = &firered_data::script_menu_gen::FOSSIL_PALETTES[pal_idx];
        let mut palette = [0u16; 16];
        for (i, rgb) in raw_pal.iter().enumerate() {
            palette[i] = rgb_to_rgb555(*rgb);
        }
        let tiles = pack_fossil_4bpp_tiles_arc(raw_tiles);
        self.create_field_picture(
            Kind::Fossil,
            species,
            self.vars.get("VAR_0x8005"),
            self.vars.get("VAR_0x8006"),
            None,
            tiles,
            palette,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn create_field_picture(
        &mut self,
        kind: Kind,
        species: String,
        x: u16,
        y: u16,
        palette_tag: Option<u16>,
        tiles_4bpp: Arc<[u8]>,
        palette_rgb555: [u16; 16],
        studio_rgba_fallback: Option<Arc<[u8]>>,
    ) -> bool {
        if self.native_field_tasks.pool.slots.iter().all(|t| t.active) {
            self.script_field_runtime_fault("picture task pool exhausted".into());
            return false;
        }
        let Some(id) = self.allocate_field_sprite(FieldSpriteOwner::Picture(kind), false) else {
            self.script_field_runtime_fault("picture sprite pool exhausted".into());
            return false;
        };
        let palette_num = self
            .field_pictures
            .allocate_obj_palette(palette_tag, &palette_rgb555);
        #[cfg(test)]
        self.field_pictures.events.push("S+");
        let task = self.native_field_tasks.pool.create(kind.function(), 80);
        #[cfg(test)]
        self.field_pictures.events.push("T+");
        let window_id = kind.index() as u8;
        let data = &mut self.native_field_tasks.pool.slots[usize::from(task)].data;
        if kind == Kind::Mon {
            data[1] = self.pokedex.native_species_id(&species).unwrap_or(0) as i16;
        }
        data[2] = i16::from(id);
        data[5] = i16::from(window_id);
        let window = build_native_window_arc(window_id, species, x, y, self.frame_type);
        self.field_pictures.write_window_to_bg0(&window);
        let pic = &mut self.field_pictures.pictures[kind.index()];
        pic.sprite = Some(Arc::new(Sprite {
            id,
            center: (
                i32::from(x.wrapping_mul(8).wrapping_add(40) as i16),
                i32::from(y.wrapping_mul(8).wrapping_add(40) as i16),
            ),
            palette_num,
            palette_tag,
            tiles_4bpp,
            palette_rgb555,
            studio_rgba_fallback,
        }));
        pic.window = Some(window.clone());
        pic.map_pending = Some(Some(window));
        #[cfg(test)]
        self.field_pictures.events.push("W+");
        true
    }

    /// HidePokemonPic/CloseMuseumFossilPic increment, rather than assign,
    /// tState. An early or repeated hide retains the source's behavior.
    pub(super) fn hide_field_picture(&mut self, kind: Kind) -> bool {
        let Some(id) = self.field_picture_task(kind) else {
            return false;
        };
        let state = &mut self.native_field_tasks.pool.slots[usize::from(id)].data[0];
        *state = state.wrapping_add(1);
        true
    }

    pub(super) fn run_field_picture_task(&mut self, id: u8, kind: Kind) {
        match self.native_field_tasks.pool.slots[usize::from(id)].data[0] {
            0 => self.native_field_tasks.pool.slots[usize::from(id)].data[0] = 1,
            2 => {
                self.free_field_picture_sprite(kind);
                self.native_field_tasks.pool.slots[usize::from(id)].data[0] = 3;
            }
            3 => {
                self.remove_field_picture_window(kind);
                self.native_field_tasks.pool.destroy(id);
                #[cfg(test)]
                self.field_pictures.events.push("T-");
            }
            _ => {}
        }
    }

    fn free_field_picture_sprite(&mut self, kind: Kind) {
        if let Some(sprite) = self.field_pictures.pictures[kind.index()].sprite.take() {
            self.field_pictures.free_obj_palette(sprite.palette_tag);
            let slot = &mut self.field_sprite_slots[usize::from(sprite.id)];
            if *slot == Some(FieldSpriteOwner::Picture(kind)) {
                *slot = None;
            }
            #[cfg(test)]
            self.field_pictures.events.push("S-");
        }
    }

    fn remove_field_picture_window(&mut self, kind: Kind) {
        let removed = self.field_pictures.pictures[kind.index()].window.take();
        if let Some(w) = &removed {
            self.field_pictures.clear_window_from_bg0(w);
        }
        self.field_pictures.pictures[kind.index()].map_pending = Some(None);
        #[cfg(test)]
        self.field_pictures.events.push("W-");
    }

    /// PicboxCancel only owns the normal mon task; a museum fossil is a
    /// distinct task and is not cancelled by this special.
    pub(super) fn cancel_field_mon_picture(&mut self) {
        let Some(id) = self.field_picture_task(Kind::Mon) else {
            return;
        };
        let state = self.native_field_tasks.pool.slots[usize::from(id)].data[0];
        if (0..=2).contains(&state) {
            self.free_field_picture_sprite(Kind::Mon);
        }
        if (0..=3).contains(&state) {
            self.remove_field_picture_window(Kind::Mon);
            self.native_field_tasks.pool.destroy(id);
            #[cfg(test)]
            self.field_pictures.events.push("T-");
        }
    }

    pub(super) fn abort_field_picture_display(&mut self) {
        for kind in [Kind::Mon, Kind::Fossil] {
            if self
                .field_picture_task(kind)
                .is_some_and(|id| self.native_field_tasks.pool.slots[usize::from(id)].data[0] < 2)
            {
                self.free_field_picture_sprite(kind);
            }
        }
    }

    pub(super) fn reset_field_picture_windows(&mut self) {
        self.reset_field_picture_sprites();
        *self.field_pictures = FieldPictures::default();
    }

    pub(super) fn reset_field_picture_sprites(&mut self) {
        for kind in [Kind::Mon, Kind::Fossil] {
            self.free_field_picture_sprite(kind);
        }
    }
}

#[cfg(test)]
#[path = "field_picture_tests.rs"]
mod tests;
