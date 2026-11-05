//! Unown letter forms (src/wild_encounter.c + include/pokemon.h): the
//! personality word selects one of 28 letter shapes (A-Z, ! , ?), and the
//! seven Tanoby Ruins chambers each roll from their own letter pool
//! (`sUnownLetterSlots`). Letter → sprite/glyph art is a display-layer
//! 挂账; the mechanic lives here.

use crate::encounters::EncounterRng;

include!("unown_coords_gen.rs");

/// GetBattlerSpriteDefault_Y selects the letter's own coordinate record,
/// including when the displayed Unown belongs to a transformed battler.
pub fn battle_y_offsets(picture_personality: u32) -> (u8, u8) {
    let letter = usize::from(unown_letter(picture_personality));
    (FRONT_Y[letter], BACK_Y[letter])
}

/// NUM_UNOWN_FORMS (pokemon.h:273): A-Z (26) plus `!` (26) and `?` (27).
pub const NUM_UNOWN_FORMS: u32 = 28;

/// GET_UNOWN_LETTER (pokemon.h:275): two low bits from every byte of the
/// personality word folded into an 8-bit value, mod 28.
pub fn unown_letter(personality: u32) -> u8 {
    let v = ((personality & 0x0300_0000) >> 18)
        | ((personality & 0x0003_0000) >> 12)
        | ((personality & 0x0000_0300) >> 6)
        | (personality & 3);
    (v % NUM_UNOWN_FORMS) as u8
}

/// Letter index → glyph (0=A .. 25=Z, 26=`!`, 27=`?`).
pub fn letter_glyph(letter: u8) -> char {
    match letter {
        26 => '!',
        27 => '?',
        n => (b'A' + n) as char,
    }
}

/// sUnownLetterSlots (wild_encounter.c:49): 7 chambers × 12 encounter
/// slots. Row order follows the map nums Monean, Liptoo, Weepth,
/// Dilford, Scufib, Rixy, Viapois.
pub static UNOWN_LETTER_SLOTS: [[u8; 12]; 7] = [
    //  A   A   A   A   A   A   A   A   A   A   A   ?
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 27],
    //  C   C   C   D   D   D   H   H   H   U   U   O
    [2, 2, 2, 3, 3, 3, 7, 7, 7, 20, 20, 14],
    //  N   N   N   N   S   S   S   S   I   I   E   E
    [13, 13, 13, 13, 18, 18, 18, 18, 8, 8, 4, 4],
    //  P   P   L   L   J   J   R   R   R   Q   Q   Q
    [15, 15, 11, 11, 9, 9, 17, 17, 17, 16, 16, 16],
    //  Y   Y   T   T   G   G   G   F   F   F   K   K
    [24, 24, 19, 19, 6, 6, 6, 5, 5, 5, 10, 10],
    //  V   V   V   W   W   W   X   X   M   M   B   B
    [21, 21, 21, 22, 22, 22, 23, 23, 12, 12, 1, 1],
    //  Z   Z   Z   Z   Z   Z   Z   Z   Z   Z   Z   !
    [25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 26],
];

/// Display suffix for a Unown ("A".."Z", "!", "?") from its personality
/// — the letter→sprite mapping for the dex/battle panels. None for any
/// other species.
pub fn display_suffix(species: &str, personality: u32) -> Option<String> {
    if species == "UNOWN" {
        Some(format!("-{}", letter_glyph(unown_letter(personality))))
    } else {
        None
    }
}

/// The Tanoby chamber a map belongs to (0..7 = Monean..Viapois), per
/// GenerateWildMon's mapNum arithmetic (wild_encounter.c:237).
pub fn chamber_of_map(map: &str) -> Option<usize> {
    let idx = [
        "SevenIsland_TanobyRuins_MoneanChamber",
        "SevenIsland_TanobyRuins_LiptooChamber",
        "SevenIsland_TanobyRuins_WeepthChamber",
        "SevenIsland_TanobyRuins_DilfordChamber",
        "SevenIsland_TanobyRuins_ScufibChamber",
        "SevenIsland_TanobyRuins_RixyChamber",
        "SevenIsland_TanobyRuins_ViapoisChamber",
    ]
    .iter()
    .position(|m| *m == map)?;
    Some(idx)
}

