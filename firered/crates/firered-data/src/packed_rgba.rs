//! Lossless compile-time indexed + PackBits RLE RGBA asset tables.
//!
//! `build.rs` packs RGBA8888 assets on disk into exact 4bpp/8bpp RGBA palettes
//! plus optional byte-level PackBits RLE streams in `$OUT_DIR`, keeping every
//! asset in `firered/assets/` untouched for Studio while cutting `.rodata` and
//! `.wasm` size by ~34 MiB with zero pixel difference.
//!
//! `PackedRgba` itself contains zero interior mutability (`Copy`), ensuring all
//! static `PackedRgba` arrays reside in ROM `.rodata` (`0 B` EWRAM `.data`).

use std::ops::{Deref, Index};
use std::slice::SliceIndex;

pub(crate) const MODE_RAW: u8 = 0;
pub(crate) const MODE_4BPP: u8 = 1;
pub(crate) const MODE_4BPP_RLE: u8 = 2;
pub(crate) const MODE_8BPP: u8 = 3;
pub(crate) const MODE_8BPP_RLE: u8 = 4;

#[repr(C, align(4))]
struct Aligned4<T: ?Sized>(T);

static PACKED_BLOB_ALIGNED: &Aligned4<[u8]> =
    &Aligned4(*include_bytes!(concat!(env!("OUT_DIR"), "/packed_rgba.blob")));
static PACKED_PALS_ALIGNED: &Aligned4<[u8]> =
    &Aligned4(*include_bytes!(concat!(env!("OUT_DIR"), "/packed_rgba_pals.blob")));
static SPRITE_BLOB_ALIGNED: &Aligned4<[u8]> =
    &Aligned4(*include_bytes!(concat!(env!("OUT_DIR"), "/packed_sprites.blob")));
static SPRITE_PALS_ALIGNED: &Aligned4<[u8]> =
    &Aligned4(*include_bytes!(concat!(env!("OUT_DIR"), "/packed_sprite_pals.blob")));

static PACKED_BLOB: &[u8] = &PACKED_BLOB_ALIGNED.0;
static PACKED_PALS: &[u8] = &PACKED_PALS_ALIGNED.0;
static SPRITE_BLOB: &[u8] = &SPRITE_BLOB_ALIGNED.0;
static SPRITE_PALS: &[u8] = &SPRITE_PALS_ALIGNED.0;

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

#[derive(Clone, Copy, Debug)]
pub struct PackedRgba {
    raw_pixels: u32,
    pal_off: u32,
    data_off: u32,
    data_len: u32,
    mode: u8,
}

#[cfg(not(target_os = "none"))]
fn lookup_or_decode_cached(desc: &PackedRgba) -> &'static [u8] {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    type Key = (u32, u32, u8);
    static CACHE: OnceLock<Mutex<HashMap<Key, &'static [u8]>>> = OnceLock::new();
    let map = CACHE.get_or_init(|| Mutex::new(HashMap::with_capacity(256)));
    let key = (desc.data_off, desc.pal_off, desc.mode);
    {
        let guard = map.lock().unwrap();
        if let Some(&slice) = guard.get(&key) {
            return slice;
        }
    }
    let decoded: &'static [u8] = Box::leak(desc.decode());
    let mut guard = map.lock().unwrap();
    *guard.entry(key).or_insert(decoded)
}

#[cfg(target_os = "none")]
struct GbaDecodeRing {
    slots: [Option<((u32, u32, u8), Box<[u8]>)>; 1],
    next: usize,
    large_key: (u32, u32, u8),
    large_buf: Option<Box<[u8]>>,
}

#[cfg(target_os = "none")]
struct SyncGbaDecodeRing(core::cell::UnsafeCell<GbaDecodeRing>);
#[cfg(target_os = "none")]
unsafe impl Sync for SyncGbaDecodeRing {}

#[cfg(target_os = "none")]
static GBA_DECODE_RING: SyncGbaDecodeRing = SyncGbaDecodeRing(core::cell::UnsafeCell::new(
    GbaDecodeRing {
        slots: [None],
        next: 0,
        large_key: (u32::MAX, u32::MAX, u8::MAX),
        large_buf: None,
    },
));

/// Reclaim any cached `PackedRgba` decode buffer on bare-metal GBA (e.g. upon returning to Mode 0).
pub fn release_gba_decode_ring() {
    #[cfg(target_os = "none")]
    unsafe {
        let ring = &mut *GBA_DECODE_RING.0.get();
        ring.slots = [None];
        ring.large_key = (u32::MAX, u32::MAX, u8::MAX);
        ring.large_buf = None;
    }
}

/// Reclaim only oversized (`> 24 KiB`) decode buffers while keeping the small portrait/sprite slot warm.
pub fn release_gba_large_decode_buf() {
    #[cfg(target_os = "none")]
    unsafe {
        let ring = &mut *GBA_DECODE_RING.0.get();
        ring.large_key = (u32::MAX, u32::MAX, u8::MAX);
        ring.large_buf = None;
    }
}

#[cfg(target_os = "none")]
fn lookup_or_decode_gba_ring(desc: &PackedRgba) -> &'static [u8] {
    const SLOTS: usize = 1;
    let need_bytes = (desc.raw_pixels as usize) * 4;
    let key = (desc.data_off, desc.pal_off, desc.mode);
    // Safety: GBA bare-metal runtime is strictly single-threaded; ISRs never call `PackedRgba`.
    let ring = unsafe { &mut *GBA_DECODE_RING.0.get() };
    if need_bytes <= 64 * 96 * 4 {
        for slot in ring.slots.iter().flatten() {
            if slot.0 == key && slot.1.len() == need_bytes {
                return unsafe { core::slice::from_raw_parts(slot.1.as_ptr(), slot.1.len()) };
            }
        }
        ring.large_buf = None;
        ring.large_key = (u32::MAX, u32::MAX, u8::MAX);
        let idx = ring.next % SLOTS;
        ring.next = ring.next.wrapping_add(1);
        ring.slots[idx] = None; // Free evicted buffer before allocating!
        ring.slots[idx] = Some((key, desc.decode()));
        let b = &ring.slots[idx].as_ref().unwrap().1;
        unsafe { core::slice::from_raw_parts(b.as_ptr(), b.len()) }
    } else {
        if ring.large_key != key || ring.large_buf.as_ref().is_none_or(|b| b.len() != need_bytes) {
            ring.slots = [None];
            ring.large_buf = None; // Free previous buffer before allocating!
            ring.large_buf = Some(desc.decode());
            ring.large_key = key;
        }
        let b = ring.large_buf.as_ref().unwrap();
        unsafe { core::slice::from_raw_parts(b.as_ptr(), b.len()) }
    }
}

