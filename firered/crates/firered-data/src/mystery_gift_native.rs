//! Byte-exact BPRE revision 0 Mystery Gift save ownership.
//! See assets/recreation-mystery-gift/native/provenance.json for original C,
//! preserved received packets and independent original-C expectations.

use crate::ram_script_native::RamScript1004;

pub const MYSTERY_GIFT_BYTES: usize = 876;
pub const WONDER_NEWS_BYTES: usize = 444;
pub const WONDER_CARD_BYTES: usize = 332;
pub const WC3_RECEIPT_BYTES: usize = 1420;
pub const MAX_STAMP_CARD_STAMPS: usize = 7;

pub const CARD_TYPE_GIFT: u8 = 0;
pub const CARD_TYPE_STAMP: u8 = 1;
pub const CARD_TYPE_LINK_STAT: u8 = 2;

pub const SEND_TYPE_DISALLOWED: u8 = 0;
pub const SEND_TYPE_ALLOWED: u8 = 1;
pub const SEND_TYPE_ALLOWED_ALWAYS: u8 = 2;

pub const WONDER_NEWS_NONE: u8 = 0;
pub const WONDER_NEWS_RECV_FRIEND: u8 = 1;
pub const WONDER_NEWS_RECV_WIRELESS: u8 = 2;
pub const WONDER_NEWS_SENT: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StampResult {
    Added,
    AddedComplete,
    AlreadyHad,
    Full,
    NotStampCard,
    Invalid,
}
pub const MYSTERY_GIFT_TEMP_FLAGS: [u16; 16] = [
    0x3d8, 0x3d9, 0x3da, 0x3db, 0x3dc, 0x3dd, 0x3de, 0x3df,
    0x3e0, 0x3e1, 0x3e2, 0x3e3, 0x3e4, 0x3e5, 0x3e6, 0x3e7,
];
pub const MYSTERY_GIFT_TEMP_VARS: [u16; 9] = [
    0x40b5, 0x40b6, 0x40b7, 0x40b8, 0x40b9, 0x40ba, 0x40bb, 0x40bc, 0x4024,
];

#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(transparent)]
pub struct MysteryGiftSave876(pub Box<[u8; MYSTERY_GIFT_BYTES]>);

