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
/// The two frames each icon PNG carries (the menu pose and its bounce),
/// laid out back to back.
pub const ICON_STRIDE: usize = ICON_BYTES * 2;

/// The egg's own icon (`graphics/pokemon/egg/icon.png`, the
/// `gMonIconTable[SPECIES_EGG]` entry), two 32x32 frames like every other
/// icon.  The egg carries no national dex number, so it is not part of the
/// species-ordered sheet — and the ROM prints it for every unhatched mon
/// (`MON_DATA_SPECIES_OR_EGG` hands the storage system `SPECIES_EGG`, M887).
const EGG_ICON_BIN: &[u8] = include_bytes!("../../../assets/egg_icon.bin");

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

/// Player-back battle sprites: 384 species × 64×64 RGBA (back.png; the
/// egg/ghost specials have no back). Extracted by
/// tools/firered-asset-converter/extract_backs.py (M350).
const BACKS_BIN: &[u8] = include_bytes!("../../../assets/battle_backs.bin");
const BACKS_INDEX: &str = include_str!("../../../assets/battle_backs.json");
/// 64×64 RGBA × 28 letter forms.
const UNOWN_BACKS_BIN: &[u8] = include_bytes!("../../../assets/unown_backs.bin");

pub struct IconDb {
    preview: Option<std::sync::Arc<crate::studio_graphics::PreviewSprites>>,
    sources: BTreeMap<String,String>,
    offsets: BTreeMap<String, usize>,
}

impl IconDb {
    pub fn load(dex: &Pokedex) -> Self {
        let mut offsets = BTreeMap::new();
        for (i, name) in dex.species_names().iter().enumerate() {
            offsets.insert(name.clone(), i * ICON_STRIDE);
        }
        // Battle front offsets: the extractor keys sheets by lowercase
        // species dir name.
        let index: BTreeMap<String, usize> = serde_json::from_str(BATTLE_FRONTS_INDEX)
            .expect("fronts index parse");
        for (dir, off) in &index {
            offsets.insert(format!("FRONT:{}", dir), *off);
        }
        let backs: BTreeMap<String, usize> =
            serde_json::from_str(BACKS_INDEX).expect("backs index parse");
        for (dir, off) in &backs {
            offsets.insert(format!("BACK:{}", dir), *off);
        }
        Self { offsets,preview:None,sources:BTreeMap::new() }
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
        let species=self.graphics_source(species);
        let off = *self.offsets.get(species)?;
        let frame = frame.min(1);
        ICONS_BIN.get(off + frame * ICON_BYTES..off + frame * ICON_BYTES + ICON_BYTES)
    }

        /// RGBA pixels for the Unown letter form (a=0 .. ?=27).
    pub fn unown_icon(letter: u8) -> Option<&'static [u8]> {
        let off = letter as usize * ICON_BYTES;
        UNOWN_ICONS_BIN.get(off..off + ICON_BYTES)
    }

    /// 64×64 battle front sprite RGBA pixels for a species (M339:
    /// graphics/pokemon/<species>/front.png top frame). UNOWN letter
    /// forms live in unown_front(); castform has no front sheet.
    pub fn front(&self, species: &str) -> Option<&[u8]> {
        if let Some(image)=self.bound_image("battle_front",species,0) {return Some(image)}
        let species=self.graphics_source(species);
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

    /// 64×64 player-back battle sprite RGBA pixels for a species (M350:
    /// graphics/pokemon/<species>/back.png top frame).
    pub fn back(&self, species: &str) -> Option<&[u8]> {
        if let Some(image)=self.bound_image("battle_back",species,0) {return Some(image)}
        let species=self.graphics_source(species);
        if species == "UNOWN" {
            return None;
        }
        let sp = species.to_lowercase();
        let off = *self.offsets.get(&format!("BACK:{}", sp))?;
        BACKS_BIN.get(off..off + FRONT_BYTES)
    }

    /// 64×64 player-back sprite for the Unown letter form.
    pub fn unown_back(letter: u8) -> Option<&'static [u8]> {
        let off = letter as usize * FRONT_BYTES;
        UNOWN_BACKS_BIN.get(off..off + FRONT_BYTES)
    }

    /// Form-aware battle front (M348): UNOWN picks the letter front by
    /// personality (decomp GetUnownLetter); other species use the sheet.
    pub fn front_for(&self, species: &str, personality: u32) -> Option<&[u8]> {
        if let Some(image)=self.bound_image("battle_front",species,0){return Some(image)}
        let species=self.graphics_source(species);
        if species == "UNOWN" {
            Self::unown_front(crate::unown::unown_letter(personality))
        } else {
            self.front(species)
        }
    }

    /// Form-aware player back (M350): UNOWN dispatches by personality
    /// letter like front_for.
    pub fn back_for(&self, species: &str, personality: u32) -> Option<&[u8]> {
        if let Some(image)=self.bound_image("battle_back",species,0){return Some(image)}
        let species=self.graphics_source(species);
        if species == "UNOWN" {
            Self::unown_back(crate::unown::unown_letter(personality))
        } else {
            self.back(species)
        }
    }

    /// The unhatched egg's icon (M887): 32x32 RGBA, frame 0 — what the ROM
    /// prints for a mon whose `MON_DATA_SPECIES_OR_EGG` is `SPECIES_EGG`.
    pub fn egg_icon() -> Option<&'static [u8]> {
        EGG_ICON_BIN.get(..ICON_BYTES)
    }

    /// Form-aware menu icon (M348) — the icon counterpart of front_for.
    pub fn icon_for(&self, species: &str, personality: u32) -> Option<&[u8]> {
        if let Some(image)=self.bound_image("species_icon",species,0){return Some(image)}
        let species=self.graphics_source(species);
        if species == "UNOWN" {
            Self::unown_icon(crate::unown::unown_letter(personality))
        } else {
            self.icon(species)
        }
    }


}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(egg, &EGG_ICON_BIN[..ICON_BYTES]);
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
        assert_eq!(a.front_for("STUDIO_TEMPLATE",42).unwrap(),native);assert_eq!(a.front_for("STUDIO_FORM",1),IconDb::unown_front(1));assert_eq!(a.back_for("STUDIO_FORM",1),IconDb::unown_back(1));assert_eq!(a.icon_for("STUDIO_FORM",1),IconDb::unown_icon(1));
        assert!(IconDb::shared().front_for("STUDIO_ALIAS",0).is_none());assert_eq!(IconDb::shared().front("PIDGEY").unwrap(),native);drop(a);assert!(weak.upgrade().is_none());
    }
}
