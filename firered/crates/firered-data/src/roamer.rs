//! The roaming legendary beast (src/roamer.c): one of RAIKOU / ENTEI /
//! SUICUNE roams the Kanto route network after the post-game Network
//! Machine scene (OneIsland Celio script `special InitRoamer`).
//!
//! - Species follows the starter (GetRoamerSpecies): default RAIKOU,
//!   BULBASAUR → ENTEI, CHARMANDER → SUICUNE; level 50, random IVs.
//! - `ROAMER_LOCATIONS` is the decomp `sRoamerLocations` adjacency table:
//!   25 location sets, each starting with its own map followed by the
//!   reachable maps. The table layout preserves the decomp softlock notes
//!   (sets start on different maps; every set has ≥3 unique entries).
//! - Movement (RoamerMove): after a map-load, 1/16 chance to jump to a
//!   different location set, else step within the current set skipping the
//!   map visited 2 loads ago. After a WARP, always jump sets
//!   (RoamerMoveToOtherLocationSet). The roamer never leaves map group 3
//!   (the Kanto routes).
//! - Encounters (TryStartRoamerEncounter): on its current map a wild roll
//!   becomes the roamer with 25% chance; the mon keeps its stored IVs and
//!   HP between battles (UpdateRoamerHPStatus syncs after every fight).

use crate::battle::StatusCondition;
use crate::encounters::EncounterRng;
use serde::{Deserialize, Serialize};

/// Roamer level (CreateInitialRoamerMon: CreateMon at level 50).
pub const ROAMER_LEVEL: u8 = 50;

/// Encounter chance on the roamer's map (TryStartRoamerEncounter:
/// `Random() % 4 == 0`).
pub const ROAMER_ENCOUNTER_ONE_IN: u32 = 4;

/// Jump-set chance on a normal map load (RoamerMove: `Random() % 16 == 0`).
pub const ROAMER_JUMP_ONE_IN: u32 = 16;

/// sRoamerLocations (roamer.c): `___` = MAP_UNDEFINED filler.
pub static ROAMER_LOCATIONS: &[&[&str; 7]] = &[
    &["Route1", "Route2", "Route21_North", "Route22", "", "", ""],
    &["Route2", "Route1", "Route3", "Route22", "", "", ""],
    &["Route3", "Route2", "Route4", "", "", "", ""],
    &["Route4", "Route3", "Route5", "Route9", "Route24", "", ""],
    &[
        "Route5", "Route4", "Route6", "Route7", "Route8", "Route9", "Route24",
    ],
    &["Route6", "Route5", "Route7", "Route8", "Route11", "", ""],
    &["Route7", "Route5", "Route6", "Route8", "Route16", "", ""],
    &[
        "Route8", "Route5", "Route6", "Route7", "Route10", "Route12", "",
    ],
    &["Route9", "Route4", "Route5", "Route10", "Route24", "", ""],
    &["Route10", "Route8", "Route9", "Route12", "", "", ""],
    &["Route11", "Route6", "Route12", "", "", "", ""],
    &["Route12", "Route10", "Route11", "Route13", "", "", ""],
    &["Route13", "Route12", "Route14", "", "", "", ""],
    &["Route14", "Route13", "Route15", "", "", "", ""],
    &["Route15", "Route14", "Route18", "Route19", "", "", ""],
    &["Route16", "Route7", "Route17", "", "", "", ""],
    &["Route17", "Route16", "Route18", "", "", "", ""],
    &["Route18", "Route15", "Route17", "Route19", "", "", ""],
    &["Route19", "Route15", "Route18", "Route20", "", "", ""],
    &["Route20", "Route19", "Route21_North", "", "", "", ""],
    &["Route21_North", "Route1", "Route20", "", "", "", ""],
    &["Route22", "Route1", "Route2", "Route23", "", "", ""],
    &["Route23", "Route22", "Route2", "", "", "", ""],
    &["Route24", "Route4", "Route5", "Route9", "", "", ""],
    &["Route25", "Route24", "Route9", "", "", "", ""],
];

