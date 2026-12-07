//! Pokédex entry texts (category + FR description) per species, extracted
//! from pokedex_entries.h + pokedex_text_fr.h.

use serde::Deserialize;
use std::collections::BTreeMap;

include!(concat!(env!("OUT_DIR"), "/static_dex_entries.rs"));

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
    /// The habitat page's own size comparison: the mon's silhouette is
    /// scaled by `pokemon_scale`/256 and shifted by `pokemon_offset`, the
    /// trainer's by `trainer_scale`/256 and `trainer_offset`
    /// (`DexScreen_DrawMonAreaPage`'s `SetOamMatrix` + OAM `y2`).
    #[serde(default)]
    pub pokemon_scale: u16,
    #[serde(default)]
    pub pokemon_offset: i16,
    #[serde(default)]
    pub trainer_scale: u16,
    #[serde(default)]
    pub trainer_offset: i16,
}

/// The charmap's `{SGL_QUOTE_RIGHT}` and `{DBL_QUOTE_RIGHT}` glyph codes
/// (0xB4 / 0xB2): the dex page's height value ends in these, and the ASCII
/// straight quotes are *different* glyphs in this charmap.
pub const SGL_QUOTE_RIGHT: char = '\u{2019}';
pub const DBL_QUOTE_RIGHT: char = '\u{201D}';

impl DexEntryText {
    /// FRLG-style imperial height: `1'05"` (feet/inches).
    pub fn height_imperial(&self) -> String {
        let inches = self.height * 12 / 10;
        format!("{}\\'{:02}\\\"", inches / 12, inches % 12)
    }

    /// The dex page's own height value (`DexScreen_PrintMonHeight`,
    /// src/pokedex_screen.c:2712): decimetres → tenths of an inch (10000/254),
    /// rounded up to the nearer inch, then split into feet and inches —
    /// BULBASAUR's 7 dm → `  2'04"` (the buffer's own leading space plus the
    /// pad a one-digit foot count gets, both `CHAR_SPACE` = charmap 0x00).
    pub fn feet_inches(&self) -> String {
        let mut tenths = 10000 * self.height as u32 / 254;
        if tenths % 10 >= 5 {
            tenths += 10;
        }
        let feet = tenths / 120;
        let inches = (tenths - feet * 120) / 10;
        let body = format!("{}{}{:02}{}", feet, SGL_QUOTE_RIGHT, inches, DBL_QUOTE_RIGHT);
        // The buffer opens with a space of its own and only *then* pads a
        // one-digit foot count, so BULBASAUR's is "  2'04\"" — two spaces —
        // while ONIX's is " 28'10\"".
        if feet / 10 == 0 {
            format!("  {}", body)
        } else {
            format!(" {}", body)
        }
    }

    /// The dex page's own weight value (`DexScreen_PrintMonWeight`, :2760):
    /// hectograms → hundredths of a pound (100000/4536), rounded to the nearer
    /// tenth, printed with its leading zeros as spaces and one decimal —
    /// BULBASAUR's 69 → `15.2` (the caller appends `gText_Lbs` = `lbs.`).
    /// The value is printed under `MIN_LETTER_SPACING 5`; the label and the
    /// unit are not.
    pub fn pounds(&self) -> String {
        let mut lbs = self.weight as u32 * 100000 / 4536;
        if lbs % 10 >= 5 {
            lbs += 10;
        }
        let mut out = String::new();
        let mut started = false;
        for div in [100000u32, 10000, 1000] {
            let digit = lbs / div % 10;
            if digit == 0 && !started {
                out.push(' ');
            } else {
                started = true;
                out.push((b'0' + digit as u8) as char);
            }
        }
        out.push((b'0' + (lbs / 100 % 10) as u8) as char);
        out.push('.');
        out.push((b'0' + (lbs / 10 % 10) as u8) as char);
        out
    }

    pub fn meters(&self) -> String {
        format!("{}.{} m", self.height / 10, self.height % 10)
    }

    pub fn kg(&self) -> String {
        format!("{}.{} kg", self.weight / 10, self.weight % 10)
    }
}

