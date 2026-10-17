//! Original `wild_pokemon_area.c` marker selection. Uses the original ordered
//! FireRed ROM headers, including all nine separate Altering Cave tables.

use crate::dex_area::AreaMarker;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AreaContext {
    pub unlocked_sevii: u8,
    pub altering_cave: u16,
    pub starter_species: u16,
    /// `GetRoamerLocationMapSectionId`: None when the roamer is inactive.
    pub roamer_map_section: Option<u16>,
}

/// `DexScreen_DrawMonAreaPage`: postgame island maps put Kanto at the top.
pub const fn kanto_vertical_offset(context: &AreaContext) -> i32 {
    if context.unlocked_sevii & 0x78 != 0 { 0 } else { 32 }
}

mod original {
    include!("pokedex_area_gen.rs");
}

pub fn markers_for(species: u16, context: &AreaContext) -> Vec<AreaMarker> {
    // Roamer species always take the special branch, even if inactive or
    // belonging to a different starter. Never fall back to ordinary tables.
    if let Some((_, starter)) = [(244, 1), (245, 4), (243, 7)]
        .iter().find(|(roamer, _)| *roamer == species)
    {
        if context.starter_species != *starter { return Vec::new(); }
        return context.roamer_map_section.and_then(|section| {
            original::KANTO.iter().find(|&&(s, _)| s == section)
                .map(|&(_, area)| AreaMarker::for_area(area as usize))
        }).into_iter().collect();
    }
    let altering = if context.altering_cave >= 9 { 0 } else { context.altering_cave };
    let mut cave_count = 0u16;
    let mut out = Vec::new();
    for &(section, mons) in original::HEADERS {
        if section == original::ALTERING_CAVE {
            let skip = altering != cave_count;
            cave_count += 1;
            if skip { continue; }
        }
        if !mons.contains(&species) { continue; }
        for &(s, area) in original::KANTO {
            if s == section && area != 0 { out.push(AreaMarker::for_area(area as usize)); }
        }
        for (i, entries) in original::SEVII.iter().enumerate() {
            if context.unlocked_sevii & (1 << i) == 0 { continue; }
            for &(s, area) in *entries {
                if s == section && area != 0 { out.push(AreaMarker::for_area(area as usize)); }
            }
        }
    }
    out
}