#[cfg_attr(target_os = "none", instruction_set(arm::a32))]
#[cfg_attr(target_os = "none", link_section = ".iwram")]
#[inline(never)]
unsafe fn unpack_4bpp_opaque_iwram_impl(
    src: *const u8,
    lut: *const u32,
    dst: *mut u32,
    total_px: usize,
) {
    let mut si = 0usize;
    let mut di = 0usize;
    while di + 8 <= total_px && (((src as usize) + si) & 3) != 0 {
        let b = unsafe { *src.add(si) };
        unsafe {
            *dst.add(di) = *lut.add((b >> 4) as usize);
            *dst.add(di + 1) = *lut.add((b & 0xF) as usize);
        }
        si += 1;
        di += 2;
    }
    while di + 8 <= total_px {
        let w = unsafe { *(src.add(si) as *const u32) };
        let b0 = (w & 0xFF) as usize;
        let b1 = ((w >> 8) & 0xFF) as usize;
        let b2 = ((w >> 16) & 0xFF) as usize;
        let b3 = (w >> 24) as usize;
        unsafe {
            *dst.add(di) = *lut.add(b0 >> 4);
            *dst.add(di + 1) = *lut.add(b0 & 0xF);
            *dst.add(di + 2) = *lut.add(b1 >> 4);
            *dst.add(di + 3) = *lut.add(b1 & 0xF);
            *dst.add(di + 4) = *lut.add(b2 >> 4);
            *dst.add(di + 5) = *lut.add(b2 & 0xF);
            *dst.add(di + 6) = *lut.add(b3 >> 4);
            *dst.add(di + 7) = *lut.add(b3 & 0xF);
        }
        si += 4;
        di += 8;
    }
    while di < total_px {
        let b = unsafe { *src.add(si) };
        unsafe {
            *dst.add(di) = *lut.add((b >> 4) as usize);
            if di + 1 < total_px {
                *dst.add(di + 1) = *lut.add((b & 0xF) as usize);
            }
        }
        si += 1;
        di += 2;
    }
}

#[cfg_attr(target_os = "none", instruction_set(arm::a32))]
#[cfg_attr(target_os = "none", link_section = ".iwram")]
#[inline(never)]
unsafe fn unpack_8bpp_opaque_rom_impl(
    src: *const u8,
    lut: *const u32,
    dst: *mut u32,
    total_px: usize,
) {
    let mut i = 0usize;
    while i < total_px && (((src as usize) + i) & 3) != 0 {
        unsafe {
            *dst.add(i) = *lut.add(*src.add(i) as usize);
        }
        i += 1;
    }
    while i + 4 <= total_px {
        let w = unsafe { *(src.add(i) as *const u32) };
        unsafe {
            *dst.add(i) = *lut.add((w & 0xFF) as usize);
            *dst.add(i + 1) = *lut.add(((w >> 8) & 0xFF) as usize);
            *dst.add(i + 2) = *lut.add(((w >> 16) & 0xFF) as usize);
            *dst.add(i + 3) = *lut.add((w >> 24) as usize);
        }
        i += 4;
    }
    while i < total_px {
        unsafe {
            *dst.add(i) = *lut.add(*src.add(i) as usize);
        }
        i += 1;
    }
}

#[cfg_attr(target_os = "none", instruction_set(arm::a32))]
#[cfg_attr(target_os = "none", link_section = ".iwram")]
#[cfg_attr(target_os = "none", optimize(size))]
#[inline(never)]
unsafe fn blit_4bpp_contig_span_iwram(
    src_base: *const u8,
    mut src_px: usize,
    lut: *const u32,
    mut dst: *mut u32,
    mut len: usize,
    zero_transparent: bool,
) {
    if (src_px & 1) != 0 && len > 0 {
        let b = unsafe { *src_base.add(src_px >> 1) };
        let c = unsafe { *lut.add((b & 0xF) as usize) };
        if c != 0 {
            unsafe {
                *dst = c;
            }
        }
        src_px += 1;
        dst = unsafe { dst.add(1) };
        len -= 1;
    }
    let mut sp = unsafe { src_base.add(src_px >> 1) };
    while len >= 2 && ((sp as usize) & 3) != 0 {
        let b = unsafe { *sp };
        sp = unsafe { sp.add(1) };
        if !(b == 0 && zero_transparent) {
            let c0 = unsafe { *lut.add((b >> 4) as usize) };
            if c0 != 0 {
                unsafe {
                    *dst = c0;
                }
            }
            let c1 = unsafe { *lut.add((b & 0xF) as usize) };
            if c1 != 0 {
                unsafe {
                    *dst.add(1) = c1;
                }
            }
        }
        dst = unsafe { dst.add(2) };
        len -= 2;
    }
    while len >= 8 {
        let w = unsafe { *(sp as *const u32) };
        sp = unsafe { sp.add(4) };
        if !(w == 0 && zero_transparent) {
            let b0 = (w & 0xFF) as usize;
            let b1 = ((w >> 8) & 0xFF) as usize;
            let b2 = ((w >> 16) & 0xFF) as usize;
            let b3 = (w >> 24) as usize;
            unsafe {
                let c0 = *lut.add(b0 >> 4);
                if c0 != 0 {
                    *dst = c0;
                }
                let c1 = *lut.add(b0 & 0xF);
                if c1 != 0 {
                    *dst.add(1) = c1;
                }
                let c2 = *lut.add(b1 >> 4);
                if c2 != 0 {
                    *dst.add(2) = c2;
                }
                let c3 = *lut.add(b1 & 0xF);
                if c3 != 0 {
                    *dst.add(3) = c3;
                }
                let c4 = *lut.add(b2 >> 4);
                if c4 != 0 {
                    *dst.add(4) = c4;
                }
                let c5 = *lut.add(b2 & 0xF);
                if c5 != 0 {
                    *dst.add(5) = c5;
                }
                let c6 = *lut.add(b3 >> 4);
                if c6 != 0 {
                    *dst.add(6) = c6;
                }
                let c7 = *lut.add(b3 & 0xF);
                if c7 != 0 {
                    *dst.add(7) = c7;
                }
            }
        }
        dst = unsafe { dst.add(8) };
        len -= 8;
    }
    while len >= 2 {
        let b = unsafe { *sp };
        sp = unsafe { sp.add(1) };
        if !(b == 0 && zero_transparent) {
            let c0 = unsafe { *lut.add((b >> 4) as usize) };
            if c0 != 0 {
                unsafe {
                    *dst = c0;
                }
            }
            let c1 = unsafe { *lut.add((b & 0xF) as usize) };
            if c1 != 0 {
                unsafe {
                    *dst.add(1) = c1;
                }
            }
        }
        dst = unsafe { dst.add(2) };
        len -= 2;
    }
    if len == 1 {
        let b = unsafe { *sp };
        let c0 = unsafe { *lut.add((b >> 4) as usize) };
        if c0 != 0 {
            unsafe {
                *dst = c0;
            }
        }
    }
}

