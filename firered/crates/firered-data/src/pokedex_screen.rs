//! FireRed Pokédex facts shared by the screen, scripts and save projections.
//!
//! Numbers in the flag arrays are National 1..=386; list items and habitat
//! slots carry original native SPECIES_* IDs. The imported species vector is
//! deliberately not used as a National ordering.

use crate::pokedex::species_numbers::{
    native_species_id, native_to_national, national_to_native,
};

pub const KANTO_COUNT: u16 = 151;
pub const NATIONAL_COUNT: u16 = 386;
pub const LIST_HEADER: i32 = -3;
pub const LIST_CANCEL: i32 = -2;

/// `src/event_data.c:IsNationalPokedexEnabled`, including the independent
/// SaveBlock2 byte. Legacy-save inference belongs to the save adapter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NationalDexState {
    pub magic: u8,
    pub var: u16,
    pub flag: bool,
}

impl NationalDexState {
    pub const fn enabled(self) -> bool {
        self.magic == 0xB9 && self.var == 0x6258 && self.flag
    }
}

/// Immutable facts captured when the original field callback hands over.
/// Controller clocks and committed drawing state are deliberately separate.
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub flags: DexFlags,
    pub national: bool,
    pub personalities: crate::save::DexPersonalities,
    pub female: bool,
    pub button_mode: u8,
    pub areas: crate::pokedex_area::AreaContext,
}

impl Snapshot {
    pub fn personality(&self, species: u16) -> u32 {
        crate::pokedex::species_numbers::native_species_name(species)
            .map_or(0, |name| self.personalities.get(name))
    }
}

/// Effective canonical flags, after `DexScreen_GetSetPokedexFlag` checks.
/// The portable names adapter mirrors its single seen plane into seen1/2.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DexFlags {
    pub seen: [bool; NATIONAL_COUNT as usize],
    pub caught: [bool; NATIONAL_COUNT as usize],
}

impl Default for DexFlags {
    fn default() -> Self {
        Self { seen: [false; NATIONAL_COUNT as usize], caught: [false; NATIONAL_COUNT as usize] }
    }
}

fn canonical_index(species: u16) -> Option<usize> {
    let n = native_to_national(species)?;
    (1..=NATIONAL_COUNT).contains(&n).then(|| usize::from(n - 1))
}

impl DexFlags {
    pub fn from_names(seen: &[String], caught: &[String]) -> Self {
        let mut flags = Self::default();
        for name in seen {
            if let Some(i) = native_species_id(name).and_then(canonical_index) {
                flags.seen[i] = true;
            }
        }
        for name in caught {
            if let Some(i) = native_species_id(name).and_then(canonical_index) {
                // The original GET_CAUGHT also checks all three seen copies.
                flags.caught[i] = flags.seen[i];
            }
        }
        flags
    }

    /// Independent original raw bitplanes, useful for original-save imports
    /// and the four-copy flag oracle. DEX_FLAGS_NO is 52 in FireRed.
    pub fn from_raw(owned: &[u8; 52], seen: &[u8; 52], seen1: &[u8; 52], seen2: &[u8; 52]) -> Self {
        let mut flags = Self::default();
        for n in 0..NATIONAL_COUNT as usize {
            let mask = 1 << (n % 8);
            let i = n / 8;
            flags.seen[n] = seen[i] & seen1[i] & seen2[i] & mask != 0;
            flags.caught[n] = owned[i] & mask != 0 && flags.seen[n];
        }
        flags
    }

    pub fn count(&self, max: u16, caught: bool) -> u16 {
        let flags = if caught { &self.caught } else { &self.seen };
        flags[..usize::from(max.min(NATIONAL_COUNT))].iter().filter(|&&v| v).count() as u16
    }
    pub fn seen_count(&self, max: u16) -> u16 { self.count(max, false) }
    pub fn caught_count(&self, max: u16) -> u16 { self.count(max, true) }
    pub fn is_seen(&self, species: u16) -> bool {
        canonical_index(species).is_some_and(|i| self.seen[i])
    }
    pub fn is_caught(&self, species: u16) -> bool {
        canonical_index(species).is_some_and(|i| self.caught[i])
    }
}

