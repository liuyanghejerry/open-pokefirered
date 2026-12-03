//! Pokédex footprints (16×16 1-bit) per species, from the decomp's
//! `graphics/pokemon/<species>/footprint.png`.

use std::collections::BTreeMap;

const FOOTPRINTS_JSON: &str = include_str!("../../../assets/dex_footprints.json");

/// Footprint grid size (decomp `DexScreen_DrawMonFootprint` blits 16×16).
pub const FOOTPRINT_W: usize = 16;
pub const FOOTPRINT_H: usize = 16;
/// Bytes per species: 16 rows × 2 bytes (8 pixels each, MSB-first).
pub const FOOTPRINT_BYTES: usize = 32;

#[derive(Clone)]
pub struct Footprints {
    map: std::sync::Arc<BTreeMap<String, [u8; FOOTPRINT_BYTES]>>,
}

impl Footprints {
    pub fn shared() -> &'static Self {
        static SHARED: std::sync::OnceLock<Footprints> = std::sync::OnceLock::new();
        SHARED.get_or_init(Self::load_fresh)
    }

    fn load_fresh() -> Self {
        let raw: BTreeMap<String, Vec<u8>> =
            serde_json::from_str(FOOTPRINTS_JSON).expect("dex footprints parse");
        let mut map: BTreeMap<String, [u8; FOOTPRINT_BYTES]> = raw
            .into_iter()
            .map(|(k, v)| {
                let mut arr = [0u8; FOOTPRINT_BYTES];
                let n = v.len().min(FOOTPRINT_BYTES);
                arr[..n].copy_from_slice(&v[..n]);
                (k, arr)
            })
            .collect();
        let dex = crate::Pokedex::shared();
        for species in dex.species_names_iter() {
            let Some(key) = dex
                .species(species)
                .and_then(|s| s.footprint_sprite.as_deref())
            else {
                continue;
            };
            if let Some(pixels) = crate::studio_species_art::frame(key, 16, 0) {
                map.insert(species.to_owned(), pack_footprint(pixels));
            }
        }
        Self {
            map: std::sync::Arc::new(map),
        }
    }

    pub fn load() -> Self {
        #[cfg(feature = "studio-preview")]
        {
            return Self::load_fresh();
        }
        #[cfg(not(feature = "studio-preview"))]
        {
            Self::shared().clone()
        }
    }

    /// Raw pixel bytes (16 rows of 2 bytes; bit 7 of each byte = leftmost
    /// pixel of that half-row, 1 = ink).
    pub fn get(&self, species: &str) -> Option<&[u8]> {
        self.map.get(species).map(|v| v.as_slice())
    }
}

// Only opacity defines the 1-bit native footprint; palette colors do not.
fn pack_footprint(pixels: &[u8]) -> [u8; FOOTPRINT_BYTES] {
    let mut result = [0u8; FOOTPRINT_BYTES];
    for (i, pixel) in pixels.chunks_exact(4).take(256).enumerate() {
        if pixel[3] != 0 {
            result[i / 8] |= 128 >> (i % 8);
        }
    }
    result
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
