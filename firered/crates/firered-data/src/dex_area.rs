//! The Pokédex's habitat page's markers (M669): which spots on the Kanto map
//! light up for a species, following `GetSpeciesPokedexAreaMarkers`
//! (src/wild_pokemon_area.c:164).
//!
//! The chain is: every wild-encounter table that lists the species → the
//! map's own `region_map_section` → `sDexAreas_Kanto` → `sAreaMarkers`'
//! shape and position inside the map window. A species that appears in
//! several tables gets one marker per table (the ROM does not deduplicate),
//! which is why PIDGEY lights up a whole string of routes.

use crate::dex_area_gen::{AREA_SHAPES, AREA_X, AREA_Y, KANTO_MAPSEC_AREAS, MAP_SECTIONS};
use crate::encounters::{EncounterTables, MapTable};

/// One lit-up spot: `AREA_NAMES[area]` is its own name, and (`x`, `y`) its
/// position inside the Kanto map window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AreaMarker {
    pub area: usize,
    pub shape: &'static str,
    pub x: i32,
    pub y: i32,
}

/// A map's own `region_map_section` (`MAPSEC_*`).
pub fn map_section(map_name: &str) -> Option<&'static str> {
    MAP_SECTIONS
        .iter()
        .find(|(name, _)| *name == map_name)
        .map(|(_, sec)| *sec)
}

/// The `DEX_AREA` a `MAPSEC` uses (`sDexAreas_Kanto`), if any.
pub fn area_for_mapsec(mapsec: &str) -> Option<usize> {
    KANTO_MAPSEC_AREAS
        .iter()
        .find(|(name, _)| *name == mapsec)
        .map(|(_, area)| *area)
}

impl AreaMarker {
    /// The marker for `DEX_AREA` index `area` (`GetAreaMarkerSubsprite`).
    pub fn for_area(area: usize) -> Self {
        Self {
            area,
            shape: AREA_SHAPES[area],
            x: AREA_X[area] as i32,
            y: AREA_Y[area] as i32,
        }
    }

    /// The `DEX_AREA`'s own name, for tests and the notes.
    pub fn name(&self) -> &'static str {
        crate::dex_area_gen::AREA_NAMES[self.area]
    }
}

fn table_lists(table: &MapTable, species: &str) -> bool {
    let has = |mons: &Vec<crate::encounters::WildMon>| mons.iter().any(|m| m.species == species);
    has(&table.mons)
        || table.water.as_ref().is_some_and(|t| has(&t.mons))
        || table.fishing.as_ref().is_some_and(|t| has(&t.mons))
        || table.rock_smash.as_ref().is_some_and(|t| has(&t.mons))
}

/// Every marker `species` gets on the Kanto map, in the encounter tables'
/// own order (`GetSpeciesPokedexAreaMarkers`).
///
/// The ROM walks its wild-header list; the port walks the same tables by map
/// name, so only the *draw order* of overlapping markers can differ.
pub fn markers_for(species: &str, encounters: &EncounterTables) -> Vec<AreaMarker> {
    markers_for_set(species, encounters, 0)
}

pub fn markers_for_set(species: &str, encounters: &EncounterTables, cave_set: u16) -> Vec<AreaMarker> {
    let mut out = Vec::new();
    for (map, table) in encounters.maps() {
        let table = encounters.selected_table(map, table, cave_set);
        if !table_lists(table, species) {
            continue;
        }
        let Some(section) = map_section(map) else {
            continue;
        };
        if let Some(area) = area_for_mapsec(section) {
            out.push(AreaMarker::for_area(area));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DexEntries;

    /// The two ends of the chain: a starter that no wild table lists gets no
    /// marker at all (the page prints AREA UNKNOWN — the reference frame's
    /// BULBASAUR page), while PIDGEY's own routes light up (the reference
    /// frame's PIDGEY page shows the string of red markers up the map).
    #[test]
    fn pidgey_lights_up_its_routes_and_starters_do_not() {
        let encounters = EncounterTables::load();
        let pidgey = markers_for("PIDGEY", &encounters);
        // The reference frame's own page lights up the routes north and
        // west of Viridian plus the eastern and southern ones — thirteen
        // tables list PIDGEY in all.
        assert_eq!(pidgey.len(), 13, "PIDGEY's markers: {:?}", pidgey);
        let names: Vec<&str> = pidgey.iter().map(|m| m.name()).collect();
        for want in ["DEX_AREA_ROUTE_1", "DEX_AREA_ROUTE_2", "DEX_AREA_ROUTE_24"] {
            assert!(names.contains(&want), "{want} missing from {names:?}");
        }
        // Every one of them is a real marker with a shape and a spot; the
        // spots are window-relative and may sit a couple of pixels above the
        // window's own top (ROUTE_25's is at y -2, the ROM's own value).
        for m in &pidgey {
            assert!(!m.shape.is_empty(), "{} has no shape", m.name());
            assert!((-8..120).contains(&m.x) && (-8..120).contains(&m.y),
                    "{} at ({}, {})", m.name(), m.x, m.y);
        }
        assert!(markers_for("BULBASAUR", &encounters).is_empty());
        assert!(markers_for("CHARMANDER", &encounters).is_empty());
        assert!(markers_for("SQUIRTLE", &encounters).is_empty());
    }

    /// The habitat page's own size comparison reads four per-species fields
    /// off the dex entries (`DexScreen_DrawMonAreaPage`'s `SetOamMatrix` and
    /// `y2`): BULBASAUR's are the source's 356/16 and 256/-2, ONIX's the
    /// large-mon 257/0 with a trainer scaled up to 515.
    #[test]
    fn dex_entries_carry_the_size_comparison_scales() {
        let e = DexEntries::load();
        let bulb = e.get("BULBASAUR").expect("bulbasaur");
        assert_eq!(bulb.pokemon_scale, 356);
        assert_eq!(bulb.pokemon_offset, 16);
        assert_eq!(bulb.trainer_scale, 256);
        assert_eq!(bulb.trainer_offset, -2);
        let onix = e.get("ONIX").expect("onix");
        assert_eq!(onix.pokemon_scale, 257);
        assert_eq!(onix.trainer_scale, 515);
        assert_eq!(onix.trainer_offset, 12);
    }

    /// The map-section table answers for the maps the wild tables use — both
    /// the towns and the indoor sections the region map itself does not list.
    #[test]
    fn every_wild_map_knows_its_section() {
        let encounters = EncounterTables::load();
        for (map, _) in encounters.maps() {
            assert!(map_section(map).is_some(), "{map} has no region_map_section");
        }
        assert_eq!(map_section("ViridianForest"), Some("MAPSEC_VIRIDIAN_FOREST"));
        assert_eq!(map_section("PalletTown"), Some("MAPSEC_PALLET_TOWN"));
    }
}
