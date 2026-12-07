//! Wild encounter tables and the roll logic, following the decomp's
//! `src/wild_encounter.c`:
//!
//! - step onto a land-encounter tile (metatile attribute bits 24-26 == 1)
//! - 60% "global dice" gate (only when the previous tile's behavior differed)
//! - rate test: `rand % 1600 < rate * 16`
//! - slot by weights [20,20,10,10,10,10,5,5,4,4,1,1] / 100
//! - level uniform in [min, max]
//!
//! Randomness flows through a seedable LCG so tests (and later replays) are
//! deterministic.

use serde::Deserialize;

pub mod rate;

include!(concat!(env!("OUT_DIR"), "/static_encounters.rs"));

const ALTERING_CAVE: &str = "SixIsland_AlteringCave";

/// The original GetCurrentMapWildMonHeaderId and Pokédex area lookup
/// both fall back to the first header for an out-of-range save value.
pub(crate) const fn altering_cave_set(value: u16) -> u16 {
    if value < 9 { value } else { 0 }
}

/// `MAX_ENCOUNTER_RATE` — rate*16 tested against this.
const MAX_ENCOUNTER_RATE: u32 = 1600;

#[derive(Deserialize, Debug, Clone)]
pub struct WildMon {
    pub species: String,
    pub min_level: u8,
    pub max_level: u8,
}

impl WildMon {
    /// ChooseWildMonLevel always draws, including a one-level range.
    fn roll_level(&self, rng: &mut EncounterRng) -> u8 {
        let lo = self.min_level.min(self.max_level);
        let hi = self.min_level.max(self.max_level);
        lo + rng.next(u32::from(hi - lo) + 1) as u8
    }
}

#[derive(Deserialize, Debug, Clone)]
pub struct LandMons {
    pub rate: u16,
    pub mons: Vec<WildMon>,
}

/// One map's encounter tables (land + optional surf water).
#[derive(Deserialize, Debug, Clone)]
pub struct MapTable {
    pub rate: u16,
    #[serde(default)]
    pub mons: Vec<WildMon>,
    #[serde(default)]
    pub water: Option<LandMons>,
    #[serde(default)]
    pub fishing: Option<LandMons>,
    /// Rock Smash table (`rock_smash_mons`): five slots, one per smashed
    /// boulder (decomp `ChooseWildMonIndex_RockSmash`).
    #[serde(default)]
    pub rock_smash: Option<LandMons>,
}

impl StaticWildMon {
    fn to_owned(self) -> WildMon {
        WildMon {
            species: self.species.to_string(),
            min_level: self.min_level,
            max_level: self.max_level,
        }
    }
}

impl StaticLandMons {
    fn to_owned(self) -> LandMons {
        LandMons {
            rate: self.rate,
            mons: self.mons.iter().copied().map(StaticWildMon::to_owned).collect(),
        }
    }
}

impl StaticMapTable {
    fn into_owned(self) -> MapTable {
        MapTable {
            rate: self.rate,
            mons: self.mons.iter().copied().map(StaticWildMon::to_owned).collect(),
            water: self.water.map(StaticLandMons::to_owned),
            fishing: self.fishing.map(StaticLandMons::to_owned),
            rock_smash: self.rock_smash.map(StaticLandMons::to_owned),
        }
    }
}

/// Simple deterministic LCG (same shape as the GBA's Random()).
#[derive(Debug, Clone)]
pub struct EncounterRng {
    state: u32,
    /// How many draws this stream has served — the debug traces carry it so a
    /// run that *shifts* the call order (or spends one draw more somewhere)
    /// shows up at the first divergence instead of at the next damage roll
    /// (M738).
    calls: u64,
}

impl EncounterRng {
    pub fn new(seed: u32) -> Self {
        Self { state: seed.wrapping_mul(2654435761).wrapping_add(1), calls: 0 }
    }

    /// An exact `gRngValue`, without the fixture constructor's seed mixing.
    pub fn from_native_state(state: u32) -> Self {
        Self { state, calls: 0 }
    }

