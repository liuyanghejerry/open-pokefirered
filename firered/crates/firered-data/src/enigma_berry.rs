//! Dynamic Enigma Berry (`struct EnigmaBerry`, `include/global.berry.h:46-53`,
//! `src/berry.c:926-1005`, `include/constants/hold_effects.h:4-70`).

use serde::{Deserialize, Serialize};

pub const ENIGMA_BERRY_BYTES: usize = 52;
pub const ENIGMA_CHECKSUM_OFFSET: usize = 48;
pub const BERRY_NAME_COUNT: usize = 7;
pub const BERRY_ITEM_EFFECT_COUNT: usize = 18;

fn is_zero_u8(v: &u8) -> bool {
    *v == 0
}

fn is_zero_u32(v: &u32) -> bool {
    *v == 0
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnigmaBerry {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name_raw: Option<[u8; BERRY_NAME_COUNT]>,
    #[serde(default)]
    pub firmness: u8,
    #[serde(default)]
    pub size: u16,
    #[serde(default)]
    pub max_yield: u8,
    #[serde(default)]
    pub min_yield: u8,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub desc1_ptr: u32,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub desc2_ptr: u32,
    #[serde(default)]
    pub stage_duration: u8,
    #[serde(default)]
    pub spicy: u8,
    #[serde(default)]
    pub dry: u8,
    #[serde(default)]
    pub sweet: u8,
    #[serde(default)]
    pub bitter: u8,
    #[serde(default)]
    pub sour: u8,
    #[serde(default)]
    pub smoothness: u8,
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub pad27: u8,
    #[serde(default)]
    pub item_effect: [u8; BERRY_ITEM_EFFECT_COUNT],
    #[serde(default)]
    pub hold_effect: u8,
    #[serde(default)]
    pub hold_effect_param: u8,
    #[serde(default)]
    pub checksum: u32,
}

fn encode_gen3_char(ch: char) -> u8 {
    match ch {
        ' ' => 0x00,
        '0'..='9' => 0xA1 + (ch as u8 - b'0'),
        '!' => 0xAB,
        '?' => 0xAC,
        '.' => 0xAD,
        '-' => 0xAE,
        'A'..='Z' => 0xBB + (ch as u8 - b'A'),
        'a'..='z' => 0xD5 + (ch as u8 - b'a'),
        _ => 0x00,
    }
}

fn decode_gen3_name(raw: &[u8; BERRY_NAME_COUNT]) -> String {
    let mut out = String::new();
    for &b in raw {
        if b == 0xFF {
            break;
        }
        let ch = match b {
            0x00 => ' ',
            0xA1..=0xAA => char::from(b'0' + (b - 0xA1)),
            0xAB => '!',
            0xAC => '?',
            0xAD => '.',
            0xAE => '-',
            0xBB..=0xD4 => char::from(b'A' + (b - 0xBB)),
            0xD5..=0xEE => char::from(b'a' + (b - 0xD5)),
            _ => '?',
        };
        out.push(ch);
    }
    out
}

fn encode_gen3_name(name: &str) -> [u8; BERRY_NAME_COUNT] {
    let mut raw = [0xFFu8; BERRY_NAME_COUNT];
    for (idx, ch) in name.chars().take(BERRY_NAME_COUNT - 1).enumerate() {
        raw[idx] = encode_gen3_char(ch);
    }
    raw
}

/// Map FireRed `HOLD_EFFECT_*` (`include/constants/hold_effects.h:4-70`) to the
/// canonical item key used across `firered-data` and `firered-app`.
pub fn hold_effect_to_item_name(hold_effect: u8) -> Option<&'static str> {
    match hold_effect {
        1 => Some("ORAN_BERRY"),
        2 => Some("CHERI_BERRY"),
        3 => Some("CHESTO_BERRY"),
        4 => Some("PECHA_BERRY"),
        5 => Some("RAWST_BERRY"),
        6 => Some("ASPEAR_BERRY"),
        7 => Some("LEPPA_BERRY"),
        8 => Some("PERSIM_BERRY"),
        9 => Some("LUM_BERRY"),
        10 => Some("FIGY_BERRY"),
        11 => Some("WIKI_BERRY"),
        12 => Some("MAGO_BERRY"),
        13 => Some("AGUAV_BERRY"),
        14 => Some("IAPAPA_BERRY"),
        15 => Some("LIECHI_BERRY"),
        16 => Some("GANLON_BERRY"),
        17 => Some("SALAC_BERRY"),
        18 => Some("PETAYA_BERRY"),
        19 => Some("APICOT_BERRY"),
        20 => Some("LANSAT_BERRY"),
        21 => Some("STARF_BERRY"),
        22 => Some("BRIGHT_POWDER"),
        23 => Some("WHITE_HERB"),
        24 => Some("MACHO_BRACE"),
        25 => Some("EXP_SHARE"),
        26 => Some("QUICK_CLAW"),
        27 => Some("SOOTHE_BELL"),
        28 => Some("MENTAL_HERB"),
        29 => Some("CHOICE_BAND"),
        30 => Some("KINGS_ROCK"),
        31 => Some("SILVER_POWDER"),
        32 => Some("AMULET_COIN"),
        33 => Some("CLEANSE_TAG"),
        34 => Some("SOUL_DEW"),
        35 => Some("DEEP_SEA_TOOTH"),
        36 => Some("DEEP_SEA_SCALE"),
        37 => Some("SMOKE_BALL"),
        38 => Some("EVERSTONE"),
        39 => Some("FOCUS_BAND"),
        40 => Some("LUCKY_EGG"),
        41 => Some("SCOPE_LENS"),
        42 => Some("METAL_COAT"),
        43 => Some("LEFTOVERS"),
        44 => Some("DRAGON_SCALE"),
        45 => Some("LIGHT_BALL"),
        46 => Some("SOFT_SAND"),
        47 => Some("HARD_STONE"),
        48 => Some("MIRACLE_SEED"),
        49 => Some("BLACK_GLASSES"),
        50 => Some("BLACK_BELT"),
        51 => Some("MAGNET"),
        52 => Some("MYSTIC_WATER"),
        53 => Some("SHARP_BEAK"),
        54 => Some("POISON_BARB"),
        55 => Some("NEVER_MELT_ICE"),
        56 => Some("SPELL_TAG"),
        57 => Some("TWISTED_SPOON"),
        58 => Some("CHARCOAL"),
        59 => Some("DRAGON_FANG"),
        60 => Some("SILK_SCARF"),
        61 => Some("UP_GRADE"),
        62 => Some("SHELL_BELL"),
        63 => Some("LUCKY_PUNCH"),
        64 => Some("METAL_POWDER"),
        65 => Some("THICK_CLUB"),
        66 => Some("STICK"),
        _ => None,
    }
}

