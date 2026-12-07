//! Kanto region map: the FLY destination network (region_map.c
//! sMapFlyDestinations + heal_locations.json) and the section grid
//! coordinates (region_map_layout_kanto.h) that draw the TOWN MAP.
//!
//! A section is FLY-viable when its destination row has a real map: the
//! 11 cities/towns + the two route-side Poké Centers + the 7 Sevii
//! islands. Routes appear on the map but FLY lands only on visited
//! destinations (decomp: the fly flag comes from the town-map "visited"
//! bits AND this table's non-NONE heal entry for cities).

/// One TOWN MAP section: display name + grid cell (x, y, w, h from
/// region_map_layout_kanto.h) + the optional FLY landing.
#[derive(Clone)]
pub struct MapSection {
    pub id: &'static str,
    pub name: &'static str,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    /// FLY landing: (map, tile x, tile y) — None when this section can't
    /// be flown to (filler sections and the indoor ones).
    pub fly: Option<(&'static str, i32, i32)>,
}

macro_rules! sec {
    ($id:literal, $name:literal, $x:expr, $y:expr, $w:expr, $h:expr, $fly:expr) => {
        MapSection { id: $id, name: $name, x: $x, y: $y, width: $w, height: $h, fly: $fly }
    };
}

/// Kanto + Sevii sections with fly landings (heal_locations.json gives the
/// coordinates; region_map_layout_kanto.h the grid cells).
pub static MAP_SECTIONS: &[MapSection] = &[
    sec!("PALLET_TOWN", "PALLET TOWN", 4, 11, 1, 1, Some(("PalletTown", 6, 8))),
    sec!("VIRIDIAN_CITY", "VIRIDIAN CITY", 4, 8, 1, 1, Some(("ViridianCity", 26, 27))),
    sec!("PEWTER_CITY", "PEWTER CITY", 4, 4, 1, 1, Some(("PewterCity", 17, 26))),
    sec!("CERULEAN_CITY", "CERULEAN CITY", 14, 3, 1, 1, Some(("CeruleanCity", 22, 20))),
    sec!("LAVENDER_TOWN", "LAVENDER TOWN", 18, 6, 1, 1, Some(("LavenderTown", 6, 6))),
    sec!("VERMILION_CITY", "VERMILION CITY", 14, 9, 1, 1, Some(("VermilionCity", 15, 7))),
    sec!("CELADON_CITY", "CELADON CITY", 11, 6, 1, 1, Some(("CeladonCity", 48, 12))),
    sec!("FUCHSIA_CITY", "FUCHSIA CITY", 12, 12, 1, 1, Some(("FuchsiaCity", 25, 32))),
    sec!("CINNABAR_ISLAND", "CINNABAR ISLAND", 4, 14, 1, 1, Some(("CinnabarIsland", 14, 12))),
    sec!("INDIGO_PLATEAU", "INDIGO PLATEAU", 2, 3, 1, 1, Some(("IndigoPlateau_Exterior", 11, 7))),
    sec!("SAFFRON_CITY", "SAFFRON CITY", 14, 6, 1, 1, Some(("SaffronCity", 24, 39))),
    sec!("ROUTE_4_POKECENTER", "ROUTE 4", 8, 3, 1, 1, Some(("Route4", 12, 6))),
    sec!("ROUTE_10_POKECENTER", "ROUTE 10", 18, 3, 1, 1, Some(("Route10", 13, 21))),
    sec!("ONE_ISLAND", "ONE ISLAND", 1, 8, 1, 1, Some(("OneIsland", 14, 6))),
    sec!("TWO_ISLAND", "TWO ISLAND", 9, 9, 1, 1, Some(("TwoIsland", 21, 8))),
    sec!("THREE_ISLAND", "THREE ISLAND", 18, 12, 1, 1, Some(("ThreeIsland", 14, 28))),
    sec!("FOUR_ISLAND", "FOUR ISLAND", 3, 4, 1, 1, Some(("FourIsland", 18, 21))),
    sec!("FIVE_ISLAND", "FIVE ISLAND", 16, 11, 1, 1, Some(("FiveIsland", 18, 7))),
    sec!("SIX_ISLAND", "SIX ISLAND", 17, 5, 1, 1, Some(("SixIsland", 11, 12))),
    sec!("SEVEN_ISLAND", "SEVEN ISLAND", 5, 8, 1, 1, Some(("SevenIsland", 12, 4))),
    sec!("ROUTE_1", "ROUTE 1", 4, 9, 1, 2, None),
    sec!("ROUTE_2", "ROUTE 2", 4, 5, 1, 3, None),
    sec!("ROUTE_3", "ROUTE 3", 5, 4, 4, 1, None),
    sec!("ROUTE_4", "ROUTE 4", 8, 3, 6, 1, None),
    sec!("ROUTE_5", "ROUTE 5", 14, 4, 1, 2, None),
    sec!("ROUTE_6", "ROUTE 6", 14, 7, 1, 2, None),
    sec!("ROUTE_7", "ROUTE 7", 12, 6, 2, 1, None),
    sec!("ROUTE_8", "ROUTE 8", 15, 6, 3, 1, None),
    sec!("ROUTE_9", "ROUTE 9", 15, 3, 3, 1, None),
    sec!("ROUTE_10", "ROUTE 10", 18, 3, 1, 3, None),
    sec!("ROUTE_11", "ROUTE 11", 15, 9, 3, 1, None),
    sec!("ROUTE_12", "ROUTE 12", 18, 7, 1, 5, None),
    sec!("ROUTE_13", "ROUTE 13", 16, 11, 2, 1, None),
    sec!("ROUTE_14", "ROUTE 14", 15, 11, 1, 2, None),
    sec!("ROUTE_15", "ROUTE 15", 13, 12, 2, 1, None),
    sec!("ROUTE_16", "ROUTE 16", 7, 6, 4, 1, None),
    sec!("ROUTE_17", "ROUTE 17", 7, 7, 1, 5, None),
    sec!("ROUTE_18", "ROUTE 18", 7, 12, 5, 1, None),
    sec!("ROUTE_19", "ROUTE 19", 12, 13, 1, 2, None),
    sec!("ROUTE_20", "ROUTE 20", 5, 14, 7, 1, None),
    sec!("ROUTE_21", "ROUTE 21", 4, 12, 1, 2, None),
    sec!("ROUTE_22", "ROUTE 22", 2, 8, 2, 1, None),
    sec!("ROUTE_23", "ROUTE 23", 2, 4, 1, 4, None),
    sec!("ROUTE_24", "ROUTE 24", 14, 1, 1, 2, None),
    sec!("ROUTE_25", "ROUTE 25", 15, 1, 2, 1, None),
];

/// TOWN MAP grid dimensions (region_map_layout_kanto.h: 20×15 cells plus
/// a margin column/row on each side).
pub const MAP_GRID_W: i32 = 20;
pub const MAP_GRID_H: i32 = 15;

/// The FLY-viable sections, in TOWN MAP cursor order (top-to-bottom,
/// left-to-right — region_map.c sorts by the layout grid).
pub fn fly_sections() -> impl Iterator<Item = &'static MapSection> {
    let mut list: Vec<&'static MapSection> =
        sections().iter().filter(|s| s.fly.is_some()).collect();
    list.sort_by_key(|s| (s.y, s.x));
    list.into_iter()
}

