//! Pokédex entry texts (category + FR description) per species, extracted
//! from pokedex_entries.h + pokedex_text_fr.h.

use serde::Deserialize;
use std::collections::BTreeMap;

const ENTRIES_JSON: &str = include_str!("../../../assets/pokedex_entries.json");

#[derive(Deserialize, Debug, Clone)]
pub struct DexEntryText {
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub desc: String,
    /// Height in decimeters (pokedex_entries.h `.height`).
    #[serde(default)]
    pub height: u16,
    /// Weight in tenths of a kilogram (`.weight`).
    #[serde(default)]
    pub weight: u16,
}

impl DexEntryText {
    /// FRLG-style imperial height: `1'05"` (feet/inches).
    pub fn height_imperial(&self) -> String {
        let inches = self.height * 12 / 10;
        format!("{}\\'{:02}\\\"", inches / 12, inches % 12)
    }

    pub fn meters(&self) -> String {
        format!("{:.1} m", self.height as f32 / 10.0)
    }

    pub fn kg(&self) -> String {
        format!("{:.1} kg", self.weight as f32 / 10.0)
    }
}

pub struct DexEntries {
    map: BTreeMap<String, DexEntryText>,
}

impl DexEntries {
    pub fn load() -> Self {
        let map: BTreeMap<String, DexEntryText> =
            serde_json::from_str(ENTRIES_JSON).expect("pokedex entries parse");
        Self { map }
    }

    pub fn get(&self, species: &str) -> Option<&DexEntryText> {
        self.map.get(species)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_carry_height_and_weight() {
        let e = DexEntries::load();
        let bulb = e.get("BULBASAUR").expect("bulbasaur entry");
        // pokedex_entries.h: height 7 (0.7 m), weight 69 (6.9 kg).
        assert_eq!(bulb.height, 7);
        assert_eq!(bulb.weight, 69);
        assert_eq!(bulb.meters(), "0.7 m");
        assert_eq!(bulb.kg(), "6.9 kg");
        // 7 dm -> 8" total (0'08").
        assert_eq!(bulb.height_imperial(), "0\\'08\\\"");
        let pig = e.get("PIDGEY").expect("pidgey entry");
        assert_eq!(pig.height, 3);
        assert_eq!(pig.weight, 18);
        assert_eq!(pig.height_imperial(), "0\\'03\\\"");
        assert_eq!(pig.meters(), "0.3 m");
        assert_eq!(pig.kg(), "1.8 kg");
        // Category still imported.
        assert_eq!(bulb.category, "SEED");
    }
}
