//! The scripting flag layer (`FLAG_*`): the name -> number table of
//! `include/constants/flags.h` (`assets/flags.json`, M567) plus the store the
//! port keeps behind it.
//!
//! In the reference every flag is one bit of `gSaveBlock1Ptr->flags`
//! (`FlagGet`/`FlagSet`/`FlagClear`, `src/event_data.c`), indexed by the number
//! the header defines; scripts only ever name them. The port used to model this
//! with its own string list and a `hidden:FLAG_*` convention (the marker stood
//! for "this flag is set"), which is why the object-visibility rule had no way
//! to answer "is `FLAG_HIDE_MEWTWO` set?" — [`FlagSet`] is that answer.
//!
//! The ranges the callers care about:
//!
//! * `TEMP_FLAGS_START` .. `TEMP_FLAGS_END` (0x0-0x1F) — wiped by every map
//!   load (`ClearTempFieldEventData`, `src/event_data.c:49-56`). Cut trees and
//!   rock-smash rocks carry one of these as their object flag, which is why
//!   they grow back when you leave the map, and `SetHideObstacleFlag`
//!   (`src/event_object_movement.c:1467-1471`) sets `FLAG_TEMP_11`-`FLAG_TEMP_1F`
//!   for obstacles parked on the map's south edge.
//! * `TRAINER_FLAGS_START` .. `TRAINER_FLAGS_END` — the `FLAG_DEFEATED_*` half.
//! * `SYS_FLAGS` .. — the system flags (`FLAG_SYS_*`, `FLAG_WORLD_MAP_*`).
//! * `SPECIAL_FLAGS_START` .. — EWRAM flags, not in the save block
//!   (`FLAG_DONT_SHOW_MAP_NAME_POPUP`, …).

use std::collections::BTreeSet;

include!(concat!(env!("OUT_DIR"), "/static_flags.rs"));

/// The decomp's flag table (names and the ranges the engine treats specially).
pub struct Flags;

impl Flags {
    pub fn shared() -> &'static Flags {
        static TABLE: Flags = Flags;
        &TABLE
    }

    /// `FLAG_HIDE_MEWTWO` -> 129; a bare number token passes through. `None`
    /// for a name the header does not carry.
    pub fn num(&self, token: &str) -> Option<u16> {
        if let Ok(idx) = STATIC_FLAG_BY_NAME.binary_search_by_key(&token, |&(k, _)| k) {
            return Some(STATIC_FLAG_BY_NAME[idx].1);
        }
        if let Some(hex) = token.strip_prefix("FLAG_0x") {
            return u16::from_str_radix(hex, 16).ok();
        }
        match token {
            t if t.starts_with("0x") || t.starts_with("0X") => {
                u16::from_str_radix(&t[2..], 16).ok()
            }
            t if t.chars().all(|c| c.is_ascii_digit()) && !t.is_empty() => t.parse().ok(),
            _ => None,
        }
    }

    #[inline]
    pub fn name_by_num(&self, num: u16) -> Option<&'static str> {
        STATIC_FLAG_BY_NUM
            .binary_search_by_key(&num, |&(n, _)| n)
            .ok()
            .map(|i| STATIC_FLAG_BY_NUM[i].1)
    }

    /// `TEMP_FLAGS_START` .. `TEMP_FLAGS_END`, inclusive.
    pub fn temp_range(&self) -> (u16, u16) {
        STATIC_FLAG_TEMP_RANGE
    }

    /// The system flags `ClearTempFieldEventData` clears alongside the temp
    /// block (`src/event_data.c:53-56`).
    pub fn cleared_with_temp(&self) -> &[&'static str] {
        STATIC_FLAG_TEMP_CLEARED
    }

    /// The flags `EventScript_ResetAllMapFlags` sets on a fresh save
    /// (`data/event_scripts.s:1012-1062`, run by `src/new_game.c:149`) — the
    /// "not yet" half of every `FLAG_HIDE_*` the scenes later clear.
    pub fn new_game_set(&self) -> &[&'static str] {
        STATIC_FLAG_NEW_GAME_SET
    }

    /// How many names the header defines (1469 for this revision).
    pub fn count(&self) -> usize {
        STATIC_FLAG_COUNT
    }
}

const INLINE_FLAG_WORDS: usize = 64; // 4,096 inline flag bits (`512` bytes, `0 B` heap!)
const INLINE_FLAG_BITS: u16 = (INLINE_FLAG_WORDS * 64) as u16;

/// `gSaveBlock1Ptr->flags`: the set bits, keyed by the table above.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlagSet {
    words: [u64; INLINE_FLAG_WORDS],
    overflow: Option<Box<BTreeSet<u16>>>,
}

impl Default for FlagSet {
    fn default() -> Self {
        Self {
            words: [0; INLINE_FLAG_WORDS],
            overflow: None,
        }
    }
}

impl FlagSet {
    pub fn new() -> Self {
        Self::default()
    }

