//! Lossless compile-time indexed + PackBits RLE RGBA asset tables.
//!
//! `build.rs` packs RGBA8888 assets on disk into exact 4bpp/8bpp RGBA palettes
//! plus optional byte-level PackBits RLE streams in `$OUT_DIR`, keeping every
//! asset in `firered/assets/` untouched for Studio while cutting `.rodata` and
//! `.wasm` size by ~34 MiB with zero pixel difference.

use std::ops::{Deref, Index};
use std::slice::SliceIndex;
use std::sync::OnceLock;

pub(crate) const MODE_RAW: u8 = 0;
pub(crate) const MODE_4BPP: u8 = 1;
pub(crate) const MODE_4BPP_RLE: u8 = 2;
pub(crate) const MODE_8BPP: u8 = 3;
pub(crate) const MODE_8BPP_RLE: u8 = 4;

static PACKED_BLOB: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/packed_rgba.blob"));
static PACKED_PALS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/packed_rgba_pals.blob"));
static SPRITE_BLOB: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/packed_sprites.blob"));
static SPRITE_PALS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/packed_sprite_pals.blob"));

#[inline]
pub(crate) fn sprite_blob() -> &'static [u8] {
    SPRITE_BLOB
}

#[inline]
pub(crate) fn sprite_palettes() -> &'static [u8] {
    SPRITE_PALS
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct PackedSpriteDesc {
    pub width: u16,
    pub height: u16,
    pub pal_off: u32,
    pub data_off: u32,
    pub bpp: u8,
}

pub struct PackedRgba {
    raw_pixels: u32,
    pal_off: u32,
    data_off: u32,
    data_len: u32,
    mode: u8,
    decoded: OnceLock<Box<[u8]>>,
}

impl PackedRgba {
    pub const fn new(
        raw_pixels: u32,
        pal_off: u32,
        data_off: u32,
        data_len: u32,
        mode: u8,
    ) -> Self {
        Self {
            raw_pixels,
            pal_off,
            data_off,
            data_len,
            mode,
            decoded: OnceLock::new(),
        }
    }

    #[inline]
    pub fn as_slice(&self) -> &[u8] {
        if self.mode == MODE_RAW {
            let start = self.data_off as usize;
            return &PACKED_BLOB[start..start + self.data_len as usize];
        }
        self.decoded.get_or_init(|| self.decode())
    }

    #[inline]
    pub fn as_static_slice(&'static self) -> &'static [u8] {
        if self.mode == MODE_RAW {
            let start = self.data_off as usize;
            return &PACKED_BLOB[start..start + self.data_len as usize];
        }
        self.decoded.get_or_init(|| self.decode())
    }

    #[cold]
    fn decode(&self) -> Box<[u8]> {
        let total_px = self.raw_pixels as usize;
        let mut out = vec![0u8; total_px * 4];
        let pal = &PACKED_PALS[self.pal_off as usize..];
        let src = &PACKED_BLOB[self.data_off as usize..self.data_off as usize + self.data_len as usize];
        match self.mode {
            MODE_4BPP => {
                let mut dst = 0usize;
                for (i, &b) in src.iter().enumerate() {
                    let p0 = ((b >> 4) as usize) * 4;
                    out[dst..dst + 4].copy_from_slice(&pal[p0..p0 + 4]);
                    dst += 4;
                    if i * 2 + 1 < total_px {
                        let p1 = ((b & 0xF) as usize) * 4;
                        out[dst..dst + 4].copy_from_slice(&pal[p1..p1 + 4]);
                        dst += 4;
                    }
                }
            }
            MODE_4BPP_RLE => {
                let mut si = 0usize;
                let mut px_written = 0usize;
                let mut emit_byte = |b: u8| {
                    if px_written < total_px {
                        let p0 = ((b >> 4) as usize) * 4;
                        let dst0 = px_written * 4;
                        out[dst0..dst0 + 4].copy_from_slice(&pal[p0..p0 + 4]);
                        px_written += 1;
                    }
                    if px_written < total_px {
                        let p1 = ((b & 0xF) as usize) * 4;
                        let dst1 = px_written * 4;
                        out[dst1..dst1 + 4].copy_from_slice(&pal[p1..p1 + 4]);
                        px_written += 1;
                    }
                };
                while si < src.len() {
                    let ctrl = src[si];
                    si += 1;
                    if ctrl < 128 {
                        let count = ctrl as usize + 1;
                        for &b in &src[si..si + count] {
                            emit_byte(b);
                        }
                        si += count;
                    } else {
                        let count = (ctrl - 128) as usize + 3;
                        let val = src[si];
                        si += 1;
                        for _ in 0..count {
                            emit_byte(val);
                        }
                    }
                }
                debug_assert_eq!(px_written, total_px);
            }
            MODE_8BPP => {
                for (dst, &idx) in out.chunks_exact_mut(4).zip(src.iter()) {
                    let p = (idx as usize) * 4;
                    dst.copy_from_slice(&pal[p..p + 4]);
                }
            }
            MODE_8BPP_RLE => {
                let mut si = 0usize;
                let mut dst = 0usize;
                while si < src.len() {
                    let ctrl = src[si];
                    si += 1;
                    if ctrl < 128 {
                        let count = ctrl as usize + 1;
                        for &idx in &src[si..si + count] {
                            let p = (idx as usize) * 4;
                            out[dst..dst + 4].copy_from_slice(&pal[p..p + 4]);
                            dst += 4;
                        }
                        si += count;
                    } else {
                        let count = (ctrl - 128) as usize + 3;
                        let p = (src[si] as usize) * 4;
                        si += 1;
                        let color = [pal[p], pal[p + 1], pal[p + 2], pal[p + 3]];
                        for _ in 0..count {
                            out[dst..dst + 4].copy_from_slice(&color);
                            dst += 4;
                        }
                    }
                }
                debug_assert_eq!(dst, total_px * 4);
            }
            _ => unreachable!("unknown PackedRgba mode"),
        }
        out.into_boxed_slice()
    }
}

impl Deref for PackedRgba {
    type Target = [u8];
    #[inline]
    fn deref(&self) -> &[u8] {
        self.as_slice()
    }
}

impl<I: SliceIndex<[u8]>> Index<I> for PackedRgba {
    type Output = I::Output;
    #[inline]
    fn index(&self, index: I) -> &Self::Output {
        Index::index(self.as_slice(), index)
    }
}

include!(concat!(env!("OUT_DIR"), "/static_packed_rgba.rs"));
