//! Pokémon menu icons (32×32 RGBA), one per species in Pokedex table order
//! (from the decomp's `graphics/pokemon/<species>/icon.png` top frame).

use crate::Pokedex;
use std::collections::BTreeMap;

const ICONS_BIN: &[u8] = include_bytes!("../../../assets/pokemon_icons.bin");

/// Icon width/height in pixels (decomp party menu icon).
pub const ICON_W: usize = 32;
pub const ICON_H: usize = 32;
/// RGBA bytes per icon.
pub const ICON_BYTES: usize = ICON_W * ICON_H * 4;

pub struct IconDb {
    offsets: BTreeMap<String, usize>,
}

impl IconDb {
    pub fn load(dex: &Pokedex) -> Self {
        let mut offsets = BTreeMap::new();
        for (i, name) in dex.species_names().iter().enumerate() {
            offsets.insert(name.clone(), i * ICON_BYTES);
        }
        Self { offsets }
    }

    /// Raw RGBA pixels (4096 bytes) for `species` (None if unknown).
    pub fn icon(&self, species: &str) -> Option<&'static [u8]> {
        let off = *self.offsets.get(species)?;
        ICONS_BIN.get(off..off + ICON_BYTES)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_cover_the_dex_with_pixels() {
        let dex = Pokedex::load();
        let icons = IconDb::load(&dex);
        let named: Vec<String> = dex
            .species_names()
            .into_iter()
            .filter(|n| n != "NONE")
            .collect();
        for sp in &named {
            let Some(icon) = icons.icon(sp) else {
                panic!("{} has no icon", sp);
            };
            assert_eq!(icon.len(), ICON_BYTES, "{} icon size", sp);
        }
        // PIKACHU has visible pixels (non-transparent somewhere).
        let pikachu = icons.icon("PIKACHU").expect("pikachu icon");
        assert!(
            pikachu.chunks(4).any(|p| p[3] != 0),
            "pikachu icon has visible pixels"
        );
    }
}