/// The section covering a map name (best-effort reverse lookup used to
/// place the player marker on the TOWN MAP).
pub fn section_of_map(map_name: &str) -> Option<&'static MapSection> {
    #[cfg(target_os = "none")]
    {
        if let Some(sec) = crate::dex_area::map_section(map_name) {
            let short = sec.strip_prefix("MAPSEC_").unwrap_or(sec);
            if let Some(hit) = MAP_SECTIONS.iter().find(|s| s.id == short) {
                return Some(hit);
            }
        }
        let upper = map_name.to_ascii_uppercase();
        let compact: String = upper.chars().filter(|c| *c != '_').collect();
        return MAP_SECTIONS
            .iter()
            .filter(|s| {
                upper.starts_with(s.id) || compact.starts_with(&s.id.replace('_', ""))
            })
            .max_by_key(|s| s.id.len());
    }
    #[cfg(not(target_os = "none"))]
    {
        if let Some(location) = worlds()
            .iter()
            .flat_map(|w| &w.locations)
            .filter(|l| {
                l.maps
                    .iter()
                    .any(|m| map_name == m || map_name.starts_with(&format!("{m}_")))
            })
            .max_by_key(|l| {
                l.maps
                    .iter()
                    .filter(|m| map_name.starts_with(m.as_str()))
                    .map(String::len)
                    .max()
                    .unwrap_or(0)
            })
        {
            return sections().iter().find(|s| s.id == location.id);
        }
        // Match against both the raw upper-case name and one with underscores
        // stripped ("VIRIDIAN_CITY" -> "VIRIDIANCITY" matches "ViridianCity").
        let upper = map_name.to_ascii_uppercase();
        let compact: String = upper.chars().filter(|c| *c != '_').collect();
        sections()
            .iter()
            .filter(|s| {
                upper.starts_with(s.id) || compact.starts_with(&s.id.replace('_', ""))
            })
            .max_by_key(|s| s.id.len())
    }
}