    /// The number behind a name (or number token); `None` when neither the
    /// table nor the token itself answers.
    pub fn num(&self, token: &str) -> Option<u16> {
        Flags::shared().num(token)
    }

    /// `FlagGet` for a name we carry. `None` = "not one of ours" (the caller
    /// falls back to whatever it modelled that state with).
    #[inline]
    pub fn get(&self, token: &str) -> Option<bool> {
        let n = self.num(token)?;
        Some(self.get_num(n))
    }

    #[inline]
    pub fn get_num(&self, n: u16) -> bool {
        if n < INLINE_FLAG_BITS {
            (self.words[(n >> 6) as usize] & (1u64 << (n & 63))) != 0
        } else {
            self.overflow.as_ref().is_some_and(|s| s.contains(&n))
        }
    }

    /// `FlagSet`; false when the token names no flag.
    pub fn set(&mut self, token: &str) -> bool {
        match self.num(token) {
            Some(n) => {
                self.set_num(n);
                true
            }
            None => false,
        }
    }

    /// `FlagClear`; false when the token names no flag.
    pub fn clear(&mut self, token: &str) -> bool {
        match self.num(token) {
            Some(n) => {
                self.clear_num(n);
                true
            }
            None => false,
        }
    }

    #[inline]
    pub fn set_num(&mut self, n: u16) {
        if n < INLINE_FLAG_BITS {
            self.words[(n >> 6) as usize] |= 1u64 << (n & 63);
        } else {
            self.overflow
                .get_or_insert_with(|| Box::new(BTreeSet::new()))
                .insert(n);
        }
    }

    #[inline]
    pub fn clear_num(&mut self, n: u16) {
        if n < INLINE_FLAG_BITS {
            self.words[(n >> 6) as usize] &= !(1u64 << (n & 63));
        } else if let Some(s) = self.overflow.as_mut() {
            s.remove(&n);
            if s.is_empty() {
                self.overflow = None;
            }
        }
    }

    /// Quest Log copies the full 0x900-bit save-block flag array, including
    /// temporary flags and unnamed numeric bits. Special EWRAM is excluded.
    pub fn native_snapshot(&self) -> [u8; crate::quest_log::FLAG_BYTES] {
        let mut bytes = [0; crate::quest_log::FLAG_BYTES];
        for (w_idx, &w) in self.words[..36].iter().enumerate() {
            bytes[w_idx * 8..(w_idx + 1) * 8].copy_from_slice(&w.to_le_bytes());
        }
        bytes
    }

    /// Copy scene flags without running ClearTempFieldEventData or clearing
    /// special EWRAM flags. A subsequent map load applies its usual wipe.
    pub fn restore_native_snapshot(&mut self, bytes: &[u8; crate::quest_log::FLAG_BYTES]) {
        for (w_idx, chunk) in bytes.chunks_exact(8).enumerate() {
            self.words[w_idx] = u64::from_le_bytes(chunk.try_into().unwrap());
        }
    }

    /// `ClearTempFieldEventData`'s flag half: the temp range plus the five
    /// system flags the reference clears with it. Called from every map load.
    pub fn clear_temp(&mut self) {
        let (start, end) = Flags::shared().temp_range();
        for n in start..=end {
            self.clear_num(n);
        }
        for name in Flags::shared().cleared_with_temp() {
            self.clear(name);
        }
    }

    /// The flags set, as names (save-side view; unknown numbers are skipped).
    pub fn saved_names(&self) -> Vec<String> {
        let table = Flags::shared();
        let mut out = Vec::new();
        for (w_idx, &mut_w) in self.words.iter().enumerate() {
            let mut w = mut_w;
            while w != 0 {
                let tz = w.trailing_zeros() as u16;
                let n = (w_idx as u16) * 64 + tz;
                if let Some(name) = table.name_by_num(n) {
                    out.push(name.to_string());
                }
                w &= w - 1;
            }
        }
        if let Some(s) = &self.overflow {
            for &n in s.iter() {
                if let Some(name) = table.name_by_num(n) {
                    out.push(name.to_string());
                }
            }
        }
        out.sort();
        out
    }

    pub fn from_names(names: &[String]) -> Self {
        let mut set = Self::new();
        for n in names {
            set.set(n);
        }
        set
    }

    /// How many flags are set (debug/JSON dumps).
    pub fn len(&self) -> usize {
        let base: usize = self.words.iter().map(|w| w.count_ones() as usize).sum();
        base + self.overflow.as_ref().map_or(0, |s| s.len())
    }

