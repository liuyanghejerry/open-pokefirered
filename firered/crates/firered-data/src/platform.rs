//! Bare-metal (`target_os = "none"`) and hosted platform synchronization,
//! deterministic 32-bit word hashing, and `no_std + alloc` compatibility shims.
//!
//! On hosted targets (`Linux`, `macOS`, `Windows`, `Android`, `iOS`, `wasm32`),
//! both crates compile with full `std` and zero behavioral changes.
//! On bare-metal GBA (`thumbv4t-none-eabi`, `target_os = "none"`), execution is
//! strictly single-threaded on the main loop (`sp_usr` in EWRAM) and Rust heap
//! / `OnceLock` / `Arc` structures are never touched from hardware ISRs.

use core::hash::{BuildHasher, Hasher};

/// Deterministic 32-bit word hasher tailored for ARM7TDMI (`thumbv4t`).
/// Avoids 64-bit software multiplication (`__aeabi_lmul`) on every byte while
/// populating the upper bits required by `hashbrown`'s H2 control fingerprint.
#[derive(Clone, Default)]
pub struct WordHasher(u32);

impl WordHasher {
    #[inline]
    fn mix(&mut self, word: u32) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(0x9e37_79b9);
    }
}

impl Hasher for WordHasher {
    #[inline]
    fn write(&mut self, mut bytes: &[u8]) {
        while let Some((word, tail)) = bytes.split_first_chunk::<4>() {
            self.mix(u32::from_le_bytes(*word));
            bytes = tail;
        }
        for &byte in bytes {
            self.mix(u32::from(byte));
        }
    }

    #[inline]
    fn write_u8(&mut self, i: u8) {
        self.mix(u32::from(i));
    }

    #[inline]
    fn write_u16(&mut self, i: u16) {
        self.mix(u32::from(i));
    }

    #[inline]
    fn write_u32(&mut self, word: u32) {
        self.mix(word);
    }

    #[inline]
    fn write_u64(&mut self, word: u64) {
        self.mix(word as u32);
        self.mix((word >> 32) as u32);
    }

    #[inline]
    fn write_usize(&mut self, word: usize) {
        self.mix(word as u32);
        #[cfg(target_pointer_width = "64")]
        self.mix((word >> 32) as u32);
    }

    #[inline]
    fn finish(&self) -> u64 {
        let h = self.0 ^ (self.0 >> 16);
        u64::from(h) | (u64::from(h.rotate_left(13)) << 32)
    }
}

#[derive(Clone, Copy, Default)]
pub struct WordBuildHasher;

impl BuildHasher for WordBuildHasher {
    type Hasher = WordHasher;

    #[inline]
    fn build_hasher(&self) -> Self::Hasher {
        WordHasher::default()
    }
}

/// Exact `no_std`-compatible `(v.round() as i32)` using pure 32-bit IEEE-754 bit extraction
/// (`0` software float `__aeabi_f*` calls on ARM7TDMI, avoiding the `0.49999997 + 0.5 == 1.0` trap).
#[inline]
pub const fn round_f32_i32(v: f32) -> i32 {
    let bits = v.to_bits();
    let exp = ((bits >> 23) & 0xFF) as i32 - 127;
    if exp < -1 {
        return 0;
    }
    let sign = (bits >> 31) != 0;
    let mant = (bits & 0x007F_FFFF) | 0x0080_0000;
    if exp <= 22 {
        let mag = (((mant >> (22 - exp)) + 1) >> 1) as i32;
        return if sign { -mag } else { mag };
    }
    if exp < 31 {
        let mag = (mant << (exp - 23)) as i32;
        return if sign { -mag } else { mag };
    }
    if exp == 128 && (bits & 0x007F_FFFF) != 0 {
        0
    } else if sign {
        i32::MIN
    } else {
        i32::MAX
    }
}

/// Exact `no_std`-compatible `(v.floor() as i32)` using pure 32-bit IEEE-754 bit extraction.
#[inline]
pub const fn floor_f32_i32(v: f32) -> i32 {
    let bits = v.to_bits();
    let abs_bits = bits & 0x7FFF_FFFF;
    if abs_bits == 0 {
        return 0;
    }
    let sign = (bits >> 31) != 0;
    let exp = ((abs_bits >> 23) & 0xFF) as i32 - 127;
    if exp < 0 {
        return if sign { -1 } else { 0 };
    }
    let mant = (abs_bits & 0x007F_FFFF) | 0x0080_0000;
    if exp < 23 {
        let shift = (23 - exp) as u32;
        let mag = (mant >> shift) as i32;
        return if sign {
            let has_frac = (mant & ((1u32 << shift) - 1)) != 0;
            -mag - (has_frac as i32)
        } else {
            mag
        };
    }
    if exp < 31 {
        let mag = (mant << (exp - 23)) as i32;
        return if sign { -mag } else { mag };
    }
    if exp == 128 && (abs_bits & 0x007F_FFFF) != 0 {
        0
    } else if sign {
        i32::MIN
    } else {
        i32::MAX
    }
}