/// Studio's regional artwork uses the same grid in preview and in game.
#[derive(serde::Deserialize)]
pub struct WorldLocation {
    pub id: String, pub name: String,
    pub x: i32, pub y: i32, pub width: i32, pub height: i32,
    pub kind: String, pub maps: Vec<String>,
    #[serde(default)] pub fly: Option<StudioFly>,
}
fn default_fly_enabled() -> bool { true }
#[derive(serde::Deserialize)]
pub struct StudioFly { #[serde(default="default_fly_enabled")] pub enabled: bool, pub map: String, pub x: i32, pub y: i32, pub flag: Option<String> }
pub fn authored_fly(id: &str) -> Option<&'static StudioFly> {
    #[cfg(target_os = "none")]
    {
        let _ = id;
        return None;
    }
    #[cfg(not(target_os = "none"))]
    worlds().iter().flat_map(|w| &w.locations).find(|l| l.id==id).and_then(|l| l.fly.as_ref())
}
include!(concat!(env!("OUT_DIR"), "/static_region_map.rs"));

#[derive(serde::Deserialize)]
pub struct NativeFlyDestination {
    pub section: String,
    pub visit_flag: String,
}
/// `sMapFlyDestinations` intersected with `GetMapsecType`'s visit checks.
pub fn native_fly_destinations() -> &'static [NativeFlyDestination] {
    static ROWS: std::sync::OnceLock<Vec<NativeFlyDestination>> = std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        STATIC_NATIVE_FLY_DESTINATIONS
            .iter()
            .map(|&(s, f)| NativeFlyDestination {
                section: s.to_string(),
                visit_flag: f.to_string(),
            })
            .collect()
    })
}
pub fn fly_unlocked(id: &str, has_flag: impl Fn(&str)->bool) -> bool {
    if let Some(&(_, visit_flag)) = STATIC_NATIVE_FLY_DESTINATIONS.iter().find(|&&(sec, _)| sec == id) {
        if !has_flag(visit_flag) {
            return false;
        }
    }
    authored_fly(id).map(|f| f.enabled && f.flag.as_deref().map(has_flag).unwrap_or(true)).unwrap_or(true)
}
#[derive(serde::Deserialize)]
pub struct WorldFly { pub map: String, pub x: i32, pub y: i32 }
#[derive(serde::Deserialize)]
pub struct WorldMap {
    pub id: String, pub name: String,
    pub width: usize, pub height: usize, pub cells: Vec<u8>,
    pub locations: Vec<WorldLocation>,
}
pub const WORLD_COLORS: [[u8; 3]; 5] = [[84,127,167],[147,188,128],[213,196,138],[93,130,96],[227,238,224]];
pub fn worlds() -> &'static [WorldMap] {
    static VALUE: std::sync::OnceLock<Vec<WorldMap>> = std::sync::OnceLock::new();
    VALUE.get_or_init(|| {
        #[derive(serde::Deserialize)]
        struct Document { regions: Vec<WorldMap> }
        serde_json::from_str::<Document>(include_str!("../../../assets/editor/world-maps.json"))
            .expect("Studio world map must be validated before building").regions
    })
}
pub fn world(id: &str) -> Option<&'static WorldMap> { worlds().iter().find(|w| w.id == id) }
pub fn region_of_section(id: &str) -> &'static str {
    #[cfg(target_os = "none")]
    {
        let _ = id;
        return "kanto";
    }
    #[cfg(not(target_os = "none"))]
    worlds().iter().find(|w| w.locations.iter().any(|l| l.id == id)).map(|w| w.id.as_str()).unwrap_or("kanto")
}
pub fn region_of_map(name: &str) -> &'static str {
    section_of_map(name).map(|s| region_of_section(s.id)).unwrap_or(if name.starts_with("Johto_") { "johto" } else { "kanto" })
}
/// Stable section IDs preserve the existing fly destination and visitation rules.
/// Newly drawn locations stay visual-only unless an explicit flight configuration is enabled.
pub fn sections() -> &'static [MapSection] {
    #[cfg(target_os = "none")]
    {
        return MAP_SECTIONS;
    }
    #[cfg(not(target_os = "none"))]
    {
        static VALUE: std::sync::OnceLock<Vec<MapSection>> = std::sync::OnceLock::new();
        VALUE.get_or_init(|| worlds().iter().flat_map(|w| &w.locations).map(|l| MapSection {
            id: Box::leak(l.id.clone().into_boxed_str()), name: Box::leak(l.name.clone().into_boxed_str()),
            x: l.x, y: l.y, width: l.width, height: l.height,
            fly: match l.fly.as_ref() { Some(f) if f.enabled => Some((f.map.as_str(),f.x,f.y)), Some(_) => None, None => MAP_SECTIONS.iter().find(|s| s.id == l.id).and_then(|s| s.fly) },
        }).collect())
    }
}
pub fn fly_sections_in(region: &str) -> impl Iterator<Item = &'static MapSection> + '_ {
    fly_sections().filter(move |s| region_of_section(s.id) == region)
}