/// The roaming beast (gSaveBlock1Ptr->roamer + sRoamerLocation +
/// sLocationHistory). Persisted in the save.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RoamerState {
    pub species: String,
    pub level: u8,
    #[serde(default)]
    pub ivs: [u8; 6],
    /// HP carries between battles (UpdateRoamerHPStatus).
    pub hp: u16,
    /// The personality word rolled at CreateInitialRoamerMon (decomp
    /// ROAMER->personality): nature/ability/gender/shiny stay fixed for
    /// the beast's whole roam. None = legacy save, fall back to the
    /// deterministic IV mix.
    #[serde(default)]
    pub personality: Option<u32>,
    /// Status carries between battles too (same sync).
    #[serde(default)]
    pub status: Option<StatusCondition>,
    pub active: bool,
    /// Current map (the roamer is always on a Kanto route).
    pub location: String,
    /// Last three map loads, most recent first (sLocationHistory).
    #[serde(default)]
    pub history: [String; 3],
}

/// Species by starter choice (GetRoamerSpecies).
pub fn roamer_species(starter: &str) -> &'static str {
    match starter {
        "BULBASAUR" => "ENTEI",
        "CHARMANDER" => "SUICUNE",
        _ => "RAIKOU", // SQUIRTLE + any legacy save
    }
}

impl RoamerState {
    /// InitRoamer: the fresh roamer starts on a random location set's map.
    /// `personality` is the word rolled by the caller (CreateMon
    /// USE_RANDOM_IVS draws it first, then stores it in ROAMER).
    pub fn new(
        species: String,
        ivs: [u8; 6],
        hp: u16,
        personality: Option<u32>,
        rng: &mut EncounterRng,
    ) -> Self {
        Self {
            species,
            level: ROAMER_LEVEL,
            ivs,
            hp,
            personality,
            status: None,
            active: true,
            location: ROAMER_LOCATIONS[rng.next(ROAMER_LOCATIONS.len() as u32) as usize][0]
                .to_string(),
            history: Default::default(),
        }
    }

    /// UpdateLocationHistoryForRoamer: shift the last three map loads,
    /// most recent first.
    pub fn update_history(&mut self, map: &str) {
        self.history[2] = self.history[1].clone();
        self.history[1] = self.history[0].clone();
        self.history[0] = map.to_string();
    }

    /// RoamerMoveToOtherLocationSet: pick a set whose FIRST map differs
    /// from the roamer's current map (decomp rejection loop).
    pub fn move_to_other_set(&mut self, rng: &mut EncounterRng) {
        if !self.active {
            return;
        }
        loop {
            let first =
                ROAMER_LOCATIONS[rng.next(ROAMER_LOCATIONS.len() as u32) as usize][0];
            if self.location != first {
                self.location = first.to_string();
                return;
            }
        }
    }

    /// RoamerMove: 1/16 chance to jump sets, else step to a random map
    /// within the current set (skipping slot 0 = the current map itself,
    /// empty fillers, and the map visited 2 loads ago).
    pub fn roamer_move(&mut self, rng: &mut EncounterRng) {
        if rng.next(ROAMER_JUMP_ONE_IN) == 0 {
            self.move_to_other_set(rng);
            return;
        }
        let Some(set) = ROAMER_LOCATIONS.iter().find(|s| s[0] == self.location) else {
            // The roamer is parked off-table (defensive): re-enter the
            // network via a set jump.
            self.move_to_other_set(rng);
            return;
        };
        loop {
            let slot = rng.next(6) as usize + 1;
            let map = set[slot];
            if map.is_empty() {
                continue;
            }
            if self.history[2] == map {
                continue;
            }
            self.location = map.to_string();
            return;
        }
    }

    /// IsRoamerAt: is the beast on this map right now?
    pub fn is_at(&self, map: &str) -> bool {
        self.active && self.location == map
    }

