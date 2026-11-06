//! Big/small size records — `src/pokemon_size_record.c`. Two NPCs in FRLG
//! measure a monster the player shows them (the Route 12 fishing house's
//! MAGIKARP and Six Island Water Path's HERACROSS), keep the biggest one in a
//! var, and hang a chart on the wall with the record on it.
//!
//! ```text
//! size hash  = GetMonSizeHash   (pokemon_size_record.c:47-60)
//!   hibyte = (atkIV ^ defIV) * hpIV   ^ (personality & 0xFF)
//!   lobyte = (spAtkIV ^ spDefIV) * speIV ^ (personality >> 8)
//!   hash   = hibyte << 8 | lobyte        (each byte-masked in practice)
//!
//! size (mm)  = GetMonSize       (…:74-89)
//!   height  = the dex height in decimetres (GetPokedexHeightWeight, src/pokedex.c:11-22)
//!   idx     = TranslateBigMonSizeTableIndex (…:62-72)
//!   size    = height * (unk0 + (hash - unk4) / unk2) / 10
//!
//! inches     = FormatMonSizeRecord (…:91-102) under UNITS_IMPERIAL
//!   size    = size * 100 / 254  then "size/10.size%10"
//! ```
//!
//! The record var holds a *hash*, not a size (`CompareMonSize` writes
//! `sizeParams` back, …:139), and starts at `DEFAULT_MAX_SIZE` = 0, which is
//! the smallest size the table can produce.

use crate::pokedex::Mon;

/// `sBigMonSizeTable` (pokemon_size_record.c:18-36) — `(unk0, unk2, unk4)`.
pub const SIZE_TABLE: [(u16, u8, u16); 16] = [
    (290, 1, 0),
    (300, 1, 10),
    (400, 2, 110),
    (500, 4, 310),
    (600, 20, 710),
    (700, 50, 2710),
    (800, 100, 7710),
    (900, 150, 17710),
    (1000, 150, 32710),
    (1100, 100, 47710),
    (1200, 50, 57710),
    (1300, 20, 62710),
    (1400, 5, 64710),
    (1500, 2, 65210),
    (1600, 1, 65410),
    (1700, 1, 65510),
];

/// `DEFAULT_MAX_SIZE` (pokemon_size_record.c:9): 0 — the table's floor.
pub const DEFAULT_MAX_SIZE: u16 = 0;

/// `VAR_MAGIKARP_SIZE_RECORD` (include/constants/vars.h).
pub const MAGIKARP_RECORD_VAR: &str = "VAR_MAGIKARP_SIZE_RECORD";
/// `VAR_HERACROSS_SIZE_RECORD`.
pub const HERACROSS_RECORD_VAR: &str = "VAR_HERACROSS_SIZE_RECORD";

/// The two record keepers, each with the species it measures, the dex height
/// it is measured against, its record var and the item a new record pays
/// (`…_EventScript_NewRecordMagikarp` → NET BALL,
/// `…_EventScript_ShownBigHeracross` → NEST BALL).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordKeeper {
    pub species: &'static str,
    /// The species' height in decimetres (`gPokedexEntries[].height`).
    pub height_dm: u16,
    pub record_var: &'static str,
    pub reward: &'static str,
}

pub const MAGIKARP_KEEPER: RecordKeeper = RecordKeeper {
    species: "MAGIKARP",
    height_dm: 9,
    record_var: MAGIKARP_RECORD_VAR,
    reward: "NET_BALL",
};

pub const HERACROSS_KEEPER: RecordKeeper = RecordKeeper {
    species: "HERACROSS",
    height_dm: 15,
    record_var: HERACROSS_RECORD_VAR,
    reward: "NEST_BALL",
};

/// `GetMonSizeHash` (pokemon_size_record.c:47-60). The ROM reads the
/// personality into a `u16` and masks every IV with `& 0xF` (IVs are 0-31,
/// so only the low nibble counts).
pub fn size_hash(personality: u32, ivs: [u8; 6]) -> u16 {
    let personality = personality as u16;
    let [hp, atk, def, spe, spa, spd] = ivs.map(|iv| (iv & 0xF) as u16);
    let hibyte = (atk ^ def).wrapping_mul(hp) ^ (personality & 0xFF);
    let lobyte = (spa ^ spd).wrapping_mul(spe) ^ (personality >> 8);
    ((hibyte & 0xFF) << 8) as u16 | (lobyte & 0xFF)
}

/// `TranslateBigMonSizeTableIndex` (pokemon_size_record.c:62-72): the first row
/// whose `unk4` is above the hash, one back; the last row otherwise.
pub fn table_index(hash: u16) -> usize {
    for i in 1..15usize {
        if hash < SIZE_TABLE[i].2 {
            return i - 1;
        }
    }
    15
}

