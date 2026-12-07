//! Safe EWRAM tail-sentinel & non-allocating free-list inspector for `agb`'s `BlockAllocator`.
//!
//! ## Why `seal_agb_bump_tail_and_init_probe()` is required in ALL builds
//! `agb` `0.25.0`'s `BlockAllocatorInner::grow` (`src/agb_alloc/block_allocator.rs:210-213`) has
//! an upstream bug when growing an allocation sitting right at `BumpAllocator.tip()`:
//! ```ignore
//! if self.is_block_at_end(ptr, either_layout_initial) {
//!     let _additional_space = self.inner_allocator.alloc(difference); // <-- ignores None!
//!     return NonNull::new(ptr);
//! }
//! ```
//! When `tip()` reaches near `0x0204_0000`, `inner_allocator.alloc` returns `None`, yet `grow`
//! still returns `Some(ptr)`, causing `Vec` writes to wrap past `0x0204_0000` onto `0x0200_0000`
//! (hardware EWRAM mirror) and corrupt `.ewram` / `GLOBAL_ALLOC` even when tens of KiB are free in
//! `first_free_block`!
//!
//! By pinning a permanent 16-byte sentinel at `0x0203_FFE8..0x0203_FFF8` (`tip()`) at boot and
//! returning the entire remaining EWRAM arena below it as a single coalesced block in
//! `first_free_block`, `is_block_at_end` is **permanently `false`** for all user allocations,
//! routing 100% of `alloc`/`dealloc`/`grow`/`realloc` through `BlockAllocator`'s bounds-checked,
//! coalescing free-list paths!

const EWRAM_START: usize = 0x0200_0000;
const EWRAM_END: usize = 0x0204_0000;

#[cfg(target_os = "none")]
use firered_data::platform::std_shim::sync::atomic::{AtomicUsize, Ordering};

#[cfg(target_os = "none")]
static FREE_HEAD_WORD_ADDR: AtomicUsize = AtomicUsize::new(0);

/// Pin a 16-byte sentinel at `BumpAllocator.tip()` (`0x0203_FFE8..0x0203_FFF8`) so `agb`'s
/// unchecked `is_block_at_end` `grow()` path can never wrap `0x0204_0000`, and locate
/// `GLOBAL_ALLOC`'s `first_free_block` pointer in `.ewram` for O(1) read-only watermark queries.
#[cfg(target_os = "none")]
#[inline(never)]
pub fn seal_agb_bump_tail_and_init_probe() {
    use core::alloc::Layout;
    unsafe extern "C" {
        static __ewram_data_end: u8;
    }
    let data_end = (core::ptr::addr_of!(__ewram_data_end) as usize + 3) & !3;

    // 1. Allocate and free an 8-byte probe via raw `alloc` + `write_volatile` + `black_box`
    //    (preventing LLVM's DeadMalloc pass from eliding any step!) to read `p0_addr`:
    let p0_layout = Layout::from_size_align(8, 8).unwrap();
    let p0_ptr = unsafe { alloc::alloc::alloc(p0_layout) };
    assert!(!p0_ptr.is_null(), "p0 probe alloc failed");
    unsafe { p0_ptr.write_volatile(0x11) };
    let p0_ptr = core::hint::black_box(p0_ptr);
    let p0_addr = p0_ptr as usize;
    unsafe { alloc::alloc::dealloc(p0_ptr, p0_layout) };
    // `p0` (`8` bytes at `p0_addr`) is now in `first_free_block`; `tip` is `p0_addr + 8`.

    let after_p0 = p0_addr + 8;
    let target_sentinel_start = EWRAM_END - 24; // `0x0203_FFE8` (leaves `new_current_ptr = 0x0203_FFF8 < 0x0204_0000`)
    if target_sentinel_start > after_p0 + 32 {
        let middle_len = (target_sentinel_start - after_p0) & !7;
        let middle_layout = Layout::from_size_align(middle_len, 8).unwrap();
        // `middle_len > 8`, so `BlockAllocator` skips `p0` and bump-allocates `after_p0 .. target_sentinel_start`:
        let middle_ptr = unsafe { alloc::alloc::alloc(middle_layout) };
        assert!(!middle_ptr.is_null(), "middle arena seal alloc failed");
        unsafe { middle_ptr.write_volatile(0xAA) };
        let middle_ptr = core::hint::black_box(middle_ptr);

        // `16 > 8`, so `sentinel` skips `p0` and bump-allocates `0x0203_FFE8 .. 0x0203_FFF8`:
        let sentinel_layout = Layout::from_size_align(16, 8).unwrap();
        let sentinel_ptr = unsafe { alloc::alloc::alloc(sentinel_layout) };
        assert!(!sentinel_ptr.is_null(), "tail sentinel alloc failed");
        unsafe {
            sentinel_ptr
                .cast::<u64>()
                .write_volatile(0x5E47_14E1_CAFE_BABEu64);
        }
        let sentinel_addr = core::hint::black_box(sentinel_ptr) as usize;
        assert!(
            sentinel_addr >= EWRAM_END - 32,
            "tail sentinel was not placed at EWRAM end"
        );

        // Freeing `middle` coalesces `p0` + `middle` into one contiguous free block at `p0_addr`!
        unsafe { alloc::alloc::dealloc(middle_ptr, middle_layout) };
    }

    // 2. Locate `GLOBAL_ALLOC`'s `first_free_block` word in `.ewram` (currently holding `p0_addr`):
    let mut addr = EWRAM_START;
    while addr < data_end {
        let val = unsafe { (addr as *const usize).read_volatile() };
        if val == p0_addr {
            FREE_HEAD_WORD_ADDR.store(addr, Ordering::Relaxed);
            break;
        }
        addr += 4;
    }
}

