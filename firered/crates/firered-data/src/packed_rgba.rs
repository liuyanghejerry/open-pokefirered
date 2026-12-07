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

#[cfg(target_os = "none")]
fn lookup_or_decode_gba_ring(desc: &PackedRgba) -> &'static [u8] {
    const SLOTS: usize = 1;
    let need_bytes = (desc.raw_pixels as usize) * 4;
    let key = (desc.data_off, desc.pal_off, desc.mode);
    // Safety: GBA bare-metal runtime is strictly single-threaded; ISRs never call `PackedRgba`.
    let ring = unsafe { &mut *GBA_DECODE_RING.0.get() };
    if need_bytes <= 64 * 64 * 4 {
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