/// Exact `no_std`-compatible `(v.ceil() as i32)` using pure 32-bit IEEE-754 bit extraction.
#[inline]
pub const fn ceil_f32_i32(v: f32) -> i32 {
    let bits = v.to_bits();
    let abs_bits = bits & 0x7FFF_FFFF;
    if abs_bits == 0 {
        return 0;
    }
    let sign = (bits >> 31) != 0;
    let exp = ((abs_bits >> 23) & 0xFF) as i32 - 127;
    if exp < 0 {
        return if sign { 0 } else { 1 };
    }
    let mant = (abs_bits & 0x007F_FFFF) | 0x0080_0000;
    if exp < 23 {
        let shift = (23 - exp) as u32;
        let mag = (mant >> shift) as i32;
        return if sign {
            -mag
        } else {
            let has_frac = (mant & ((1u32 << shift) - 1)) != 0;
            mag + (has_frac as i32)
        };
    }
    if exp < 31 {
        let mag = (mant << (exp - 23)) as i32;
        return if sign { -mag } else { mag };
    }
    if exp == 128 && (abs_bits & 0x007F_FFFF) != 0 {
        0
    } else if sign {
        i32::MIN
    } else {
        i32::MAX
    }
}

#[cfg(any(target_os = "none", test))]
pub mod bare_metal {
    use super::WordBuildHasher;
    use alloc::boxed::Box;
    use alloc::rc::{Rc, Weak as RcWeak};
    use alloc::string::String;
    use alloc::vec::Vec;
    use core::borrow::Borrow;
    use core::cell::{Cell, UnsafeCell};
    use core::cmp::Ordering as CmpOrdering;
    use core::fmt;
    use core::hash::{BuildHasher, Hash, Hasher};
    use core::ops::{Deref, DerefMut, Index};

    // =========================================================================
    // Single-threaded Reference-Counted Pointer (`Arc` / `Weak` drop-in)
    // =========================================================================

    #[repr(transparent)]
    pub struct Arc<T: ?Sized>(Rc<T>);

    // Safety: GBA bare-metal runtime is strictly single-threaded; ISRs never
    // touch Rust `Arc`s.
    unsafe impl<T: ?Sized> Send for Arc<T> {}
    unsafe impl<T: ?Sized> Sync for Arc<T> {}

    impl<T> Arc<T> {
        #[inline]
        pub fn new(value: T) -> Self {
            Self(Rc::new(value))
        }

        #[inline]
        pub fn try_unwrap(this: Self) -> Result<T, Self> {
            Rc::try_unwrap(this.0).map_err(Self)
        }
    }

    impl<T: Clone> Arc<T> {
        #[inline]
        pub fn make_mut(this: &mut Self) -> &mut T {
            Rc::make_mut(&mut this.0)
        }
    }

    impl<T: ?Sized> Arc<T> {
        #[inline]
        pub fn ptr_eq(this: &Self, other: &Self) -> bool {
            Rc::ptr_eq(&this.0, &other.0)
        }

        #[inline]
        pub fn strong_count(this: &Self) -> usize {
            Rc::strong_count(&this.0)
        }

        #[inline]
        pub fn downgrade(this: &Self) -> Weak<T> {
            Weak(Rc::downgrade(&this.0))
        }

        #[inline]
        pub fn as_ptr(this: &Self) -> *const T {
            Rc::as_ptr(&this.0)
        }

        #[inline]
        pub fn get_mut(this: &mut Self) -> Option<&mut T> {
            Rc::get_mut(&mut this.0)
        }
    }

    impl<T: ?Sized> Clone for Arc<T> {
        #[inline]
        fn clone(&self) -> Self {
            Self(Rc::clone(&self.0))
        }
    }

    impl<T: ?Sized> Deref for Arc<T> {
        type Target = T;
        #[inline]
        fn deref(&self) -> &T {
            &self.0
        }
    }

    impl<T: ?Sized> AsRef<T> for Arc<T> {
        #[inline]
        fn as_ref(&self) -> &T {
            self.0.as_ref()
        }
    }

    impl<T: ?Sized> Borrow<T> for Arc<T> {
        #[inline]
        fn borrow(&self) -> &T {
            self.0.borrow()
        }
    }

    impl<T: Default> Default for Arc<T> {
        #[inline]
        fn default() -> Self {
            Self(Rc::default())
        }
    }

    impl<T: ?Sized + PartialEq> PartialEq for Arc<T> {
        #[inline]
        fn eq(&self, other: &Self) -> bool {
            self.0 == other.0
        }
    }

    impl<T: ?Sized + Eq> Eq for Arc<T> {}

    impl<T: ?Sized + PartialOrd> PartialOrd for Arc<T> {
        #[inline]
        fn partial_cmp(&self, other: &Self) -> Option<CmpOrdering> {
            self.0.partial_cmp(&other.0)
        }
    }

    impl<T: ?Sized + Ord> Ord for Arc<T> {
        #[inline]
        fn cmp(&self, other: &Self) -> CmpOrdering {
            self.0.cmp(&other.0)
        }
    }

    impl<T: ?Sized + Hash> Hash for Arc<T> {
        #[inline]
        fn hash<H: Hasher>(&self, state: &mut H) {
            self.0.hash(state);
        }
    }

