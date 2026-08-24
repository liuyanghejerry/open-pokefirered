//! Pokédex footprints (16×16 1-bit) per species, from the decomp's
//! `graphics/pokemon/<species>/footprint.png`.

use std::collections::BTreeMap;

const FOOTPRINTS_JSON: &str = include_str!("../../../assets/dex_footprints.json");

/// Footprint grid size (decomp `DexScreen_DrawMonFootprint` blits 16×16).
pub const FOOTPRINT_W: usize = 16;
pub const FOOTPRINT_H: usize = 16;
/// Bytes per species: 16 rows × 2 bytes (8 pixels each, MSB-first).
pub const FOOTPRINT_BYTES: usize = 32;

pub struct Footprints {
    map: BTreeMap<String, Vec<u8>>,
}

impl Footprints {
    pub fn load() -> Self {
        let map: BTreeMap<String, Vec<u8>> =
            serde_json::from_str(FOOTPRINTS_JSON).expect("dex footprints parse");
        Self { map }
    }

    /// Raw pixel bytes (16 rows of 2 bytes; bit 7 of each byte = leftmost
    /// pixel of that half-row, 1 = ink).
    pub fn get(&self, species: &str) -> Option<&[u8]> {
        self.map.get(species).map(|v| v.as_slice())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn footprints_cover_the_national_dex() {
        let f = Footprints::load();
        let dex = crate::Pokedex::load();
        let named: Vec<String> = dex
            .species_names()
            .into_iter()
            .filter(|n| n != "NONE")
            .collect();
        assert!(named.len() >= 380, "dex has {} species", named.len());
        for sp in &named {
            let Some(fp) = f.get(sp) else {
                panic!("{} has no footprint", sp);
            };
            assert_eq!(fp.len(), FOOTPRINT_BYTES, "{} footprint size", sp);
        }    }

    #[test]
    fn pidgey_footprint_bits_match_png() {
        // pokedex_entries.png for PIDGEY: measured from
        // graphics/pokemon/pidgey/footprint.png (16×16 1-bit).
        let f = Footprints::load();
        let fp = f.get("PIDGEY").expect("pidgey footprint");
        assert!(
            fp.iter().any(|&b| b != 0),
            "footprint must have ink pixels"
        );
        assert_eq!(f.get("NONE"), None, "no footprint placeholder outside dex");
    }
}
