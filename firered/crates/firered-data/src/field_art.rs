//! Editable field-effect frames retain native 4bpp indices and palette roles.
use crate::{field_effects_gen as native,studio_ui_art};

pub struct FieldArt {
    pub pixels: &'static [u8],
    pub palette: &'static [[u8;3];16],
}
fn resolve(slot:&str,pixels:&'static [u8],palette:&'static [[u8;3];16])->FieldArt {
    let (pixels,palette)=studio_ui_art::indexed(slot).unwrap_or((pixels,palette));
    FieldArt {pixels,palette}
}
pub fn grass()->FieldArt {resolve("field_grass",native::TALL_GRASS_GFX,&native::TALL_GRASS_PALETTE)}
pub fn dust()->FieldArt {resolve("field_dust",native::DUST_GFX,&native::DUST_PALETTE)}
pub fn heal_ball()->FieldArt {resolve("field_heal_ball",&native::POKECENTER_GFX[..32],&native::POKECENTER_PALETTE)}
pub fn heal_monitor()->FieldArt {resolve("field_heal_monitor",&native::POKECENTER_GFX[32..],&native::POKECENTER_PALETTE)}
pub fn hof_monitor()->FieldArt {resolve("field_hof_monitor",native::HOF_MONITOR_GFX,&native::HOF_MONITOR_PALETTE)}
/// A complete tile-bank binding takes precedence over legacy icon-only art.
/// Unbinding restores the legacy art selection and native layout independently.
pub fn streaks(indoor:bool)->FieldArt {
    use std::sync::OnceLock;
    static INDOOR: OnceLock<[[u8;3];16]> = OnceLock::new();
    static OUTDOOR: OnceLock<[[u8;3];16]> = OnceLock::new();
    let slot=if indoor {"field_streaks_indoors"} else {"field_streaks_outdoors"};
    if let (Some(pixels),Some(colors))=(crate::studio_ui_tiles::packed(slot),crate::studio_ui_tiles::palette(slot)) {
        let cache=if indoor {&INDOOR} else {&OUTDOOR};
        let palette=cache.get_or_init(||std::array::from_fn(|i|[colors[i*4],colors[i*4+1],colors[i*4+2]]));
        return FieldArt {pixels,palette};
    }
    if indoor {resolve("field_streaks_indoors",native::STREAKS_INDOORS_GFX,&native::STREAKS_INDOORS_PALETTE)}
    else {resolve("field_streaks_outdoors",native::STREAKS_GFX,&native::STREAKS_PALETTE)}
}
pub fn streaks_map(indoor:bool)->&'static [u8] {
    let slot=if indoor {"field_streaks_indoors"} else {"field_streaks_outdoors"};
    crate::studio_ui_tiles::layout(slot,"banner").unwrap_or(if indoor {native::STREAKS_INDOORS_MAP} else {native::STREAKS_MAP})
}
