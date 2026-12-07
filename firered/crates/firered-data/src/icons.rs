//! Pokémon menu icons (32×32 RGBA), one per species in Pokedex table order
//! (from the decomp's `graphics/pokemon/<species>/icon.png` top frame).
//!
//! Also carries the 28 Unown letter form icons (M335) from the decomp's
//! `graphics/pokemon/unown/<letter>/icon.png`, addressed by the M316
//! letter index (a=0 .. z=25, 26=`!`, 27=`?`).

use crate::Pokedex;
use std::collections::BTreeMap;

/// Icon width/height in pixels (decomp party menu icon).
pub const ICON_W: usize = 32;
pub const ICON_H: usize = 32;
/// RGBA bytes per icon.
pub const ICON_BYTES: usize = ICON_W * ICON_H * 4;
/// The two frames each icon PNG carries (the menu pose and its bounce),
/// laid out back to back.
pub const ICON_STRIDE: usize = ICON_BYTES * 2;

const EGG_ICON_BIN: &[u8] = include_bytes!("../../../assets/egg_icon.bin");
const DEOXYS_ICON_ATTACK: &[u8] = include_bytes!("../../../assets/deoxys_icon_attack.bin");
/// Front sprite side in pixels.
pub const FRONT_W: usize = 64;
pub const FRONT_H: usize = 64;
/// RGBA bytes per front sprite.
pub const FRONT_BYTES: usize = FRONT_W * FRONT_H * 4;

include!(concat!(env!("OUT_DIR"), "/static_icon_offsets.rs"));

const SPINDA_INDICES: &[u8; 4096] = include_bytes!("../../../assets/spinda_front_indices.bin");
const SPINDA_PALETTE: &[u8; 64] = include_bytes!("../../../assets/spinda_palette.bin");
const SPINDA_SPOTS: &[u8; 128] = include_bytes!("../../../assets/spinda_spots.bin");

/// pokemon.c DRAW_SPINDA_SPOTS: only front body indices 1..3 become 5..7.
/// Already painted spot pixels cannot be painted again by overlapping masks.
fn spinda_front(mut personality: u32) -> Vec<u8> {
    let mut indices = *SPINDA_INDICES;
    for (spot, (base_x, base_y)) in [(16i32,7i32),(40,8),(22,25),(34,26)].into_iter().enumerate() {
        let x = base_x + (personality & 15) as i32 - 8;
        let y = base_y + ((personality >> 4) & 15) as i32 - 8;
        for row in 0..16usize {
            let offset = spot*32+row*2;
            let mask = u16::from_le_bytes([SPINDA_SPOTS[offset],SPINDA_SPOTS[offset+1]]);
            for col in 0..16usize {
                if mask & (1 << col) == 0 { continue; }
                let (px,py) = (x+col as i32,y+row as i32);
                if !(0..64).contains(&px) || !(0..64).contains(&py) { continue; }
                let index = &mut indices[py as usize*64+px as usize];
                if (1..=3).contains(index) { *index += 4; }
            }
        }
        personality >>= 8;
    }
    indices.iter().flat_map(|index| SPINDA_PALETTE[*index as usize*4..*index as usize*4+4].iter().copied()).collect()
}

#[derive(Default, Clone)]
pub(crate) struct CustomIconOffsets {
    pub(crate) icon: std::collections::HashMap<String, usize>,
    pub(crate) front: std::collections::HashMap<String, usize>,
    pub(crate) back: std::collections::HashMap<String, usize>,
}

#[derive(Default, Clone)]
pub(crate) struct IconOffsets {
    pub(crate) custom: Option<Box<CustomIconOffsets>>,
}

impl IconOffsets {
    #[inline]
    pub(crate) fn icon_get(&self, species: &str) -> Option<usize> {
        if let Some(c) = &self.custom {
            if let Some(&off) = c.icon.get(species) {
                return Some(off);
            }
        }
        STATIC_ICON_OFFSETS
            .binary_search_by_key(&species, |&(k, _)| k)
            .ok()
            .map(|i| STATIC_ICON_OFFSETS[i].1)
    }

    #[inline]
    pub(crate) fn front_get(&self, species: &str) -> Option<usize> {
        if let Some(c) = &self.custom {
            if let Some(&off) = c.front.get(species) {
                return Some(off);
            }
        }
        STATIC_FRONT_OFFSETS
            .binary_search_by_key(&species, |&(k, _)| k)
            .ok()
            .map(|i| STATIC_FRONT_OFFSETS[i].1)
    }

