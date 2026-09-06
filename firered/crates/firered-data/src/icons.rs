//! Pokémon menu icons (32×32 RGBA), one per species in Pokedex table order
//! (from the decomp's `graphics/pokemon/<species>/icon.png` top frame).
//!
//! Also carries the 28 Unown letter form icons (M335) from the decomp's
//! `graphics/pokemon/unown/<letter>/icon.png`, addressed by the M316
//! letter index (a=0 .. z=25, 26=`!`, 27=`?`).

use crate::Pokedex;
use std::collections::BTreeMap;

const ICONS_BIN: &[u8] = include_bytes!("../../../assets/pokemon_icons.bin");

/// Icon width/height in pixels (decomp party menu icon).
pub const ICON_W: usize = 32;
pub const ICON_H: usize = 32;
/// RGBA bytes per icon.
pub const ICON_BYTES: usize = ICON_W * ICON_H * 4;

/// Unown form icons: 28 letter variants (a..z, `!`, `?`) from the
/// decomp's graphics/pokemon/unown/<letter>/icon.png top frame. Letter
/// index matches crate::unown::letter_glyph (a=0 .. z=25, 26=`!`, 27=`?`).
const UNOWN_ICONS_BIN: &[u8] = include_bytes!("../../../assets/unown_icons.bin");
/// Unown battle front sprites (graphics/pokemon/unown/<letter>/front.png,
/// 64×64 RGBA × 28 letters).
const UNOWN_FRONTS_BIN: &[u8] = include_bytes!("../../../assets/unown_fronts.bin");
/// Battle front sprites: 386 species × 64×64 RGBA (top frame of
/// graphics/pokemon/<species>/front.png), indexed by lowercase species.
const BATTLE_FRONTS_BIN: &[u8] = include_bytes!("../../../assets/battle_fronts.bin");
const BATTLE_FRONTS_INDEX: &str = include_str!("../../../assets/battle_fronts.json");
/// Front sprite side in pixels.
pub const FRONT_W: usize = 64;
pub const FRONT_H: usize = 64;
/// RGBA bytes per front sprite.
pub const FRONT_BYTES: usize = FRONT_W * FRONT_H * 4;

pub struct IconDb {
    offsets: BTreeMap<String, usize>,
}

impl IconDb {
    pub fn load(dex: &Pokedex) -> Self {
        let mut offsets = BTreeMap::new();
        for (i, name) in dex.species_names().iter().enumerate() {
            offsets.insert(name.clone(), i * ICON_BYTES);
        }
        // Battle front offsets: the extractor keys sheets by lowercase
        // species dir name.
        let index: BTreeMap<String, usize> = serde_json::from_str(BATTLE_FRONTS_INDEX)
            .expect("fronts index parse");
        for (dir, off) in &index {
            offsets.insert(format!("FRONT:{}", dir), *off);
        }
        Self { offsets }
    }

    /// Raw RGBA pixels (4096 bytes) for `species` (None if unknown).
    pub fn icon(&self, species: &str) -> Option<&'static [u8]> {
        let off = *self.offsets.get(species)?;
        ICONS_BIN.get(off..off + ICON_BYTES)
    }

        /// RGBA pixels for the Unown letter form (a=0 .. ?=27).
    pub fn unown_icon(letter: u8) -> Option<&'static [u8]> {
        let off = letter as usize * ICON_BYTES;
        UNOWN_ICONS_BIN.get(off..off + ICON_BYTES)
    }

    /// 64×64 battle front sprite RGBA pixels for a species (M339:
    /// graphics/pokemon/<species>/front.png top frame). UNOWN letter
    /// forms live in unown_front(); castform has no front sheet.
    pub fn front(&self, species: &str) -> Option<&'static [u8]> {
        if species == "UNOWN" {
            return None;
        }
        let sp = species.to_lowercase();
        let off = *self.offsets.get(&format!("FRONT:{}", sp))?;
        BATTLE_FRONTS_BIN.get(off..off + FRONT_BYTES)
    }

    /// 64×64 battle front sprite RGBA pixels for the Unown letter form.
    pub fn unown_front(letter: u8) -> Option<&'static [u8]> {
        let off = letter as usize * FRONT_BYTES;
        UNOWN_FRONTS_BIN.get(off..off + FRONT_BYTES)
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

    /// The 28 Unown letter form icons all carry opaque pixels and are
    /// addressable by the M316 letter index (a=0 .. ?=27).
    #[test]
    fn unown_icons_cover_all_letters() {
        for letter in 0..28u8 {
            let icon = IconDb::unown_icon(letter).expect("letter icon");
            let opaque = icon.iter().skip(3).step_by(4).filter(|&&a| a != 0).count();
            assert!(opaque > 32, "letter {letter} icon has {opaque} px");
        }
        assert!(IconDb::unown_icon(28).is_none(), "only 28 forms");
        // Front sprites: every letter form carries opaque pixels.
        for letter in 0..28u8 {
            let front = IconDb::unown_front(letter).expect("front sprite");
            assert_eq!(front.len(), 64 * 64 * 4);
            let opaque = front.iter().skip(3).step_by(4).filter(|&&a| a != 0).count();
            assert!(opaque > 64, "letter {letter} front has {opaque} px");
        }
        assert!(IconDb::unown_front(28).is_none());
    }
}