pub(crate) fn serialize_raw<S: serde::Serializer, const N: usize>(raw: &[u8; N], serializer: S) -> Result<S::Ok, S::Error> {
    use serde::ser::SerializeTuple;
    let mut tuple = serializer.serialize_tuple(N)?;
    for byte in raw { tuple.serialize_element(byte)?; }
    tuple.end()
}
pub(crate) fn deserialize_raw<'de, D: serde::Deserializer<'de>, const N: usize>(deserializer: D) -> Result<[u8; N], D::Error> {
    struct Bytes<const N: usize>;
    impl<'de, const N: usize> serde::de::Visitor<'de> for Bytes<N> {
        type Value = [u8; N];
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "exactly {N} native save bytes") }
        fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut raw = [0; N];
            for (i, byte) in raw.iter_mut().enumerate() {
                *byte = seq.next_element()?.ok_or_else(|| serde::de::Error::invalid_length(i, &self))?;
            }
            if seq.next_element::<serde::de::IgnoredAny>()?.is_some() {
                return Err(serde::de::Error::invalid_length(N + 1, &self));
            }
            Ok(raw)
        }
    }
    deserializer.deserialize_tuple(N, Bytes::<N>)
}
pub(crate) fn deserialize_raw_boxed<'de, D: serde::Deserializer<'de>, const N: usize>(deserializer: D) -> Result<Box<[u8; N]>, D::Error> {
    struct Bytes<const N: usize>;
    impl<'de, const N: usize> serde::de::Visitor<'de> for Bytes<N> {
        type Value = Box<[u8; N]>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "exactly {N} native save bytes") }
        fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut raw = Box::new([0; N]);
            for (i, byte) in raw.iter_mut().enumerate() {
                *byte = seq.next_element()?.ok_or_else(|| serde::de::Error::invalid_length(i, &self))?;
            }
            if seq.next_element::<serde::de::IgnoredAny>()?.is_some() {
                return Err(serde::de::Error::invalid_length(N + 1, &self));
            }
            Ok(raw)
        }
    }
    deserializer.deserialize_tuple(N, Bytes::<N>)
}
impl serde::Serialize for MysteryGiftSave876 {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { serialize_raw(&self.0, serializer) }
}
impl<'de> serde::Deserialize<'de> for MysteryGiftSave876 {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> { deserialize_raw_boxed(deserializer).map(Self) }
}
impl Default for MysteryGiftSave876 { fn default() -> Self { Self::cleared() } }
impl MysteryGiftSave876 {
    pub fn cleared() -> Self {
        let mut bank = Self(Box::new([0; MYSTERY_GIFT_BYTES]));
        bank.set_questionnaire_words([0xffff; 4]);
        bank
    }
    pub fn clear(&mut self) { *self = Self::cleared(); }
    pub fn questionnaire_words(&self) -> [u16; 4] {
        std::array::from_fn(|i| u16::from_le_bytes(self.0[0x338 + 2*i..0x33a + 2*i].try_into().unwrap()))
    }
    pub fn set_questionnaire_words(&mut self, words: [u16; 4]) {
        for (i, word) in words.into_iter().enumerate() {
            self.0[0x338 + 2*i..0x33a + 2*i].copy_from_slice(&word.to_le_bytes());
        }
    }
    pub fn news(&self) -> &[u8; WONDER_NEWS_BYTES] {
        self.0[4..0x1c0].try_into().unwrap()
    }
    pub fn news_crc(&self) -> u32 {
        u32::from_le_bytes(self.0[..4].try_into().unwrap())
    }
    pub fn validate_saved_wonder_news(&self) -> bool {
        let news = &self.0[4..0x1c0];
        u16::from_le_bytes([news[0], news[1]]) != 0
            && u32::from_le_bytes(self.0[..4].try_into().unwrap()) == u32::from(calc_crc16(news))
    }
    pub fn is_sending_wonder_news_allowed(&self) -> bool {
        self.validate_saved_wonder_news() && self.0[6] != SEND_TYPE_DISALLOWED
    }
    pub fn is_wonder_news_same_as_saved(&self, news: &[u8; WONDER_NEWS_BYTES]) -> bool {
        self.validate_saved_wonder_news() && self.news() == news
    }
    pub fn save_wonder_news(&mut self, news: &[u8; WONDER_NEWS_BYTES]) -> bool {
        if u16::from_le_bytes([news[0], news[1]]) == 0 {
            return false;
        }
        self.0[..0x1c0].fill(0);
        self.0[4..0x1c0].copy_from_slice(news);
        self.0[..4].copy_from_slice(&u32::from(calc_crc16(news)).to_le_bytes());
        true
    }
    /// `WonderNews_SetReward` (`src/wonder_news.c:21-40`).
    pub fn set_wonder_news_reward(&mut self, news_type: u8, rng_val: u16) {
        let news_type = news_type & 3;
        self.0[0x340] = (self.0[0x340] & !3) | news_type;
        match news_type {
            WONDER_NEWS_RECV_FRIEND | WONDER_NEWS_RECV_WIRELESS => {
                self.0[0x341] = (rng_val % 15) as u8 + 16; // ITEM_RAZZ_BERRY..ITEM_NOMEL_BERRY
            }
            WONDER_NEWS_SENT => {
                self.0[0x341] = (rng_val % 15) as u8 + 1; // ITEM_CHERI_BERRY..ITEM_IAPAPA_BERRY
            }
            _ => {}
        }
    }
    /// WonderNews_GetRewardInfo returns the script branch and writes VAR_RESULT
    /// only for a gift. Native consumes its metadata before giveitem checks room.
    pub fn wonder_news_reward(&mut self, enabled: bool) -> (u16, Option<u16>) {
        if !enabled || !self.validate_saved_wonder_news() {
            return (0, None);
        }
        // global.h WonderNewsMetadata packs newsType:2, sentRewardCounter:3,
        // rewardCounter:3 in one byte, followed by the one-based berry number.
        let metadata = self.0[0x340];
        let sent = (metadata >> 2) & 7;
        let count = metadata >> 5;
        if count == 5 {
            return (6, None);
        }
        let (reward, next_sent) = match metadata & 3 {
            0 => return (3, None),
            1 => (1, sent),
            2 => (2, sent),
            3 if sent < 3 => (4, sent + 1),
            _ => (5, 0),
        };
        let item = crate::items::BERRY_FIRST_ITEM_ID as u16 + u16::from(self.0[0x341]) - 1;
        let next_count = ((count + 1) & 7).min(5);
        self.0[0x340] = (next_count << 5) | (next_sent << 2);
        self.0[0x341] = 0;
        (reward, Some(item))
    }
    /// WonderNews_IncrementStepCounter uses the same physical step as hidden
    /// items. A queued news type, sent counter and berry survive the cooldown.
    pub fn advance_wonder_news_steps(&mut self, steps: u16) -> Option<u16> {
        if self.0[0x340] >> 5 < 5 { return None; }
        let next = steps.wrapping_add(1);
        if next < 500 { return Some(next); }
        self.0[0x340] &= 0x1f;
        Some(0)
    }
    pub fn card(&self) -> WonderCardRef<'_> { WonderCardRef(self.0[0x1c4..0x310].try_into().unwrap()) }
    pub fn card_crc(&self) -> u32 { u32::from_le_bytes(self.0[0x1c0..0x1c4].try_into().unwrap()) }
    pub fn validate_saved_wonder_card(&self, ram: &RamScript1004) -> bool {
        // Native C compares the full u32 and deliberately does not validate
        // metadataCrc, icon species, text bytes or the receipt flag range.
        self.card_crc() == u32::from(calc_crc16(self.card().as_bytes()))
            && self.card().validate() && ram.validate()
    }
    pub fn wonder_card_flag_id(&self, ram: &RamScript1004) -> u16 {
        if self.validate_saved_wonder_card(ram) { self.card().flag_id() } else { 0 }
    }
    /// Caller also clears MYSTERY_GIFT_TEMP_FLAGS, MYSTERY_GIFT_TEMP_VARS and
    /// the e-Reader trainer owner. Permanent received flags remain untouched.
    pub fn clear_saved_wonder_card_and_related(&mut self, ram: &mut RamScript1004) {
        self.0[0x1c0..0x338].fill(0); // card/Crc and metadata/Crc
        self.0[0x344..0x36c].fill(0); // two five-trainer ID arrays
        ram.clear();
    }
    /// Invalid card fields must leave both original banks completely unchanged.
    /// On success the caller applies the same external clears as discard.
    pub fn save_wonder_card(&mut self, card: &[u8; WONDER_CARD_BYTES], ram: &mut RamScript1004) -> bool {
        let source = WonderCardRef(card);
        if !source.validate() { return false; }
        self.clear_saved_wonder_card_and_related(ram);
        self.0[0x1c4..0x310].copy_from_slice(card);
        self.0[0x1c0..0x1c4].copy_from_slice(&u32::from(calc_crc16(card)).to_le_bytes());
        self.0[0x31a..0x31c].copy_from_slice(&source.icon_species().to_le_bytes());
        true
    }
    pub fn saved_ram_script_if_valid<'a>(&self, ram: &'a RamScript1004) -> Option<&'a [u8]> {
        // GetSavedRamScriptIfValid's repeated CRC-clear branch cannot be
        // reached after ValidateSavedWonderCard has already checked that CRC.
        self.validate_saved_wonder_card(ram).then(|| ram.script().as_slice())
    }
    pub fn is_sending_wonder_card_allowed(&self, ram: &RamScript1004) -> bool {
        self.validate_saved_wonder_card(ram) && self.card().send_type() != SEND_TYPE_DISALLOWED
    }
    /// `DisableWonderCardSending` (`src/mystery_gift.c:235-239`): one-hop
    /// `SEND_TYPE_ALLOWED` becomes `SEND_TYPE_DISALLOWED` on the outgoing copy;
    /// `SEND_TYPE_ALLOWED_ALWAYS` stays shareable.
    pub fn disable_wonder_card_sending(card: &mut [u8; WONDER_CARD_BYTES]) {
        if (card[8] >> 6) == SEND_TYPE_ALLOWED {
            card[8] &= 0x3f;
        }
    }
    /// Read raw `(species_id, trainer_id)` at `stampData[0..2][index]` (`0x31C..0x338`).
    pub fn stamp_slot(&self, index: usize) -> Option<(u16, u16)> {
        if index >= MAX_STAMP_CARD_STAMPS {
            return None;
        }
        let sp = u16::from_le_bytes(self.0[0x31c + 2 * index..0x31e + 2 * index].try_into().unwrap());
        let tid = u16::from_le_bytes(self.0[0x32a + 2 * index..0x32c + 2 * index].try_into().unwrap());
        (sp != 0 && tid != 0).then_some((sp, tid))
    }
    pub fn stamps(&self) -> Vec<(u16, u16)> {
        if self.card().card_type() != CARD_TYPE_STAMP {
            return Vec::new();
        }
        let max = usize::from(self.card().max_stamps()).min(MAX_STAMP_CARD_STAMPS);
        (0..max).filter_map(|i| self.stamp_slot(i)).collect()
    }
    pub fn num_stamps(&self) -> u8 {
        self.stamps().len() as u8
    }
    pub fn is_stamp_card_complete(&self) -> bool {
        let max = self.card().max_stamps().min(MAX_STAMP_CARD_STAMPS as u8);
        self.card().card_type() == CARD_TYPE_STAMP && max > 0 && self.num_stamps() >= max
    }
    /// `MysteryGift_TrySaveStamp` (`src/mystery_gift.c:307-327`): record unique
    /// `(species_id, trainer_id)` pairs into `stampData`, capped at `maxStamps <= 7`.
    pub fn try_save_stamp(&mut self, species: u16, trainer_id: u16) -> StampResult {
        if trainer_id == 0 || species == 0 || species >= 412 {
            return StampResult::Invalid;
        }
        if self.card().card_type() != CARD_TYPE_STAMP || self.card().max_stamps() == 0 {
            return StampResult::NotStampCard;
        }
        let max = usize::from(self.card().max_stamps()).min(MAX_STAMP_CARD_STAMPS);
        for i in 0..max {
            if let Some((sp, tid)) = self.stamp_slot(i) {
                if sp == species && tid == trainer_id {
                    return StampResult::AlreadyHad;
                }
            }
        }
        for i in 0..max {
            let sp = u16::from_le_bytes(self.0[0x31c + 2 * i..0x31e + 2 * i].try_into().unwrap());
            let tid = u16::from_le_bytes(self.0[0x32a + 2 * i..0x32c + 2 * i].try_into().unwrap());
            if sp == 0 && tid == 0 {
                self.0[0x31c + 2 * i..0x31e + 2 * i].copy_from_slice(&species.to_le_bytes());
                self.0[0x32a + 2 * i..0x32c + 2 * i].copy_from_slice(&trainer_id.to_le_bytes());
                return if usize::from(self.num_stamps()) >= max {
                    StampResult::AddedComplete
                } else {
                    StampResult::Added
                };
            }
        }
        StampResult::Full
    }
    /// `GetMysteryGiftCardStat` (`src/field_specials.c:1955-1970`).
    pub fn card_stat(&self, ram: &RamScript1004, which: u16) -> u16 {
        if !self.validate_saved_wonder_card(ram) {
            return 0;
        }
        match which {
            0 if self.card().card_type() == CARD_TYPE_STAMP => u16::from(self.num_stamps()),
            1 if self.card().card_type() == CARD_TYPE_STAMP => u16::from(self.card().max_stamps()),
            2 if self.card().card_type() == CARD_TYPE_LINK_STAT => {
                u16::from_le_bytes(self.0[0x314..0x316].try_into().unwrap())
            }
            3 if self.card().card_type() == CARD_TYPE_LINK_STAT => {
                u16::from_le_bytes(self.0[0x316..0x318].try_into().unwrap())
            }
            4 if self.card().card_type() == CARD_TYPE_LINK_STAT => {
                u16::from_le_bytes(self.0[0x318..0x31a].try_into().unwrap())
            }
            _ => 0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct WonderCardRef<'a>(pub &'a [u8; WONDER_CARD_BYTES]);
impl<'a> WonderCardRef<'a> {
    pub fn as_bytes(self) -> &'a [u8; WONDER_CARD_BYTES] { self.0 }
    pub fn flag_id(self) -> u16 { u16::from_le_bytes(self.0[..2].try_into().unwrap()) }
    pub fn icon_species(self) -> u16 { u16::from_le_bytes(self.0[2..4].try_into().unwrap()) }
    pub fn id_number(self) -> u32 { u32::from_le_bytes(self.0[4..8].try_into().unwrap()) }
    pub fn card_type(self) -> u8 { self.0[8] & 3 }
    pub fn background(self) -> u8 { (self.0[8] >> 2) & 15 }
    pub fn send_type(self) -> u8 { self.0[8] >> 6 }
    pub fn max_stamps(self) -> u8 { self.0[9] }
    pub fn validate(self) -> bool {
        self.flag_id() != 0 && self.card_type() < 3 && self.send_type() <= 2
            && self.background() < 8 && self.max_stamps() <= 7
    }
    pub fn title(self) -> &'a [u8] { &self.0[10..50] }
    pub fn subtitle(self) -> &'a [u8] { &self.0[50..90] }
    pub fn body(self, line: usize) -> Option<&'a [u8]> { (line < 4).then(|| &self.0[90 + line * 40..130 + line * 40]) }
    pub fn footer(self, line: usize) -> Option<&'a [u8]> { (line < 2).then(|| &self.0[250 + line * 40..290 + line * 40]) }
}

// Frozen gCrc16Table from original src/util.c; its u16LE SHA256 is
// 638dbc5f735cced09b3d0d767a72a8800baeb1b3bb399a514af61b3ea7be8a01.
const CRC16_TABLE: [u16; 256] = [
    0x0000, 0x1189, 0x2312, 0x329B, 0x4624, 0x57AD, 0x6536, 0x74BF,
    0x8C48, 0x9DC1, 0xAF5A, 0xBED3, 0xCA6C, 0xDBE5, 0xE97E, 0xF8F7,
    0x1081, 0x0108, 0x3393, 0x221A, 0x56A5, 0x472C, 0x75B7, 0x643E,
    0x9CC9, 0x8D40, 0xBFDB, 0xAE52, 0xDAED, 0xCB64, 0xF9FF, 0xE876,
    0x2102, 0x308B, 0x0210, 0x1399, 0x6726, 0x76AF, 0x4434, 0x55BD,
    0xAD4A, 0xBCC3, 0x8E58, 0x9FD1, 0xEB6E, 0xFAE7, 0xC87C, 0xD9F5,
    0x3183, 0x200A, 0x1291, 0x0318, 0x77A7, 0x662E, 0x54B5, 0x453C,
    0xBDCB, 0xAC42, 0x9ED9, 0x8F50, 0xFBEF, 0xEA66, 0xD8FD, 0xC974,
    0x4204, 0x538D, 0x6116, 0x709F, 0x0420, 0x15A9, 0x2732, 0x36BB,
    0xCE4C, 0xDFC5, 0xED5E, 0xFCD7, 0x8868, 0x99E1, 0xAB7A, 0xBAF3,
    0x5285, 0x430C, 0x7197, 0x601E, 0x14A1, 0x0528, 0x37B3, 0x263A,
    0xDECD, 0xCF44, 0xFDDF, 0xEC56, 0x98E9, 0x8960, 0xBBFB, 0xAA72,
    0x6306, 0x728F, 0x4014, 0x519D, 0x2522, 0x34AB, 0x0630, 0x17B9,
    0xEF4E, 0xFEC7, 0xCC5C, 0xDDD5, 0xA96A, 0xB8E3, 0x8A78, 0x9BF1,
    0x7387, 0x620E, 0x5095, 0x411C, 0x35A3, 0x242A, 0x16B1, 0x0738,
    0xFFCF, 0xEE46, 0xDCDD, 0xCD54, 0xB9EB, 0xA862, 0x9AF9, 0x8B70,
    0x8408, 0x9581, 0xA71A, 0xB693, 0xC22C, 0xD3A5, 0xE13E, 0xF0B7,
    0x0840, 0x19C9, 0x2B52, 0x3ADB, 0x4E64, 0x5FED, 0x6D76, 0x7CFF,
    0x9489, 0x8500, 0xB79B, 0xA612, 0xD2AD, 0xC324, 0xF1BF, 0xE036,
    0x18C1, 0x0948, 0x3BD3, 0x2A5A, 0x5EE5, 0x4F6C, 0x7DF7, 0x6C7E,
    0xA50A, 0xB483, 0x8618, 0x9791, 0xE32E, 0xF2A7, 0xC03C, 0xD1B5,
    0x2942, 0x38CB, 0x0A50, 0x1BD9, 0x6F66, 0x7EEF, 0x4C74, 0x5DFD,
    0xB58B, 0xA402, 0x9699, 0x8710, 0xF3AF, 0xE226, 0xD0BD, 0xC134,
    0x39C3, 0x284A, 0x1AD1, 0x0B58, 0x7FE7, 0x6E6E, 0x5CF5, 0x4D7C,
    0xC60C, 0xD785, 0xE51E, 0xF497, 0x8028, 0x91A1, 0xA33A, 0xB2B3,
    0x4A44, 0x5BCD, 0x6956, 0x78DF, 0x0C60, 0x1DE9, 0x2F72, 0x3EFB,
    0xD68D, 0xC704, 0xF59F, 0xE416, 0x90A9, 0x8120, 0xB3BB, 0xA232,
    0x5AC5, 0x4B4C, 0x79D7, 0x685E, 0x1CE1, 0x0D68, 0x3FF3, 0x2E7A,
    0xE70E, 0xF687, 0xC41C, 0xD595, 0xA12A, 0xB0A3, 0x8238, 0x93B1,
    0x6B46, 0x7ACF, 0x4854, 0x59DD, 0x2D62, 0x3CEB, 0x0E70, 0x1FF9,
    0xF78F, 0xE606, 0xD49D, 0xC514, 0xB1AB, 0xA022, 0x92B9, 0x8330,
    0x7BC7, 0x6A4E, 0x58D5, 0x495C, 0x3DE3, 0x2C6A, 0x1EF1, 0x0F78,
];

/// Exact original CalcCRC16WithTable, including its seed and final complement.
pub fn calc_crc16(bytes: &[u8]) -> u16 {
    let mut crc = 0x1121u16;
    for &byte in bytes {
        let high = crc >> 8;
        crc ^= u16::from(byte);
        crc = high ^ CRC16_TABLE[usize::from(crc as u8)];
    }
    !crc
}
pub fn received_gift_flag(card_flag_id: u16) -> Option<u16> {
    (1000..1020).contains(&card_flag_id).then(|| 0x2a7 + card_flag_id - 1000)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceiptError(pub String);
impl std::fmt::Display for ReceiptError { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { self.0.fmt(f) } }
impl std::error::Error for ReceiptError {}

/// A community WC3 envelope used as an offline *receive* packet. This is not a
/// raw native save restore: donor metadata, CRC, map header and padding are not
/// copied into recipient banks. Explicit raw-bank deserialization is lossless.
#[derive(Clone, Copy, Debug)]
pub struct Wc3Receipt<'a> {
    pub card_crc: u32,
    pub card: &'a [u8; WONDER_CARD_BYTES],
    pub script: &'a [u8; 995],
    pub donor_ram: &'a [u8; 1004],
}
impl<'a> Wc3Receipt<'a> {
    pub fn parse(packet: &'a [u8]) -> Result<Self, ReceiptError> {
        if packet.len() != WC3_RECEIPT_BYTES {
            return Err(ReceiptError(format!("WC3 packet must contain exactly {WC3_RECEIPT_BYTES} bytes")));
        }
        let card_crc = u32::from_le_bytes(packet[..4].try_into().unwrap());
        let card: &[u8; WONDER_CARD_BYTES] = packet[4..0x150].try_into().unwrap();
        if card_crc != u32::from(calc_crc16(card)) {
            return Err(ReceiptError("Wonder Card CRC does not match original BPRE CRC".into()));
        }
        if !WonderCardRef(card).validate() {
            return Err(ReceiptError("Wonder Card fields fail original BPRE validation".into()));
        }
        Ok(Self { card_crc, card, script: packet[0x1a8..0x58b].try_into().unwrap(), donor_ram: packet[0x1a0..0x58c].try_into().unwrap() })
    }
    pub fn card(self) -> &'a [u8; WONDER_CARD_BYTES] { self.card }
    pub fn script(self) -> &'a [u8; 995] { self.script }
    pub fn receive(self, gift: &mut MysteryGiftSave876, ram: &mut RamScript1004) -> bool {
        if self.card_crc != u32::from(calc_crc16(self.card)) || !gift.save_wonder_card(self.card, ram) { return false; }
        ram.init_no_object_event(self.script);
        true
    }
}

#[cfg(test)]
#[path = "mystery_gift_native_tests.rs"]
mod tests;