    #[inline]
    pub(crate) fn back_get(&self, species: &str) -> Option<usize> {
        if let Some(c) = &self.custom {
            if let Some(&off) = c.back.get(species) {
                return Some(off);
            }
        }
        STATIC_BACK_OFFSETS
            .binary_search_by_key(&species, |&(k, _)| k)
            .ok()
            .map(|i| STATIC_BACK_OFFSETS[i].1)
    }

    pub(crate) fn custom_mut(&mut self) -> &mut CustomIconOffsets {
        self.custom.get_or_insert_with(|| Box::new(CustomIconOffsets::default()))
    }
}

pub struct IconDb {
    preview: Option<std::sync::Arc<crate::studio_graphics::PreviewSprites>>,
    sources: BTreeMap<String,String>,
    offsets: std::sync::Arc<IconOffsets>,
}

impl IconDb {
    fn build_offsets(dex: &Pokedex) -> std::sync::Arc<IconOffsets> {
        #[cfg_attr(not(feature = "studio-preview"), allow(unused_mut))]
        let mut offsets = IconOffsets::default();
        if !dex.shares_default_species() {
            let c = offsets.custom_mut();
            for (i, name) in dex.species_names_iter().enumerate() {
                c.icon.insert(name.to_owned(), i * ICON_STRIDE);
            }
        }
        #[cfg(feature="studio-preview")]
        crate::studio_preview_resources::apply_icon_templates(&mut offsets);
        std::sync::Arc::new(offsets)
    }

    pub fn load(dex: &Pokedex) -> Self {
        #[cfg(not(feature = "studio-preview"))]
        if dex.shares_default_species() {
            static DEFAULT_OFFSETS: std::sync::OnceLock<std::sync::Arc<IconOffsets>> =
                std::sync::OnceLock::new();
            let offsets = DEFAULT_OFFSETS
                .get_or_init(|| std::sync::Arc::new(IconOffsets::default()))
                .clone();
            return Self {
                offsets,
                preview: None,
                sources: BTreeMap::new(),
            };
        }
        Self {
            offsets: Self::build_offsets(dex),
            preview: None,
            sources: BTreeMap::new(),
        }
    }

    /// Use draft bindings and sources without modifying the shared image library.
    pub fn with_preview(dex:&Pokedex,sources:BTreeMap<String,String>,sprites:std::sync::Arc<crate::studio_graphics::PreviewSprites>)->Self{
        let mut db=Self::load(dex);db.sources=sources;db.preview=Some(sprites);db
    }
    pub fn graphics_source<'a>(&'a self,species:&'a str)->&'a str{
        self.sources.get(species).map(String::as_str).unwrap_or_else(||crate::studio_species::graphics_source(species))
    }
    fn bound_image(&self,kind:&str,species:&str,frame:usize)->Option<&[u8]>{
        if let Some(preview)=&self.preview {
            let image=preview.image(kind,species,frame);
            if image.is_some()||preview.owns_species(species){return image;}
        }
        crate::studio_graphics::image(kind,species,frame)
    }
    /// Authored art only; native callers can retain their original indexed
    /// sheets and palettes when no replacement is bound.
    pub fn battle_override(&self,species:&str,back:bool)->Option<&[u8]>{
        let kind=if back {"battle_back"} else {"battle_front"};
        if let Some(image)=self.bound_image(kind,species,0){return Some(image);}
        let (front_key, back_key, _) = Pokedex::shared().species_sprite_keys(species)?;
        let key=if back {back_key} else {front_key}?;
        crate::studio_species_art::frame(key,64,0)
    }

