//! Native SpriteFrameImage mapping and geometry. A picture number is not a
//! horizontal PNG frame number: aliases and cross-source pictures are retained.
use crate::{SpriteSheet, vars::VarStore};

/// Row-major colour indices decoded from original 4bpp tile bytes. CI0 is
/// transparent; colours come from the current real OAM paletteNum/PLTT bank.
pub struct IndexedObjectPicture {
    pub width: usize,
    pub height: usize,
    pub pixels: &'static [u8],
    pub raw_4bpp: &'static [u8],
}

include!(concat!(env!("OUT_DIR"), "/static_object_pictures.rs"));

pub struct ObjectPictures {
    pub(crate) indexed: &'static [IndexedObjectPicture],
}

static SHARED_OBJECT_PICTURES: ObjectPictures = ObjectPictures {
    indexed: &STATIC_OBJECT_INDEXED_PICTURES,
};

impl ObjectPictures {
    pub fn shared() -> &'static Self {
        &SHARED_OBJECT_PICTURES
    }
    #[inline]
    fn table_for(&self, graphics: u8, vars: &VarStore) -> &'static [u16] {
        let id = crate::object_graphics::ObjectGraphics::shared().info_id(graphics, vars);
        let tbl_idx = usize::from(STATIC_OBJECT_PICTURE_GRAPHICS_TABLE[usize::from(id)]);
        STATIC_OBJECT_PICTURE_TABLES[tbl_idx]
    }
    pub fn get(&self, graphics: u8, vars: &VarStore, image: u16) -> Option<&'static SpriteSheet> {
        let idx = usize::from(*self.table_for(graphics, vars).get(usize::from(image))?);
        STATIC_OBJECT_PICTURE_SHEETS.get(idx)
    }
    pub fn get_indexed(
        &self,
        graphics: u8,
        vars: &VarStore,
        image: u16,
    ) -> Option<&'static IndexedObjectPicture> {
        let idx = usize::from(*self.table_for(graphics, vars).get(usize::from(image))?);
        self.indexed.get(idx)
    }
    /// Exact immutable original SpriteFrameImage source, preserving aliases.
    pub fn get_native_raw(&self, graphics: u8, vars: &VarStore, image: u16) -> Option<&'static [u8]> {
        self.get_indexed(graphics, vars, image).map(|p| p.raw_4bpp)
    }
    pub fn picture_count(&self, graphics: u8, vars: &VarStore) -> usize {
        self.table_for(graphics, vars).len()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn id(name: &str) -> u8 { crate::object_graphics::ObjectGraphics::shared().num(name).unwrap() }
    #[test]
    fn native_aliases_geometry_and_cross_source_player_pictures() {
        let bank = ObjectPictures::shared(); let vars = VarStore::new();
        let nurse = id("OBJ_EVENT_GFX_NURSE");
        assert!(std::ptr::eq(bank.get(nurse, &vars, 7).unwrap(), bank.get(nurse, &vars, 8).unwrap()));
        assert!(std::ptr::eq(bank.get(nurse, &vars, 2).unwrap(), bank.get(nurse, &vars, 7).unwrap()));
        let bow = bank.get(nurse, &vars, 9).unwrap();
        let original = SpriteSheet::npc("nurse").unwrap();
        for y in 0..32 { for x in 0..16 { assert_eq!(bow.pixel(0,x,y), original.pixel(3,x,y)); } }
        let slow = id("OBJ_EVENT_GFX_SLOWPOKE");
        assert_eq!(bank.get(slow, &vars, 8).unwrap().frame_size(), (16,16));
        assert!(std::ptr::eq(bank.get(slow, &vars, 8).unwrap(), bank.get(slow, &vars, 2).unwrap()));
        assert_eq!(bank.get(id("OBJ_EVENT_GFX_SNORLAX"), &vars, 0).unwrap().frame_size(), (32,32));
        assert_eq!(bank.get(id("OBJ_EVENT_GFX_TOWN_MAP"), &vars, 0).unwrap().frame_size(), (16,32));
        let player = id("OBJ_EVENT_GFX_RED_NORMAL");
        assert_eq!(bank.picture_count(player, &vars), 20);
        let walk = bank.get(player, &vars, 3).unwrap(); let run = bank.get(player, &vars, 9).unwrap();
        assert!((0..32).any(|y| (0..16).any(|x| walk.pixel(0,x,y) != run.pixel(0,x,y))),
            "native run points to red_surf_run rather than the normal source");
    }
    #[test]
    fn graphics_palette_overrides_authoring_preview_colours() {
        let bank = ObjectPictures::shared(); let vars = VarStore::new();
        // WorkerM uses NPC_WHITE, not its PNG preview palette. Native
        // palette entry at this opaque texel is (57,57,24).
        let worker = bank.get(id("OBJ_EVENT_GFX_WORKER_M"), &vars, 0).unwrap();
        assert_eq!(worker.pixel(0,6,11), dotzuki_engine::render::Rgba::new(57,57,24,255));
        let preview = SpriteSheet::npc("worker_m").unwrap();
        assert_ne!(worker.pixel(0,6,11), preview.pixel(0,6,11));
    }

    #[test]
    fn every_native_binding_has_pictures_and_dynamic_ids_use_existing_resolution() {
        let bank = ObjectPictures::shared(); let mut vars = VarStore::new();
        assert_eq!((STATIC_OBJECT_INDEXED_PICTURES.len(), STATIC_OBJECT_PICTURE_TABLES.len(), STATIC_OBJECT_PICTURE_GRAPHICS_TABLE.len()), (875,155,152));
        for gfx in 0..152 { for image in 0..bank.picture_count(gfx, &vars) {
            let picture = bank.get(gfx, &vars, image as u16).unwrap();
            let (w,h) = picture.frame_size();
            assert!(w%8 == 0 && h%8 == 0 && picture.frames() == 1);
        } }
        vars.set("VAR_OBJ_GFX_ID_0", u16::from(id("OBJ_EVENT_GFX_NURSE")));
        assert!(std::ptr::eq(bank.get(240,&vars,9).unwrap(),bank.get(id("OBJ_EVENT_GFX_NURSE"),&vars,9).unwrap()));
        assert!(std::ptr::eq(bank.get(200,&vars,0).unwrap(),bank.get(16,&vars,0).unwrap()));
        assert!(bank.get(16,&vars,255).is_none(), "out-of-range native picture is not fabricated");
    }
}

#[cfg(test)]
#[path = "tests/object_pictures_indexed_original_tests.rs"]
mod indexed_original_tests;
