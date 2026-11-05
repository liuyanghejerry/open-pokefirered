//! SaveBlock1.fameChecker: sixteen native u16 words, including unused bits.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Bank(pub [u16; 16]);

impl Default for Bank {
    fn default() -> Self {
        let mut words = [0; 16];
        words[0] = 2; // ResetFameChecker: only PROF. OAK starts colored.
        Self(words)
    }
}
impl Bank {
    pub fn pick(&self, person: usize) -> u16 {
        self.0.get(person).copied().unwrap_or(0) & 3
    }
    pub fn flavors(&self, person: usize) -> u16 {
        (self.0.get(person).copied().unwrap_or(0) >> 2) & 0xfff
    }
    /// UpdatePickStateFromSpecialVar8005, including NO_DRAW and downgrade gates.
    pub fn update_pick(&mut self, person: usize, state: u16) {
        if person >= 16 || state >= 3 || state == 0 || (state == 1 && self.pick(person) == 2) {
            return;
        }
        self.0[person] = (self.0[person] & !3) | state;
    }
    /// SetFlavorTextFlagFromSpecialVars also rewrites VAR_0x8005 to SILHOUETTE.
    pub fn grant(&mut self, person: usize, page: &mut u16) {
        if person < 16 && *page < 6 {
            self.0[person] |= 1 << (2 + *page);
            *page = 1;
            self.update_pick(person, *page);
        }
    }
    /// Old host saves only retained these flavor flags. Missing historical
    /// colored states and reserved bits cannot be recovered from those flags.
    pub fn from_legacy_flags(flags: &[String]) -> Self {
        let mut bank = Self::default();
        for (person, (key, _)) in crate::fame_checker::PEOPLE.iter().enumerate() {
            for page in 0..6u16 {
                if flags.iter().any(|f| f == &format!("fame_{key}_{page}")) {
                    let mut parameter = page;
                    bank.grant(person, &mut parameter);
                }
            }
        }
        bank
    }
    pub fn bytes(&self) -> [u8; 32] {
        std::array::from_fn(|i| self.0[i / 2].to_le_bytes()[i % 2])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hash(mut hash: u64, bytes: impl IntoIterator<Item = u8>) -> u64 {
        for byte in bytes {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
        }
        hash
    }
    #[test]
    fn fame_bank_matches_exhaustive_original_pick_and_grant_functions() {
        let oracle: serde_json::Value = serde_json::from_str(include_str!(
            "../../../assets/fame_checker_native/original/bank-cases.json"
        ))
        .unwrap();
        assert_eq!(serde_json::json!(Bank::default().0), oracle["reset"]);
        for (grant, key) in [(false, "pick_digest"), (true, "grant_digest")] {
            let mut digest = 0xcbf29ce484222325;
            for raw in 0..=65535u16 {
                for person in [0usize, 15, 16, 65535] {
                    for input in if grant {
                        [0u16, 5, 6, 65535]
                    } else {
                        [0, 1, 2, 3]
                    } {
                        let mut bank = Bank::default();
                        if person < 16 {
                            bank.0[person] = raw;
                        }
                        let mut parameter = input;
                        if grant {
                            bank.grant(person, &mut parameter);
                        } else {
                            bank.update_pick(person, parameter);
                        }
                        digest = hash(digest, bank.bytes());
                        digest = hash(digest, parameter.to_le_bytes());
                    }
                }
            }
            assert_eq!(format!("{digest:016x}"), oracle[key].as_str().unwrap());
        }
    }
    #[test]
    fn fame_bank_preserves_full_words_and_migrates_only_known_legacy_flavors() {
        let mut bank = Bank::default();
        bank.0[15] = 0xfde7;
        assert_eq!(
            serde_json::from_str::<Bank>(&serde_json::to_string(&bank).unwrap()).unwrap(),
            bank
        );
        let old = Bank::from_legacy_flags(&[
            "fame_MISTY_1".into(),
            "fame_MISTY_6".into(),
            "fame_OAK_0".into(),
        ]);
        assert_eq!(old.pick(0), 2);
        assert_eq!(old.pick(3), 1);
        assert_eq!(old.flavors(3), 2);
        assert_eq!(old.pick(2), 0);
    }
}
