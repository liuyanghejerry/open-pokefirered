//! The game-stat counters (`gSaveBlock2Ptr->gameStats`): `include/constants/
//! game_stat.h` tells `incrementgamestat`/`getgamestat` which slot to touch
//! (`GetGameStat`/`SetGameStat`, `src/game_stat.c:2-16`), and the port keeps
//! the same array (`assets/game_stats.json`, M574).
//!
//! Before this the port counted the few stats it cared about in one-off fields
//! (`ledges_hopped`, `total_steps`, …). Those still exist for save
//! compatibility, but the script-facing count is this table now.

use std::collections::BTreeMap;
use std::sync::OnceLock;

const STATS_JSON: &str = include_str!("../../../assets/game_stats.json");

#[derive(serde::Deserialize)]
struct Raw {
    names: Vec<String>,
}

struct Table {
    /// `id` -> `GAME_STAT_*` name (the header's own numbering).
    names: Vec<&'static str>,
    ids: BTreeMap<&'static str, usize>,
}

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        let raw: Raw = serde_json::from_str(STATS_JSON).expect("game stats parse");
        let names: Vec<&'static str> = raw
            .names
            .into_iter()
            .map(|n| -> &'static str { Box::leak(n.into_boxed_str()) })
            .collect();
        let ids = names.iter().enumerate().map(|(i, n)| (*n, i)).collect();
        Table { names, ids }
    })
}

/// The counter's id, or `None` for a name the header does not carry.
pub fn id_of(name: &str) -> Option<usize> {
    table().ids.get(name).copied()
}

/// How many counters the header defines (52).
pub fn count() -> usize {
    table().names.len()
}

/// The `GAME_STAT_*` names in id order (audits and tests iterate this).
pub fn names() -> &'static [&'static str] {
    &table().names
}

/// The counter array itself, indexed by id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GameStats {
    counts: Vec<u32>,
}

impl GameStats {
    pub fn new() -> Self {
        Self { counts: vec![0; count()] }
    }

    /// `GetGameStat` — an unknown name reads 0.
    pub fn get(&self, name: &str) -> u32 {
        id_of(name)
            .and_then(|id| self.counts.get(id).copied())
            .unwrap_or(0)
    }

    /// `SetGameStat`.
    pub fn set(&mut self, name: &str, value: u32) {
        if let Some(id) = id_of(name) {
            if self.counts.len() <= id {
                self.counts.resize(id + 1, 0);
            }
            self.counts[id] = value;
        }
    }

    /// `IncrementGameStat` (with the reference's 999999 wrap and its
    /// per-stat cap where one applies — the cap is 999999 for every counter
    /// the scripts here touch).
    pub fn increment(&mut self, name: &str) {
        let v = self.get(name).saturating_add(1).min(999_999);
        self.set(name, v);
    }

    /// Save-side view: `(name, count)` for the counters that are not zero.
    pub fn saved_pairs(&self) -> Vec<(String, u32)> {
        let names = names();
        self.counts
            .iter()
            .enumerate()
            .filter(|(_, c)| **c != 0)
            .map(|(i, c)| (names.get(i).unwrap_or(&"?").to_string(), *c))
            .collect()
    }

    pub fn from_saved_pairs(pairs: &[(String, u32)]) -> Self {
        let mut stats = Self::new();
        for (name, value) in pairs {
            stats.set(name, *value);
        }
        stats
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The table is the header's own numbering.
    #[test]
    fn the_table_carries_the_headers_numbering() {
        assert_eq!(count(), 52);
        assert_eq!(id_of("GAME_STAT_SAVED_GAME"), Some(0));
        assert_eq!(id_of("GAME_STAT_STEPS"), Some(5));
        assert_eq!(id_of("GAME_STAT_USED_CUT"), Some(18));
        assert_eq!(id_of("GAME_STAT_JUMPED_DOWN_LEDGES"), Some(43));
        assert_eq!(id_of("NOT_A_STAT"), None);
    }

    /// Counting, the round trip, and the unknown-name behaviour.
    #[test]
    fn counters_increment_and_round_trip() {
        let mut s = GameStats::new();
        assert_eq!(s.get("GAME_STAT_USED_CUT"), 0);
        s.increment("GAME_STAT_USED_CUT");
        s.increment("GAME_STAT_USED_CUT");
        s.set("GAME_STAT_STEPS", 1200);
        assert_eq!(s.get("GAME_STAT_USED_CUT"), 2);
        assert_eq!(s.get("GAME_STAT_STEPS"), 1200);
        assert_eq!(s.get("NOT_A_STAT"), 0, "unknown names read zero");
        let pairs = s.saved_pairs();
        assert_eq!(
            pairs,
            vec![
                ("GAME_STAT_STEPS".to_string(), 1200),
                ("GAME_STAT_USED_CUT".to_string(), 2)
            ],
            "only the non-zero counters ride the save"
        );
        let back = GameStats::from_saved_pairs(&pairs);
        assert_eq!(back.get("GAME_STAT_STEPS"), 1200);
        assert_eq!(back.get("GAME_STAT_USED_CUT"), 2);
    }
}