impl EnigmaBerry {
    pub fn new_custom(name: &str, hold_effect: u8, hold_effect_param: u8) -> Self {
        Self {
            name: name.chars().take(BERRY_NAME_COUNT - 1).collect(),
            name_raw: None,
            firmness: 1,
            size: 155,
            max_yield: 2,
            min_yield: 1,
            desc1_ptr: 0,
            desc2_ptr: 0,
            stage_duration: 24,
            spicy: 10,
            dry: 10,
            sweet: 10,
            bitter: 10,
            sour: 10,
            smoothness: 40,
            pad27: 0,
            item_effect: [0; BERRY_ITEM_EFFECT_COUNT],
            hold_effect,
            hold_effect_param,
            checksum: 0,
        }
        .with_valid_checksum()
    }

    pub fn from_bytes(bytes: &[u8; ENIGMA_BERRY_BYTES]) -> Self {
        let mut name_raw = [0u8; BERRY_NAME_COUNT];
        name_raw.copy_from_slice(&bytes[0..7]);
        let mut item_effect = [0u8; BERRY_ITEM_EFFECT_COUNT];
        item_effect.copy_from_slice(&bytes[28..46]);
        Self {
            name: decode_gen3_name(&name_raw),
            name_raw: Some(name_raw),
            firmness: bytes[7],
            size: u16::from_le_bytes([bytes[8], bytes[9]]),
            max_yield: bytes[10],
            min_yield: bytes[11],
            desc1_ptr: u32::from_le_bytes(bytes[12..16].try_into().unwrap()),
            desc2_ptr: u32::from_le_bytes(bytes[16..20].try_into().unwrap()),
            stage_duration: bytes[20],
            spicy: bytes[21],
            dry: bytes[22],
            sweet: bytes[23],
            bitter: bytes[24],
            sour: bytes[25],
            smoothness: bytes[26],
            pad27: bytes[27],
            item_effect,
            hold_effect: bytes[46],
            hold_effect_param: bytes[47],
            checksum: u32::from_le_bytes(bytes[48..52].try_into().unwrap()),
        }
    }

