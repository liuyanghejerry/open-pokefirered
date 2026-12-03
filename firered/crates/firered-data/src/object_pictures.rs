//! Native SpriteFrameImage mapping and geometry. A picture number is not a
//! horizontal PNG frame number: aliases and cross-source pictures are retained.
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::{Arc,OnceLock};
use crate::{SpriteSheet, vars::VarStore};

#[derive(Deserialize)]
struct PictureInfo { width: usize, height: usize, offset: usize, size: usize }
#[derive(Deserialize)]
struct Metadata { pictures: Vec<PictureInfo>, tables: BTreeMap<String, Vec<usize>>, graphics: Vec<String> }
/// Row-major colour indices decoded from original 4bpp tile bytes. CI0 is
/// transparent; colours come from the current real OAM paletteNum/PLTT bank.
pub struct IndexedObjectPicture { pub width:usize,pub height:usize,pub pixels:Arc<[u8]>,pub raw_4bpp:&'static[u8] }
pub struct ObjectPictures { tables: BTreeMap<String, Vec<usize>>, graphics: Vec<String>, pictures: Vec<SpriteSheet>, indexed:Vec<IndexedObjectPicture> }
impl ObjectPictures {
    pub fn shared() -> &'static Self {
        static BANK: OnceLock<ObjectPictures> = OnceLock::new();
        BANK.get_or_init(|| {
            let meta: Metadata = serde_json::from_str(include_str!("../../../assets/object_pictures.json"))
                .expect("native object picture mapping");
            assert_eq!(meta.pictures.len(), crate::packed_rgba::STATIC_OBJECT_PICTURES.len());
            let pictures = meta
                .pictures
                .iter()
                .zip(crate::packed_rgba::STATIC_OBJECT_PICTURES.iter().copied())
                .map(|(p, desc)| {
                    assert_eq!(p.size, p.width * p.height * 4);
                    SpriteSheet::from_packed_desc(desc, p.width, p.height)
                })
                .collect();
            let raw=include_bytes!("../../../assets/object_pictures_indexed.bin");
            let indexed=meta.pictures.iter().map(|p| {
                assert_eq!(p.offset%8,0);assert_eq!(p.size%8,0);
                let tiles=&raw[p.offset/8..(p.offset+p.size)/8];
                let pixels=(0..p.width*p.height).map(|i| {
                    let (x,y)=(i%p.width,i/p.width);
                    let texel=((y/8)*(p.width/8)+x/8)*64+(y%8)*8+x%8;
                    (tiles[texel/2]>>((texel%2)*4))&15
                }).collect::<Vec<_>>().into();
                IndexedObjectPicture{width:p.width,height:p.height,pixels,raw_4bpp:tiles}
            }).collect();
            Self { tables: meta.tables, graphics: meta.graphics, pictures, indexed }
        })
    }
    pub fn get(&self, graphics: u8, vars: &VarStore, image: u16) -> Option<&SpriteSheet> {
        let id = crate::object_graphics::ObjectGraphics::shared().info_id(graphics, vars);
        let table = self.tables.get(&self.graphics[usize::from(id)])?;
        self.pictures.get(*table.get(usize::from(image))?)
    }
    pub fn get_indexed(&self,graphics:u8,vars:&VarStore,image:u16)->Option<&IndexedObjectPicture> {
        let id=crate::object_graphics::ObjectGraphics::shared().info_id(graphics,vars);
        let table=self.tables.get(&self.graphics[usize::from(id)])?;
        self.indexed.get(*table.get(usize::from(image))?)
    }
    /// Exact immutable original SpriteFrameImage source, preserving aliases.
    pub fn get_native_raw(&self,graphics:u8,vars:&VarStore,image:u16)->Option<&'static[u8]> {
        self.get_indexed(graphics,vars,image).map(|p|p.raw_4bpp)
    }
    pub fn picture_count(&self, graphics: u8, vars: &VarStore) -> usize {
        let id = crate::object_graphics::ObjectGraphics::shared().info_id(graphics, vars);
        self.tables[&self.graphics[usize::from(id)]].len()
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
        assert_eq!((bank.pictures.len(), bank.tables.len(), bank.graphics.len()), (875,155,152));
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