    impl<T: ?Sized + fmt::Debug> fmt::Debug for Arc<T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            fmt::Debug::fmt(&self.0, f)
        }
    }

    impl<T: ?Sized + fmt::Display> fmt::Display for Arc<T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            fmt::Display::fmt(&self.0, f)
        }
    }

    impl From<&str> for Arc<str> {
        #[inline]
        fn from(s: &str) -> Self {
            Self(Rc::from(s))
        }
    }

    impl From<String> for Arc<str> {
        #[inline]
        fn from(s: String) -> Self {
            Self(Rc::from(s))
        }
    }

    impl<T: Clone> From<&[T]> for Arc<[T]> {
        #[inline]
        fn from(s: &[T]) -> Self {
            Self(Rc::from(s))
        }
    }

    impl<T> From<Vec<T>> for Arc<[T]> {
        #[inline]
        fn from(v: Vec<T>) -> Self {
            Self(Rc::from(v))
        }
    }

    impl<T: ?Sized> From<Box<T>> for Arc<T> {
        #[inline]
        fn from(b: Box<T>) -> Self {
            Self(Rc::from(b))
        }
    }

    impl<A> core::iter::FromIterator<A> for Arc<[A]> {
        #[inline]
        fn from_iter<I: IntoIterator<Item = A>>(iter: I) -> Self {
            Self(iter.into_iter().collect::<Vec<A>>().into())
        }
    }

    #[cfg(feature = "serde")]
    impl<T: ?Sized + serde::Serialize> serde::Serialize for Arc<T> {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            (**self).serialize(serializer)
        }
    }

    #[cfg(feature = "serde")]
    impl<'de, T: serde::Deserialize<'de>> serde::Deserialize<'de> for Arc<T> {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            T::deserialize(deserializer).map(Self::new)
        }
    }

    #[repr(transparent)]
    pub struct Weak<T: ?Sized>(RcWeak<T>);

    unsafe impl<T: ?Sized> Send for Weak<T> {}
    unsafe impl<T: ?Sized> Sync for Weak<T> {}

    impl<T> Weak<T> {
        #[inline]
        pub const fn new() -> Self {
            Self(RcWeak::new())
        }
    }

    impl<T: ?Sized> Weak<T> {
        #[inline]
        pub fn upgrade(&self) -> Option<Arc<T>> {
            self.0.upgrade().map(Arc)
        }
    }

    impl<T: ?Sized> Clone for Weak<T> {
        #[inline]
        fn clone(&self) -> Self {
            Self(self.0.clone())
        }
    }

    impl<T> Default for Weak<T> {
        #[inline]
        fn default() -> Self {
            Self::new()
        }
    }

    // =========================================================================
    // Single-threaded `OnceLock`, `LazyLock`, `Mutex`, `RwLock`, `LocalCell`
    // =========================================================================

    pub struct OnceLock<T> {
        value: UnsafeCell<Option<T>>,
        initializing: Cell<bool>,
    }

    unsafe impl<T> Sync for OnceLock<T> {}
    unsafe impl<T: Send> Send for OnceLock<T> {}

    struct InitGuard<'a>(&'a Cell<bool>);
    impl Drop for InitGuard<'_> {
        fn drop(&mut self) {
            self.0.set(false);
        }
    }

    impl<T> OnceLock<T> {
        pub const fn new() -> Self {
            Self {
                value: UnsafeCell::new(None),
                initializing: Cell::new(false),
            }
        }

        #[inline]
        pub fn get(&self) -> Option<&T> {
            unsafe { (*self.value.get()).as_ref() }
        }

        #[inline]
        pub fn get_mut(&mut self) -> Option<&mut T> {
            self.value.get_mut().as_mut()
        }

        pub fn set(&self, value: T) -> Result<(), T> {
            if self.get().is_some() {
                return Err(value);
            }
            assert!(
                !self.initializing.replace(true),
                "recursive OnceLock::set"
            );
            let _guard = InitGuard(&self.initializing);
            unsafe { *self.value.get() = Some(value) };
            Ok(())
        }

        pub fn get_or_init<F: FnOnce() -> T>(&self, init: F) -> &T {
            if self.get().is_none() {
                assert!(
                    !self.initializing.replace(true),
                    "recursive OnceLock initialization"
                );
                let _guard = InitGuard(&self.initializing);
                unsafe { *self.value.get() = Some(init()) };
            }
            self.get().expect("OnceLock initialized")
        }
    }

    impl<T> Default for OnceLock<T> {
        fn default() -> Self {
            Self::new()
        }
    }

    impl<T: Clone> Clone for OnceLock<T> {
        fn clone(&self) -> Self {
            let cell = Self::new();
            if let Some(v) = self.get() {
                let _ = cell.set(v.clone());
            }
            cell
        }
    }

    impl<T: fmt::Debug> fmt::Debug for OnceLock<T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_tuple("OnceLock").field(&self.get()).finish()
        }
    }

    impl<T: PartialEq> PartialEq for OnceLock<T> {
        fn eq(&self, other: &Self) -> bool {
            self.get() == other.get()
        }
    }

    impl<T: Eq> Eq for OnceLock<T> {}

    pub struct LazyLock<T, F = fn() -> T> {
        cell: OnceLock<T>,
        init: Cell<Option<F>>,
    }

    unsafe impl<T, F> Sync for LazyLock<T, F> {}

    impl<T, F: FnOnce() -> T> LazyLock<T, F> {
        pub const fn new(init: F) -> Self {
            Self {
                cell: OnceLock::new(),
                init: Cell::new(Some(init)),
            }
        }
    }

    impl<T, F: FnOnce() -> T> Deref for LazyLock<T, F> {
        type Target = T;
        fn deref(&self) -> &T {
            self.cell.get_or_init(|| {
                let f = self.init.take().expect("LazyLock initializer already taken");
                f()
            })
        }
    }

    pub struct Mutex<T> {
        value: UnsafeCell<T>,
        locked: Cell<bool>,
    }

    unsafe impl<T> Sync for Mutex<T> {}
    unsafe impl<T: Send> Send for Mutex<T> {}

    pub struct MutexGuard<'a, T> {
        mutex: &'a Mutex<T>,
    }

    impl<T> Deref for MutexGuard<'_, T> {
        type Target = T;
        #[inline]
        fn deref(&self) -> &T {
            unsafe { &*self.mutex.value.get() }
        }
    }

    impl<T> DerefMut for MutexGuard<'_, T> {
        #[inline]
        fn deref_mut(&mut self) -> &mut T {
            unsafe { &mut *self.mutex.value.get() }
        }
    }

    impl<T> Drop for MutexGuard<'_, T> {
        #[inline]
        fn drop(&mut self) {
            self.mutex.locked.set(false);
        }
    }

    impl<T> Mutex<T> {
        pub const fn new(value: T) -> Self {
            Self {
                value: UnsafeCell::new(value),
                locked: Cell::new(false),
            }
        }

        #[inline]
        pub fn get_mut(&mut self) -> Result<&mut T, core::convert::Infallible> {
            Ok(self.value.get_mut())
        }

        #[inline]
        pub fn lock(&self) -> Result<MutexGuard<'_, T>, core::convert::Infallible> {
            assert!(
                !self.locked.replace(true),
                "recursive bare-metal Mutex::lock"
            );
            Ok(MutexGuard { mutex: self })
        }

        #[inline]
        pub fn into_inner(self) -> Result<T, core::convert::Infallible> {
            Ok(self.value.into_inner())
        }
    }

    impl<T: Default> Default for Mutex<T> {
        fn default() -> Self {
            Self::new(T::default())
        }
    }

    impl<T: fmt::Debug> fmt::Debug for Mutex<T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("Mutex").finish_non_exhaustive()
        }
    }

    pub type RwLock<T> = Mutex<T>;
    pub type RwLockReadGuard<'a, T> = MutexGuard<'a, T>;
    pub type RwLockWriteGuard<'a, T> = MutexGuard<'a, T>;

    impl<T> Mutex<T> {
        #[inline]
        pub fn read(&self) -> Result<MutexGuard<'_, T>, core::convert::Infallible> {
            self.lock()
        }

        #[inline]
        pub fn write(&self) -> Result<MutexGuard<'_, T>, core::convert::Infallible> {
            self.lock()
        }
    }

    pub struct LocalCell<T>(UnsafeCell<T>);

    unsafe impl<T> Sync for LocalCell<T> {}

    impl<T> LocalCell<T> {
        pub const fn new(value: T) -> Self {
            Self(UnsafeCell::new(value))
        }

        #[inline]
        pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
            f(unsafe { &*self.0.get() })
        }
    }

    // =========================================================================
    // Single-threaded Atomics (ARMv4T lacks hardware LDREX/STREX / AtomicU64)
    // =========================================================================

    pub mod atomic {
        use core::cell::Cell;
        pub use core::sync::atomic::{Ordering, compiler_fence, fence};

        macro_rules! impl_single_thread_int_atomic {
            ($Name:ident, $Int:ty) => {
                pub struct $Name(Cell<$Int>);
                unsafe impl Sync for $Name {}
                unsafe impl Send for $Name {}

                impl $Name {
                    #[inline]
                    pub const fn new(v: $Int) -> Self {
                        Self(Cell::new(v))
                    }

                    #[inline]
                    pub fn load(&self, _order: Ordering) -> $Int {
                        self.0.get()
                    }

                    #[inline]
                    pub fn store(&self, val: $Int, _order: Ordering) {
                        self.0.set(val);
                    }

                    #[inline]
                    pub fn swap(&self, val: $Int, _order: Ordering) -> $Int {
                        self.0.replace(val)
                    }

                    #[inline]
                    pub fn fetch_add(&self, val: $Int, _order: Ordering) -> $Int {
                        let prev = self.0.get();
                        self.0.set(prev.wrapping_add(val));
                        prev
                    }

                    #[inline]
                    pub fn fetch_sub(&self, val: $Int, _order: Ordering) -> $Int {
                        let prev = self.0.get();
                        self.0.set(prev.wrapping_sub(val));
                        prev
                    }

                    #[inline]
                    pub fn compare_exchange(
                        &self,
                        current: $Int,
                        new: $Int,
                        _success: Ordering,
                        _failure: Ordering,
                    ) -> Result<$Int, $Int> {
                        let prev = self.0.get();
                        if prev == current {
                            self.0.set(new);
                            Ok(prev)
                        } else {
                            Err(prev)
                        }
                    }

                    #[inline]
                    pub fn try_update<F: FnMut($Int) -> Option<$Int>>(
                        &self,
                        _set_order: Ordering,
                        _fetch_order: Ordering,
                        mut f: F,
                    ) -> Result<$Int, $Int> {
                        let prev = self.0.get();
                        match f(prev) {
                            Some(next) => {
                                self.0.set(next);
                                Ok(prev)
                            }
                            None => Err(prev),
                        }
                    }

                    #[inline]
                    pub fn fetch_update<F: FnMut($Int) -> Option<$Int>>(
                        &self,
                        set_order: Ordering,
                        fetch_order: Ordering,
                        f: F,
                    ) -> Result<$Int, $Int> {
                        self.try_update(set_order, fetch_order, f)
                    }
                }

                impl Default for $Name {
                    fn default() -> Self {
                        Self::new(0)
                    }
                }

                impl core::fmt::Debug for $Name {
                    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                        core::fmt::Debug::fmt(&self.0.get(), f)
                    }
                }
            };
        }

        impl_single_thread_int_atomic!(AtomicU8, u8);
        impl_single_thread_int_atomic!(AtomicU16, u16);
        impl_single_thread_int_atomic!(AtomicU32, u32);
        impl_single_thread_int_atomic!(AtomicU64, u64);
        impl_single_thread_int_atomic!(AtomicUsize, usize);
        impl_single_thread_int_atomic!(AtomicI32, i32);
        impl_single_thread_int_atomic!(AtomicIsize, isize);

        pub struct AtomicBool(Cell<bool>);
        unsafe impl Sync for AtomicBool {}
        unsafe impl Send for AtomicBool {}

        impl AtomicBool {
            #[inline]
            pub const fn new(v: bool) -> Self {
                Self(Cell::new(v))
            }

            #[inline]
            pub fn load(&self, _order: Ordering) -> bool {
                self.0.get()
            }

            #[inline]
            pub fn store(&self, val: bool, _order: Ordering) {
                self.0.set(val);
            }

            #[inline]
            pub fn swap(&self, val: bool, _order: Ordering) -> bool {
                self.0.replace(val)
            }
        }

        impl Default for AtomicBool {
            fn default() -> Self {
                Self::new(false)
            }
        }

        impl core::fmt::Debug for AtomicBool {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                core::fmt::Debug::fmt(&self.0.get(), f)
            }
        }
    }

    // =========================================================================
    // Drop-in `HashMap` & `HashSet` with `WordBuildHasher`
    // =========================================================================

    #[repr(transparent)]
    #[derive(Clone)]
    pub struct HashMap<K, V, S = WordBuildHasher>(pub hashbrown::HashMap<K, V, S>);

    impl<K, V> HashMap<K, V, WordBuildHasher> {
        #[inline]
        pub const fn new() -> Self {
            Self(hashbrown::HashMap::with_hasher(WordBuildHasher))
        }

        #[inline]
        pub fn with_capacity(capacity: usize) -> Self {
            Self(hashbrown::HashMap::with_capacity_and_hasher(
                capacity,
                WordBuildHasher,
            ))
        }
    }

    impl<K, V, S: Default> Default for HashMap<K, V, S> {
        #[inline]
        fn default() -> Self {
            Self(hashbrown::HashMap::with_hasher(S::default()))
        }
    }

    impl<K, V, S> HashMap<K, V, S> {
        #[inline]
        pub fn into_keys(self) -> hashbrown::hash_map::IntoKeys<K, V> {
            self.0.into_keys()
        }

        #[inline]
        pub fn into_values(self) -> hashbrown::hash_map::IntoValues<K, V> {
            self.0.into_values()
        }
    }

    impl<K, V, S> Deref for HashMap<K, V, S> {
        type Target = hashbrown::HashMap<K, V, S>;
        #[inline]
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }

    impl<K, V, S> DerefMut for HashMap<K, V, S> {
        #[inline]
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }

    impl<K: fmt::Debug, V: fmt::Debug, S> fmt::Debug for HashMap<K, V, S> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            fmt::Debug::fmt(&self.0, f)
        }
    }

    impl<K: Eq + Hash, V: PartialEq, S: BuildHasher> PartialEq for HashMap<K, V, S> {
        fn eq(&self, other: &Self) -> bool {
            self.0 == other.0
        }
    }

    impl<K: Eq + Hash, V: Eq, S: BuildHasher> Eq for HashMap<K, V, S> {}

    impl<K, V, S, Q: ?Sized> Index<&Q> for HashMap<K, V, S>
    where
        K: Eq + Hash + Borrow<Q>,
        Q: Eq + Hash,
        S: BuildHasher,
    {
        type Output = V;
        #[inline]
        fn index(&self, key: &Q) -> &V {
            &self.0[key]
        }
    }

    impl<K: Eq + Hash, V, S: BuildHasher + Default> core::iter::FromIterator<(K, V)>
        for HashMap<K, V, S>
    {
        #[inline]
        fn from_iter<T: IntoIterator<Item = (K, V)>>(iter: T) -> Self {
            Self(iter.into_iter().collect())
        }
    }

    impl<K: Eq + Hash, V, const N: usize> From<[(K, V); N]> for HashMap<K, V, WordBuildHasher> {
        #[inline]
        fn from(arr: [(K, V); N]) -> Self {
            arr.into_iter().collect()
        }
    }

    impl<K: Eq + Hash, V, S: BuildHasher> Extend<(K, V)> for HashMap<K, V, S> {
        #[inline]
        fn extend<T: IntoIterator<Item = (K, V)>>(&mut self, iter: T) {
            self.0.extend(iter);
        }
    }

    impl<K, V, S> IntoIterator for HashMap<K, V, S> {
        type Item = (K, V);
        type IntoIter = hashbrown::hash_map::IntoIter<K, V>;
        #[inline]
        fn into_iter(self) -> Self::IntoIter {
            self.0.into_iter()
        }
    }

    impl<'a, K, V, S> IntoIterator for &'a HashMap<K, V, S> {
        type Item = (&'a K, &'a V);
        type IntoIter = hashbrown::hash_map::Iter<'a, K, V>;
        #[inline]
        fn into_iter(self) -> Self::IntoIter {
            self.0.iter()
        }
    }

    impl<'a, K, V, S> IntoIterator for &'a mut HashMap<K, V, S> {
        type Item = (&'a K, &'a mut V);
        type IntoIter = hashbrown::hash_map::IterMut<'a, K, V>;
        #[inline]
        fn into_iter(self) -> Self::IntoIter {
            self.0.iter_mut()
        }
    }

    #[cfg(feature = "serde")]
    impl<K, V, S> serde::Serialize for HashMap<K, V, S>
    where
        K: Eq + Hash + serde::Serialize,
        V: serde::Serialize,
        S: BuildHasher,
    {
        fn serialize<Ser: serde::Serializer>(&self, serializer: Ser) -> Result<Ser::Ok, Ser::Error> {
            self.0.serialize(serializer)
        }
    }

    #[cfg(feature = "serde")]
    impl<'de, K, V, S> serde::Deserialize<'de> for HashMap<K, V, S>
    where
        K: Eq + Hash + serde::Deserialize<'de>,
        V: serde::Deserialize<'de>,
        S: BuildHasher + Default,
    {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            hashbrown::HashMap::<K, V, S>::deserialize(deserializer).map(Self)
        }
    }

    #[repr(transparent)]
    #[derive(Clone)]
    pub struct HashSet<T, S = WordBuildHasher>(pub hashbrown::HashSet<T, S>);

    impl<T> HashSet<T, WordBuildHasher> {
        #[inline]
        pub const fn new() -> Self {
            Self(hashbrown::HashSet::with_hasher(WordBuildHasher))
        }

        #[inline]
        pub fn with_capacity(capacity: usize) -> Self {
            Self(hashbrown::HashSet::with_capacity_and_hasher(
                capacity,
                WordBuildHasher,
            ))
        }
    }

    impl<T, S: Default> Default for HashSet<T, S> {
        #[inline]
        fn default() -> Self {
            Self(hashbrown::HashSet::with_hasher(S::default()))
        }
    }

    impl<T, S> Deref for HashSet<T, S> {
        type Target = hashbrown::HashSet<T, S>;
        #[inline]
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }

    impl<T, S> DerefMut for HashSet<T, S> {
        #[inline]
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }

    impl<T: fmt::Debug, S> fmt::Debug for HashSet<T, S> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            fmt::Debug::fmt(&self.0, f)
        }
    }

    impl<T: Eq + Hash, S: BuildHasher> PartialEq for HashSet<T, S> {
        fn eq(&self, other: &Self) -> bool {
            self.0 == other.0
        }
    }

    impl<T: Eq + Hash, S: BuildHasher> Eq for HashSet<T, S> {}

    impl<T: Eq + Hash, S: BuildHasher + Default> core::iter::FromIterator<T> for HashSet<T, S> {
        #[inline]
        fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
            Self(iter.into_iter().collect())
        }
    }

    impl<T: Eq + Hash, const N: usize> From<[T; N]> for HashSet<T, WordBuildHasher> {
        #[inline]
        fn from(arr: [T; N]) -> Self {
            arr.into_iter().collect()
        }
    }

    impl<T: Eq + Hash, S: BuildHasher> Extend<T> for HashSet<T, S> {
        #[inline]
        fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
            self.0.extend(iter);
        }
    }

    impl<T, S> IntoIterator for HashSet<T, S> {
        type Item = T;
        type IntoIter = hashbrown::hash_set::IntoIter<T>;
        #[inline]
        fn into_iter(self) -> Self::IntoIter {
            self.0.into_iter()
        }
    }

    impl<'a, T, S> IntoIterator for &'a HashSet<T, S> {
        type Item = &'a T;
        type IntoIter = hashbrown::hash_set::Iter<'a, T>;
        #[inline]
        fn into_iter(self) -> Self::IntoIter {
            self.0.iter()
        }
    }

    #[cfg(feature = "serde")]
    impl<T, S> serde::Serialize for HashSet<T, S>
    where
        T: Eq + Hash + serde::Serialize,
        S: BuildHasher,
    {
        fn serialize<Ser: serde::Serializer>(&self, serializer: Ser) -> Result<Ser::Ok, Ser::Error> {
            self.0.serialize(serializer)
        }
    }

    #[cfg(feature = "serde")]
    impl<'de, T, S> serde::Deserialize<'de> for HashSet<T, S>
    where
        T: Eq + Hash + serde::Deserialize<'de>,
        S: BuildHasher + Default,
    {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            hashbrown::HashSet::<T, S>::deserialize(deserializer).map(Self)
        }
    }

    pub struct LazyLocal<T, F = fn() -> T>(LazyLock<T, F>);

    unsafe impl<T, F> Sync for LazyLocal<T, F> {}

    impl<T, F: FnOnce() -> T> LazyLocal<T, F> {
        pub const fn new(init: F) -> Self {
            Self(LazyLock::new(init))
        }

        #[inline]
        pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
            f(&self.0)
        }
    }
}