/// GenerateUnownPersonalityByLetter (wild_encounter.c:243): reuse the
/// selected land encounter slot, then rejection-roll high word before low
/// word (this routine deliberately differs from Random32) for its letter.
pub fn roll_unown_personality(chamber: usize, slot: usize, rng: &mut EncounterRng) -> u32 {
    let want = UNOWN_LETTER_SLOTS[chamber][slot];
    loop {
        let p = (rng.next(0x1_0000) << 16) | rng.next(0x1_0000);
        if unown_letter(p) == want {
            return p;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letter_macro_matches_decomp() {
        assert_eq!(unown_letter(0), 0, "word 0 is an A");
        // Hand-folded: every low bit pair set → 0xFF → 255 % 28 = 3.
        assert_eq!(unown_letter(0x0303_0303), 3);
        // Only the byte-3 pair set: 192 % 28 = 24.
        assert_eq!(unown_letter(0x0300_0000), 24);
        assert_eq!(NUM_UNOWN_FORMS, 28);
    }

    #[test]
    fn letter_pools_match_decomp_shape() {
        assert_eq!(UNOWN_LETTER_SLOTS.len(), 7, "seven chambers");
        // Monean: eleven A plus one ?; Viapois: eleven Z plus one !.
        assert_eq!(UNOWN_LETTER_SLOTS[0], [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 27]);
        assert_eq!(
            UNOWN_LETTER_SLOTS[6],
            [25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 26]
        );
        for row in UNOWN_LETTER_SLOTS.iter() {
            assert_eq!(row.len(), 12, "LAND_WILD_COUNT slots");
            assert!(row.iter().all(|&l| l < NUM_UNOWN_FORMS as u8));
        }
        assert_eq!(letter_glyph(0), 'A');
        assert_eq!(letter_glyph(25), 'Z');
        assert_eq!(letter_glyph(26), '!');
        assert_eq!(letter_glyph(27), '?');
    }

    /// The display suffix maps letters A..Z/!/? and passes non-Unown
    /// species through as None.
    #[test]
    fn display_suffix_maps_letters() {
        assert_eq!(display_suffix("UNOWN", 0).as_deref(), Some("-A"));
        assert_eq!(display_suffix("UNOWN", 0x0303_0303).as_deref(), Some("-D"));
        assert_eq!(display_suffix("PIKACHU", 0), None);
    }

    #[test]
    fn chamber_lookup_covers_the_ruins() {
        assert_eq!(chamber_of_map("SevenIsland_TanobyRuins_MoneanChamber"), Some(0));
        assert_eq!(chamber_of_map("SevenIsland_TanobyRuins_ViapoisChamber"), Some(6));
        assert_eq!(chamber_of_map("SevenIsland_TanobyRuins_SevaultCanyon"), None);
        assert_eq!(chamber_of_map("Route1"), None);
    }

    #[test]
    fn rolled_words_carry_chamber_letters() {
        let mut rng = EncounterRng::new(4242);
        // Monean's slot 11 is ?, while slots 0..10 are A. Encounter
        // weights, rather than a uniform second roll, select these slots.
        for slot in (0..12).cycle().take(40) {
            let p = roll_unown_personality(0, slot, &mut rng);
            assert!(
                matches!(unown_letter(p), 0 | 27),
                "monean letter pool violated: {}",
                unown_letter(p)
            );
        }
        // Viapois: slots 0..10 are Z, slot 11 is !; both land in the pool and
        // the words use the full 32 bits.
        for slot in (0..12).cycle().take(40) {
            let p = roll_unown_personality(6, slot, &mut rng);
            assert!(matches!(unown_letter(p), 25 | 26));
        }
    }
}
