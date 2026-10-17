//! The script variable layer (`VAR_*`): the store behind `setvar`/`compare`/
//! `goto_if_eq`, plus the two-tier lifetime the decomp gives it.
//!
//! In the reference the vars live in one array inside the save block and the
//! script engine indexes it by `id - VARS_START` (0x4000):
//! `GetVarPointer` (`src/event_data.c:185-214`) returns
//! `&gSaveBlock1Ptr->vars[idx - VARS_START]` for every id below
//! `SPECIAL_VARS_START` (0x8000) and `gSpecialVars[idx - SPECIAL_VARS_START]`
//! above it. The array is zeroed at new-game time (`InitEventData`,
//! `src/event_data.c:42-47`), **except** for the temp block, which every map
//! transition wipes: `ClearTempFieldEventData` (`src/event_data.c:49-56`) memsets
//! `vars + (TEMP_VARS_START - VARS_START)` for `TEMP_VARS_SIZE`
//! (= `VAR_TEMP_0..VAR_TEMP_F`, `include/constants/vars.h:6-22`), and it runs
//! from both map loaders (`src/overworld.c:762` `LoadMapFromCameraTransition`,
//! `:797` `LoadMapFromWarp`).
//!
//! So the lifetime rules this port mirrors are:
//!
//! * `VAR_TEMP_*` (0x4000-0x400F) — saved for continue, cleared on map transitions.
//! * `VAR_0x8000+` (`gSpecialVars`, e.g. `VAR_FACING`, `VAR_RESULT`) — scratch,
//!   not saved.
//! * everything else — `VAR_MAP_SCENE_*` (0x4050+), `VAR_0x40xx` — **persisted
//!   in the save**, never reset by a map load. "Per map" here means "the map
//!   scene this var narrates", not "reset when the map loads": `VAR_MAP_SCENE_*`
//!   is exactly the state a map's scripts read to decide *what stage* the scene
//!   is in (the OnTransition scripts branch on it), so it has to outlive the
//!   visit.
//!
//! Vars are keyed by their decomp names (`"VAR_MAP_SCENE_ROUTE16"`), the same
//! spelling the map assets use in `coord_events[].var`, so a trigger's
//! `var`/`var_value` pair can be compared directly.

use std::collections::BTreeMap;

/// `SPECIAL_VARS_START` (`include/constants/vars.h:313`; the block runs to
/// `SPECIAL_VARS_END` 0x8014 at `:337`): ids at or above it are the scratch
/// `gSpecialVars` array.
pub const SPECIAL_VARS_START: u16 = 0x8000;

/// Whether a var lives in the temp block — zeroed by `ClearTempFieldEventData`
/// on each map transition (not save continue). That is the `VAR_TEMP_*` family alone; the `VAR_0x8xxx`
/// special vars are *scratch*, not temp (see [`is_scratch`]).
pub fn is_temp(name: &str) -> bool {
    name.starts_with("VAR_TEMP_")
        // The temp *flag* block shares the loader's wipe
        // (`ClearTempFieldEventData` memsets `flags + TEMP_FLAGS_START/8` right
        // next to the temp vars, src/event_data.c:49-56), so `FLAG_TEMP_*`
        // entries are kept here and cleared with them.
        || name.starts_with("FLAG_TEMP_")
}

/// Whether a var lives in `gSpecialVars` (`SPECIAL_VARS_START` 0x8000 up to
/// `SPECIAL_VARS_END` 0x8014): `VAR_0x8004..`, `VAR_FACING`, `VAR_RESULT`,
/// `VAR_LAST_TALKED`… `GetVarPointer` hands those back as
/// `gSpecialVars[idx - SPECIAL_VARS_START]` (`src/event_data.c:185-214`), a
/// separate EWRAM array that `ClearTempFieldEventData` **never touches** — so
/// they are not saved, but they *do* survive a map load (M576: the Seagallop
/// crossing reads `VAR_0x8006` back after the warp, which only works if the
/// block outlives the map).
pub fn is_scratch(name: &str) -> bool {
    name.starts_with("VAR_0x8") || matches!(name,"VAR_FACING"|"VAR_RESULT"|"VAR_ITEM_ID"|"VAR_LAST_TALKED"|"VAR_MON_BOX_ID"|"VAR_MON_BOX_POS"|"VAR_TEXT_COLOR"|"VAR_PREV_TEXT_COLOR")
}

/// The `VAR_*` store: save-block vars plus the temp block the map loader wipes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VarStore {
    saved: BTreeMap<String, u16>,
    temp: BTreeMap<String, u16>,
    /// `gSpecialVars` (0x8000+): scratch — not saved, not wiped by a map load.
    scratch: BTreeMap<String, u16>,
}

