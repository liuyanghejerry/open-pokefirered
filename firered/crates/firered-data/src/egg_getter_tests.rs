//! Getter output compared with the complete original Get(Box)MonData host C.
//! JSON has one egg bit, so only raw combinations 0/3/4/7 are representable.
use crate::{Mon, Pokedex};

fn original_name_bytes(name: &str, japanese_normal_name: bool) -> Vec<u8> {
    // Test encoding of the original stored strings. This is not a new raw
    // import or font renderer: the corpus has three explicit raw nicknames.
    let mut bytes = Vec::new();
    if japanese_normal_name { bytes.extend([0xfc, 0x15]); }
    for ch in name.chars() {
        bytes.push(match ch {
            'タ' => 0x60,
            'マ' => 0x6f,
            'ゴ' => 0x8b,
            _ => u8::try_from(crate::font::LatinFont::code_char(ch)
                .expect("the host corpus names use supported original glyphs"))
                .expect("the host corpus name glyph is a single byte"),
        });
    }
    if japanese_normal_name { bytes.extend([0xfc, 0x16]); }
    bytes.push(0xff);
    bytes
}

fn hex_bytes(hex: &str) -> Vec<u8> {
    hex.as_bytes().chunks_exact(2).map(|pair|
        u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect()
}

fn species_id(name: &str) -> u32 {
    match name {
        "NONE" | "" => 0,
        "CHARMANDER" => 4,
        "EGG" => 412,
        _ => panic!("unexpected species in the three-species host corpus: {name}"),
    }
}

#[test]
fn egg_getters_match_original_name_bytes_raw_flag_and_species_without_mutating_metadata() {
    let dex = Pokedex::load();
    let mut checked = 0;
    for line in include_str!("../tests/fixtures/egg_getters_original.csv").lines().skip(1) {
        let fields: Vec<_> = line.split(',').collect();
        let n = |i: usize| fields[i].parse::<u32>().unwrap();
        let bits = n(1);
        if !matches!(bits, 0 | 3 | 4 | 7) { continue; }
        // Original header/substruct egg bits must agree before collapsing
        // them into JSON's one raw flag. Bad-only is kept distinct.
        assert_eq!(n(4), n(5), "{line}");
        let mut mon = Mon::new(&dex, "CHARMANDER", 5, &[]);
        mon.species = if n(8) == 0 { "NONE" } else { "CHARMANDER" }.into();
        mon.is_egg = n(5) != 0;
        mon.is_bad_egg = n(3) != 0;
        mon.language = n(6) as u8;
        mon.nickname = match n(7) {
            0 => "タマゴ", 1 => "CUSTOM", 2 => "EGG", _ => unreachable!(),
        }.into();
        let before = serde_json::to_value(&mon).unwrap();
        let japanese_normal_name = mon.language == 1 && !mon.is_egg && !mon.is_bad_egg;
        assert_eq!(original_name_bytes(mon.display_name(), japanese_normal_name),
            hex_bytes(fields[9]), "MON_DATA_NICKNAME {line}");
        assert_eq!(u32::from(mon.is_egg), n(13), "MON_DATA_IS_EGG {line}");
        assert_eq!(species_id(mon.species_or_egg()), n(12), "MON_DATA_SPECIES_OR_EGG {line}");
        assert_eq!(serde_json::to_value(&mon).unwrap(), before,
            "getters must preserve raw nickname/language/flags/species and all saved metadata: {line}");
        checked += 1;
    }
    assert_eq!(checked, 48, "four JSON-representable bit combinations × two languages × three nicknames × zero/nonzero species");
}
