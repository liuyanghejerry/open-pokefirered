//! PokeSum_PrintTrainerMemo_Egg and its original-owner name comparison.
use crate::Mon;
pub const VERSION_FIRE_RED: u8 = 4;
pub const VERSION_LEAF_GREEN: u8 = 5;
pub const SPECIAL_EGG: u8 = 0xfd;
pub const FATEFUL_ENCOUNTER: u8 = 0xff;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EggOrigin {
    #[default]
    DayCare,
    Trade,
    TravelingMan,
    NicePlace,
    Spa,
}
impl EggOrigin {
    pub fn text(self) -> &'static str {
        match self {
            Self::DayCare => "An odd POKéMON EGG found by the\nDAY-CARE couple.",
            Self::Trade => "A peculiar POKéMON EGG obtained\nin a trade.",
            Self::TravelingMan => "An odd POKéMON EGG obtained from\nthe traveling man.",
            Self::NicePlace => "A wondrously peculiar POKéMON EGG\nobtained at a nice place.",
            Self::Spa => "An odd POKéMON EGG obtained from\nan old woman at the SPA.",
        }
    }
    #[cfg(test)]
    fn text_index(self) -> u8 {
        match self { Self::DayCare=>0, Self::Trade=>1, Self::TravelingMan=>2, Self::NicePlace=>4, Self::Spa=>5 }
    }
}

pub fn origin(enemy_list: bool, bad: bool, fateful: bool, location: u8, version: u8, same_owner: bool) -> EggOrigin {
    if bad { return EggOrigin::DayCare; }
    if fateful || location == FATEFUL_ENCOUNTER { return EggOrigin::NicePlace; }
    let frlg = matches!(version, VERSION_FIRE_RED | VERSION_LEAF_GREEN);
    if (!enemy_list && !frlg) || !same_owner { return EggOrigin::Trade; }
    if location == SPECIAL_EGG {
        if frlg { EggOrigin::TravelingMan } else { EggOrigin::Spa }
    } else { EggOrigin::DayCare }
}

/// Getter copies the seven-byte OT field, then adds EOS. String comparison
/// skips the original extended-control sequences; identity uses only ID low16.
pub fn owner_equal_raw(ot_id: u32, ot_name: &[u8], owner_id: u32, owner_name: &[u8]) -> bool {
    if ot_id as u16 != owner_id as u16 { return false; }
    let mut ot: Vec<_> = ot_name.iter().copied().take(7).collect(); ot.push(0xff);
    const LENGTHS: [usize; 25] = [1,2,2,2,4,2,2,1,2,1,1,3,2,2,2,1,3,2,2,2,2,1,1,1,1];
    let next = |name: &[u8], mut i: usize| {
        while name.get(i) == Some(&0xfc) {
            i += 1;
            i += name.get(i).and_then(|&c| LENGTHS.get(c as usize)).copied().unwrap_or(0);
        }
        (name.get(i).copied().unwrap_or(0xff), i + 1)
    };
    let (mut a, mut b) = (0, 0);
    loop {
        let (ca, na) = next(&ot, a); let (cb, nb) = next(owner_name, b);
        if ca != cb { return false; }
        if ca == 0xff { return true; }
        a = na; b = nb;
    }
}

/// Current JSON names are decoded strings from the English naming flow.
/// Encode supported charmap characters into the original seven-byte fields.
fn name_bytes(name: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    for ch in name.chars().take(7) {
        out.push(u8::try_from(crate::font::LatinFont::code_char(ch)?).ok()?);
    }
    out.push(0xff); Some(out)
}
pub fn for_mon(mon: &Mon, owner_id: u32, owner_name: &str) -> EggOrigin {
    let location = mon.met_location.unwrap_or(match mon.met_place.as_str() {
        "SPECIAL EGG" => SPECIAL_EGG,
        "FATEFUL ENCOUNTER" => FATEFUL_ENCOUNTER,
        _ => 0,
    });
    let same_owner = match (name_bytes(&mon.ot_name), name_bytes(owner_name)) {
        (Some(ot), Some(owner)) => owner_equal_raw(mon.ot_id, &ot, owner_id, &owner),
        _ => false,
    };
    origin(false, mon.is_bad_egg, mon.modern_fateful_encounter, location, mon.met_game, same_owner)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn egg_origin_and_owner_match_complete_original_host_c_cases() {
        let decode = |s: &str| -> Vec<u8> { s.as_bytes().chunks_exact(2).map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(),16).unwrap()).collect() };
        let mut count = 0;
        for line in include_str!("../tests/fixtures/summary_egg_origin_original.csv").lines().skip(1) {
            let v: Vec<_> = line.split(',').collect();
            let n = |i: usize| v[i].parse::<u32>().unwrap();
            let owner_id = if n(1) != 0 {n(9)} else {n(8)};
            let equal = owner_equal_raw(n(10), &decode(v[14]), owner_id, &decode(v[13]));
            assert_eq!(equal, n(15) != 0, "owner {line}");
            let got = origin(n(1) != 0, n(2) != 0, n(3) != 0, n(4) as u8, n(5) as u8, equal);
            assert_eq!(got.text_index(), n(17) as u8, "origin {line}"); count += 1;
        }
        assert_eq!(count, 4368);
    }
    #[test]
    fn egg_metadata_roundtrips_and_old_native_saves_keep_fire_red_defaults() {
        let mut mon = Mon::new(&crate::Pokedex::load(), "TOGEPI", 5, &[]);
        mon.is_egg = true; mon.ot_id = 0x12345678; mon.ot_name = "RED".into();
        mon.met_location = Some(SPECIAL_EGG); mon.met_game = VERSION_FIRE_RED;
        assert_eq!(for_mon(&mon, 0xabcdef78, "RED"), EggOrigin::Trade);
        assert_eq!(for_mon(&mon, 0xabcd5678, "RED"), EggOrigin::TravelingMan);
        mon.modern_fateful_encounter = true;
        assert_eq!(for_mon(&mon, 0, "BLUE"), EggOrigin::NicePlace);
        mon.is_bad_egg = true;
        assert_eq!(for_mon(&mon, 0, "BLUE"), EggOrigin::DayCare);
        let mut json = serde_json::to_value(&mon).unwrap();
        assert_eq!(serde_json::from_value::<Mon>(json.clone()).unwrap(), mon);
        for field in ["met_game", "met_location", "is_bad_egg"] {json.as_object_mut().unwrap().remove(field);}
        let old: Mon = serde_json::from_value(json).unwrap();
        assert_eq!((old.met_game, old.met_location, old.is_bad_egg), (VERSION_FIRE_RED, None, false));
        assert_eq!(for_mon(&old, 0, "BLUE"), EggOrigin::NicePlace);
    }
}