impl VarStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// `VarGet` (`src/event_data.c:216-224`): unset vars read 0.
    pub fn get(&self, name: &str) -> u16 {
        if is_temp(name) {
            self.temp.get(name).copied().unwrap_or(0)
        } else if is_scratch(name) {
            self.scratch.get(name).copied().unwrap_or(0)
        } else {
            self.saved.get(name).copied().unwrap_or(0)
        }
    }

    /// `VarSet` (`src/event_data.c:226-234`) — `setvar`.
    pub fn set(&mut self, name: &str, value: u16) {
        if is_temp(name) {
            self.temp.insert(name.to_string(), value);
        } else if is_scratch(name) {
            self.scratch.insert(name.to_string(), value);
        } else {
            self.saved.insert(name.to_string(), value);
        }
    }

    /// `ClearTempFieldEventData`'s var half: called from every map loader
    /// (`src/overworld.c:762`, `:797`).
    pub fn clear_temp(&mut self) {
        self.temp.clear();
    }

    /// `clearflag`-style reset of a single var to 0.
    pub fn clear(&mut self, name: &str) {
        if is_temp(name) {
            self.temp.remove(name);
        } else if is_scratch(name) {
            self.scratch.remove(name);
        } else {
            self.saved.remove(name);
        }
    }

    /// Save-block vars include the temporary map block. Only gSpecialVars
    /// are scratch; continue restores map temps before on-load scripts.
    pub fn saved_pairs(&self) -> Vec<(String, u16)> {
        self.saved.iter().chain(self.temp.iter()).map(|(k, v)| (k.clone(), *v)).collect()
    }

    pub fn from_saved_pairs(pairs: &[(String, u16)]) -> Self {
        let mut store = Self::new();
        for (k, v) in pairs {
            if !is_scratch(k) {store.set(k, *v);}
        }
        store
    }

    /// Number of live saved vars (debug/JSON dumps).
    pub fn saved_len(&self) -> usize {
        self.saved.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The two lifetimes: temp vars die with the map load, the save-block ones
    /// (the `VAR_MAP_SCENE_*` family included) survive it.
    #[test]
    fn temp_vars_clear_on_map_load_and_saved_ones_do_not() {
        let mut v = VarStore::new();
        v.set("VAR_TEMP_1", 7);
        v.set("VAR_MAP_SCENE_ROUTE16", 1);
        v.set("VAR_0x8008", 4); // special var (gSpecialVars)
        v.set("VAR_FACING", 2);
        v.set("FLAG_TEMP_2", 1);
        assert_eq!(v.get("VAR_TEMP_1"), 7);
        assert_eq!(v.get("FLAG_TEMP_2"), 1, "temp flags live here too");
        assert_eq!(v.get("VAR_MAP_SCENE_ROUTE16"), 1);
        v.clear_temp();
        assert_eq!(v.get("VAR_TEMP_1"), 0, "TEMP_VARS_START block is wiped");
        // `gSpecialVars` is EWRAM scratch, *not* part of the wipe: M576's
        // Seagallop crossing reads `VAR_0x8006` back after the warp.
        assert_eq!(v.get("VAR_0x8008"), 4, "gSpecialVars survives the wipe");
        assert_eq!(v.get("VAR_FACING"), 2, "VAR_FACING is a special var");
        assert_eq!(v.get("FLAG_TEMP_2"), 0, "temp flags share the wipe");
        assert_eq!(v.get("VAR_MAP_SCENE_ROUTE16"), 1, "map scene var persists");
    }

    /// Unset vars read 0 (`VarGet` returns the zeroed slot, `event_data.c:216`).
    #[test]
    fn unset_vars_read_zero() {
        let v = VarStore::new();
        assert_eq!(v.get("VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN"), 0);
        assert_eq!(v.get("VAR_TEMP_F"), 0);
    }

    /// The save round-trip carries the saved block and drops the scratch.
    #[test]
    fn save_round_trip_keeps_map_temps_but_drops_special_scratch() {
        let mut v = VarStore::new();
        v.set("VAR_MAP_SCENE_ROUTE23", 3);
        v.set("VAR_TEMP_2", 9);
        v.set("VAR_RESULT",1);
        let pairs = v.saved_pairs();
        assert_eq!(pairs, vec![("VAR_MAP_SCENE_ROUTE23".to_string(), 3),("VAR_TEMP_2".to_string(),9)]);
        let mut back = VarStore::from_saved_pairs(&pairs);
        assert_eq!(back.get("VAR_MAP_SCENE_ROUTE23"), 3);
        assert_eq!(back.get("VAR_TEMP_2"), 9);
        assert_eq!(back.get("VAR_RESULT"),0);
        assert_eq!(back.saved_len(), 1);
        back.clear_temp();assert_eq!(back.get("VAR_TEMP_2"),0);assert_eq!(back.get("VAR_MAP_SCENE_ROUTE23"),3);
        assert_eq!(VarStore::from_saved_pairs(&[("VAR_RESULT".into(),7)]).get("VAR_RESULT"),0);
    }

    /// `clear` mirrors `setvar X, 0` on a single var without touching the rest.
    #[test]
    fn clear_zeroes_one_var() {
        let mut v = VarStore::new();
        v.set("VAR_MAP_SCENE_ROUTE16", 1);
        v.set("VAR_MAP_SCENE_ROUTE23", 8);
        v.clear("VAR_MAP_SCENE_ROUTE16");
        assert_eq!(v.get("VAR_MAP_SCENE_ROUTE16"), 0);
        assert_eq!(v.get("VAR_MAP_SCENE_ROUTE23"), 8);
    }
}
