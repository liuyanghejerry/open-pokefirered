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
use std::sync::OnceLock;

const FLAGS_JSON: &str = include_str!("../../../assets/flags.json");

#[derive(serde::Deserialize)]
struct Raw {
    count: usize,
    ranges: Ranges,
    temp_cleared: Vec<String>,
    #[serde(default)]
    new_game_set: Vec<String>,
    flags: std::collections::BTreeMap<String, u16>,
}

#[derive(serde::Deserialize)]
struct Ranges {
    temp: Option<[u16; 2]>,
    trainer: Option<[u16; 2]>,
    sys: Option<[u16; 2]>,
    special: Option<[u16; 2]>,
}

/// The decomp's flag table (names and the ranges the engine treats specially).
pub struct Flags {
    by_name: std::collections::HashMap<&'static str, u16>,
    by_num: std::collections::HashMap<u16, &'static str>,
    temp: (u16, u16),
    temp_cleared: Vec<&'static str>,
    new_game_set: Vec<&'static str>,
    count: usize,
}

impl Flags {
    pub fn shared() -> &'static Flags {
        static TABLE: OnceLock<Flags> = OnceLock::new();
        TABLE.get_or_init(|| {
            let raw: Raw = serde_json::from_str(FLAGS_JSON).expect("flag table parses");
            let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
            let by_name: std::collections::HashMap<_, _> =
                raw.flags.into_iter().map(|(k, v)| (leak(k), v)).collect();
            // Keep the same first alias that the former per-flag scan chose,
            // but resolve it once. Debug observations also use the save view
            // every frame, so scanning the whole name table per bit is costly.
            let mut by_num = std::collections::HashMap::new();
            for (&name, &num) in &by_name {
                by_num.entry(num).or_insert(name);
            }
            Flags {
                by_name,
                by_num,
                temp: raw.ranges.temp.map(|r| (r[0], r[1])).unwrap_or((0, 0x1F)),
                temp_cleared: raw.temp_cleared.into_iter().map(leak).collect(),
                new_game_set: raw.new_game_set.into_iter().map(leak).collect(),
                count: raw.count,
            }
        })
    }

    /// `FLAG_HIDE_MEWTWO` -> 129; a bare number token passes through. `None`
    /// for a name the header does not carry.
    pub fn num(&self, token: &str) -> Option<u16> {
        if let Some(n) = self.by_name.get(token) {
            return Some(*n);
        }
        let t = token.strip_prefix("FLAG_0x").map(|h| format!("0x{h}"));
        match t.as_deref().unwrap_or(token) {
            t if t.starts_with("0x") || t.starts_with("0X") => {
                u16::from_str_radix(&t[2..], 16).ok()
            }
            t if t.chars().all(|c| c.is_ascii_digit()) && !t.is_empty() => t.parse().ok(),
            _ => None,
        }
    }

    /// `TEMP_FLAGS_START` .. `TEMP_FLAGS_END`, inclusive.
    pub fn temp_range(&self) -> (u16, u16) {
        self.temp
    }

    /// The system flags `ClearTempFieldEventData` clears alongside the temp
    /// block (`src/event_data.c:53-56`).
    pub fn cleared_with_temp(&self) -> &[&'static str] {
        &self.temp_cleared
    }

    /// The flags `EventScript_ResetAllMapFlags` sets on a fresh save
    /// (`data/event_scripts.s:1012-1062`, run by `src/new_game.c:149`) — the
    /// "not yet" half of every `FLAG_HIDE_*` the scenes later clear.
    pub fn new_game_set(&self) -> &[&'static str] {
        &self.new_game_set
    }

    /// How many names the header defines (1469 for this revision).
    pub fn count(&self) -> usize {
        self.count
    }
}

/// `gSaveBlock1Ptr->flags`: the set bits, keyed by the table above.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FlagSet {
    bits: BTreeSet<u16>,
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
    pub fn get(&self, token: &str) -> Option<bool> {
        let n = self.num(token)?;
        Some(self.bits.contains(&n))
    }

    pub fn get_num(&self, n: u16) -> bool {
        self.bits.contains(&n)
    }

    /// `FlagSet`; false when the token names no flag.
    pub fn set(&mut self, token: &str) -> bool {
        match self.num(token) {
            Some(n) => {
                self.bits.insert(n);
                true
            }
            None => false,
        }
    }

    /// `FlagClear`; false when the token names no flag.
    pub fn clear(&mut self, token: &str) -> bool {
        match self.num(token) {
            Some(n) => {
                self.bits.remove(&n);
                true
            }
            None => false,
        }
    }

    pub fn set_num(&mut self, n: u16) {
        self.bits.insert(n);
    }

    pub fn clear_num(&mut self, n: u16) {
        self.bits.remove(&n);
    }

    /// Quest Log copies the full 0x900-bit save-block flag array, including
    /// temporary flags and unnamed numeric bits. Special EWRAM is excluded.
    pub fn native_snapshot(&self) -> [u8; crate::quest_log::FLAG_BYTES] {
        let mut bytes = [0; crate::quest_log::FLAG_BYTES];
        for &bit in self.bits.range(..0x900) {
            bytes[usize::from(bit / 8)] |= 1 << (bit % 8);
        }
        bytes
    }

    /// Copy scene flags without running ClearTempFieldEventData or clearing
    /// special EWRAM flags. A subsequent map load applies its usual wipe.
    pub fn restore_native_snapshot(&mut self, bytes: &[u8; crate::quest_log::FLAG_BYTES]) {
        self.bits.retain(|bit| *bit >= 0x900);
        for (i, byte) in bytes.iter().enumerate() {
            for bit in 0..8 {
                if byte & (1 << bit) != 0 {
                    self.bits.insert((i * 8 + bit) as u16);
                }
            }
        }
    }

    /// `ClearTempFieldEventData`'s flag half: the temp range plus the five
    /// system flags the reference clears with it. Called from every map load.
    pub fn clear_temp(&mut self) {
        let (start, end) = Flags::shared().temp_range();
        self.bits.retain(|n| *n < start || *n > end);
        for name in Flags::shared().cleared_with_temp() {
            self.clear(name);
        }
    }

    /// The flags set, as names (save-side view; unknown numbers are skipped).
    pub fn saved_names(&self) -> Vec<String> {
        let table = Flags::shared();
        let mut out: Vec<String> = self
            .bits
            .iter()
            .filter_map(|n| table.by_num.get(n).map(|name| name.to_string()))
            .collect();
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
        self.bits.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bits.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
