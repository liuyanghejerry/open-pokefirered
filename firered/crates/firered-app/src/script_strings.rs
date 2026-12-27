//! Script string registers keep native bytes when an original service writes
//! them. Existing textual writes invalidate those bytes, including a write of
//! the same display spelling: spelling does not identify a native buffer.

use std::ops::{Deref, Index, IndexMut};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ScriptStrings {
    display: [String; 3],
    native: [Option<Vec<u8>>; 3],
}

impl ScriptStrings {
    pub(crate) fn set_native_name5(&mut self, slot: usize, bytes: [u8; 6]) {
        let mut nickname = [255; 10];
        nickname[..6].copy_from_slice(&bytes);
        // A display projection for legacy observers; original field text uses
        // the byte register below and never re-encodes this projection.
        self.display[slot] = firered_data::hall_of_fame::decode_nickname(&nickname);
        self.native[slot] = Some(bytes.to_vec());
    }

    pub(crate) fn buffer(&self, slot: usize) -> Result<Vec<u8>, String> {
        match &self.native[slot] {
            Some(bytes) => Ok(bytes.clone()),
            None => firered_data::field_text_native::literal_buffer(&self.display[slot]),
        }
    }
}

impl PartialEq<[String; 3]> for ScriptStrings {
    fn eq(&self, other: &[String; 3]) -> bool {
        &self.display == other
    }
}

impl Deref for ScriptStrings {
    type Target = [String; 3];
    fn deref(&self) -> &Self::Target { &self.display }
}

impl Index<usize> for ScriptStrings {
    type Output = String;
    fn index(&self, slot: usize) -> &String { &self.display[slot] }
}

impl IndexMut<usize> for ScriptStrings {
    fn index_mut(&mut self, slot: usize) -> &mut String {
        self.native[slot] = None;
        &mut self.display[slot]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_register_keeps_bytes_after_eos_and_same_spelling_write_replaces_identity() {
        let mut strings = ScriptStrings::default();
        let bytes = [0xBB, 255, 0xBC, 0, 0xBD, 255];
        strings.set_native_name5(0, bytes);
        assert_eq!(strings[0], "A");
        assert_eq!(strings.buffer(0).unwrap(), bytes);
        let before = strings.clone();
        let same_spelling = strings[0].clone();
        strings[0] = same_spelling;
        assert_eq!(strings.buffer(0).unwrap(), [0xBB, 255]);
        assert_ne!(strings, before);
    }

    #[test]
    fn modifying_another_register_does_not_discard_native_name() {
        let mut strings = ScriptStrings::default();
        let name = [0xFC, 1, 4, 0xBB, 0xBC, 255];
        strings.set_native_name5(0, name);
        strings[1] = "OTHER".into();
        assert_eq!(strings.buffer(0).unwrap(), name);
        strings[0].clear();
        assert_eq!(strings.buffer(0).unwrap(), [255]);
    }
}
