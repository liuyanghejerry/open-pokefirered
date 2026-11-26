use super::*;
#[test]
fn all_875_indexed_frames_keep_original_rom_pixels_geometry_and_native_aliases() {
    let original:serde_json::Value=serde_json::from_str(include_str!("../../../../../assets/recreation-navel-rock/drafts/field-object-palette-native-next-001/assets/object_pictures_indexed.json")).unwrap();
    let pixels=include_bytes!("../../../../../assets/recreation-navel-rock/drafts/field-object-palette-native-next-001/original/picture_pixels_ci.bin");
    let bank=ObjectPictures::shared();let mut vars=VarStore::new();
    assert_eq!(bank.indexed.len(),875);
    for (i,pic) in bank.indexed.iter().enumerate() {
        let row=&original["pictures"][i];
        assert_eq!(pic.width,row["width"].as_u64().unwrap() as usize,"row={i}");
        assert_eq!(pic.height,row["height"].as_u64().unwrap() as usize,"row={i}");
        assert_eq!(pic.pixels.len(),pic.width*pic.height);
        let offset=row["ci_row_major_offset"].as_u64().unwrap() as usize;
        assert_eq!(&*pic.pixels,&pixels[offset..offset+pic.width*pic.height],"all original row-major texels row={i}");
        let fnv=pic.pixels.iter().fold(2166136261u32,|h,v|(h^u32::from(*v)).wrapping_mul(16777619));
        assert_eq!(u64::from(fnv),row["ci_row_major_fnv32"].as_u64().unwrap(),"original ROM-backed row={i}");
    }
    let id=|name|crate::object_graphics::ObjectGraphics::shared().num(name).unwrap();
    let nurse=id("OBJ_EVENT_GFX_NURSE");
    assert!(std::ptr::eq(bank.get_indexed(nurse,&vars,2).unwrap(),bank.get_indexed(nurse,&vars,7).unwrap()));
    assert!(std::ptr::eq(bank.get_indexed(nurse,&vars,7).unwrap(),bank.get_indexed(nurse,&vars,8).unwrap()));
    assert!(!std::ptr::eq(bank.get_indexed(nurse,&vars,8).unwrap(),bank.get_indexed(nurse,&vars,9).unwrap()));
    vars.set("VAR_OBJ_GFX_ID_0",u16::from(nurse));
    assert!(std::ptr::eq(bank.get_indexed(240,&vars,9).unwrap(),bank.get_indexed(nurse,&vars,9).unwrap()));
    assert!(std::ptr::eq(bank.get_indexed(200,&vars,0).unwrap(),bank.get_indexed(16,&vars,0).unwrap()));
    assert!(bank.get_indexed(16,&vars,255).is_none());
    let graphics=crate::object_graphics::ObjectGraphics::shared();
    for gfx in 0..152 {
        assert!(crate::object_palettes::raw_palette(graphics.palette_tag(gfx,&vars)).is_some());
        for frame in 0..bank.picture_count(gfx,&vars) {
            let pic=bank.get_indexed(gfx,&vars,frame as u16).unwrap();
            assert_eq!((pic.width,pic.height),bank.get(gfx,&vars,frame as u16).unwrap().frame_size());
        }
    }
}