#[cfg_attr(target_os = "none", instruction_set(arm::a32))]
#[inline(never)]
unsafe fn blit_8bpp_contig_span_iwram(
    mut sp: *const u8,
    lut: *const u32,
    mut dst: *mut u32,
    mut len: usize,
    zero_transparent: bool,
    all_opaque: bool,
) {
    if all_opaque {
        unsafe {
            unpack_8bpp_opaque_rom_impl(sp, lut, dst, len);
        }
        return;
    }
    while len > 0 && ((sp as usize) & 3) != 0 {
        let idx = unsafe { *sp } as usize;
        sp = unsafe { sp.add(1) };
        let c = unsafe { *lut.add(idx) };
        if c != 0 {
            unsafe {
                *dst = c;
            }
        }
        dst = unsafe { dst.add(1) };
        len -= 1;
    }
    while len >= 4 {
        let w = unsafe { *(sp as *const u32) };
        sp = unsafe { sp.add(4) };
        if !(w == 0 && zero_transparent) {
            unsafe {
                let c0 = *lut.add((w & 0xFF) as usize);
                if c0 != 0 {
                    *dst = c0;
                }
                let c1 = *lut.add(((w >> 8) & 0xFF) as usize);
                if c1 != 0 {
                    *dst.add(1) = c1;
                }
                let c2 = *lut.add(((w >> 16) & 0xFF) as usize);
                if c2 != 0 {
                    *dst.add(2) = c2;
                }
                let c3 = *lut.add((w >> 24) as usize);
                if c3 != 0 {
                    *dst.add(3) = c3;
                }
            }
        }
        dst = unsafe { dst.add(4) };
        len -= 4;
    }
    while len > 0 {
        let idx = unsafe { *sp } as usize;
        sp = unsafe { sp.add(1) };
        let c = unsafe { *lut.add(idx) };
        if c != 0 {
            unsafe {
                *dst = c;
            }
        }
        dst = unsafe { dst.add(1) };
        len -= 1;
    }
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
        }
    }

    #[inline]
    pub const fn pixel_count(&self) -> usize {
        self.raw_pixels as usize
    }

    /// Direct zero-heap access to the 16-entry RGBA palette (`&'static [u8; 64]`) for `MODE_4BPP` / `MODE_4BPP_RLE`.
    #[inline]
    pub fn palette_64(&self) -> Option<&'static [u8; 64]> {
        if !matches!(self.mode, MODE_4BPP | MODE_4BPP_RLE) {
            return None;
        }
        let p0 = self.pal_off as usize;
        PACKED_PALS.get(p0..p0 + 64)?.try_into().ok()
    }

    /// Direct zero-heap access to `(packed_4bpp_bytes, rgba_palette_64)` when stored as `MODE_4BPP`.
    #[inline]
    pub fn mode_4bpp_raw(&self) -> Option<(&'static [u8], &'static [u8; 64])> {
        if self.mode != MODE_4BPP {
            return None;
        }
        let d0 = self.data_off as usize;
        let p0 = self.pal_off as usize;
        let src = PACKED_BLOB.get(d0..d0 + self.data_len as usize)?;
        let pal: &'static [u8; 64] = PACKED_PALS.get(p0..p0 + 64)?.try_into().ok()?;
        Some((src, pal))
    }

    /// Direct zero-heap access to `(packed_8bpp_bytes, rgba_palette_slice)` when stored as `MODE_8BPP`.
    #[inline]
    pub fn mode_8bpp_raw(&self) -> Option<(&'static [u8], &'static [u8])> {
        if self.mode != MODE_8BPP {
            return None;
        }
        let d0 = self.data_off as usize;
        let p0 = self.pal_off as usize;
        let src = PACKED_BLOB.get(d0..d0 + self.data_len as usize)?;
        let pal = PACKED_PALS.get(p0..)?;
        Some((src, pal))
    }

    /// Decode `MODE_4BPP` or `MODE_4BPP_RLE` packed 4bpp nibble bytes (`(pixel_count + 1) / 2`)
    /// into `out_4bpp` (`0 B` heap!) and return `(decoded_len, rgba_palette_64)`.
    pub fn decode_4bpp_into<'a>(
        &self,
        out_4bpp: &'a mut [u8],
    ) -> Option<(&'a [u8], &'static [u8; 64])> {
        let need = (self.raw_pixels as usize + 1) / 2;
        if out_4bpp.len() < need {
            return None;
        }
        let d0 = self.data_off as usize;
        let p0 = self.pal_off as usize;
        let src = PACKED_BLOB.get(d0..d0 + self.data_len as usize)?;
        let pal: &'static [u8; 64] = PACKED_PALS.get(p0..p0 + 64)?.try_into().ok()?;
        match self.mode {
            MODE_4BPP => {
                out_4bpp[..need].copy_from_slice(src.get(..need)?);
                Some((&out_4bpp[..need], pal))
            }
            MODE_4BPP_RLE => {
                let mut si = 0usize;
                let mut di = 0usize;
                while si < src.len() && di < need {
                    let ctrl = src[si];
                    si += 1;
                    if ctrl < 128 {
                        let count = (ctrl as usize + 1).min(need - di).min(src.len() - si);
                        out_4bpp[di..di + count].copy_from_slice(&src[si..si + count]);
                        si += count;
                        di += count;
                    } else {
                        let val = *src.get(si)?;
                        si += 1;
                        let count = ((ctrl - 128) as usize + 3).min(need - di);
                        out_4bpp[di..di + count].fill(val);
                        di += count;
                    }
                }
                (di == need).then_some((&out_4bpp[..need], pal))
            }
            _ => None,
        }
    }

    /// Decode `MODE_8BPP` or `MODE_8BPP_RLE` indexed bytes starting at `start_px` into `out_8bpp`.
    pub fn decode_8bpp_slice_into<'a>(
        &self,
        start_px: usize,
        out_8bpp: &'a mut [u8],
    ) -> Option<(&'a [u8], &'static [u8])> {
        let total = self.raw_pixels as usize;
        if start_px >= total {
            return None;
        }
        let len = out_8bpp.len().min(total - start_px);
        let end_px = start_px + len;
        let d0 = self.data_off as usize;
        let p0 = self.pal_off as usize;
        let src = PACKED_BLOB.get(d0..d0 + self.data_len as usize)?;
        let pal = PACKED_PALS.get(p0..)?;
        match self.mode {
            MODE_8BPP => {
                out_8bpp[..len].copy_from_slice(src.get(start_px..end_px)?);
                Some((&out_8bpp[..len], pal))
            }
            MODE_8BPP_RLE => {
                let mut si = 0usize;
                let mut pos = 0usize;
                while si < src.len() && pos < end_px {
                    let ctrl = src[si];
                    si += 1;
                    if ctrl < 128 {
                        let count = (ctrl as usize + 1).min(total - pos).min(src.len() - si);
                        let seg_end = pos + count;
                        if seg_end > start_px {
                            let c0 = start_px.max(pos);
                            let c1 = end_px.min(seg_end);
                            out_8bpp[c0 - start_px..c1 - start_px]
                                .copy_from_slice(&src[si + (c0 - pos)..si + (c1 - pos)]);
                        }
                        si += count;
                        pos = seg_end;
                    } else {
                        let val = *src.get(si)?;
                        si += 1;
                        let count = ((ctrl - 128) as usize + 3).min(total - pos);
                        let seg_end = pos + count;
                        if seg_end > start_px {
                            let c0 = start_px.max(pos);
                            let c1 = end_px.min(seg_end);
                            out_8bpp[c0 - start_px..c1 - start_px].fill(val);
                        }
                        pos = seg_end;
                    }
                }
                (pos >= end_px).then_some((&out_8bpp[..len], pal))
            }
            _ => None,
        }
    }

    /// Read one RGBA pixel at `px_idx` (`0..pixel_count()`):
    /// - On bare-metal GBA (`target_os = "none"`), decodes directly from ROM `.rodata` (`0 B` heap!).
    /// - On hosted targets, reads the cached decoded slice.
    #[inline(always)]
    pub fn rgba_at(&self, px_idx: usize) -> [u8; 4] {
        #[cfg(target_os = "none")]
        {
            self.pixel_rgba(px_idx)
        }
        #[cfg(not(target_os = "none"))]
        {
            let s = self.as_static_slice();
            let o = px_idx * 4;
            if o + 3 < s.len() {
                [s[o], s[o + 1], s[o + 2], s[o + 3]]
            } else {
                [0, 0, 0, 0]
            }
        }
    }

    /// Read one little-endian RGBA `u32` (`r | (g << 8) | (b << 16) | (a << 24)`) at `px_idx`:
    /// - On bare-metal GBA (`target_os = "none"`), performs a single 32-bit `LDR` from 4-byte-aligned ROM `.rodata`.
    /// - On hosted targets, reads the cached decoded slice.
    #[inline(always)]
    pub fn rgba_u32_at(&self, px_idx: usize) -> u32 {
        #[cfg(target_os = "none")]
        {
            self.pixel_rgba_u32(px_idx)
        }
        #[cfg(not(target_os = "none"))]
        {
            u32::from_le_bytes(self.rgba_at(px_idx))
        }
    }

    /// Zero-heap O(1) random-access 32-bit pixel read directly from 4-byte-aligned ROM `.rodata`.
    #[inline(always)]
    pub fn pixel_rgba_u32(&self, px_idx: usize) -> u32 {
        if px_idx >= self.raw_pixels as usize {
            return 0;
        }
        // Safety: `build.rs` aligns all `pal_off` and `MODE_RAW` `data_off` spans to 4 bytes
        // inside 4-byte-aligned `PACKED_PALS_ALIGNED` / `PACKED_BLOB_ALIGNED` tables.
        unsafe {
            let src = PACKED_BLOB.as_ptr().add(self.data_off as usize);
            let pal = PACKED_PALS.as_ptr().add(self.pal_off as usize) as *const u32;
            match self.mode {
                MODE_4BPP => {
                    let b = *src.add(px_idx >> 1);
                    let idx = if (px_idx & 1) == 0 { b >> 4 } else { b & 0xF } as usize;
                    *pal.add(idx)
                }
                MODE_8BPP => {
                    let idx = *src.add(px_idx) as usize;
                    *pal.add(idx)
                }
                MODE_RAW => *(src as *const u32).add(px_idx),
                _ => {
                    let s = self.as_slice();
                    let o = px_idx * 4;
                    u32::from_le_bytes([s[o], s[o + 1], s[o + 2], s[o + 3]])
                }
            }
        }
    }

    /// Zero-heap O(1) random-access pixel read directly from ROM `.rodata`
    /// when `mode` is `MODE_RAW`, `MODE_4BPP`, or `MODE_8BPP` (always true on GBA!).
    #[inline(always)]
    pub fn pixel_rgba(&self, px_idx: usize) -> [u8; 4] {
        self.pixel_rgba_u32(px_idx).to_le_bytes()
    }

    /// Decode a horizontal span of `out.len() / 4` RGBA pixels starting at `px_start`
    /// with zero heap allocation when `mode` is non-RLE.
    #[inline]
    pub fn decode_span_rgba(&self, px_start: usize, out: &mut [u8]) {
        let count = out.len() / 4;
        if matches!(self.mode, MODE_RAW | MODE_4BPP | MODE_8BPP) {
            for i in 0..count {
                out[i * 4..i * 4 + 4].copy_from_slice(&self.pixel_rgba(px_start + i));
            }
        } else {
            let s = self.as_slice();
            let start = px_start * 4;
            let end = (start + count * 4).min(s.len());
            if start < end {
                out[..end - start].copy_from_slice(&s[start..end]);
            }
        }
    }

    #[inline]
    pub fn as_slice(&self) -> &[u8] {
        self.as_static_slice()
    }

    #[inline]
    pub fn as_static_slice(&self) -> &'static [u8] {
        if self.mode == MODE_RAW {
            let start = self.data_off as usize;
            return &PACKED_BLOB[start..start + self.data_len as usize];
        }
        #[cfg(not(target_os = "none"))]
        {
            lookup_or_decode_cached(self)
        }
        #[cfg(target_os = "none")]
        {
            lookup_or_decode_gba_ring(self)
        }
    }

    /// Zero-heap ARM32 IWRAM 64x64 affine sprite blitter matching GBA OAM double-size affine sampling.
    /// Prefetches the 2 KiB `MODE_4BPP` sprite sheet into stack IWRAM (`[u32; 512]`) and evaluates
    /// `map_pal` at most 16 times to build the stack LUT.
    #[allow(clippy::too_many_arguments)]
    pub fn blit_affine_64x64_to_fb(
        &self,
        dst_bytes: &mut [u8],
        fb_w: usize,
        y_limit: i32,
        cx: i32,
        cy: i32,
        m: (i32, i32, i32, i32),
        max_v: usize,
        map_pal: impl Fn([u8; 4]) -> u32,
    ) -> bool {
        if self.mode != MODE_4BPP || self.raw_pixels != 64 * 64 || y_limit <= 0 {
            return false;
        }
        if (dst_bytes.as_ptr() as usize & 3) != 0
            || dst_bytes.len() < (y_limit as usize).saturating_mul(fb_w).saturating_mul(4)
        {
            return false;
        }
        let Some((src4, pal64)) = self.mode_4bpp_raw() else {
            return false;
        };
        if src4.len() < 2048 || max_v == 0 {
            return false;
        }
        let dy_min = (-64).max(-cy);
        let dy_max = 64.min(y_limit - cy);
        let dx_min = (-64).max(-cx);
        let dx_max = 64.min(fb_w as i32 - cx);
        if dy_min >= dy_max || dx_min >= dx_max {
            return true;
        }

        let mut lut = [0u32; 16];
        for i in 0..16 {
            let p = i * 4;
            let c = [pal64[p], pal64[p + 1], pal64[p + 2], pal64[p + 3]];
            lut[i] = if c[3] == 0 { 0 } else { map_pal(c) };
        }

        #[cfg_attr(target_os = "none", instruction_set(arm::a32))]
        #[cfg_attr(target_os = "none", link_section = ".iwram")]
        #[inline(never)]
        unsafe fn blit_affine_4bpp_scale_iwram(
            src4: *const u8,
            lut: *const u32,
            dst_u32: *mut u32,
            fb_w: usize,
            cx: i32,
            cy: i32,
            dy_min: i32,
            dy_max: i32,
            dx_min: i32,
            dx_max: i32,
            m0: i32,
            m3: i32,
            max_v: u32,
        ) {
            // Stage only one 32-byte source row (`8` u32 words) in IWRAM stack instead of 2,048 B!
            let mut row_iwram = [0u32; 8];
            let row_ptr = row_iwram.as_mut_ptr() as *mut u8;
            let mut cached_v = i32::MIN;
            let mut dy = dy_min;
            while dy < dy_max {
                let v = ((m3 * dy) >> 8) + 32;
                if (v as u32) < max_v {
                    if v != cached_v {
                        cached_v = v;
                        unsafe {
                            core::ptr::copy_nonoverlapping(
                                src4.add((v as usize) * 32),
                                row_ptr,
                                32,
                            );
                        }
                    }
                    let row_dst = unsafe { dst_u32.add(((cy + dy) as usize) * fb_w) };
                    let mut u_acc = m0 * dx_min + (32 << 8);
                    let mut dx = dx_min;
                    while dx < dx_max {
                        let u = u_acc >> 8;
                        u_acc += m0;
                        if (u as u32) < 64 {
                            let b = unsafe { *row_ptr.add((u as usize) >> 1) };
                            let ci = if (u & 1) == 0 {
                                (b >> 4) as usize
                            } else {
                                (b & 0xF) as usize
                            };
                            let c = unsafe { *lut.add(ci) };
                            if c != 0 {
                                unsafe {
                                    *row_dst.add((cx + dx) as usize) = c;
                                }
                            }
                        }
                        dx += 1;
                    }
                }
                dy += 1;
            }
        }

        #[cfg_attr(target_os = "none", instruction_set(arm::a32))]
        #[inline(never)]
        unsafe fn blit_affine_4bpp_rot_iwram(
            src4: *const u8,
            lut: *const u32,
            dst_u32: *mut u32,
            fb_w: usize,
            cx: i32,
            cy: i32,
            dy_min: i32,
            dy_max: i32,
            dx_min: i32,
            dx_max: i32,
            m0: i32,
            m1: i32,
            m2: i32,
            m3: i32,
            max_v: u32,
        ) {
            let mut dy = dy_min;
            while dy < dy_max {
                let row_dst = unsafe { dst_u32.add(((cy + dy) as usize) * fb_w) };
                let mut u_acc = m0 * dx_min + m1 * dy + (32 << 8);
                let mut v_acc = m2 * dx_min + m3 * dy + (32 << 8);
                let mut dx = dx_min;
                while dx < dx_max {
                    let u = u_acc >> 8;
                    let v = v_acc >> 8;
                    u_acc += m0;
                    v_acc += m2;
                    if (u as u32) < 64 && (v as u32) < max_v {
                        let idx = ((v as usize) << 6) | (u as usize);
                        let b = unsafe { *src4.add(idx >> 1) };
                        let ci = if (idx & 1) == 0 {
                            (b >> 4) as usize
                        } else {
                            (b & 0xF) as usize
                        };
                        let c = unsafe { *lut.add(ci) };
                        if c != 0 {
                            unsafe {
                                *row_dst.add((cx + dx) as usize) = c;
                            }
                        }
                    }
                    dx += 1;
                }
                dy += 1;
            }
        }

        #[cold]
        #[inline(never)]
        unsafe fn blit_affine_4bpp_rot_staged(
            rom_src4: *const u8,
            lut: *const u32,
            dst_u32: *mut u32,
            fb_w: usize,
            cx: i32,
            cy: i32,
            dy_min: i32,
            dy_max: i32,
            dx_min: i32,
            dx_max: i32,
            m: (i32, i32, i32, i32),
            max_v: u32,
        ) {
            let mut sheet_iwram = [0u32; 512];
            unsafe {
                core::ptr::copy_nonoverlapping(
                    rom_src4,
                    sheet_iwram.as_mut_ptr() as *mut u8,
                    2048,
                );
                blit_affine_4bpp_rot_iwram(
                    sheet_iwram.as_ptr() as *const u8,
                    lut,
                    dst_u32,
                    fb_w,
                    cx,
                    cy,
                    dy_min,
                    dy_max,
                    dx_min,
                    dx_max,
                    m.0,
                    m.1,
                    m.2,
                    m.3,
                    max_v,
                );
            }
        }

        let max_v_u32 = max_v.min(64) as u32;
        if m.1 == 0 && m.2 == 0 {
            unsafe {
                blit_affine_4bpp_scale_iwram(
                    src4.as_ptr(),
                    lut.as_ptr(),
                    dst_bytes.as_mut_ptr() as *mut u32,
                    fb_w,
                    cx,
                    cy,
                    dy_min,
                    dy_max,
                    dx_min,
                    dx_max,
                    m.0,
                    m.3,
                    max_v_u32,
                );
            }
        } else {
            unsafe {
                blit_affine_4bpp_rot_staged(
                    src4.as_ptr(),
                    lut.as_ptr(),
                    dst_bytes.as_mut_ptr() as *mut u32,
                    fb_w,
                    cx,
                    cy,
                    dy_min,
                    dy_max,
                    dx_min,
                    dx_max,
                    m,
                    max_v_u32,
                );
            }
        }
        true
    }

    #[cold]
    pub fn decode_rgba_into(&self, out: &mut [u8]) {
        let total_px = self.raw_pixels as usize;
        debug_assert_eq!(out.len(), total_px * 4);
        let pal = &PACKED_PALS[self.pal_off as usize..];
        let src = &PACKED_BLOB[self.data_off as usize..self.data_off as usize + self.data_len as usize];
        match self.mode {
            MODE_RAW => {
                out.copy_from_slice(src);
            }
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
    }

    /// Stream all `pixel_count()` RGBA pixels sequentially directly from ROM `.rodata` (`0 B` heap!).
    pub fn for_each_rgba(&self, mut f: impl FnMut(usize, [u8; 4])) {
        let total_px = self.raw_pixels as usize;
        let pal = &PACKED_PALS[self.pal_off as usize..];
        let src =
            &PACKED_BLOB[self.data_off as usize..self.data_off as usize + self.data_len as usize];
        match self.mode {
            MODE_RAW => {
                for (i, c) in src.chunks_exact(4).take(total_px).enumerate() {
                    f(i, [c[0], c[1], c[2], c[3]]);
                }
            }
            MODE_4BPP => {
                let mut px = 0usize;
                for &b in src {
                    if px < total_px {
                        let p0 = ((b >> 4) as usize) * 4;
                        f(px, [pal[p0], pal[p0 + 1], pal[p0 + 2], pal[p0 + 3]]);
                        px += 1;
                    }
                    if px < total_px {
                        let p1 = ((b & 0xF) as usize) * 4;
                        f(px, [pal[p1], pal[p1 + 1], pal[p1 + 2], pal[p1 + 3]]);
                        px += 1;
                    }
                }
            }
            MODE_4BPP_RLE => {
                let mut si = 0usize;
                let mut px = 0usize;
                let mut emit = |b: u8| {
                    if px < total_px {
                        let p0 = ((b >> 4) as usize) * 4;
                        f(px, [pal[p0], pal[p0 + 1], pal[p0 + 2], pal[p0 + 3]]);
                        px += 1;
                    }
                    if px < total_px {
                        let p1 = ((b & 0xF) as usize) * 4;
                        f(px, [pal[p1], pal[p1 + 1], pal[p1 + 2], pal[p1 + 3]]);
                        px += 1;
                    }
                };
                while si < src.len() {
                    let ctrl = src[si];
                    si += 1;
                    if ctrl < 128 {
                        let count = ctrl as usize + 1;
                        for &b in &src[si..si + count] {
                            emit(b);
                        }
                        si += count;
                    } else {
                        let count = (ctrl - 128) as usize + 3;
                        let val = src[si];
                        si += 1;
                        for _ in 0..count {
                            emit(val);
                        }
                    }
                }
            }
            MODE_8BPP => {
                for (i, &idx) in src.iter().take(total_px).enumerate() {
                    let p = (idx as usize) * 4;
                    f(i, [pal[p], pal[p + 1], pal[p + 2], pal[p + 3]]);
                }
            }
            MODE_8BPP_RLE => {
                let mut si = 0usize;
                let mut px = 0usize;
                while si < src.len() {
                    let ctrl = src[si];
                    si += 1;
                    if ctrl < 128 {
                        let count = ctrl as usize + 1;
                        for &idx in &src[si..si + count] {
                            if px < total_px {
                                let p = (idx as usize) * 4;
                                f(px, [pal[p], pal[p + 1], pal[p + 2], pal[p + 3]]);
                                px += 1;
                            }
                        }
                        si += count;
                    } else {
                        let count = (ctrl - 128) as usize + 3;
                        let p = (src[si] as usize) * 4;
                        si += 1;
                        let color = [pal[p], pal[p + 1], pal[p + 2], pal[p + 3]];
                        for _ in 0..count {
                            if px < total_px {
                                f(px, color);
                                px += 1;
                            }
                        }
                    }
                }
            }
            _ => unreachable!("unknown PackedRgba mode"),
        }
    }

    /// Zero-heap ARM32 IWRAM full-screen opaque blitter (`240×160` = `38,400` pixels).
    /// Unpacks `MODE_4BPP` (8 pixels per 32-bit ROM word) or `MODE_8BPP` (4 pixels per 32-bit ROM word)
    /// directly into `dst_bytes` using a stack-resident IWRAM `u32` palette LUT (`0 B` EWRAM heap!).
    #[inline]
    pub fn blit_opaque_screen_to_fb(&self, dst_bytes: &mut [u8]) -> bool {
        self.blit_opaque_rows_with_map(dst_bytes, 0, 160, |r, g, b| {
            u32::from_le_bytes([r, g, b, 255])
        })
    }

    #[inline]
    pub fn blit_opaque_rows_to_fb(
        &self,
        dst_bytes: &mut [u8],
        y_start: usize,
        y_end: usize,
    ) -> bool {
        self.blit_opaque_rows_with_map(dst_bytes, y_start, y_end, |r, g, b| {
            u32::from_le_bytes([r, g, b, 255])
        })
    }

    /// Like `blit_opaque_screen_to_fb`, but transforms the 16/256 palette entries through `map_rgb`
    /// BEFORE unpacking 4bpp/8bpp pixels, eliminating a full-screen EWRAM fade pass.
    pub fn blit_opaque_screen_with_map(
        &self,
        dst_bytes: &mut [u8],
        map_rgb: impl Fn(u8, u8, u8) -> u32,
    ) -> bool {
        self.blit_opaque_rows_with_map(dst_bytes, 0, 160, map_rgb)
    }

    /// Unpack only scanlines `y_start..y_end` (`0 <= y_start < y_end <= 160`) of a `240×160`
    /// full-screen `PackedRgba` directly from ROM into `dst_bytes`.
    pub fn blit_opaque_rows_with_map(
        &self,
        dst_bytes: &mut [u8],
        y_start: usize,
        y_end: usize,
        map_rgb: impl Fn(u8, u8, u8) -> u32,
    ) -> bool {
        self.blit_rows_with_rgba_map(dst_bytes, y_start, y_end, |r, g, b, _a| map_rgb(r, g, b))
    }

    /// Like `blit_opaque_rows_with_map`, but passes `(r, g, b, a)` to `map_rgba` so callers with
    /// transparent palette entry 0 (e.g. `TEXTBOX_FRAME_PACKED` over teal backdrop) can still use
    /// the zero-waitstate ARM32 `.iwram` 4bpp/8bpp unpacker.
    pub fn blit_rows_with_rgba_map(
        &self,
        dst_bytes: &mut [u8],
        y_start: usize,
        y_end: usize,
        map_rgba: impl Fn(u8, u8, u8, u8) -> u32,
    ) -> bool {
        const W: usize = 240;
        const H: usize = 160;
        let total_px = self.raw_pixels as usize;
        if total_px != W * H
            || y_start >= y_end
            || y_end > H
            || dst_bytes.len() < total_px * 4
            || (dst_bytes.as_ptr() as usize & 3) != 0
        {
            return false;
        }
        let start_px = y_start * W;
        let span_px = (y_end - y_start) * W;
        let dst_u32 = unsafe { (dst_bytes.as_mut_ptr() as *mut u32).add(start_px) };
        match self.mode {
            MODE_4BPP => {
                let Some((src, pal64)) = self.mode_4bpp_raw() else {
                    return false;
                };
                let mut lut = [0u32; 16];
                for i in 0..16 {
                    let p = i * 4;
                    lut[i] = map_rgba(pal64[p], pal64[p + 1], pal64[p + 2], pal64[p + 3]);
                }
                unsafe {
                    unpack_4bpp_opaque_iwram_impl(
                        src.as_ptr().add(start_px >> 1),
                        lut.as_ptr(),
                        dst_u32,
                        span_px,
                    );
                }
                true
            }
            MODE_8BPP => {
                let Some((src, pal)) = self.mode_8bpp_raw() else {
                    return false;
                };
                let mut lut = [0u32; 256];
                let entries = (pal.len() / 4).min(256);
                for i in 0..entries {
                    let p = i * 4;
                    lut[i] = map_rgba(pal[p], pal[p + 1], pal[p + 2], pal[p + 3]);
                }
                unsafe {
                    unpack_8bpp_opaque_rom_impl(
                        src.as_ptr().add(start_px),
                        lut.as_ptr(),
                        dst_u32,
                        span_px,
                    );
                }
                true
            }
            MODE_RAW => {
                let d0 = self.data_off as usize;
                let Some(src) = PACKED_BLOB.get(d0 + start_px * 4..d0 + (start_px + span_px) * 4) else {
                    return false;
                };
                for i in 0..span_px {
                    let o = i * 4;
                    unsafe {
                        *dst_u32.add(i) = map_rgba(src[o], src[o + 1], src[o + 2], src[o + 3]);
                    }
                }
                true
            }
            MODE_4BPP_RLE | MODE_8BPP_RLE => {
                let s = self.as_slice();
                let Some(src) = s.get(start_px * 4..(start_px + span_px) * 4) else {
                    return false;
                };
                for i in 0..span_px {
                    let o = i * 4;
                    unsafe {
                        *dst_u32.add(i) = map_rgba(src[o], src[o + 1], src[o + 2], src[o + 3]);
                    }
                }
                true
            }
            _ => false,
        }
    }

    /// Zero-heap ARM32 IWRAM transparent-keyed band/rect/wrapped blitter with pre-transformed palette LUT!
    /// `map_pal([r, g, b, a])` returns `0` for transparent pixels or `r | g<<8 | b<<16 | 0xFF00_0000` for opaque pixels.
    #[allow(clippy::too_many_arguments)]
    pub fn blit_band_with_pal_lut(
        &self,
        dst_bytes: &mut [u8],
        fb_w: usize,
        src_w: usize,
        src_h: usize,
        x0: i32,
        y0: i32,
        y_start: usize,
        y_end: usize,
        x_start: usize,
        x_end: usize,
        wrap_x: bool,
        wrap_y: bool,
        clamp_xy: bool,
        map_pal: impl Fn([u8; 4]) -> u32,
    ) {
        if src_w == 0 || src_h == 0 || x_start >= x_end || y_start >= y_end {
            return;
        }

        let aligned = (dst_bytes.as_ptr() as usize & 3) == 0
            && dst_bytes.len() >= y_end.saturating_mul(fb_w).saturating_mul(4);

        if aligned && self.mode == MODE_4BPP {
            if let Some((src4, pal64)) = self.mode_4bpp_raw() {
                let mut lut = [0u32; 16];
                for i in 0..16 {
                    let p = i * 4;
                    let c = [pal64[p], pal64[p + 1], pal64[p + 2], pal64[p + 3]];
                    lut[i] = if c[3] == 0 { 0 } else { map_pal(c) };
                }
                let zero_trans = lut[0] == 0;
                let dst_u32 = dst_bytes.as_mut_ptr() as *mut u32;
                let sw_i = src_w as i32;
                let sh_i = src_h as i32;
                for sy in y_start..y_end {
                    let raw_y = y0 + sy as i32;
                    let src_y = if wrap_y {
                        raw_y.rem_euclid(sh_i) as usize
                    } else if clamp_xy {
                        raw_y.clamp(0, sh_i - 1) as usize
                    } else if raw_y >= 0 && raw_y < sh_i {
                        raw_y as usize
                    } else {
                        continue;
                    };
                    let row_base_px = src_y * src_w;
                    let dst_row = unsafe { dst_u32.add(sy * fb_w) };
                    if wrap_x {
                        let mut cur_dx = x_start;
                        let mut cur_sx = (x0 + x_start as i32).rem_euclid(sw_i) as usize;
                        let mut rem = x_end - x_start;
                        while rem > 0 {
                            let seg = rem.min(src_w - cur_sx);
                            unsafe {
                                blit_4bpp_contig_span_iwram(
                                    src4.as_ptr(),
                                    row_base_px + cur_sx,
                                    lut.as_ptr(),
                                    dst_row.add(cur_dx),
                                    seg,
                                    zero_trans,
                                );
                            }
                            cur_dx += seg;
                            cur_sx = 0;
                            rem -= seg;
                        }
                    } else if clamp_xy {
                        let mut cur_dx = x_start;
                        let end_dx = x_end;
                        // Left clamped edge (`raw_x <= 0`):
                        let left_c = lut[{
                            let b = src4[row_base_px >> 1];
                            if (row_base_px & 1) == 0 { (b >> 4) as usize } else { (b & 0xF) as usize }
                        }];
                        while cur_dx < end_dx && (x0 + cur_dx as i32) < 0 {
                            if left_c != 0 {
                                unsafe { *dst_row.add(cur_dx) = left_c; }
                            }
                            cur_dx += 1;
                        }
                        // Interior contiguous span (`0 <= raw_x < src_w`):
                        if cur_dx < end_dx && (x0 + cur_dx as i32) < sw_i {
                            let sx0 = (x0 + cur_dx as i32) as usize;
                            let seg = (end_dx - cur_dx).min(src_w - sx0);
                            unsafe {
                                blit_4bpp_contig_span_iwram(
                                    src4.as_ptr(),
                                    row_base_px + sx0,
                                    lut.as_ptr(),
                                    dst_row.add(cur_dx),
                                    seg,
                                    zero_trans,
                                );
                            }
                            cur_dx += seg;
                        }
                        // Right clamped edge (`raw_x >= src_w`):
                        if cur_dx < end_dx {
                            let last_px = row_base_px + src_w - 1;
                            let right_c = lut[{
                                let b = src4[last_px >> 1];
                                if (last_px & 1) == 0 { (b >> 4) as usize } else { (b & 0xF) as usize }
                            }];
                            while cur_dx < end_dx {
                                if right_c != 0 {
                                    unsafe { *dst_row.add(cur_dx) = right_c; }
                                }
                                cur_dx += 1;
                            }
                        }
                    } else {
                        let raw_x0 = x0 + x_start as i32;
                        let skip_left = (-raw_x0).max(0) as usize;
                        let dx0 = x_start + skip_left;
                        if dx0 >= x_end {
                            continue;
                        }
                        let sx0 = (raw_x0 + skip_left as i32) as usize;
                        if sx0 >= src_w {
                            continue;
                        }
                        let seg = (x_end - dx0).min(src_w - sx0);
                        unsafe {
                            blit_4bpp_contig_span_iwram(
                                src4.as_ptr(),
                                row_base_px + sx0,
                                lut.as_ptr(),
                                dst_row.add(dx0),
                                seg,
                                zero_trans,
                            );
                        }
                    }
                }
                return;
            }
        }

        if aligned && self.mode == MODE_8BPP {
            if let Some((src8, pal)) = self.mode_8bpp_raw() {
                let mut lut = [0u32; 256];
                let entries = (pal.len() / 4).min(256);
                let mut all_opaque = entries > 0;
                for i in 0..entries {
                    let p = i * 4;
                    let c = [pal[p], pal[p + 1], pal[p + 2], pal[p + 3]];
                    let w = if c[3] == 0 { 0 } else { map_pal(c) };
                    if w == 0 {
                        all_opaque = false;
                    }
                    lut[i] = w;
                }
                let zero_trans = lut[0] == 0;
                let dst_u32 = dst_bytes.as_mut_ptr() as *mut u32;
                let sw_i = src_w as i32;
                let sh_i = src_h as i32;
                for sy in y_start..y_end {
                    let raw_y = y0 + sy as i32;
                    let src_y = if wrap_y {
                        raw_y.rem_euclid(sh_i) as usize
                    } else if clamp_xy {
                        raw_y.clamp(0, sh_i - 1) as usize
                    } else if raw_y >= 0 && raw_y < sh_i {
                        raw_y as usize
                    } else {
                        continue;
                    };
                    let row_base_px = src_y * src_w;
                    let dst_row = unsafe { dst_u32.add(sy * fb_w) };
                    if wrap_x {
                        let mut cur_dx = x_start;
                        let mut cur_sx = (x0 + x_start as i32).rem_euclid(sw_i) as usize;
                        let mut rem = x_end - x_start;
                        while rem > 0 {
                            let seg = rem.min(src_w - cur_sx);
                            unsafe {
                                blit_8bpp_contig_span_iwram(
                                    src8.as_ptr().add(row_base_px + cur_sx),
                                    lut.as_ptr(),
                                    dst_row.add(cur_dx),
                                    seg,
                                    zero_trans,
                                    all_opaque,
                                );
                            }
                            cur_dx += seg;
                            cur_sx = 0;
                            rem -= seg;
                        }
                    } else if clamp_xy {
                        let mut cur_dx = x_start;
                        let end_dx = x_end;
                        let left_c = lut[src8[row_base_px] as usize];
                        while cur_dx < end_dx && (x0 + cur_dx as i32) < 0 {
                            if left_c != 0 {
                                unsafe { *dst_row.add(cur_dx) = left_c; }
                            }
                            cur_dx += 1;
                        }
                        if cur_dx < end_dx && (x0 + cur_dx as i32) < sw_i {
                            let sx0 = (x0 + cur_dx as i32) as usize;
                            let seg = (end_dx - cur_dx).min(src_w - sx0);
                            unsafe {
                                blit_8bpp_contig_span_iwram(
                                    src8.as_ptr().add(row_base_px + sx0),
                                    lut.as_ptr(),
                                    dst_row.add(cur_dx),
                                    seg,
                                    zero_trans,
                                    all_opaque,
                                );
                            }
                            cur_dx += seg;
                        }
                        if cur_dx < end_dx {
                            let right_c = lut[src8[row_base_px + src_w - 1] as usize];
                            while cur_dx < end_dx {
                                if right_c != 0 {
                                    unsafe { *dst_row.add(cur_dx) = right_c; }
                                }
                                cur_dx += 1;
                            }
                        }
                    } else {
                        let raw_x0 = x0 + x_start as i32;
                        let skip_left = (-raw_x0).max(0) as usize;
                        let dx0 = x_start + skip_left;
                        if dx0 >= x_end {
                            continue;
                        }
                        let sx0 = (raw_x0 + skip_left as i32) as usize;
                        if sx0 >= src_w {
                            continue;
                        }
                        let seg = (x_end - dx0).min(src_w - sx0);
                        unsafe {
                            blit_8bpp_contig_span_iwram(
                                src8.as_ptr().add(row_base_px + sx0),
                                lut.as_ptr(),
                                dst_row.add(dx0),
                                seg,
                                zero_trans,
                                all_opaque,
                            );
                        }
                    }
                }
                return;
            }
        }

        // Generic fallback (RLE on hosted targets / unaligned slices):
        let sw_i = src_w as i32;
        let sh_i = src_h as i32;
        for sy in y_start..y_end {
            let raw_y = y0 + sy as i32;
            let src_y = if wrap_y {
                raw_y.rem_euclid(sh_i) as usize
            } else if clamp_xy {
                raw_y.clamp(0, sh_i - 1) as usize
            } else if raw_y >= 0 && raw_y < sh_i {
                raw_y as usize
            } else {
                continue;
            };
            for sx in x_start..x_end {
                let raw_x = x0 + sx as i32;
                let src_x = if wrap_x {
                    raw_x.rem_euclid(sw_i) as usize
                } else if clamp_xy {
                    raw_x.clamp(0, sw_i - 1) as usize
                } else if raw_x >= 0 && raw_x < sw_i {
                    raw_x as usize
                } else {
                    continue;
                };
                let c_px = self.rgba_at(src_y * src_w + src_x);
                if c_px[3] == 0 {
                    continue;
                }
                let word = map_pal(c_px);
                if word != 0 {
                    let o = (sy * fb_w + sx) * 4;
                    dst_bytes[o..o + 4].copy_from_slice(&word.to_le_bytes());
                }
            }
        }
    }

    /// Fast 32-bit ROM-to-FrameBuffer transparent-key blitter (`alpha != 0` writes `rgb | 0xFF00_0000`).
    /// Skips pairs of transparent pixels per byte on `MODE_4BPP` sheets (such as `COPYRIGHT_RGBA`).
    pub fn blit_keyed_rect_to_fb(
        &self,
        dst_bytes: &mut [u8],
        fb_w: usize,
        src_w: usize,
        y_start: usize,
        y_end: usize,
        x_end: usize,
    ) {
        let (pre, dst_u32, post) = unsafe { dst_bytes.align_to_mut::<u32>() };
        if !pre.is_empty() || !post.is_empty() {
            for y in y_start..y_end {
                let row_px = y * fb_w;
                let src_row = y * src_w;
                for x in 0..x_end {
                    let c = self.rgba_u32_at(src_row + x);
                    if (c >> 24) != 0 {
                        let o = (row_px + x) * 4;
                        let out = (c | 0xFF00_0000).to_le_bytes();
                        dst_bytes[o..o + 4].copy_from_slice(&out);
                    }
                }
            }
            return;
        }

        if matches!(self.mode, MODE_4BPP | MODE_8BPP | MODE_RAW) {
            unsafe {
                let src = PACKED_BLOB.as_ptr().add(self.data_off as usize);
                let pal = PACKED_PALS.as_ptr().add(self.pal_off as usize) as *const u32;
                match self.mode {
                    MODE_4BPP => {
                        let mut pal_opaque = [0u32; 16];
                        for i in 0..16 {
                            let c = *pal.add(i);
                            pal_opaque[i] = if (c >> 24) != 0 { c | 0xFF00_0000 } else { 0 };
                        }
                        let even_rows = (src_w & 1) == 0;
                        for y in y_start..y_end {
                            let dst_row = dst_u32.as_mut_ptr().add(y * fb_w);
                            let src_px = y * src_w;
                            if even_rows {
                                let row_bytes = src.add(src_px >> 1);
                                let pairs = x_end >> 1;
                                for p in 0..pairs {
                                    let b = *row_bytes.add(p);
                                    if b == 0 && pal_opaque[0] == 0 {
                                        continue;
                                    }
                                    let c0 = pal_opaque[(b >> 4) as usize];
                                    if c0 != 0 {
                                        *dst_row.add(p * 2) = c0;
                                    }
                                    let c1 = pal_opaque[(b & 0xF) as usize];
                                    if c1 != 0 {
                                        *dst_row.add(p * 2 + 1) = c1;
                                    }
                                }
                                if (x_end & 1) != 0 {
                                    let b = *row_bytes.add(pairs);
                                    let c0 = pal_opaque[(b >> 4) as usize];
                                    if c0 != 0 {
                                        *dst_row.add(x_end - 1) = c0;
                                    }
                                }
                            } else {
                                for x in 0..x_end {
                                    let idx = src_px + x;
                                    let b = *src.add(idx >> 1);
                                    let ci = if (idx & 1) == 0 { b >> 4 } else { b & 0xF } as usize;
                                    let c = pal_opaque[ci];
                                    if c != 0 {
                                        *dst_row.add(x) = c;
                                    }
                                }
                            }
                        }
                    }
                    MODE_8BPP => {
                        for y in y_start..y_end {
                            let dst_row = dst_u32.as_mut_ptr().add(y * fb_w);
                            let src_row = src.add(y * src_w);
                            for x in 0..x_end {
                                let ci = *src_row.add(x) as usize;
                                let c = *pal.add(ci);
                                if (c >> 24) != 0 {
                                    *dst_row.add(x) = c | 0xFF00_0000;
                                }
                            }
                        }
                    }
                    MODE_RAW => {
                        let raw_u32 = src as *const u32;
                        for y in y_start..y_end {
                            let dst_row = dst_u32.as_mut_ptr().add(y * fb_w);
                            let src_row = raw_u32.add(y * src_w);
                            for x in 0..x_end {
                                let c = *src_row.add(x);
                                if (c >> 24) != 0 {
                                    *dst_row.add(x) = c | 0xFF00_0000;
                                }
                            }
                        }
                    }
                    _ => unreachable!(),
                }
            }
            return;
        }

        let s = self.as_slice();
        for y in y_start..y_end {
            let dst_row = y * fb_w;
            let src_row = y * src_w;
            for x in 0..x_end {
                let o = (src_row + x) * 4;
                if s[o + 3] != 0 {
                    dst_u32[dst_row + x] = u32::from_le_bytes([s[o], s[o + 1], s[o + 2], 255]);
                }
            }
        }
    }

    #[cold]
    fn decode(&self) -> Box<[u8]> {
        let total_px = self.raw_pixels as usize;
        let mut out = vec![0u8; total_px * 4];
        self.decode_rgba_into(&mut out);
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