/// Original `DEX_ORDER_*` values; do not interchange National and native IDs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Order {
    #[default]
    NumericalKanto = 0,
    AToZ = 1,
    Type = 2,
    Lightest = 3,
    Smallest = 4,
    NumericalNational = 5,
}

impl Order {
    pub fn from_id(id: u8) -> Option<Self> {
        Some(match id {
            0 => Self::NumericalKanto, 1 => Self::AToZ, 2 => Self::Type,
            3 => Self::Lightest, 4 => Self::Smallest, 5 => Self::NumericalNational,
            _ => return None,
        })
    }
    pub const fn numerical(self) -> bool {
        matches!(self, Self::NumericalKanto | Self::NumericalNational)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListItem {
    pub species: u16,
    pub seen: bool,
    pub caught: bool,
}

impl ListItem {
    pub const fn packed(self) -> u32 {
        self.species as u32 | ((self.seen as u32) << 16) | ((self.caught as u32) << 17)
    }
    pub fn national(self) -> u16 { native_to_national(self.species).unwrap_or(0) }
}

/// `DexScreen_CountMonsInOrderedList`: numerical length is the last SEEN
/// number, retaining unseen holes; characteristic orders filter original
/// tables and retain their original tie order.
pub fn ordered_list(order: Order, flags: &DexFlags, national: bool) -> Vec<ListItem> {
    let item = |species| ListItem {
        species, seen: flags.is_seen(species), caught: flags.is_caught(species),
    };
    if order.numerical() {
        let max = if order == Order::NumericalNational { NATIONAL_COUNT } else { KANTO_COUNT };
        let last = flags.seen[..usize::from(max)].iter().rposition(|&v| v).map_or(0, |i| i + 1);
        return (1..=last as u16).filter_map(national_to_native).map(item).collect();
    }
    ordered_species(order).iter().copied()
        .filter(|&species| can_show(species, national))
        .filter(|&species| if order == Order::AToZ { flags.is_seen(species) } else { flags.is_caught(species) })
        .map(item).collect()
}

fn ordered_species(order: Order) -> &'static [u16] {
    use crate::pokedex_orders_gen::{ORDER_ALPHABETICAL, ORDER_HEIGHT, ORDER_TYPE, ORDER_WEIGHT};
    static ORDERS: std::sync::OnceLock<[Vec<u16>; 4]> = std::sync::OnceLock::new();
    let orders = ORDERS.get_or_init(|| [
        ORDER_ALPHABETICAL.as_slice(), ORDER_TYPE.as_slice(),
        ORDER_WEIGHT.as_slice(), ORDER_HEIGHT.as_slice(),
    ].map(|names| names.iter().map(|name| native_species_id(name)
        .expect("original ordered species constant")).collect()));
    &orders[order as usize - 1]
}

fn category_species() -> &'static [Vec<Vec<u16>>] {
    static CATEGORIES: std::sync::OnceLock<Vec<Vec<Vec<u16>>>> = std::sync::OnceLock::new();
    CATEGORIES.get_or_init(|| crate::dex_categories_gen::DEX_CATEGORY_PAGES.iter()
        .map(|pages| pages.iter().map(|names| names.iter()
            .map(|name| native_species_id(name).expect("original habitat species constant"))
            .collect()).collect()).collect())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TocItem { pub label: &'static str, pub id: i32 }

macro_rules! row { ($label:literal, $id:expr) => { TocItem { label: $label, id: $id } }; }
pub const TOC_KANTO: [TocItem; 19] = [
    row!("POKéMON LIST", LIST_HEADER), row!("NUMERICAL MODE", 9),
    row!("POKéMON HABITATS", LIST_HEADER), row!("Grassland POKéMON", 0),
    row!("Forest POKéMON", 1), row!("Water's-edge POKéMON", 2), row!("Sea POKéMON", 3),
    row!("Cave POKéMON", 4), row!("Mountain POKéMON", 5), row!("Rough-terrain POKéMON", 6),
    row!("Urban POKéMON", 7), row!("Rare POKéMON", 8), row!("SEARCH", LIST_HEADER),
    row!("A TO Z MODE", 10), row!("TYPE MODE", 11), row!("LIGHTEST MODE", 12),
    row!("SMALLEST MODE", 13), row!("OTHER", LIST_HEADER), row!("CLOSE POKéDEX", LIST_CANCEL),
];
pub const TOC_NATIONAL: [TocItem; 20] = [
    row!("POKéMON LIST", LIST_HEADER), row!("NUMERICAL MODE: KANTO", 9),
    row!("NUMERICAL MODE: NATIONAL", 14), row!("POKéMON HABITATS", LIST_HEADER),
    row!("Grassland POKéMON", 0), row!("Forest POKéMON", 1), row!("Water's-edge POKéMON", 2),
    row!("Sea POKéMON", 3), row!("Cave POKéMON", 4), row!("Mountain POKéMON", 5),
    row!("Rough-terrain POKéMON", 6), row!("Urban POKéMON", 7), row!("Rare POKéMON", 8),
    row!("SEARCH", LIST_HEADER), row!("A TO Z MODE", 10), row!("TYPE MODE", 11),
    row!("LIGHTEST MODE", 12), row!("SMALLEST MODE", 13), row!("OTHER", LIST_HEADER),
    row!("CLOSE POKéDEX", LIST_CANCEL),
];
pub fn toc(national: bool) -> &'static [TocItem] { if national { &TOC_NATIONAL } else { &TOC_KANTO } }

/// Display-domain form of `DexScreen_CanShowMonInDex`. The screen's source
/// tables contain canonical species only; obsolete placeholders/graphics IDs
/// are excluded at this portable-data boundary rather than becoming entries.
pub fn can_show(species: u16, national: bool) -> bool {
    native_to_national(species).is_some_and(|n| (1..=if national { NATIONAL_COUNT } else { KANTO_COUNT }).contains(&n))
}

pub fn visible_species(category: usize, page: usize, flags: &DexFlags, national: bool) -> Vec<u16> {
    category_species().get(category)
        .and_then(|pages| pages.get(page)).map(|species| species.iter().copied()
            .filter(|&species| can_show(species, national) && flags.is_seen(species)).collect())
        .unwrap_or_default()
}

pub fn unlocked_pages(category: usize, flags: &DexFlags, national: bool) -> Vec<usize> {
    let count = category_species().get(category).map_or(0, |pages| pages.len());
    (0..count).filter(|&page| !visible_species(category, page, flags, national).is_empty()).collect()
}

pub fn category_unlocked(category: usize, flags: &DexFlags, national: bool) -> bool {
    !unlocked_pages(category, flags, national).is_empty()
}

/// Original firstPageInCategory / lastPageInCategory (exclusive), or (0,0)
/// when no page is visible.
pub fn page_limits(category: usize, flags: &DexFlags, national: bool) -> (usize, usize) {
    let pages = unlocked_pages(category, flags, national);
    pages.first().zip(pages.last()).map_or((0, 0), |(&first, &last)| (first, last + 1))
}

pub fn renderable_page(category: usize, page: usize, flags: &DexFlags, national: bool) -> usize {
    // Source increments for unlocked pages strictly before this raw page.
    1 + (0..page).filter(|&p| !visible_species(category, p, flags, national).is_empty()).count()
}

/// Original habitat location and visible-slot position, not raw source-array
/// position. The target itself is normally seen before the source calls this.
pub fn lookup_category(species: u16, flags: &DexFlags, national: bool) -> Option<(usize, usize, usize)> {
    for (category, pages) in category_species().iter().enumerate() {
        for (page, candidates) in pages.iter().enumerate() {
            let mut slot = 0;
            for &candidate in candidates {
                if candidate == species { return Some((category, page, slot)); }
                if can_show(candidate, national) && flags.is_seen(candidate) { slot += 1; }
            }
        }
    }
    None
}

#[cfg(test)]
#[path = "../../../../assets/recreation-pokedex-native/tests/data_rules.rs"]
mod source_tests;