    pub fn to_bytes(&self) -> [u8; ENIGMA_BERRY_BYTES] {
        let mut out = [0u8; ENIGMA_BERRY_BYTES];
        let name_raw = self.name_raw.unwrap_or_else(|| encode_gen3_name(&self.name));
        out[0..7].copy_from_slice(&name_raw);
        out[7] = self.firmness;
        out[8..10].copy_from_slice(&self.size.to_le_bytes());
        out[10] = self.max_yield;
        out[11] = self.min_yield;
        out[12..16].copy_from_slice(&self.desc1_ptr.to_le_bytes());
        out[16..20].copy_from_slice(&self.desc2_ptr.to_le_bytes());
        out[20] = self.stage_duration;
        out[21] = self.spicy;
        out[22] = self.dry;
        out[23] = self.sweet;
        out[24] = self.bitter;
        out[25] = self.sour;
        out[26] = self.smoothness;
        out[27] = self.pad27;
        out[28..46].copy_from_slice(&self.item_effect);
        out[46] = self.hold_effect;
        out[47] = self.hold_effect_param;
        out[48..52].copy_from_slice(&self.checksum.to_le_bytes());
        out
    }

    /// `GetEnigmaBerryChecksum` (`src/berry.c:972-982`): byte sum of `[0..48)`.
    pub fn compute_checksum(&self) -> u32 {
        self.to_bytes()[..ENIGMA_CHECKSUM_OFFSET]
            .iter()
            .fold(0u32, |acc, &b| acc.wrapping_add(u32::from(b)))
    }

    pub fn with_valid_checksum(mut self) -> Self {
        self.checksum = self.compute_checksum();
        self
    }

    /// `IsEnigmaBerryValid` (`src/berry.c:984-994`).
    pub fn is_valid(&self) -> bool {
        self.stage_duration != 0
            && self.max_yield != 0
            && self.checksum == self.compute_checksum()
    }

    pub fn canonical_hold_behavior(&self) -> Option<&'static str> {
        if !self.is_valid() {
            return None;
        }
        hold_effect_to_item_name(self.hold_effect)
    }

    pub fn display_name(&self) -> String {
        if self.is_valid() && !self.name.is_empty() {
            format!("{} BERRY", self.name)
        } else {
            "ENIGMA BERRY".to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gba_binary_roundtrip_and_checksum_match_berry_c() {
        let berry = EnigmaBerry::new_custom("NUTPEA", 29, 0);
        assert!(berry.is_valid());
        assert_eq!(berry.display_name(), "NUTPEA BERRY");
        assert_eq!(berry.canonical_hold_behavior(), Some("CHOICE_BAND"));

        let raw = berry.to_bytes();
        let sum: u32 = raw[..48].iter().map(|&b| u32::from(b)).sum();
        assert_eq!(berry.checksum, sum);

        let decoded = EnigmaBerry::from_bytes(&raw);
        assert!(decoded.is_valid());
        assert_eq!(decoded.name, "NUTPEA");
        assert_eq!(decoded.hold_effect, 29);
        assert_eq!(decoded.to_bytes(), raw);

        let mut bad_crc = decoded.clone();
        bad_crc.checksum ^= 1;
        assert!(!bad_crc.is_valid());
        assert_eq!(bad_crc.canonical_hold_behavior(), None);
        assert_eq!(bad_crc.display_name(), "ENIGMA BERRY");

        let mut zero_stage = decoded.clone();
        zero_stage.stage_duration = 0;
        zero_stage = zero_stage.with_valid_checksum();
        assert!(!zero_stage.is_valid());

        let mut zero_yield = decoded;
        zero_yield.max_yield = 0;
        zero_yield = zero_yield.with_valid_checksum();
        assert!(!zero_yield.is_valid());
    }

    #[test]
    fn all_sixty_six_hold_effects_resolve_to_known_items() {
        let db = crate::ItemDb::shared();
        for effect in 1..=66u8 {
            let berry = EnigmaBerry::new_custom("TEST", effect, 25);
            let mapped = berry
                .canonical_hold_behavior()
                .unwrap_or_else(|| panic!("missing hold_effect {effect}"));
            assert!(
                db.get(mapped).is_some(),
                "hold_effect {effect} mapped to unknown item {mapped}"
            );
        }
        let none_berry = EnigmaBerry::new_custom("TEST", 0, 0);
        assert_eq!(none_berry.canonical_hold_behavior(), None);
    }
}