    /// Process-wide default instance (dex-keyed sheets), so render paths
    /// without a handy IconDb (the battle screen) can draw mon art.
    pub fn shared() -> &'static IconDb {
        static SHARED: std::sync::OnceLock<IconDb> = std::sync::OnceLock::new();
        SHARED.get_or_init(|| IconDb::load(&crate::Pokedex::load()))
    }

    /// Raw RGBA pixels (4096 bytes) for `species` (None if unknown).
    pub fn icon(&self, species: &str) -> Option<&[u8]> {
        self.icon_frame(species, 0)
    }

    /// One of the icon's two frames (0 = the menu pose, 1 = the bounce
    /// pose the party menu's selected slot flips to; `sMonIconAnim_Fast`).
    /// Sheets without a second frame repeat frame 0.
    pub fn icon_frame(&self, species: &str, frame: usize) -> Option<&[u8]> {
        if let Some(image)=self.bound_image("species_icon",species,frame) {return Some(image)}
        if let Some((_, _, Some(key))) = Pokedex::shared().species_sprite_keys(species) {
            if let Some(pixels) = crate::studio_species_art::frame(key,32,frame.min(1)) { return Some(pixels); }
        }
        let species=self.graphics_source(species);
        let frame = frame.min(1);
        if species == "EGG" {
            return Self::egg_icon_sheet().get(frame * ICON_BYTES..(frame + 1) * ICON_BYTES);
        }
        let off = self.offsets.icon_get(species)?;
        let slot = (off / ICON_BYTES) + frame;
        crate::packed_rgba::POKEMON_ICON_FRAMES.get(slot).map(|p| p.as_slice())
    }

        /// RGBA pixels for the Unown letter form (a=0 .. ?=27).
    pub fn unown_icon(letter: u8) -> Option<&'static [u8]> {
        Self::unown_icon_frame(letter, 0)
    }

    pub fn unown_icon_frame(letter: u8, frame: usize) -> Option<&'static [u8]> {
        let sheet = if frame == 0 {
            &crate::packed_rgba::UNOWN_ICON_F0_SPRITES[..]
        } else {
            &crate::packed_rgba::UNOWN_ICON_F1_SPRITES[..]
        };
        sheet.get(letter as usize).map(|p| p.as_static_slice())
    }

    /// 64×64 battle front sprite RGBA pixels for a species (M339:
    /// graphics/pokemon/<species>/front.png top frame). UNOWN letter
    /// forms live in unown_front(); Castform defaults to its normal form.
    pub fn front(&self, species: &str) -> Option<&[u8]> {
        if let Some(image)=self.bound_image("battle_front",species,0) {return Some(image)}
        if let Some((Some(key), _, _)) = Pokedex::shared().species_sprite_keys(species) {
            if let Some(pixels) = crate::studio_species_art::frame(key,64,0) { return Some(pixels); }
        }
        let species=self.graphics_source(species);
        if species == "CASTFORM" { return Some(crate::castform::pixels(crate::castform::Form::Normal, false, false)); }
        if species == "UNOWN" {
            return None;
        }
        let off = match self.offsets.front_get(species) {
            Some(off) => off,
            None if species.bytes().any(|b| b.is_ascii_lowercase()) => {
                self.offsets.front_get(&species.to_ascii_uppercase())?
            }
            None => return None,
        };
        crate::packed_rgba::BATTLE_FRONT_SPRITES.get(off / FRONT_BYTES).map(|p| p.as_slice())
    }

    /// Zero-heap `PackedRgba` descriptor for a native non-Spinda/non-Castform front sprite, if unoverridden.
    pub fn front_packed(
        &self,
        species: &str,
        personality: u32,
    ) -> Option<&'static crate::packed_rgba::PackedRgba> {
        if self.bound_image("battle_front", species, 0).is_some() {
            return None;
        }
        if let Some((Some(key), _, _)) = Pokedex::shared().species_sprite_keys(species) {
            if crate::studio_species_art::frame(key, 64, 0).is_some() {
                return None;
            }
        }
        let species = self.graphics_source(species);
        if species == "CASTFORM" || species == "SPINDA" {
            return None;
        }
        if species == "UNOWN" {
            if let Some(off) = self.offsets.front_get(species) {
                if let Some(p) = crate::packed_rgba::BATTLE_FRONT_SPRITES.get(off / FRONT_BYTES) {
                    return Some(p);
                }
            }
            let letter = crate::unown::unown_letter(personality);
            return crate::packed_rgba::UNOWN_FRONT_SPRITES.get(letter as usize);
        }
        let off = match self.offsets.front_get(species) {
            Some(off) => off,
            None if species.bytes().any(|b| b.is_ascii_lowercase()) => {
                self.offsets.front_get(&species.to_ascii_uppercase())?
            }
            None => return None,
        };
        crate::packed_rgba::BATTLE_FRONT_SPRITES.get(off / FRONT_BYTES)
    }

    /// Zero-heap `PackedRgba` descriptor for a species' 64×64 player-back battle sprite.
    pub fn back_packed(
        &self,
        species: &str,
        personality: u32,
    ) -> Option<&'static crate::packed_rgba::PackedRgba> {
        if self.bound_image("battle_back", species, 0).is_some() {
            return None;
        }
        if let Some((_, Some(key), _)) = Pokedex::shared().species_sprite_keys(species) {
            if crate::studio_species_art::frame(key, 64, 0).is_some() {
                return None;
            }
        }
        let species = self.graphics_source(species);
        if species == "CASTFORM" {
            return None;
        }
        if species == "UNOWN" {
            if let Some(off) = self.offsets.back_get(species) {
                if let Some(p) = crate::packed_rgba::BATTLE_BACK_SPRITES.get(off / FRONT_BYTES) {
                    return Some(p);
                }
            }
            let letter = crate::unown::unown_letter(personality);
            return crate::packed_rgba::UNOWN_BACK_SPRITES.get(letter as usize);
        }
        let off = match self.offsets.back_get(species) {
            Some(off) => off,
            None if species.bytes().any(|b| b.is_ascii_lowercase()) => {
                self.offsets.back_get(&species.to_ascii_uppercase())?
            }
            None => return None,
        };
        crate::packed_rgba::BATTLE_BACK_SPRITES.get(off / FRONT_BYTES)
    }

    /// 64×64 battle front sprite RGBA pixels for the Unown letter form.
    pub fn unown_front(letter: u8) -> Option<&'static [u8]> {
        crate::packed_rgba::UNOWN_FRONT_SPRITES.get(letter as usize).map(|p| p.as_static_slice())
    }

    /// 64×64 player-back battle sprite RGBA pixels for a species (M350:
    /// graphics/pokemon/<species>/back.png top frame).
    pub fn back(&self, species: &str) -> Option<&[u8]> {
        if let Some(image)=self.bound_image("battle_back",species,0) {return Some(image)}
        if let Some((_, Some(key), _)) = Pokedex::shared().species_sprite_keys(species) {
            if let Some(pixels) = crate::studio_species_art::frame(key,64,0) { return Some(pixels); }
        }
        let species=self.graphics_source(species);
        if species == "CASTFORM" { return Some(crate::castform::pixels(crate::castform::Form::Normal, true, false)); }
        if species == "UNOWN" {
            return None;
        }
        let off = match self.offsets.back_get(species) {
            Some(off) => off,
            None if species.bytes().any(|b| b.is_ascii_lowercase()) => {
                self.offsets.back_get(&species.to_ascii_uppercase())?
            }
            None => return None,
        };
        crate::packed_rgba::BATTLE_BACK_SPRITES.get(off / FRONT_BYTES).map(|p| p.as_slice())
    }

    /// 64×64 player-back sprite for the Unown letter form.
    pub fn unown_back(letter: u8) -> Option<&'static [u8]> {
        crate::packed_rgba::UNOWN_BACK_SPRITES.get(letter as usize).map(|p| p.as_static_slice())
    }

    /// Form-aware front with owned Spinda spots and instance-owned Studio art.
    pub fn front_for(&self, species: &str, personality: u32) -> Option<std::borrow::Cow<'_, [u8]>> {
        if let Some(image)=self.bound_image("battle_front",species,0){return Some(std::borrow::Cow::Borrowed(image))}
        let species=self.graphics_source(species);
        if species == "UNOWN" {
            self.front(species).or_else(||Self::unown_front(crate::unown::unown_letter(personality))).map(std::borrow::Cow::Borrowed)
        } else if species == "SPINDA" {
            Some(std::borrow::Cow::Owned(spinda_front(personality)))
        } else {
            self.front(species).map(std::borrow::Cow::Borrowed)
        }
    }

    /// Form-aware player back (M350): UNOWN dispatches by personality
    /// letter like front_for.
    pub fn back_for(&self, species: &str, personality: u32) -> Option<&[u8]> {
        if let Some(image)=self.bound_image("battle_back",species,0){return Some(image)}
        let species=self.graphics_source(species);
        if species == "UNOWN" {
            self.back(species).or_else(||Self::unown_back(crate::unown::unown_letter(personality)))
        } else {
            self.back(species)
        }
    }

    /// The unhatched egg's icon (M887): 32x32 RGBA, frame 0 — what the ROM
    /// prints for a mon whose `MON_DATA_SPECIES_OR_EGG` is `SPECIES_EGG`.
    pub fn egg_icon() -> Option<&'static [u8]> {
        Self::egg_icon_sheet().get(..ICON_BYTES)
    }

    fn egg_icon_sheet() -> &'static [u8] {
        static SHEET: std::sync::OnceLock<Box<[u8]>> = std::sync::OnceLock::new();
        SHEET.get_or_init(|| {
            let mut pixels = EGG_ICON_BIN.to_vec();
            // Original indexed egg/icon.png has no PNG tRNS. Hardware OBJ
            // index0 is transparent; its unique RGB occupies the sheet's
            // top-left pixel. Keep the stored raw asset and normalize the
            // getter, checked against independent indexed PNG expansion.
            let palette0 = [pixels[0], pixels[1], pixels[2]];
            for pixel in pixels.chunks_exact_mut(4) {
                if pixel[..3] == palette0 { pixel[3] = 0; }
            }
            pixels.into_boxed_slice()
        })
    }

    /// Form-aware menu icon (M348) — the icon counterpart of front_for.
    pub fn icon_for(&self, species: &str, personality: u32) -> Option<&[u8]> {
        self.icon_frame_for(species, personality, 0, true)
    }

    /// GetMonIconPtr's personality/FireRed form selection, retaining the
    /// frame requested by UpdateMonIconFrame. Trainer/Wonder Cards pass false
    /// for the original extra/handleDeoxys flag; player party/PC pass true.
    /// Authored images take priority.
    pub fn icon_frame_for(&self, species: &str, personality: u32, frame: usize, handle_deoxys: bool) -> Option<&[u8]> {
        let frame = frame.min(1);
        if let Some(image) = self.icon_override_frame(species, frame) { return Some(image); }
        let source = self.graphics_source(species);
        match source {
            "UNOWN" => Self::unown_icon_frame(crate::unown::unown_letter(personality), frame),
            "DEOXYS" if handle_deoxys => DEOXYS_ICON_ATTACK.get(frame * ICON_BYTES..(frame + 1) * ICON_BYTES),
            _ => self.icon_frame(species, frame),
        }
    }

    /// The native OBJ loader packs authored images into its own palette;
    /// untouched icons retain their source indices and shared palette bank.
    pub fn icon_override_frame(&self, species: &str, frame: usize) -> Option<&[u8]> {
        let frame = frame.min(1);
        if let Some(image) = self.bound_image("species_icon", species, frame) { return Some(image); }
        let source = self.graphics_source(species);
        if let Some(key) = Pokedex::shared().species(species)
            .or_else(|| Pokedex::shared().species(source)).and_then(|s| s.icon_sprite.as_deref())
        {
            if let Some(pixels) = crate::studio_species_art::frame(key, 32, frame) { return Some(pixels); }
        }
        None
    }


}