    /// Retail `SeedRng(u16)`. Reseeding does not erase the draw audit counter.
    pub fn seed_native(&mut self, seed: u16) {
        self.state = u32::from(seed);
    }

    /// Next value in `0..bound` (mod reduction, like the decomp's `Random() % n`).
    pub fn next(&mut self, bound: u32) -> u32 {
        // GBA LCG: state = state * 0x41C64E6D + 0x6073
        self.state = self
            .state
            .wrapping_mul(0x41C6_4E6D)
            .wrapping_add(0x6073);
        self.calls += 1;
        (self.state >> 16) % bound
    }

    /// Raw LCG state (debug traces: two runs diverge here first if any
    /// hidden RNG consumption differs).
    pub fn state(&self) -> u32 {
        self.state
    }

    /// `state()` plus the draw count: two runs that took the same values still
    /// differ here if one of them spent an extra draw somewhere.
    pub fn calls(&self) -> u64 {
        self.calls
    }
}

#[derive(Clone)]
struct CustomEncounters {
    maps: std::sync::Arc<std::collections::BTreeMap<String, MapTable>>,
    altering_cave_cleared: bool,
}

/// All imported encounter tables, keyed by asset map name.
#[derive(Clone, Default)]
pub struct EncounterTables {
    custom: Option<CustomEncounters>,
}

enum MapIter<'a> {
    Static(usize),
    Custom(std::collections::btree_map::Iter<'a, String, MapTable>),
}

impl<'a> Iterator for MapIter<'a> {
    type Item = (&'a str, &'a MapTable);
    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Static(i) => {
                if *i >= STATIC_ENCOUNTER_MAP_COUNT {
                    return None;
                }
                let idx = *i;
                *i += 1;
                Some((
                    STATIC_ENCOUNTER_MAPS[idx].0,
                    EncounterTables::lazy_static_map(idx),
                ))
            }
            Self::Custom(it) => it.next().map(|(k, v)| (k.as_str(), v)),
        }
    }
}

