//! Test the actual production native reader against supplied-ROM words and
//! independently retained original C pointer bindings, including aliases.
use super::*;
use crate::maps::GameMap;
use serde_json::Value;

const BINDING:&str = include_str!("../drafts/field-palette-native-next-001/native-assets-002/source-binding.json");
const HEADERS:&str = include_str!("../drafts/field-palette-native-next-001/native-assets-002/primary-headers.h");
const ROM:&[u8] = include_bytes!("../../../assets/Pokemon - Fire Red.GBA");

#[test]
fn all_native_tileset_palette_words_match_original_c_bound_rom_tables() {
    let binding:Value=serde_json::from_str(BINDING).unwrap();
    assert_eq!(sets().len(),68);
    assert_eq!(binding["palettes"].as_object().unwrap().len(),67);
    let mut colors=0;
    let mut retained_nonzero_zero_entries=0;
    for set in sets() {
        let declaration=format!("const struct Tileset {} =",set.symbol);
        let body=HEADERS.split_once(&declaration).unwrap().1.split_once("};").unwrap().0;
        let value=|field:&str|body.split_once(field).unwrap().1.split_once('=').unwrap().1
            .split_once(',').unwrap().0.trim();
        let palette_symbol=value(".palettes");
        assert_eq!(set.secondary,value(".isSecondary")=="TRUE", "{}",set.symbol);
        let source=&binding["palettes"][palette_symbol];
        assert_eq!(source["words"],256);
        for offset in source["rom_offsets"].as_array().unwrap() {
            let offset=offset.as_u64().unwrap() as usize;
            for i in 0..256 {
                let expected=u16::from_le_bytes([ROM[offset+i*2],ROM[offset+i*2+1]]);
                assert_eq!(set.colors[i],expected,"{} word{i} ROM{offset}",set.symbol);
                colors+=1;
            }
        }
        retained_nonzero_zero_entries+=(0..16).filter(|bank|set.colors[bank*16]!=0).count();
        assert!(std::ptr::eq(for_key(&set.key).unwrap(),set));
        assert!(std::ptr::eq(for_symbol(&set.symbol).unwrap(),set));
    }
    assert!(colors>=68*256);
    assert!(retained_nonzero_zero_entries>0,"native colour-zero entries must not be replaced with transparent RGBA");
    assert!(for_symbol("gTileset_NotAnOriginalSet").is_none());
}

#[test]
fn all_425_loaded_map_tileset_identities_resolve_to_original_native_palette_bindings() {
    let binding:Value=serde_json::from_str(BINDING).unwrap();
    let maps=binding["maps"].as_array().unwrap();
    assert_eq!(maps.len(),425);
    assert_eq!(GameMap::available().len(),425);
    for expected in maps {
        let map=GameMap::load(expected["map"].as_str().unwrap()).unwrap();
        let (primary,secondary)=map.tileset_keys();
        for (key,field,secondary) in [(primary,"primary",false),(secondary,"secondary",true)] {
            let actual=for_key(&key).unwrap();
            assert_eq!(actual.symbol,expected[field].as_str().unwrap());
            assert_eq!(actual.secondary,secondary);
        }
    }
    let silph=for_symbol("gTileset_SilphCo").unwrap();
    let condos=for_symbol("gTileset_Condominiums").unwrap();
    assert_ne!(silph.symbol,condos.symbol);
    assert_eq!(silph.colors,condos.colors,"original C reuses the Condominiums palette pointer");
}