    pub fn is_empty(&self) -> bool {
        self.words.iter().all(|&w| w == 0) && self.overflow.as_ref().is_none_or(|s| s.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLAGS_JSON: &str = include_str!("../../../assets/flags.json");

    #[derive(serde::Deserialize)]
    struct Raw {
        flags: std::collections::BTreeMap<String, u16>,
    }

    #[test]
    fn saved_names_round_trip_all_named_bits_and_skip_unknown_numbers() {
        let raw: Raw = serde_json::from_str(FLAGS_JSON).unwrap();
        let mut flags = FlagSet::new();
        for name in raw.flags.keys() {
            assert!(flags.set(name));
        }
        let named = flags.clone();
        let unknown = (0..=u16::MAX)
            .find(|num| !raw.flags.values().any(|value| value == num))
            .unwrap();
        flags.set_num(unknown);
        let names = flags.saved_names();
        assert_eq!(
            names.len(),
            named.len(),
            "one saved name per bit, including aliases"
        );
        assert!(names.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(FlagSet::from_names(&names), named);
    }

    #[test]
    fn native_snapshot_keeps_temp_and_unnamed_bits_but_preserves_special_ewram() {
        let bytes = std::array::from_fn(|i| (i as u8).wrapping_mul(37).wrapping_add(11));
        let mut flags = FlagSet::new();
        flags.set("FLAG_DONT_SHOW_MAP_NAME_POPUP");
        flags.set_num(0x900);
        flags.restore_native_snapshot(&bytes);
        assert_eq!(flags.native_snapshot(), bytes);
        for bit in 0..0x900 {
            assert_eq!(
                flags.get_num(bit),
                bytes[usize::from(bit / 8)] & (1 << (bit % 8)) != 0
            );
        }
        assert_eq!(flags.get("FLAG_DONT_SHOW_MAP_NAME_POPUP"), Some(true));
        assert!(flags.get_num(0x900));
        let mut empty = bytes;
        empty[0] = 0;
        empty[287] = 0;
        flags.restore_native_snapshot(&empty);
        assert!(!flags.get_num(0));
        assert!(!flags.get_num(0x8ff));
        assert!(flags.get_num(0x900));
        flags.set("FLAG_TEMP_1");
        assert_eq!(flags.native_snapshot()[0] & 2, 2);
        flags.clear_temp();
        assert_eq!(&flags.native_snapshot()[..4], &[0; 4]);
        assert_eq!(flags.get("FLAG_DONT_SHOW_MAP_NAME_POPUP"), Some(true));
    }

    /// The table carries the header's names and the ranges the engine splits
    /// them into (`include/constants/flags.h`).
    #[test]
    fn the_table_holds_the_headers_names_and_ranges() {
        let t = Flags::shared();
        assert!(t.count() > 1400, "flag names: {}", t.count());
        assert_eq!(t.num("FLAG_TEMP_1"), Some(1));
        assert_eq!(t.num("FLAG_TEMP_1F"), Some(0x1F));
        assert_eq!(t.num("FLAG_HIDE_MEWTWO"), Some(129));
        assert_eq!(t.num("FLAG_DEFEATED_BROCK"), Some(0x4B0));
        assert_eq!(t.num("FLAG_SYS_B_DASH"), Some(2095));
        assert_eq!(t.num("0x4B0"), Some(0x4B0), "numbers pass through");
        assert_eq!(t.num("NOT_A_FLAG"), None);
        assert_eq!(t.temp_range(), (0, 0x1F));
    }

    /// The store answers by name, and `clear_temp` wipes exactly what
    /// `ClearTempFieldEventData` wipes (`src/event_data.c:49-56`).
    #[test]
    fn the_temp_block_and_the_five_system_flags_clear_together() {
        let mut f = FlagSet::new();
        f.set("FLAG_TEMP_12");
        f.set("FLAG_TEMP_1F");
        f.set("FLAG_HIDE_MEWTWO"); // 129, outside the temp range
        f.set("FLAG_SYS_SPECIAL_WILD_BATTLE");
        f.set("FLAG_SYS_B_DASH");
        f.set("FLAG_SYS_WHITE_FLUTE_ACTIVE");
        assert_eq!(f.get("FLAG_TEMP_1F"), Some(true));
        assert_eq!(f.get("NOT_A_FLAG"), None, "unknown names stay unknown");
        f.clear_temp();
        assert_eq!(f.get("FLAG_TEMP_12"), Some(false));
        assert_eq!(f.get("FLAG_TEMP_1F"), Some(false));
        assert_eq!(
            f.get("FLAG_HIDE_MEWTWO"),
            Some(true),
            "save-block flags stay"
        );
        assert_eq!(f.get("FLAG_SYS_WHITE_FLUTE_ACTIVE"), Some(false));
        assert_eq!(f.get("FLAG_SYS_SPECIAL_WILD_BATTLE"), Some(false));
        assert_eq!(
            f.get("FLAG_SYS_B_DASH"),
            Some(true),
            "not in the cleared five"
        );
        // Round trip through the save-side view.
        let names = f.saved_names();
        assert_eq!(
            names,
            vec![
                "FLAG_HIDE_MEWTWO".to_string(),
                "FLAG_SYS_B_DASH".to_string()
            ]
        );
        let mut g = FlagSet::from_names(&names);
        assert_eq!(g.get("FLAG_HIDE_MEWTWO"), Some(true));
        assert!(!g.set("NOT_A_FLAG"));
        g.clear("FLAG_HIDE_MEWTWO");
        assert_eq!(g.get("FLAG_HIDE_MEWTWO"), Some(false));
    }
}