impl EncounterTables {
    #[inline]
    fn lazy_static_map(idx: usize) -> &'static MapTable {
        static CACHE: crate::static_catalogs::LazyIdxCache<MapTable> =
            crate::static_catalogs::LazyIdxCache::new();
        CACHE.get_or_init(idx, || STATIC_ENCOUNTER_MAPS[idx].1.into_owned())
    }

    #[inline]
    fn lazy_static_cave(idx: usize) -> Option<&'static MapTable> {
        static CACHE: crate::static_catalogs::LazyIdxCache<MapTable> =
            crate::static_catalogs::LazyIdxCache::new();
        let row = STATIC_ALTERING_CAVE.get(idx)?;
        Some(CACHE.get_or_init(idx, || row.into_owned()))
    }

    pub fn shared() -> &'static Self {
        static SHARED: EncounterTables = EncounterTables { custom: None };
        &SHARED
    }

    pub fn load() -> Self {
        Self { custom: None }
    }

    #[cfg(test)]
    fn altering_cave_set_count(&self) -> usize {
        if self.custom.as_ref().is_some_and(|c| c.altering_cave_cleared) {
            0
        } else {
            STATIC_ALTERING_CAVE_COUNT
        }
    }

    /// Validate the entire preview batch before changing this instance.
    pub fn apply_preview(&mut self, tables:&std::collections::BTreeMap<String,Option<MapTable>>, valid_species:impl Fn(&str)->bool)->Result<(),String> {
        for (name,table) in tables {
            let Some(t)=table else {continue;};
            let valid=|rate:u16,mons:&[WildMon],count:usize,land:bool|rate<=100 && (mons.len()==count || (land&&rate==0&&mons.is_empty())) && mons.iter().all(|m|m.min_level>=1&&m.max_level<=100&&m.min_level<=m.max_level&&valid_species(&m.species));
            if !valid(t.rate,&t.mons,12,true)||[(&t.water,5),(&t.fishing,10),(&t.rock_smash,5)].into_iter().any(|(group,n)|group.as_ref().is_some_and(|g|!valid(g.rate,&g.mons,n,false))) {return Err(format!("遭遇草稿槽位、等级、概率或物种无效：{name}"));}
        }
        let custom = self.custom.get_or_insert_with(|| {
            let maps: std::collections::BTreeMap<String, MapTable> = STATIC_ENCOUNTER_MAPS
                .iter()
                .map(|&(k, v)| (k.to_string(), v.into_owned()))
                .collect();
            CustomEncounters {
                maps: std::sync::Arc::new(maps),
                altering_cave_cleared: false,
            }
        });
        let maps = std::sync::Arc::make_mut(&mut custom.maps);
        for (name, table) in tables {
            if name == ALTERING_CAVE {
                custom.altering_cave_cleared = true;
            }
            if let Some(table) = table {
                maps.insert(name.clone(), table.clone());
            } else {
                maps.remove(name);
            }
        }
        Ok(())
    }

    /// Every map's table, in the file's own (alphabetical) order — the
    /// habitat page's marker walk (docs/regression-m669).
    pub fn maps(&self) -> impl Iterator<Item = (&str, &MapTable)> {
        match &self.custom {
            Some(c) => MapIter::Custom(c.maps.iter()),
            None => MapIter::Static(0),
        }
    }

    pub fn land(&self, map_name: &str) -> Option<&MapTable> {
        if let Some(c) = &self.custom {
            return c.maps.get(map_name);
        }
        let idx = STATIC_ENCOUNTER_MAPS
            .binary_search_by_key(&map_name, |&(k, _)| k)
            .ok()?;
        Some(Self::lazy_static_map(idx))
    }

    /// The active map header, including the saved Altering Cave distribution.
    pub fn land_for_set(&self, map_name: &str, cave_set: u16) -> Option<&MapTable> {
        let base = self.land(map_name)?;
        Some(self.selected_table(map_name, base, cave_set))
    }

    pub(crate) fn selected_table<'a>(&'a self, map_name: &str, base: &'a MapTable, cave_set: u16) -> &'a MapTable {
        let index = altering_cave_set(cave_set);
        if map_name == ALTERING_CAVE
            && index != 0
            && !self.custom.as_ref().is_some_and(|c| c.altering_cave_cleared)
        {
            return Self::lazy_static_cave(usize::from(index - 1)).unwrap_or(base);
        }
        base
    }

    /// Surf table for `map_name` (water encounters), if any.
    pub fn water(&self, map_name: &str) -> Option<&LandMons> {
        self.land(map_name)?.water.as_ref()
    }

    /// Fishing table for `map_name` (per-map 10-slot table shared by rods).
    pub fn fishing(&self, map_name: &str) -> Option<&LandMons> {
        self.land(map_name)?.fishing.as_ref()
    }

    /// Rock Smash table for `map_name`, if any.
    pub fn rock_smash(&self, map_name: &str) -> Option<&LandMons> {
        self.land(map_name)?.rock_smash.as_ref()
    }

    /// Rock Smash roll: ChooseWildMonIndex_WaterRock uses the imported
    /// weighted five-slot table after the encounter-rate draw.
    pub fn roll_rock_smash(&self, map_name: &str, rng: &mut EncounterRng) -> Option<(String, u8)> {
        let table = self.rock_smash(map_name)?;
        if rng.next(MAX_ENCOUNTER_RATE) as u32 >= table.rate as u32 * 16 {
            return None;
        }
        self.generate_rock_smash(map_name, rng)
    }

    pub fn generate_rock_smash(&self, map_name: &str, rng: &mut EncounterRng) -> Option<(String, u8)> {
        let table = self.rock_smash(map_name)?;
        if table.mons.is_empty() { return None; }
        let slot = Self::weighted_slot(STATIC_ROCK_SMASH_WEIGHTS, rng.next(100));
        let mon = table.mons.get(slot)?;
        let level = mon.roll_level(rng);
        Some((mon.species.clone(), level))
    }

    /// Pick a fishing slot for `rod` (decomp `ChooseWildMonIndex_Fishing`):
    /// a single roll over the rod's group; the group's cumulative weights
    /// pick the slot. Falls back to a uniform pick when metadata is missing.
    fn fishing_slot(&self, rod: &str, table_len: usize, roll: u32) -> usize {
        let key = rod.to_lowercase();
        let Some(slots) = STATIC_FISHING_GROUPS
            .binary_search_by_key(&key.as_str(), |&(k, _)| k)
            .ok()
            .map(|i| STATIC_FISHING_GROUPS[i].1)
        else {
            return (roll as usize) % table_len;
        };
        if slots.is_empty() {
            return 0;
        }
        let mut total: u32 = 0;
        for &s in slots {
            total += STATIC_FISHING_RATES
                .get(s as usize)
                .copied()
                .unwrap_or(0) as u32;
        }
        if total == 0 {
            return slots[0] as usize;
        }
        let mut r = roll % total;
        for &s in slots {
            let w = STATIC_FISHING_RATES
                .get(s as usize)
                .copied()
                .unwrap_or(0) as u32;
            if r < w {
                return s as usize;
            }
            r -= w;
        }
        *slots.last().unwrap() as usize
    }

    /// Whether the map has a fishing table at all (`DoesCurrentMapHaveFishingMons`,
    /// src/wild_encounter.c:509-517): the header's `fishingMonsInfo != NULL`,
    /// which is what `Task_Fishing`'s bite roll tests before it flips its coin
    /// (src/field_player_avatar.c:1785).
    pub fn has_fishing(&self, map_name: &str) -> bool {
        self.fishing(map_name).is_some()
    }

    /// The pokémon a rod pulls up (`GenerateFishingEncounter`,
    /// src/wild_encounter.c:294-302): `ChooseWildMonIndex_Fishing`'s one roll
    /// over the rod's own group, then `ChooseWildMonLevel`'s roll over the
    /// slot's level range. There is **no** encounter-rate test here — FRLG
    /// bites on `Task_Fishing`'s own coin flip and the hook's pokémon is then
    /// guaranteed (`FishingWildEncounter`, :519-524).
    pub fn fishing_encounter(
        &self,
        map_name: &str,
        rod: &str,
        rng: &mut EncounterRng,
    ) -> Option<(String, u8)> {
        let table = self.fishing(map_name)?;
        if table.mons.is_empty() {
            return None;
        }
        // `Random() % max(old, good, super)` — every rod group's weights sum
        // to 100 (`ENCOUNTER_CHANCE_FISHING_MONS_*`), so the roll is `% 100`.
        let slot = self.fishing_slot(rod, table.mons.len(), rng.next(100));
        let mon = table.mons.get(slot)?;
        let level = mon.roll_level(rng);
        Some((mon.species.clone(), level))
    }

    /// Surf encounter roll: every completed step on water tests the water
    /// rate; ChooseWildMonIndex_WaterRock uses the imported slot weights.
    pub fn roll_water(&self, map_name: &str, rng: &mut EncounterRng) -> Option<(String, u8)> {
        if !self.test_step_rate(map_name, true, false, rng) { return None; }
        self.generate_water(map_name, rng).map(|(species, level, _)| (species, level))
    }

    /// TryGenerateWildMon(WILD_AREA_WATER, flags=0): only slot and level,
    /// with no rate or repel test (SweetScentWildEncounter's path).
    pub fn generate_water(&self, map_name: &str, rng: &mut EncounterRng) -> Option<(String, u8, usize)> {
        self.generate_water_from(self.land(map_name)?, rng)
    }

    pub fn generate_water_from(&self, header: &MapTable, rng: &mut EncounterRng) -> Option<(String, u8, usize)> {
        let table = header.water.as_ref()?;
        if table.mons.is_empty() { return None; }
        let slot = Self::weighted_slot(STATIC_WATER_WEIGHTS, rng.next(100));
        let mon = table.mons.get(slot)?;
        let level = mon.roll_level(rng);
        Some((mon.species.clone(), level, slot))
    }

    /// Weighted slot pick — mirrors `ChooseWildMonIndex_Land` with the weights
    /// from wild_encounters.json's fields metadata (sums to 100).
    pub fn pick_slot(&self, rand100: u32) -> usize {
        Self::weighted_slot(STATIC_LAND_WEIGHTS, rand100)
    }

    fn weighted_slot(weights: &[u8], rand100: u32) -> usize {
        let mut acc = 0u32;
        for (i, w) in weights.iter().enumerate() {
            acc += *w as u32;
            if rand100 < acc {
                return i;
            }
        }
        weights.len().saturating_sub(1)
    }

    /// Full encounter roll for a completed step onto a land tile.
    /// `entering` = the previous tile had a different behavior (grass edge).
    /// Returns `(species, level)` when an encounter fires.
    pub fn roll(&self, map_name: &str, entering: bool, rng: &mut EncounterRng) -> Option<(String, u8)> {
        self.roll_with_slot(map_name, entering, rng).map(|(species, level, _)| (species, level))
    }

    /// Preserve ChooseWildMonIndex_Land's result for GenerateWildMon:
    /// Tanoby's letter is keyed by this slot, not by another random draw.
    pub fn roll_with_slot(&self, map_name: &str, entering: bool, rng: &mut EncounterRng) -> Option<(String, u8, usize)> {
        if !self.test_step_rate(map_name, false, entering, rng) { return None; }
        self.generate_land(map_name, rng)
    }

    /// StandardWildEncounter's gates, before the caller tries the roamer
    /// and only then generates an ordinary mon. A behavior change runs the
    /// global dice on water as well as land. This helper is a base-table roll;
    /// gameplay uses rate::WildEncounterState for the independent rate dice,
    /// cooldown, modifiers and failure buff.
    pub fn test_step_rate(&self, map_name: &str, water: bool, entering: bool, rng: &mut EncounterRng) -> bool {
        let rate = if water {
            self.water(map_name).filter(|t| !t.mons.is_empty()).map(|t| t.rate)
        } else {
            self.land(map_name).filter(|t| !t.mons.is_empty()).map(|t| t.rate)
        };
        let Some(rate) = rate else { return false; };
        if entering && rng.next(100) >= 60 { return false; }
        rng.next(MAX_ENCOUNTER_RATE) < u32::from(rate) * 16
    }

    /// TryGenerateWildMon(WILD_AREA_LAND, flags=0), retaining the slot for
    /// Tanoby. Sweet Scent bypasses the walking rate and entering gates.
    pub fn generate_land(&self, map_name: &str, rng: &mut EncounterRng) -> Option<(String, u8, usize)> {
        let table = self.land(map_name)?;
        self.generate_land_from(table, rng)
    }

    pub fn generate_land_from(&self, table: &MapTable, rng: &mut EncounterRng) -> Option<(String, u8, usize)> {
        if table.mons.is_empty() { return None; }
        let slot = self.pick_slot(rng.next(100));
        let mon = table.mons.get(slot)?;
        let level = mon.roll_level(rng);
        Some((mon.species.clone(), level, slot))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn altering_cave_headers_preserve_the_original_slot_order() {
        let tables = EncounterTables::load();
        let expected = [
            ("ZUBAT", 10), ("MAREEP", 7), ("PINECO", 23), ("HOUNDOUR", 16),
            ("TEDDIURSA", 22), ("AIPOM", 22), ("SHUCKLE", 22), ("STANTLER", 22),
            ("SMEARGLE", 22),
        ];
        assert_eq!(tables.altering_cave_set_count(), expected.len() - 1);
        for (index, (species, first_level)) in expected.into_iter().enumerate() {
            let table = tables.land_for_set(ALTERING_CAVE, index as u16).unwrap();
            assert_eq!((table.rate, table.mons.len()), (5, 12));
            assert!(table.mons.iter().all(|mon| mon.species == species));
            assert_eq!(table.mons[0].min_level, first_level);
            assert_eq!(table.mons[11].max_level, first_level + 4);
        }
        for index in [9, u16::MAX] {
            assert!(std::ptr::eq(tables.land_for_set(ALTERING_CAVE, index).unwrap(),
                                 tables.land(ALTERING_CAVE).unwrap()));
        }
        assert!(std::ptr::eq(tables.land_for_set("Route1", 8).unwrap(), tables.land("Route1").unwrap()));
        let replacement = tables.land("Route1").unwrap().clone();
        let mut preview = tables;
        preview.apply_preview(&[(ALTERING_CAVE.to_owned(), Some(replacement))].into(), |_| true).unwrap();
        assert!(std::ptr::eq(preview.land_for_set(ALTERING_CAVE, 8).unwrap(), preview.land(ALTERING_CAVE).unwrap()));
        preview.apply_preview(&[(ALTERING_CAVE.to_owned(), None)].into(), |_| true).unwrap();
        assert!(preview.land_for_set(ALTERING_CAVE, 8).is_none());
    }

    #[test]
    fn fishing_rod_slot_groups_follow_decomp() {
        let t = EncounterTables::load();
        // Metadata imported from wild_encounters.json fields.
        let find_group = |rod: &str| {
            STATIC_FISHING_GROUPS
                .iter()
                .find(|&&(k, _)| k == rod)
                .map(|&(_, v)| v)
        };
        assert_eq!(find_group("old_rod"), Some([0, 1].as_slice()));
        assert_eq!(find_group("good_rod"), Some([2, 3, 4].as_slice()));
        assert_eq!(find_group("super_rod"), Some([5, 6, 7, 8, 9].as_slice()));
        // Slot weights: 70/30 (old), 60/20/20 (good), 40/40/15/4/1 (super).
        assert_eq!(&STATIC_FISHING_RATES[0..2], &[70, 30][..]);
        assert_eq!(&STATIC_FISHING_RATES[2..5], &[60, 20, 20][..]);
        assert_eq!(&STATIC_FISHING_RATES[5..10], &[40, 40, 15, 4, 1][..]);
        // Group slot picking: within-group weighted (roll in [0, total)).
        assert_eq!(t.fishing_slot("OLD_ROD", 10, 0), 0);
        assert_eq!(t.fishing_slot("OLD_ROD", 10, 69), 0);
        assert_eq!(t.fishing_slot("OLD_ROD", 10, 70), 1);
        assert_eq!(t.fishing_slot("OLD_ROD", 10, 99), 1);
        assert_eq!(t.fishing_slot("GOOD_ROD", 10, 59), 2);
        assert_eq!(t.fishing_slot("GOOD_ROD", 10, 60), 3);
        assert_eq!(t.fishing_slot("GOOD_ROD", 10, 80), 4);
        assert_eq!(t.fishing_slot("SUPER_ROD", 10, 39), 5);
        assert_eq!(t.fishing_slot("SUPER_ROD", 10, 40), 6);
        assert_eq!(t.fishing_slot("SUPER_ROD", 10, 79), 6);
        assert_eq!(t.fishing_slot("SUPER_ROD", 10, 80), 7);
        assert_eq!(t.fishing_slot("SUPER_ROD", 10, 94), 7);
        assert_eq!(t.fishing_slot("SUPER_ROD", 10, 95), 8);
        assert_eq!(t.fishing_slot("SUPER_ROD", 10, 98), 8);
        assert_eq!(t.fishing_slot("SUPER_ROD", 10, 99), 9);
        // Unknown rod: uniform fallback.
        assert_eq!(t.fishing_slot("UNKNOWN_ROD", 10, 42), 42 % 10);
    }

    #[test]
    fn fishing_roll_respects_rod_group() {
        let t = EncounterTables::load();
        // VermilionCity: slot 0/1 are MAGIKARP Lv5 — the only Old Rod catch.
        let mut rng = EncounterRng::new(1);
        let mut old_only = true;
        let mut seen = 0;
        for _ in 0..200 {
            if let Some((sp, _)) = t.fishing_encounter("VermilionCity", "OLD_ROD", &mut rng) {
                seen += 1;
                if sp != "MAGIKARP" {
                    old_only = false;
                }
            }
        }
        // A hooked rod always lands a pokémon: `GenerateFishingEncounter` has
        // no rate test (`WildEncounterRateDiceRoll` is the land/water path's,
        // src/wild_encounter.c:302-304).
        assert_eq!(seen, 200, "every hook lands a mon");
        assert!(old_only, "old rod catches only its slots on Vermilion");
        // Route 1 has no fishing table at all: `DoesCurrentMapHaveFishingMons`
        // is what `Task_Fishing`'s bite roll reads first.
        assert!(!t.has_fishing("Route1"));
        let mut rng = EncounterRng::new(1);
        assert!(t.fishing_encounter("Route1", "OLD_ROD", &mut rng).is_none());
        assert!(t.has_fishing("VermilionCity"));
    }

    #[test]
    fn route1_table_imported() {
        let t = EncounterTables::load();
        let r1 = t.land("Route1").expect("Route1 encounters");
        assert_eq!(r1.rate, 21);
        assert_eq!(r1.mons.len(), 12);
        assert_eq!(r1.mons[0].species, "PIDGEY");
        assert_eq!((r1.mons[0].min_level, r1.mons[0].max_level), (3, 3));
        // Slots only contain PIDGEY / RATTATA on Route 1.
        assert!(r1.mons.iter().all(|m| matches!(m.species.as_str(), "PIDGEY" | "RATTATA")));
    }

    #[test]
    fn mtmoon_route_tables_imported() {
        // The Mt. Moon chapter tables (FireRed variant): Route3/Route4 are
        // 12-slot land tables; MtMoon_B1F is Paras-only in FireRed.
        let t = EncounterTables::load();
        let r3 = t.land("Route3").expect("Route3 encounters");
        assert_eq!(r3.rate, 21);
        assert_eq!(r3.mons.len(), 12);
        assert!(r3.mons.iter().any(|m| m.species == "SPEAROW"));
        assert!(r3.mons.iter().any(|m| m.species == "JIGGLYPUFF"));
        let r4 = t.land("Route4").expect("Route4 encounters");
        assert_eq!(r4.rate, 21);
        assert!(r4.mons.iter().any(|m| m.species == "RATTATA"));
        assert!(r4.mons.iter().any(|m| m.species == "EKANS"));
        let f1 = t.land("MtMoon_1F").expect("MtMoon_1F encounters");
        assert_eq!(f1.rate, 7);
        assert!(f1.mons.iter().any(|m| m.species == "ZUBAT"));
        let b1 = t.land("MtMoon_B1F").expect("MtMoon_B1F encounters");
        // FireRed B1F floor is all Paras.
        assert!(b1.mons.iter().all(|m| m.species == "PARAS"));
        let b2 = t.land("MtMoon_B2F").expect("MtMoon_B2F encounters");
        assert!(b2.mons.iter().any(|m| m.species == "CLEFAIRY"));
        assert!(b2.mons.iter().any(|m| m.species == "GEODUDE"));
    }

    #[test]
    fn rocktunnel_route_encounters() {
        let t = EncounterTables::load();
        let r9 = t.land("Route9").expect("Route9");
        assert_eq!(r9.rate, 21);
        assert!(r9.mons.iter().any(|m| m.species == "EKANS"));
        let r10 = t.land("Route10").expect("Route10");
        assert!(r10.mons.iter().any(|m| m.species == "VOLTORB"));
        let t1 = t.land("RockTunnel_1F").expect("tunnel 1F");
        assert_eq!(t1.rate, 7);
        assert!(t1.mons.iter().any(|m| m.species == "MACHOP"));
        assert!(t1.mons.iter().any(|m| m.species == "ONIX"));
        let b1 = t.land("RockTunnel_B1F").expect("tunnel B1F");
        assert_eq!(b1.rate, 7);
        assert!(b1.mons.iter().any(|m| m.species == "MACHOP"));
    }

    #[test]
    fn native_water_and_rock_weights_cover_all_one_hundred_rolls() {
        for weights in [STATIC_WATER_WEIGHTS, STATIC_ROCK_SMASH_WEIGHTS] {
            let mut counts = [0usize; 5];
            for roll in 0..100 {
                counts[EncounterTables::weighted_slot(weights, roll)] += 1;
            }
            assert_eq!(counts, [60,30,5,4,1]);
            for (roll, slot) in [(0,0),(59,0),(60,1),(89,1),(90,2),(94,2),
                                 (95,3),(98,3),(99,4)] {
                assert_eq!(EncounterTables::weighted_slot(weights, roll), slot);
            }
        }
    }

    #[test]
    fn native_water_slot_vector_uses_weighted_not_uniform_slot() {
        let t = EncounterTables::load();
        let mut rng = EncounterRng::new(205);
        // Independent Random replay: rate 23, slot roll 31 (slot 0), level 34.
        assert_eq!(t.roll_water("CeruleanCave_1F", &mut rng), Some(("PSYDUCK".into(), 34)));
        assert_eq!((rng.calls(), rng.state()), (3, 0x2427e0eb));
    }

    #[test]
    fn native_rock_slot_vector_uses_weighted_not_uniform_slot() {
        let t = EncounterTables::load();
        let mut rng = EncounterRng::new(205);
        assert_eq!(t.roll_rock_smash("CeruleanCave_1F", &mut rng), Some(("GEODUDE".into(), 34)));
        assert_eq!((rng.calls(), rng.state()), (3, 0x2427e0eb));
    }

    #[test]
    fn native_land_roll_keeps_rare_slot_and_spends_fixed_level_draw() {
        let t = EncounterTables::load();
        let mut rng = EncounterRng::new(2372);
        assert_eq!(t.roll_with_slot("SevenIsland_TanobyRuins_MoneanChamber", false, &mut rng),
            Some(("UNOWN".into(), 25, 11)));
        assert_eq!(rng.calls(), 3, "rate, slot and level even when min==max");
        assert_eq!((0..100).filter(|&roll| t.pick_slot(roll) == 11).count(), 1,
            "Monean's question mark uses the one-percent land slot");
    }

    #[test]
    fn slot_weights_sum_and_pick() {
        let t = EncounterTables::load();
        assert_eq!(STATIC_LAND_WEIGHTS.iter().map(|&w| w as u32).sum::<u32>(), 100);
        assert_eq!(t.pick_slot(0), 0);
        assert_eq!(t.pick_slot(19), 0);
        assert_eq!(t.pick_slot(20), 1);
        assert_eq!(t.pick_slot(99), 11);
    }

    #[test]
    fn roll_is_deterministic_and_fires() {
        let t = EncounterTables::load();
        // Find a seed that fires within a reasonable number of steps (rate 21
        // -> ~21% per step plus the entering gate, so a few steps suffice).
        let mut fired = None;
        for seed in 0..64u32 {
            let mut rng = EncounterRng::new(seed);
            for _ in 0..50 {
                if let Some((species, level)) = t.roll("Route1", false, &mut rng) {
                    assert!(matches!(species.as_str(), "PIDGEY" | "RATTATA"));
                    assert!((2..=5).contains(&level));
                    fired = Some((seed, species, level));
                    break;
                }
            }
            if fired.is_some() {
                break;
            }
        }
        assert!(fired.is_some(), "some seed must produce an encounter");

        // Same seed sequence -> same outcomes.
        let (seed, _, _) = fired.unwrap();
        let mut a = EncounterRng::new(seed);
        let mut b = EncounterRng::new(seed);
        for _ in 0..8 {
            assert_eq!(a.next(1000), b.next(1000));
        }
    }

    #[test]
    fn maps_without_table_never_fire() {
        let t = EncounterTables::load();
        let mut rng = EncounterRng::new(1);
        assert!(t.roll("PalletTown", false, &mut rng).is_none());
        assert!(t.roll("NoSuchMap", true, &mut rng).is_none());
    }
}