/// Bare-metal substitute for `std::thread_local!`: declares a static single-threaded `LocalCell` / `LazyLocal`.
#[cfg(target_os = "none")]
#[macro_export]
macro_rules! gba_thread_local {
    ($(#[$attr:meta])* $vis:vis static $name:ident : $ty:ty = const { $init:expr } ; $($rest:tt)*) => {
        $(#[$attr])*
        $vis static $name: $crate::platform::bare_metal::LocalCell<$ty> =
            $crate::platform::bare_metal::LocalCell::new($init);
        $crate::gba_thread_local!($($rest)*);
    };
    ($(#[$attr:meta])* $vis:vis static $name:ident : $ty:ty = $init:expr ; $($rest:tt)*) => {
        $(#[$attr])*
        $vis static $name: $crate::platform::bare_metal::LazyLocal<$ty> =
            $crate::platform::bare_metal::LazyLocal::new(|| $init);
        $crate::gba_thread_local!($($rest)*);
    };
    () => {};
}

#[cfg(target_os = "none")]
#[macro_export]
macro_rules! gba_noop_print {
    ($($arg:tt)*) => {{
        let _ = core::format_args!($($arg)*);
    }};
}

#[cfg(target_os = "none")]
pub mod std_shim {
    pub use alloc::{borrow, boxed, fmt, rc, slice, str, string, vec};
    pub use core::{
        any, array, ascii, cell, char, clone, cmp, convert, default, error, f32, f64, ffi, future,
        hash, hint, i8, i16, i32, i64, i128, isize, iter, marker, mem, num, ops, option, panic,
        pin, primitive, ptr, result, task, time, u8, u16, u32, u64, u128, usize,
    };
    pub use crate::gba_thread_local as thread_local;
    pub use crate::gba_noop_print as eprintln;
    pub use crate::gba_noop_print as println;
    pub use crate::gba_noop_print as eprint;
    pub use crate::gba_noop_print as print;

    pub mod collections {
        pub use super::super::bare_metal::{HashMap, HashSet};
        pub use alloc::collections::{
            BTreeMap, BTreeSet, BinaryHeap, LinkedList, TryReserveError, VecDeque, binary_heap,
            btree_map, btree_set, linked_list, vec_deque,
        };
        pub mod hash_map {
            pub use super::super::super::bare_metal::HashMap;
            pub use hashbrown::hash_map::{Entry, IntoIter, Iter, IterMut, Keys, OccupiedEntry, VacantEntry, Values, ValuesMut};
        }
        pub mod hash_set {
            pub use super::super::super::bare_metal::HashSet;
            pub use hashbrown::hash_set::{IntoIter, Iter};
        }
    }

    pub mod sync {
        pub use super::super::bare_metal::{
            Arc, LazyLock, LocalCell, Mutex, MutexGuard, OnceLock, RwLock, RwLockReadGuard,
            RwLockWriteGuard, Weak, atomic,
        };
    }

    pub mod thread {
        pub use crate::gba_thread_local as LocalKey;
    }

    pub mod io {
        use alloc::string::String;
        use core::fmt;

        #[derive(Debug, Clone)]
        pub struct Error(String);

        impl Error {
            pub fn other(msg: impl fmt::Display) -> Self {
                Self(alloc::format!("{msg}"))
            }
        }

        impl fmt::Display for Error {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl core::error::Error for Error {}

        pub type Result<T> = core::result::Result<T, Error>;

        pub trait Write {
            fn write(&mut self, buf: &[u8]) -> Result<usize>;
            fn flush(&mut self) -> Result<()> {
                Ok(())
            }
            fn write_all(&mut self, mut buf: &[u8]) -> Result<()> {
                while !buf.is_empty() {
                    let n = self.write(buf)?;
                    if n == 0 {
                        return Err(Error::other("write zero"));
                    }
                    buf = &buf[n..];
                }
                Ok(())
            }
            fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> Result<()> {
                struct Adapter<'a, W: ?Sized>(&'a mut W);
                impl<W: Write + ?Sized> fmt::Write for Adapter<'_, W> {
                    fn write_str(&mut self, s: &str) -> fmt::Result {
                        self.0.write_all(s.as_bytes()).map_err(|_| fmt::Error)
                    }
                }
                fmt::write(&mut Adapter(self), args).map_err(|_| Error::other("write_fmt error"))
            }
        }

        pub struct Cursor<T> {
            inner: T,
            pos: u64,
        }

        impl<T> Cursor<T> {
            #[inline]
            pub const fn new(inner: T) -> Self {
                Self { inner, pos: 0 }
            }

            #[inline]
            pub const fn position(&self) -> u64 {
                self.pos
            }

            #[inline]
            pub fn set_position(&mut self, pos: u64) {
                self.pos = pos;
            }

            #[inline]
            pub fn into_inner(self) -> T {
                self.inner
            }
        }

        impl Write for Cursor<&mut [u8]> {
            fn write(&mut self, buf: &[u8]) -> Result<usize> {
                let pos = (self.pos as usize).min(self.inner.len());
                let rem = &mut self.inner[pos..];
                let n = rem.len().min(buf.len());
                rem[..n].copy_from_slice(&buf[..n]);
                self.pos += n as u64;
                Ok(n)
            }
        }
    }
}

#[cfg(target_os = "none")]
pub mod alloc_prelude {
    pub use super::std_shim as std;
    pub use crate::gba_thread_local as thread_local;
    pub use crate::gba_noop_print as eprintln;
    pub use crate::gba_noop_print as println;
    pub use crate::gba_noop_print as eprint;
    pub use crate::gba_noop_print as print;
    pub use alloc::borrow::ToOwned;
    pub use alloc::boxed::Box;
    pub use alloc::format;
    pub use alloc::string::{String, ToString};
    pub use alloc::vec;
    pub use alloc::vec::Vec;
    pub use core::convert::{TryFrom, TryInto};
    pub use core::iter::FromIterator;
    pub use core::prelude::rust_2021::*;
    pub use core::{
        assert, assert_eq, assert_ne, cfg, column, compile_error, concat, debug_assert,
        debug_assert_eq, debug_assert_ne, env, file, include, include_bytes, include_str, line,
        matches, module_path, option_env, panic, stringify, todo, unimplemented, unreachable,
        write, writeln,
    };
}

#[cfg(test)]
mod tests {
    use super::bare_metal::{Arc, HashMap, HashSet, Mutex, OnceLock};
    use super::{WordBuildHasher, ceil_f32_i32, floor_f32_i32, round_f32_i32};
    use core::hash::BuildHasher;

    #[test]
    fn word_hasher_distinguishes_keys_and_populates_upper_bits() {
        let h1 = WordBuildHasher.hash_one("PalletTown");
        let h2 = WordBuildHasher.hash_one("ViridianCity");
        assert_ne!(h1, h2);
        assert_ne!(h1 >> 57, 0);
    }

    #[test]
    fn float_rounding_helpers_match_std_ieee754() {
        let mut samples = vec![
            0.0f32,
            -0.0,
            f32::from_bits(1),
            f32::from_bits(0x8000_0001),
            0.49999997,
            -0.49999997,
            0.5,
            -0.5,
            0.50000006,
            -0.50000006,
            1.0,
            -1.0,
            1.5,
            -1.5,
            128.25,
            -128.75,
            240.0,
            -160.0,
            8_388_607.5,
            -8_388_607.5,
            8_388_608.0,
            -8_388_608.0,
            16_777_216.0,
            -16_777_216.0,
            i32::MIN as f32,
            i32::MAX as f32,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NAN,
        ];
        for k in -512..=512 {
            for frac in [-0.75f32, -0.5, -0.25, 0.0, 0.25, 0.5, 0.75] {
                let v = (k as f32) + frac;
                samples.push(v);
                samples.push(f32::from_bits(v.to_bits().wrapping_sub(1)));
                samples.push(f32::from_bits(v.to_bits().wrapping_add(1)));
            }
        }
        for v in samples {
            assert_eq!(round_f32_i32(v), v.round() as i32, "round({v:?})");
            assert_eq!(floor_f32_i32(v), v.floor() as i32, "floor({v:?})");
            assert_eq!(ceil_f32_i32(v), v.ceil() as i32, "ceil({v:?})");
        }
    }

    #[test]
    fn bare_metal_primitives_work_and_guard_recursion() {
        let mut map = HashMap::new();
        map.insert("BULBASAUR", 1u16);
        assert_eq!(map.get("BULBASAUR"), Some(&1));

        let mut set = HashSet::new();
        set.insert("FLAG_TEST");
        assert!(set.contains("FLAG_TEST"));

        let s: Arc<str> = Arc::from("PIKACHU");
        assert_eq!(&*s, "PIKACHU");

        let lock = OnceLock::new();
        assert_eq!(*lock.get_or_init(|| 42), 42);

        let mutex = Mutex::new(7);
        *mutex.lock().unwrap() = 9;
        assert_eq!(*mutex.lock().unwrap(), 9);
    }
}