/// The map header's exact region name (`GetCurrentRegionMapSectionId`),
/// including indoor/dungeon sections absent from the FLY destination list.
pub fn native_section_name(map_name: &str) -> Option<&'static str> {
    native_section_name_for_section(crate::dex_area::map_section(map_name)?)
}

/// `GetMapName` also accepts a section directly, as the preview window does.
pub fn native_section_name_for_section(section: &str) -> Option<&'static str> {
    STATIC_REGION_SECTION_NAMES
        .binary_search_by_key(&section, |&(k, _)| k)
        .ok()
        .map(|i| STATIC_REGION_SECTION_NAMES[i].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_fly_destinations_require_their_own_visit_flag() {
        let original: serde_json::Value = serde_json::from_str(include_str!(
            "../../../assets/region_map_fly.json")).unwrap();
        let rows = original["destinations"].as_array().unwrap();
        assert_eq!(rows.len(), 20);
        for destination in rows {
            let id = destination["section"].as_str().unwrap();
            let flag = destination["visit_flag"].as_str().unwrap();
            assert!(!fly_unlocked(id, |_| false), "unvisited {id}");
            assert!(fly_unlocked(id, |visited| visited == flag), "visited {id}");
            for other in rows {
                let other_flag = other["visit_flag"].as_str().unwrap();
                assert_eq!(fly_unlocked(id, |visited| visited == other_flag),
                    flag == other_flag, "{id} with only {other_flag}");
            }
        }
    }

    #[test]
    fn original_fly_landings_match_heal_locations_and_loadable_maps() {
        // SetFlyWarpDestination uses the original heal-location row, not an
        // obsolete display/door alias. Checking only nonempty names missed
        // Indigo's removed PokemonLeague_Gate and allowed a load-time panic.
        let original: serde_json::Value = serde_json::from_str(include_str!(
            "../../../assets/region_map_fly.json")).unwrap();
        for row in original["destinations"].as_array().unwrap() {
            let id = row["section"].as_str().unwrap();
            let heal_id = row["heal_location"].as_str().unwrap()
                .strip_prefix("HEAL_LOCATION_").unwrap();
            let heal = crate::heal_locations::table().get(heal_id).unwrap();
            let expected = Some((heal.map.as_str(), heal.x, heal.y));
            assert_eq!(MAP_SECTIONS.iter().find(|s| s.id == id).unwrap().fly,
                expected, "original table landing for {id}");
            assert_eq!(sections().iter().find(|s| s.id == id).unwrap().fly,
                expected, "runtime landing for {id}");
            assert_eq!(crate::maps::GameMap::name_of_map_id(row["map"].as_str().unwrap()),
                Some(heal.map.as_str()), "original map identity for {id}");
            let map = crate::maps::GameMap::load(&heal.map).expect("loadable Fly destination");
            assert!(heal.x >= 0 && heal.y >= 0
                && heal.x < map.map_width() as i32 && heal.y < map.map_height() as i32,
                "{id} landing is within its actual map");
            assert!(!map.is_blocked(heal.x, heal.y), "{id} landing is walkable");
        }
    }

    #[test]
    fn studio_worlds_bind_locations_without_granting_new_flight() {
        let johto=world("johto").unwrap();
        assert_eq!(johto.cells.len(),johto.width*johto.height);
        assert_eq!(region_of_map("Johto_NewBarkTown"),"johto");
        let location=section_of_map("Johto_NewBarkTown").unwrap();
        assert_eq!(location.id,"Johto_NewBarkTown");
        assert!(location.fly.is_none());
        assert_eq!(fly_sections_in("johto").count(),0);
        assert_eq!(fly_sections_in("kanto").count(),20);
        for native in MAP_SECTIONS.iter().filter(|s| s.fly.is_some()) {
            assert_eq!(sections().iter().find(|s| s.id==native.id).unwrap().fly,native.fly);
        }
    }

    #[test]
    fn native_origin_names_cover_indoor_maps_and_every_original_header() {
        for (map, expected) in [
            ("SilphCo_7F", "SILPH CO."),
            ("SSAnne_CaptainsOffice", "S.S. ANNE"),
            ("RocketHideout_B4F", "ROCKET HIDEOUT"),
            ("ViridianForest", "VIRIDIAN FOREST"),
            ("PalletTown_PlayersHouse_2F", "PALLET TOWN"),
        ] {
            assert_eq!(native_section_name(map), Some(expected), "{map}");
        }
        let headers: std::collections::BTreeMap<String, String> =
            serde_json::from_str(include_str!("../../../assets/maps/sections.json")).unwrap();
        assert_eq!(headers.len(), 425);
        for map in headers.keys() {
            assert!(native_section_name(map).is_some(), "unmapped original header {map}");
        }
        assert_eq!(native_section_name("SilphCo_UnrecognizedRoom"), None);
    }

    #[test]
    fn sections_match_layout_and_fly_table() {
        // 45 Kanto + Sevii sections in the layout (route_21_north is
        // ROUTE_21's north half).
        assert_eq!(MAP_SECTIONS.len(), 45);
        // Every fly landing names a real map with positive coordinates.
        for s in MAP_SECTIONS {
            if let Some((map, x, y)) = s.fly {
                assert!(!map.is_empty(), "{} fly map empty", s.id);
                assert!(x > 0 && y > 0, "{} fly coords", s.id);
            }
        }
        // 20 fly-viable sections: 11 cities + 2 route centers + 7 islands.
        assert_eq!(fly_sections().count(), 20);
    }

    #[test]
    fn fly_order_sorts_top_down() {
        let names: Vec<&str> = fly_sections().map(|s| s.id).collect();
        let mut sorted = names.clone();
        sorted.sort_by_key(|id| {
            let s = MAP_SECTIONS.iter().find(|s| s.id == *id).unwrap();
            (s.y, s.x)
        });
        assert_eq!(fly_sections().map(|s| s.id).collect::<Vec<_>>(), {
            let mut v: Vec<&str> = MAP_SECTIONS
                .iter()
                .filter(|s| s.fly.is_some())
                .map(|s| s.id)
                .collect();
            v.sort_by_key(|id| {
                let s = MAP_SECTIONS.iter().find(|s| s.id == *id).unwrap();
                (s.y, s.x)
            });
            v
        });
        assert_eq!(names[0], "INDIGO_PLATEAU", "northernmost lands first (y=3, x=2)");
    }

    #[test]
    fn section_lookup_covers_common_maps() {
        assert_eq!(section_of_map("PalletTown").unwrap().id, "PALLET_TOWN");
        assert_eq!(section_of_map("ViridianCity").unwrap().id, "VIRIDIAN_CITY");
        assert_eq!(section_of_map("Route1").unwrap().id, "ROUTE_1");
        assert_eq!(section_of_map("Route21_North").unwrap().id, "ROUTE_21");
        assert!(section_of_map("PalletTown_PlayersHouse_1F").is_some(),
            "indoor maps fall back to their town");
    }
}