/// `GetMonSize` (pokemon_size_record.c:74-89): the size in millimetres, from
/// the dex height and the record hash.
pub fn mon_size_mm(height_dm: u16, hash: u16) -> u32 {
    let idx = table_index(hash);
    let (unk0, unk2, unk4) = SIZE_TABLE[idx];
    // GetMonSize promotes the subtraction and addition to u64. Its index
    // search skips row 14, so hashes 65410..65509 use row 15 below its floor;
    // the wrapped subtraction is cancelled by adding that row's base 1700.
    // Wrapping at u16 instead invents a much larger size and false records.
    let unk0 = (unk0 as u64)
        .wrapping_add((hash as u64).wrapping_sub(unk4 as u64) / unk2 as u64);
    (u64::from(height_dm).wrapping_mul(unk0) / 10) as u32
}

/// `FormatMonSizeRecord` (pokemon_size_record.c:91-102) under
/// `UNITS_IMPERIAL`: millimetres → `"<inches>.<tenths>"`.
pub fn format_size(size_mm: u32) -> String {
    let size = size_mm * 100 / 254;
    format!("{}.{}", size / 10, size % 10)
}

/// What `CompareMonSize` (pokemon_size_record.c:104-144) answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// 1: an EGG, or not the species the keeper measures.
    WrongMon,
    /// 2: smaller than the record (`Hmm… doesn't measure up`).
    Smaller,
    /// 3: a new record — the keeper stores the hash.
    NewRecord,
    /// 4: exactly the record (`Huh? Same size as the one I saw before`).
    Tie,
}

/// `CompareMonSize`: the keeper's verdict for `member`, plus the record var's
/// new value and both formatted sizes (`{STR_VAR_2}` for the shown monster,
/// `{STR_VAR_3}` for the record).
pub fn compare(
    keeper: RecordKeeper,
    member: &Mon,
    record: u16,
) -> (Verdict, u16, String, String) {
    if member.is_egg || member.species != keeper.species {
        return (
            Verdict::WrongMon,
            record,
            String::new(),
            String::new(),
        );
    }
    let hash = size_hash(member.personality, member.ivs);
    let new_size = mon_size_mm(keeper.height_dm, hash);
    let old_size = mon_size_mm(keeper.height_dm, record);
    let verdict = if new_size == old_size {
        Verdict::Tie
    } else if new_size < old_size {
        Verdict::Smaller
    } else {
        Verdict::NewRecord
    };
    let stored = if verdict == Verdict::NewRecord { hash } else { record };
    (
        verdict,
        stored,
        format_size(new_size),
        format_size(old_size),
    )
}

