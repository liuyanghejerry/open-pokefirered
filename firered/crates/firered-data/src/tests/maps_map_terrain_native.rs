//! Preserve original embedded attribute bytes through the real parser/grid.
//! Whole hardware memory reads beyond the converted tables are not claimed.
use super::*;

#[test]
fn all_embedded_tileset_records_keep_their_original_full_attribute_words() {
    let mut records=0usize;
    for f in MAP_ASSETS {
        for (kind,tiles,attributes) in [
            ("primary",f.metatiles_primary,f.attributes_primary),
            ("secondary",f.metatiles_secondary,f.attributes_secondary),
        ] {
            let decoded=parse_metatiles(tiles,attributes);
            assert_eq!(decoded.len(),(tiles.len()/16).min(attributes.len()/4));
            for (i,(m,bytes)) in decoded.iter().zip(attributes.chunks_exact(4)).enumerate() {
                assert_eq!(m.attributes.to_le_bytes(),bytes,
                    "{} {kind} record{i}: parser must retain every original attribute bit",f.name);
                records+=1;
            }
        }
    }
    assert!(records>100_000,"course must cover all embedded map tilesets");
}

#[test]
fn real_pallet_ground_grass_water_and_waterfall_have_distinct_native_terrain() {
    let mut m=GameMap::load("PalletTown").unwrap();
    // Literal original primary words, not inferred from their encounter type:
    // Normal, tall grass, water, waterfall. Both water records have encounter2.
    for (id,attributes,terrain,encounter) in [
        (0,0x0000_0000u32,0,0),
        (10,0x0100_0202,1,1),
        (256,0x0200_0415,2,2),
        (295,0x0200_0613,3,2),
    ] {
        assert_eq!(m.metatile(id).unwrap().attributes,attributes);
        m.set_block(0,0,0x3000|id);
        assert_eq!(m.terrain_at(0,0),terrain);
        assert_eq!(m.encounter_type_at(0,0),encounter);
    }
    m.restore_blocks();
    // Off-map queries resolve the actual repeating border before attributes.
    for (x,y) in [(-1,-1),(24,20),(-5,7),(50,-8)] {
        let id=GameMap::block_metatile_id(m.block_at(x,y));
        let original=m.metatile(id).unwrap().attributes.to_le_bytes();
        assert_eq!(m.terrain_at(x,y),(original[1]>>1)&31);
    }
}
