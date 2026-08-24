//! Game Corner prize tables (from the PrizeRoom script's `setvar VAR_TEMP_1,
//! ITEM_X / SPECIES_X` + `VAR_TEMP_2, <coins>` pairs): items and monsters
//! purchasable with coins, keyed by asset map name.

use serde::Deserialize;
use std::collections::BTreeMap;

const PRIZES_JSON: &str = include_str!("../../../assets/prizes.json");

#[derive(Deserialize, Debug, Clone)]
pub struct PrizeEntry {
    #[serde(default)]
    pub items: BTreeMap<String, u32>,
    #[serde(default)]
    pub mons: BTreeMap<String, u32>,
}

pub struct PrizeTables {
    maps: BTreeMap<String, PrizeEntry>,
}

impl PrizeTables {
    pub fn load() -> Self {
        let maps: BTreeMap<String, PrizeEntry> =
            serde_json::from_str(PRIZES_JSON).expect("prizes parse");
        Self { maps }
    }

    pub fn get(&self, map_name: &str) -> Option<&PrizeEntry> {
        self.maps.get(map_name)
    }
}