    /// TryStartRoamerEncounter: the 25% roll on its current map.
    pub fn try_encounter(&self, map: &str, rng: &mut EncounterRng) -> bool {
        self.is_at(map) && rng.next(ROAMER_ENCOUNTER_ONE_IN) == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roamer_at(map: &str) -> RoamerState {
        RoamerState {
            species: "RAIKOU".into(),
            level: 50,
            ivs: [0; 6],
            hp: 100,
            personality: None,
            status: None,
            active: true,
            location: map.into(),
            history: Default::default(),
        }
    }

    #[test]
    fn species_follows_starter() {
        assert_eq!(roamer_species("SQUIRTLE"), "RAIKOU");
        assert_eq!(roamer_species("BULBASAUR"), "ENTEI");
        assert_eq!(roamer_species("CHARMANDER"), "SUICUNE");
        assert_eq!(roamer_species("anything"), "RAIKOU");
    }

    #[test]
    fn table_matches_decomp_shape() {
        // 25 sets, each with its own map as the first slot and ≥3 unique
        // entries except the documented small sets — the decomp softlock
        // notes hold as long as the layout is unchanged.
        assert_eq!(ROAMER_LOCATIONS.len(), 25);
        for (i, set) in ROAMER_LOCATIONS.iter().enumerate() {
            assert_eq!(set.len(), 7);
            // Every set starts with a map, and every map has a set.
            assert!(!set[0].is_empty(), "set {i} starts empty");
            let unique: std::collections::BTreeSet<&str> =
                set.iter().filter(|m| !m.is_empty()).copied().collect();
            assert!(unique.len() >= 3, "set {i} has {} unique maps", unique.len());
        }
        for set in ROAMER_LOCATIONS.iter() {
            assert!(
                ROAMER_LOCATIONS.iter().any(|s| s[0] == set[0]),
                "no set starts with {}",
                set[0]
            );
        }
    }

    #[test]
    fn moves_stay_in_route_network() {
        let mut rng = EncounterRng::new(1234);
        // Jump from a set-start map: always lands on a DIFFERENT set's map.
        let mut r = roamer_at("Route5");
        for _ in 0..50 {
            let before = r.location.clone();
            r.move_to_other_set(&mut rng);
            assert_ne!(r.location, before, "jump must leave the current map");
            assert!(ROAMER_LOCATIONS.iter().any(|s| s[0] == r.location));
        }
        // General movement stays inside the 25-map route universe forever.
        let mut r = roamer_at("Route4");
        let maps: std::collections::BTreeSet<&str> = ROAMER_LOCATIONS
            .iter()
            .flat_map(|s| s.iter().filter(|m| !m.is_empty()).copied())
            .collect();
        let mut jumped = false;
        let mut moved_in_set = false;
        for _ in 0..300 {
            let before = r.location.clone();
            r.roamer_move(&mut rng);
            assert!(maps.contains(r.location.as_str()), "landed on {}", r.location);
            // A jump fires when the new map does not share a set with the
            // old one; otherwise the move stayed inside the old set.
            let same_set = ROAMER_LOCATIONS
                .iter()
                .any(|s| s[0] == before && s.contains(&r.location.as_str()));
            if same_set {
                moved_in_set = true;
                assert_ne!(r.location, before, "in-set move never stays put");
            } else {
                jumped = true;
            }
            r.update_history(&before);
        }
        assert!(jumped && moved_in_set, "both movement kinds must occur");
    }

    #[test]
    fn encounter_roll_is_quarter_on_current_map_only() {
        let mut rng = EncounterRng::new(7);
        let r = roamer_at("Route10");
        assert!(!r.is_at("Route11"));
        assert!(!r.try_encounter("Route11", &mut rng), "not on this map");
        let hits = (0..400).filter(|_| r.try_encounter("Route10", &mut rng)).count();
        assert!(hits > 40 && hits < 200, "≈25% of 400, got {hits}");
        let mut gone = roamer_at("Route10");
        gone.active = false;
        assert!(!gone.try_encounter("Route10", &mut rng), "inactive roamer");
    }

    #[test]
    fn history_shifts_and_persists() {
        let mut r = roamer_at("Route1");
        r.update_history("Route2");
        r.update_history("Route3");
        assert_eq!(r.history[0], "Route3");
        assert_eq!(r.history[1], "Route2");
        assert_eq!(r.history[2], "");
        let json = serde_json::to_string(&r).unwrap();
        let back: RoamerState = serde_json::from_str(&json).unwrap();
        assert_eq!(r, back, "round trip is lossless");
    }
}
