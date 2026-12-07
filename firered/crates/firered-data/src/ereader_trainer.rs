//! The saved visiting trainer used by Seven Island's Trainer House.
//!
//! `global.h::BattleTowerEReaderTrainer` is a 0xBC-byte little-endian record.
//! Keep its bytes intact: the original checksum includes padding, Easy Chat
//! words, and all three BattleTowerPokemon records, not just visible fields.

pub const RECORD_BYTES: usize = 0xBC;
const CHECKSUM_OFFSET: usize = 0xB8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speech { Greeting, PlayerLost, PlayerWon }

/// battle_tower.c::BufferBattleTowerTrainerMessage. Long 3x2 phrases become
/// 2x3 with the second newline changed to PROMPT_SCROLL, rather than a third
/// line drawn below the original two-line field message window.
pub fn trainer_message(words: &[u16; 6]) -> Vec<u8> {
    use crate::native_easy_chat as ec;
    if ec::exceeds_line_length(words, 3, 2, 18).expect("six-word trainer phrase") {
        let mut raw = ec::convert(words, 2, 3).expect("six-word trainer phrase");
        let second_newline = raw.iter().enumerate().filter(|(_, byte)| **byte == 0xfe)
            .nth(1).expect("three native Easy Chat rows").0;
        raw[second_newline] = 0xfa;
        raw
    } else {
        ec::convert(words, 3, 2).expect("six-word trainer phrase")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EReaderTrainer {
    bytes: Box<[u8; RECORD_BYTES]>,
}

impl serde::Serialize for EReaderTrainer {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::mystery_gift_native::serialize_raw(&self.bytes, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for EReaderTrainer {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::mystery_gift_native::deserialize_raw(deserializer).map(Self::from_bytes)
    }
}

impl Default for EReaderTrainer {
    fn default() -> Self {
        Self::from_bytes([0; RECORD_BYTES])
    }
}

impl EReaderTrainer {
    pub fn from_bytes(bytes: [u8; RECORD_BYTES]) -> Self {
        Self {
            bytes: Box::new(bytes),
        }
    }

    pub fn as_bytes(&self) -> &[u8; RECORD_BYTES] {
        &self.bytes
    }

    pub fn trainer_class(&self) -> u8 {
        self.bytes[1]
    }

    /// Three physical enemy slots; do not compact/filter species zero or
    /// reinterpret native species/move/item IDs as national indices.
    pub fn party(&self) -> [crate::battle_tower_pokemon::BattleTowerPokemon; 3] {
        std::array::from_fn(|slot| {
            let offset = 0x34 + slot * crate::battle_tower_pokemon::RECORD_BYTES;
            crate::battle_tower_pokemon::BattleTowerPokemon::from_bytes(
                self.bytes[offset..offset + crate::battle_tower_pokemon::RECORD_BYTES].try_into().unwrap())
        })
    }

    /// The three independent raw six-word arrays in the saved record. Reading
    /// a greeting or farewell does not validate, repair or mutate the save.
    pub fn speech_words(&self, speech: Speech) -> [u16; 6] {
        let offset = match speech { Speech::Greeting => 0x10, Speech::PlayerLost => 0x1c, Speech::PlayerWon => 0x28 };
        std::array::from_fn(|i| u16::from_le_bytes([self.bytes[offset + i * 2], self.bytes[offset + i * 2 + 1]]))
    }

    pub fn speech(&self, speech: Speech) -> Vec<u8> { trainer_message(&self.speech_words(speech)) }

    /// `battle_tower.c::ValidateEReaderTrainer`: false means VAR_RESULT=1.
    /// An empty payload is rejected without clearing the checksum word. A
    /// nonempty payload with a bad sum clears the entire record in the save.
    /// Validation deliberately does not impose extra species/name restrictions.
    pub fn validate(&mut self) -> bool {
        let mut any = 0;
        let mut checksum = 0u32;
        for bytes in self.bytes[..CHECKSUM_OFFSET].chunks_exact(4) {
            let word = u32::from_le_bytes(bytes.try_into().unwrap());
            any |= word;
            checksum = checksum.wrapping_add(word);
        }
        if any == 0 {
            return false;
        }
        let saved = u32::from_le_bytes(self.bytes[CHECKSUM_OFFSET..].try_into().unwrap());
        if checksum != saved {
            self.bytes.fill(0);
            return false;
        }
        true
    }

    /// `CopyEReaderTrainerName5` copies exactly five native text bytes, even
    /// if an earlier byte is EOS, then writes EOS into the sixth byte.
    pub fn name5(&self) -> [u8; 6] {
        let mut name = [0xFF; 6];
        name[..5].copy_from_slice(&self.bytes[4..9]);
        name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_794624_original_c_trainer_phrases_keep_raw_spacing_and_scroll() {
        use std::io::Read;
        let compressed = include_bytes!("../../../assets/ereader_speech_native/cases.bin.gz");
        let mut raw = Vec::new();
        flate2::read::GzDecoder::new(&compressed[..]).read_to_end(&mut raw).unwrap();
        assert_eq!(&raw[..4], b"ETM1");
        let count = u32::from_le_bytes(raw[4..8].try_into().unwrap());
        assert_eq!(count, 794624);
        let mut offset = 8;
        let mut branches = [0; 2];
        for case in 0..count {
            let words = std::array::from_fn(|i| u16::from_le_bytes([raw[offset + i * 2], raw[offset + i * 2 + 1]]));
            let long = raw[offset + 12] != 0;
            let length = usize::from(u16::from_le_bytes([raw[offset + 13], raw[offset + 14]]));
            offset += 15;
            assert_eq!(crate::native_easy_chat::exceeds_line_length(&words, 3, 2, 18).unwrap(), long, "length case{case}");
            let expected = &raw[offset..offset + length];
            let actual = trainer_message(&words);
            assert_eq!(actual, expected, "raw phrase case{case} words{words:?}");
            assert_eq!(actual.contains(&0xfa), long, "scroll case{case}");
            branches[usize::from(long)] += 1;
            offset += length;
        }
        assert_eq!(offset, raw.len());
        assert!(branches.iter().all(|count| *count > 0));
    }

    #[test]
    fn speech_reads_three_independent_saved_arrays_without_validation() {
        let raw = std::array::from_fn(|i| (i * 17 + 3) as u8);
        let trainer = EReaderTrainer::from_bytes(raw);
        for (speech, offset) in [(Speech::Greeting, 0x10), (Speech::PlayerLost, 0x1c), (Speech::PlayerWon, 0x28)] {
            let words = std::array::from_fn(|i| u16::from_le_bytes([raw[offset + i * 2], raw[offset + i * 2 + 1]]));
            assert_eq!(trainer.speech_words(speech), words);
            assert_eq!(trainer.speech(speech), trainer_message(&words));
        }
        assert_eq!(trainer.as_bytes(), &raw);
    }

    #[test]
    fn eighteen_byte_threshold_is_strict_and_undefined_columns_reserve_space() {
        use crate::native_easy_chat as ec;
        let word = |length: usize| (0..u16::MAX).find(|&id| !ec::is_invalid(id) && ec::copy_word(id).len() == length + 1).unwrap();
        let exact = [word(8), ec::NONE, ec::NONE, ec::UNDEFINED, ec::UNDEFINED, ec::UNDEFINED];
        assert!(!ec::exceeds_line_length(&exact, 3, 2, 18).unwrap());
        let mut over = exact; over[0] = word(9);
        assert!(ec::exceeds_line_length(&over, 3, 2, 18).unwrap());
        assert!(!trainer_message(&exact).contains(&0xfa));
        assert!(trainer_message(&over).contains(&0xfa));
        assert_eq!(ec::exceeds_line_length(&[ec::UNDEFINED; 6], 3, 2, 1), Ok(true));
        assert_eq!(ec::exceeds_line_length(&[ec::UNDEFINED; 6], 3, 2, 2), Ok(false));
        assert_eq!(ec::exceeds_line_length(&[], 0, 2, 18), Err(ec::ConvertError::EmptyDimensions));
        assert_eq!(ec::exceeds_line_length(&[], 3, 0, 18), Err(ec::ConvertError::EmptyDimensions));
        assert_eq!(ec::exceeds_line_length(&[ec::NONE], 3, 2, 18), Err(ec::ConvertError::WordCountMismatch));
    }

    #[test]
    fn save_bytes_are_lossless_and_validation_is_explicit() {
        let bytes = std::array::from_fn(|i| (i * 73 + 19) as u8);
        let record = EReaderTrainer::from_bytes(bytes);
        let encoded = serde_json::to_string(&record).unwrap();
        let restored: EReaderTrainer = serde_json::from_str(&encoded).unwrap();
        assert_eq!(record, restored, "loading must not repair a bad checksum");
        let mut invalid = restored;
        assert!(!invalid.validate());
        assert_eq!(invalid, EReaderTrainer::default());
        for size in [0, 187, 189] {
            let encoded = serde_json::to_string(&vec![0u8; size]).unwrap();
            assert!(serde_json::from_str::<EReaderTrainer>(&encoded).is_err(), "size {size}");
        }
    }

    #[test]
    fn validation_and_name_bytes_match_original_c() {
        // Each case: input[188], VAR_RESULT[1], saved output[188], name[6].
        let cases = include_bytes!("../../../assets/ereader_trainer_native/cases.bin");
        const CASE_BYTES: usize = RECORD_BYTES * 2 + 7;
        assert_eq!(cases.len() % CASE_BYTES, 0);
        assert_eq!(cases.len() / CASE_BYTES, 194);
        for (index, case) in cases.chunks_exact(CASE_BYTES).enumerate() {
            let mut trainer = EReaderTrainer::from_bytes(case[..RECORD_BYTES].try_into().unwrap());
            let valid = trainer.validate();
            assert_eq!(u8::from(!valid), case[RECORD_BYTES], "result case {index}");
            assert_eq!(trainer.as_bytes().as_slice(), &case[189..377], "save case {index}");
            assert_eq!(trainer.name5().as_slice(), &case[377..383], "name case {index}");
        }
    }
}