/// `GetMonSizeRecordInfo` (pokemon_size_record.c:147-153) for the chart:
/// the recorded size, printed.
pub fn record_size_text(keeper: RecordKeeper, record: u16) -> String {
    format_size(mon_size_mm(keeper.height_dm, record))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pokedex::Pokedex;

    fn magikarp(personality: u32, ivs: [u8; 6]) -> Mon {
        let dex = Pokedex::load();
        let mut mon = Mon::new(&dex, "MAGIKARP", 20, &["SPLASH"]);
        mon.personality = personality;
        mon.ivs = ivs;
        mon
    }

    /// Every hash is a byte pair, exactly as `GetMonSizeHash` writes it.
    #[test]
    fn the_size_hash_masks_ivs_and_both_personality_bytes() {
        // All IVs equal: (atk ^ def) = 0 and (spa ^ spd) = 0, so the hash is
        // just the personality's two bytes — low byte into the high half.
        assert_eq!(size_hash(0x1234_5678, [15; 6]), 0x7856);
        // A different low byte lands in the high byte of the hash.
        let a = size_hash(0x0000_0000, [1, 2, 3, 4, 5, 6]);
        let b = size_hash(0x0000_00FF, [1, 2, 3, 4, 5, 6]);
        assert_ne!(a, b);
        assert_eq!(a & 0xFF, b & 0xFF, "the low byte is untouched by bits 0-7");
        // IVs above 15 are masked off (`& 0xF`).
        assert_eq!(size_hash(7, [31; 6]), size_hash(7, [15; 6]));
        // A hand-computed case: atk 15 ^ def 15 = 0, hp 15 → 0, personality's
        // low byte 0x34 → hi 0x34; spa 15 ^ spd 15 = 0, personality >> 8 = 0
        // → lo 0x00.
        assert_eq!(size_hash(0x0034, [15; 6]), 0x3400);
        // One where the IV product matters: hp 15 × (atk ^ def = 1) = 15, and
        // 15 ^ 0x00 = 0x0F.
        assert_eq!(size_hash(0x0000, [15, 1, 0, 0, 0, 0]), 0x0F00);
    }

    /// `TranslateBigMonSizeTableIndex` walks the 15 `unk4` boundaries.
    #[test]
    fn the_table_index_follows_the_unk4_boundaries() {
        assert_eq!(table_index(0), 0, "below the first boundary");
        assert_eq!(table_index(9), 0, "9 < 10");
        assert_eq!(table_index(10), 1, "10 is the second row's floor");
        assert_eq!(table_index(110), 2);
        assert_eq!(table_index(17_710), 7);
        assert_eq!(table_index(65_535), 15, "past the last boundary");
    }

    /// `GetMonSize` for MAGIKARP (dex height 9 dm): the floor, a mid hash and
    /// the ceiling, in millimetres and in the chart's inches.
    #[test]
    fn magikarp_sizes_run_from_the_floor_to_the_ceiling() {
        // The record var's default, 0: row 0 (unk0 290, unk2 1, unk4 0) →
        // 9 * 290 / 10 = 261 mm → 261 * 100 / 254 = 102 → "10.2".
        assert_eq!(mon_size_mm(9, 0), 261);
        assert_eq!(format_size(261), "10.2");
        // A mid hash, 13,330: row 6 (800, 100, 7710) because 13,330 < 17,710
        // → 800 + (13,330 - 7,710) / 100 = 856 → 9 * 856 / 10 = 770 mm.
        assert_eq!(table_index(13_330), 6);
        assert_eq!(mon_size_mm(9, 13_330), 770);
        assert_eq!(format_size(770), "30.3");
        // The very top: row 15 (1700, 1, 65510) → 1700 + 25 = 1725 →
        // 9 * 1725 / 10 = 1552 mm → "61.1".
        assert_eq!(mon_size_mm(9, 0xFFFF), 1552);
        assert_eq!(format_size(1552), "61.1");
        // HERACROSS is taller (15 dm), so the same hash is bigger.
        assert_eq!(mon_size_mm(15, 0xFFFF), 2587);
    }

    /// Original C results at the skipped row and both neighboring boundaries.
    #[test]
    fn high_hash_sizes_use_the_original_u64_arithmetic() {
        for (hash, magikarp_mm, heracross_mm) in [
            (65409, 1439, 2398),
            (65410, 1440, 2400),
            (65509, 1529, 2548),
            (65510, 1530, 2550),
        ] {
            assert_eq!(mon_size_mm(9, hash), magikarp_mm, "Magikarp hash {hash}");
            assert_eq!(mon_size_mm(15, hash), heracross_mm, "Heracross hash {hash}");
        }
        assert_eq!(record_size_text(MAGIKARP_KEEPER, 65410), "56.6");
        assert_eq!(record_size_text(HERACROSS_KEEPER, 65410), "94.4");
    }

    #[test]
    fn a_high_hash_smaller_mon_cannot_replace_the_larger_record() {
        let member = magikarp(0x82ff, [0; 6]);
        assert_eq!(size_hash(member.personality, member.ivs), 65410);
        let (verdict, stored, new_text, old_text) = compare(MAGIKARP_KEEPER, &member, 65510);
        assert_eq!(verdict, Verdict::Smaller);
        assert_eq!(stored, 65510, "do not overwrite a larger record or trigger its reward");
        assert_eq!((new_text.as_str(), old_text.as_str()), ("56.6", "60.2"));
    }

    /// `CompareMonSize`'s four outcomes, and the record var only moving up.
    #[test]
    fn comparing_a_mon_answers_the_four_verdicts() {
        let big = magikarp(0x1234, [15; 6]); // hash 0x3412 = 13,330 → 30.3"
        // Personality 0 and no IVs: hash 0, the table's floor → 10.2".
        let small = magikarp(0x0000, [0; 6]);
        // No record yet: anything beats the default 0.
        let (verdict, stored, new_text, old_text) =
            compare(MAGIKARP_KEEPER, &big, DEFAULT_MAX_SIZE);
        assert_eq!(verdict, Verdict::NewRecord);
        assert_eq!(stored, 13_330, "the record var keeps the hash");
        assert_eq!(new_text, "30.3");
        assert_eq!(old_text, "10.2", "the default record's own size");
        // A smaller one loses, and the record stays put.
        let (verdict, stored, new_text, old_text) = compare(MAGIKARP_KEEPER, &small, stored);
        assert_eq!(verdict, Verdict::Smaller);
        assert_eq!(stored, 13_330);
        assert_eq!(new_text, "10.2", "the shown monster");
        assert_eq!(old_text, "30.3", "the record");
        // The same one ties.
        let (verdict, stored, _, _) = compare(MAGIKARP_KEEPER, &big, stored);
        assert_eq!(verdict, Verdict::Tie);
        assert_eq!(stored, 13_330);
        // A wrong species (or an egg) is turned away.
        let dex = Pokedex::load();
        let mut other = Mon::new(&dex, "CHARMANDER", 20, &["SCRATCH"]);
        other.personality = 0x1234;
        other.ivs = [15; 6];
        assert_eq!(compare(MAGIKARP_KEEPER, &other, 0).0, Verdict::WrongMon);
        let mut egg = magikarp(0x1234, [15; 6]);
        egg.is_egg = true;
        assert_eq!(compare(MAGIKARP_KEEPER, &egg, 0).0, Verdict::WrongMon);
    }

    /// The chart prints the stored record through the same formula.
    #[test]
    fn the_chart_prints_the_record() {
        assert_eq!(record_size_text(MAGIKARP_KEEPER, DEFAULT_MAX_SIZE), "10.2");
        assert_eq!(record_size_text(MAGIKARP_KEEPER, 13_330), "30.3");
        assert_eq!(record_size_text(HERACROSS_KEEPER, 13_330), "50.5");
    }
}