impl StaticDexEntry {
    fn to_owned(&self) -> DexEntryText {
        DexEntryText {
            category: self.category.to_string(),
            desc: self.desc.to_string(),
            height: self.height,
            weight: self.weight,
            pokemon_scale: self.pokemon_scale,
            pokemon_offset: self.pokemon_offset,
            trainer_scale: self.trainer_scale,
            trainer_offset: self.trainer_offset,
        }
    }
}

#[derive(Clone, Default)]
pub struct DexEntries {
    overrides: Option<std::sync::Arc<BTreeMap<String, DexEntryText>>>,
}

impl DexEntries {
    pub fn shared() -> &'static std::sync::Arc<Self> {
        static DATA: std::sync::OnceLock<std::sync::Arc<DexEntries>> = std::sync::OnceLock::new();
        DATA.get_or_init(|| std::sync::Arc::new(Self::load_fresh()))
    }

    fn load_fresh() -> Self {
        Self { overrides: None }
    }

    pub fn load() -> Self {
        Self { overrides: None }
    }

    pub fn apply_overrides(&mut self, entries: impl IntoIterator<Item = (String, DexEntryText)>) {
        let map = self
            .overrides
            .get_or_insert_with(|| std::sync::Arc::new(BTreeMap::new()));
        std::sync::Arc::make_mut(map).extend(entries);
    }

    pub fn get(&self, species: &str) -> Option<&DexEntryText> {
        if let Some(ov) = &self.overrides {
            if let Some(hit) = ov.get(species) {
                return Some(hit);
            }
        }
        static CACHE: crate::static_catalogs::LazyIdxCache<DexEntryText> =
            crate::static_catalogs::LazyIdxCache::new();
        let idx = STATIC_DEX_ENTRIES
            .binary_search_by_key(&species, |e| e.species)
            .ok()?;
        Some(CACHE.get_or_init(idx, || STATIC_DEX_ENTRIES[idx].to_owned()))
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
        // Every entry keeps all three of its lines (the extractor used to stop
        // at the first adjacent literal, docs/regression-m668).
        assert_eq!(bulb.desc.lines().count(), 3);
        assert!(bulb.desc.ends_with("The seed slowly grows larger."), "{}", bulb.desc);
        assert_eq!(
            e.get("PIKACHU").expect("pikachu entry").desc.lines().count(),
            3
        );
    }

    /// The mon page's own two values (`DexScreen_PrintMonHeight` /
    /// `DexScreen_PrintMonWeight`): BULBASAUR's are read straight off the
    /// reference frame (docs/regression-m668), PIDGEY's off the field's
    /// standard numbers.
    #[test]
    fn the_dex_page_values_follow_the_roms_own_formulas() {
        let e = DexEntries::load();
        let bulb = e.get("BULBASAUR").expect("bulbasaur entry");
        // 7 dm -> 275 tenths of an inch -> rounds to 285 -> 2 ft 4 in.
        assert_eq!(bulb.feet_inches(), "  2\u{2019}04\u{201D}");
        // 69 hg -> 1521 hundredths of a pound -> 15.2, its five-digit field's
        // two empty leading places printed as spaces (the reference frame's
        // own ink starts eleven pixels into the value's cell).
        assert_eq!(bulb.pounds(), "  15.2");
        let pig = e.get("PIDGEY").expect("pidgey entry");
        // 3 dm -> 118 tenths -> rounds to 120 -> exactly 1'00".
        assert_eq!(pig.feet_inches(), "  1\u{2019}00\u{201D}");
        // 18 hg -> 397 -> 407 hundredths: the leading zeros become spaces and
        // the hundreds digit always prints, so the value is "   4.0".
        assert_eq!(pig.pounds(), "   4.0");
        // A big one keeps both digits of the feet (ONIX is 88 dm = 28'10").
        let onix = e.get("ONIX").expect("onix entry");
        assert_eq!(onix.feet_inches(), " 28\u{2019}10\u{201D}");
        assert_eq!(onix.pounds(), " 463.0");
    }
}