#[cfg(test)]
mod egg_icon_tests {
    use super::*;

    /// Independent RGBA expansion of the original indexed egg/icon.png,
    /// outside the species-ordered production sheet (SPECIES_EGG = 412).
    #[test]
    fn egg_icon_two_party_frames_match_original_png_and_keep_storage_frame_zero() {
        let original = include_bytes!("../tests/fixtures/egg_icon_original_rgba.bin");
        assert_eq!(original.len(), 2 * ICON_BYTES);
        let icons = IconDb::shared();
        let first = icons.icon_frame("EGG", 0).expect("egg party frame0");
        let second = icons.icon_frame("EGG", 1).expect("egg party frame1");
        assert_eq!(first, &original[..ICON_BYTES]);
        assert_eq!(second, &original[ICON_BYTES..]);
        assert_ne!(first, second, "the original egg has two distinct poses");
        assert_eq!(IconDb::egg_icon(), Some(first));
        assert_eq!(icons.icon_for("EGG", u32::MAX), Some(first));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Golden FNV-1a hashes from the original pokemon.c macro compiled as C,
    /// run on native tiled 4bpp data and expanded through the source palette.
    #[test]
    fn spinda_spots_match_native_c_front_hashes() {
        let icons = IconDb::shared();
        for (personality,expected) in [
            (0x00000000u32,0x471cff4ad1e212cf_u64),
            (0x88888888u32,0x43e3129cbae961d6_u64),
            (0xffffffffu32,0x3a7c211a35fa15ae_u64),
            (0x12345678u32,0xd1437f55f585b276_u64),
            (0xdeadbeefu32,0x8ca8715b61809dfe_u64),
            (0x87654321u32,0xe1568b29d1518ddf_u64),
            (0x00000001u32,0x84ba4c3eabba3972_u64),
            (0xf0f0f0f0u32,0x841128bc7efff002_u64),
            (0x0f0f0f0fu32,0x5b7eb4afcde30fcf_u64)
        ] {
            let art = icons.front_for("SPINDA",personality).unwrap();
            let hash = art.iter().fold(14695981039346656037u64,|h,b| (h ^ *b as u64).wrapping_mul(1099511628211));
            assert_eq!(hash,expected,"personality {personality:08x}");
            assert!(matches!(art,std::borrow::Cow::Owned(_)));
            assert!(art.chunks_exact(4).zip(icons.front("SPINDA").unwrap().chunks_exact(4))
                .all(|(spot,base)| spot[3] == base[3]),"spots preserve transparency");
        }
        assert_eq!(icons.back_for("SPINDA",0),icons.back_for("SPINDA",u32::MAX));
        assert_eq!(icons.icon_for("SPINDA",0),icons.icon_for("SPINDA",u32::MAX));
        assert!(matches!(icons.front_for("DITTO",0).unwrap(),std::borrow::Cow::Borrowed(_)));
    }

    #[test]
    fn spinda_spots_recolour_through_own_shiny_palette() {
        let icons = IconDb::shared();
        let normal = icons.front_for("SPINDA",0x12345678).unwrap();
        let shiny = crate::battle_bg::tint_shiny("SPINDA",&normal).unwrap();
        let mut spots = 0;
        // Source normal.pal -> shiny.pal indices 5, 6 and 7, independent
        // of the recolouring implementation and generated colour map.
        for (a,b) in normal.chunks_exact(4).zip(shiny.chunks_exact(4)) {
            assert_eq!(a[3],b[3]);
            let expected = match &a[..3] {
                [222,139,74] => Some([180,197,90,255]),
                [222,106,57] => Some([148,164,57,255]),
                [180,90,41] => Some([115,131,24,255]),
                _ => None,
            };
            if let Some(expected) = expected { assert_eq!(b,expected); spots += 1; }
        }
        assert!(spots > 20); assert_ne!(normal.as_ref(),shiny.as_slice());
    }

    /// M348: form-aware getters — UNOWN dispatches to the letter front/
    /// icon by personality; other species pass straight through. Content
    /// equality, not pointer identity: `include_bytes!` statics may be
    /// duplicated by the optimizer, so `as_ptr` differs across call sites
    /// (that pointer assumption broke the suite on rustc 1.95).
    #[test]
    fn front_and_icon_form_dispatch() {
        let icons = IconDb::load(&crate::Pokedex::load());
        let a = icons.front_for("UNOWN", 0).expect("unown letter front");
        let b = icons.front_for("UNOWN", 1).expect("unown letter front");
        assert_eq!(a, IconDb::unown_front(0).unwrap());
        assert_eq!(b, IconDb::unown_front(1).unwrap());
        let ic = icons.icon_for("UNOWN", 1).expect("unown letter icon");
        assert_eq!(ic, IconDb::unown_icon(1).unwrap());
        let p = icons.icon_for("PIDGEY", 42).expect("pidgey icon");
        assert_eq!(p, icons.icon("PIDGEY").unwrap());
        // M887: the egg is its own sheet (no dex number), and it is not any
        // species' art.
        let egg = IconDb::egg_icon().expect("egg icon");
        assert_eq!(egg, &include_bytes!("../tests/fixtures/egg_icon_original_rgba.bin")[..ICON_BYTES]);
        assert_ne!(egg, p, "the egg is not a PIDGEY");
    }

    /// M350: player-back getters — species sheets, the Unown letter
    /// dispatch, and the egg/ghost specials falling out.
    #[test]
    fn back_form_dispatch() {
        let icons = IconDb::load(&crate::Pokedex::load());
        assert!(icons.back("SNORLAX").is_some(), "snorlax back sheet");
        assert!(icons.back("UNOWN").is_none(), "unown uses letter forms");
        let a = icons.back_for("UNOWN", 0).expect("unown letter back");
        let b = icons.back_for("UNOWN", 1).expect("unown letter back");
        assert_eq!(a, IconDb::unown_back(0).unwrap());
        assert_ne!(a, b, "letter backs differ");
        assert!(icons.back("EGG").is_none(), "egg has no back sheet");
    }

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
        for letter in 0..28u8 {
            let personality = u32::from(letter & 3) | (u32::from(letter & 12) << 6)
                | (u32::from(letter & 48) << 12);
            for frame in 0..2 {
                let art = IconDb::unown_icon_frame(letter,frame).unwrap();
                assert_eq!(art.len(),ICON_BYTES);
                assert_eq!(IconDb::shared().icon_frame_for("UNOWN",personality,frame,true),Some(art));
            }
        }
        assert!(IconDb::unown_icon_frame(28,1).is_none());
        assert_ne!(IconDb::shared().icon_for("DEOXYS",0),IconDb::shared().icon("DEOXYS"));
        for frame in 0..2 {
            assert_eq!(IconDb::shared().icon_frame_for("DEOXYS",0,frame,false),
                IconDb::shared().icon_frame("DEOXYS",frame));
        }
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


#[cfg(test)]
mod owned_preview_tests {
    use super::*;
    #[test]
    fn owned_images_precede_template_aliases_and_keep_forms_frames_and_lifetimes(){
        let dex=Pokedex::load();let native=IconDb::shared().front("PIDGEY").unwrap().to_vec();
        let make=|color:&str|{
            let mut palette=vec!["#000000";16];palette[1]=color;palette[2]="#abcdef";
            let mut front=vec![1;4096];front[0]=0;
            let raw=serde_json::json!({"tilesets":[{"id":"draft","palette":palette,"sprites":[
                {"id":"front","width":64,"height":64,"resource":{"kind":"battle_front","target":"STUDIO_ALIAS"},"frames":[front]},
                {"id":"back","width":64,"height":64,"resource":{"kind":"battle_back","target":"STUDIO_ALIAS"},"frames":[vec![2;4096]]},
                {"id":"icon","width":32,"height":32,"resource":{"kind":"species_icon","target":"STUDIO_ALIAS"},"frames":[vec![1;1024],vec![2;1024]]}
            ]}]}).to_string();std::sync::Arc::new(crate::studio_graphics::PreviewSprites::from_json(&raw).unwrap())
        };
        let sprites=make("#112233");let weak=std::sync::Arc::downgrade(&sprites);
        let sources=BTreeMap::from([("STUDIO_ALIAS".into(),"PIDGEY".into()),("STUDIO_FORM".into(),"UNOWN".into()),("STUDIO_TEMPLATE".into(),"PIDGEY".into())]);
        let a=IconDb::with_preview(&dex,sources.clone(),sprites);let b=IconDb::with_preview(&dex,sources,make("#992244"));
        assert_eq!(&a.front_for("STUDIO_ALIAS",12).unwrap()[..8],&[0,0,0,0,17,34,51,255]);assert_eq!(&b.front_for("STUDIO_ALIAS",12).unwrap()[4..8],&[153,34,68,255]);
        assert_eq!(&a.back_for("STUDIO_ALIAS",12).unwrap()[..4],&[171,205,239,255]);assert_eq!(&a.icon_for("STUDIO_ALIAS",12).unwrap()[..4],&[17,34,51,255]);assert_eq!(&a.icon_frame("STUDIO_ALIAS",1).unwrap()[..4],&[171,205,239,255]);
        assert_eq!(&a.icon_frame_for("STUDIO_ALIAS",12,1,true).unwrap()[..4],&[171,205,239,255]);
        assert_eq!(a.front_for("STUDIO_TEMPLATE",42).unwrap(),native);assert_eq!(a.front_for("STUDIO_FORM",1).as_deref(),IconDb::unown_front(1));assert_eq!(a.back_for("STUDIO_FORM",1),IconDb::unown_back(1));assert_eq!(a.icon_for("STUDIO_FORM",1),IconDb::unown_icon(1));
        assert!(IconDb::shared().front_for("STUDIO_ALIAS",0).is_none());assert_eq!(IconDb::shared().front("PIDGEY").unwrap(),native);drop(a);assert!(weak.upgrade().is_none());
    }
}