/// Read the largest contiguous free block in EWRAM without allocating (`0` mutations).
#[cfg(target_os = "none")]
#[allow(dead_code)]
pub fn max_contiguous_free_ewram() -> usize {
    let head_addr = FREE_HEAD_WORD_ADDR.load(Ordering::Relaxed);
    if head_addr == 0 {
        return 0;
    }
    let mut blk = unsafe { (head_addr as *const usize).read_volatile() };
    let mut best = 0usize;
    let mut guard = 0usize;
    while (EWRAM_START..EWRAM_END).contains(&blk) && (blk & 3) == 0 && guard < 1024 {
        let w0 = unsafe { (blk as *const usize).read_volatile() };
        let w1 = unsafe { ((blk + 4) as *const usize).read_volatile() };
        // Independent of `repr(Rust)` field order in `agb`'s `Block { size, next }`:
        // `next` is either `0` (`None`) or an EWRAM pointer (`0x0200_0000..0x0204_0000`),
        // whereas `size` is a non-zero multiple of 8 `<= 0x0004_0000`.
        let (sz, next) = if w0 > 0 && w0 <= (EWRAM_END - EWRAM_START) && (w1 == 0 || (EWRAM_START..EWRAM_END).contains(&w1)) {
            (w0, w1)
        } else if w1 > 0 && w1 <= (EWRAM_END - EWRAM_START) && (w0 == 0 || (EWRAM_START..EWRAM_END).contains(&w0)) {
            (w1, w0)
        } else {
            break;
        };
        best = best.max(sz);
        blk = next;
        guard += 1;
    }
    best
}

/// Pure helper retained for host unit tests.
#[allow(dead_code)]
pub fn running_minimum(previous: usize, mut fits: impl FnMut(usize) -> bool) -> usize {
    const MAX_PROBE: usize = 256 * 1024;
    let limit = previous.min(MAX_PROBE);
    if limit == 0 || fits(limit) {
        return limit;
    }
    let mut lo = 0;
    let mut hi = limit - 1;
    while lo < hi {
        let mid = lo + (hi - lo + 1) / 2;
        if fits(mid) {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    lo
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn running_minimum_tracks_exact_contiguous_watermark() {
        let mut minimum = usize::MAX;
        for cap in [180_000, 190_000, 96_000, 140_000, 42_000, 120_000] {
            minimum = running_minimum(minimum, |sz| sz <= cap);
            assert!(minimum <= cap);
        }
        assert_eq!(minimum, 42_000);
    }
}
