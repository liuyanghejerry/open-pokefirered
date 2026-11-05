//! Native u16 Easy Chat dictionary and string assembly (src/easy_chat.c).
//! Encoded bytes and word IDs stay intact, including duplicate spellings.
//! Literal NONE (0x142f) and the undefined-word sentinel (0xffff) are distinct.

const INDEX: &[u8] = include_bytes!("../../../assets/easy_chat_native/index.bin");
const WORDS: &[u8] = include_bytes!("../../../assets/easy_chat_native/words.bin");
const VALID: &[u8] = include_bytes!("../../../assets/easy_chat_native/valid-word-ids.bin");
pub const UNDEFINED: u16 = 0xffff;
pub const NONE: u16 = 0x142f;
pub const EOS: u8 = 0xff;

pub fn is_invalid(word: u16) -> bool {
    VALID[usize::from(word) / 8] & (1 << (word % 8)) == 0
}

/// Includes the native EOS byte. Disabled writer words remain readable.
pub fn copy_word(word: u16) -> &'static [u8] {
    if word == UNDEFINED { return &[EOS]; }
    let (mut low, mut high) = (0, INDEX.len() / 8);
    while low < high {
        let middle = (low + high) / 2;
        let row = &INDEX[middle * 8..middle * 8 + 8];
        let native = u16::from_le_bytes([row[0], row[1]]);
        match native.cmp(&word) {
            std::cmp::Ordering::Less => low = middle + 1,
            std::cmp::Ordering::Greater => high = middle,
            std::cmp::Ordering::Equal => {
                let len = usize::from(u16::from_le_bytes([row[2], row[3]]));
                let offset = u32::from_le_bytes(row[4..8].try_into().unwrap()) as usize;
                return &WORDS[offset..offset + len];
            }
        }
    }
    // Native CopyEasyChatWord renders invalid raw IDs as ???, preserving the ID.
    &[0xac, 0xac, 0xac, EOS]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConvertError { EmptyDimensions, WordCountMismatch }

/// Original EC_DoesEasyChatStringFitOnLine returns TRUE when a row is TOO
/// LONG, despite its name. This measures native StringLength bytes, not pixels
/// or Unicode display characters; even undefined columns reserve a separator.
pub fn exceeds_line_length(words: &[u16], columns: u8, rows: u8, max_length: u16) -> Result<bool, ConvertError> {
    if columns == 0 || rows == 0 { return Err(ConvertError::EmptyDimensions); }
    if words.len() != usize::from(columns) * usize::from(rows) {
        return Err(ConvertError::WordCountMismatch);
    }
    Ok(words.chunks_exact(usize::from(columns)).any(|row| {
        let length = row.iter().fold(u16::from(columns) - 1, |length, &word| {
            length.wrapping_add((copy_word(word).len() - 1) as u16)
        });
        length > max_length
    }))
}

/// Native ConvertEasyChatWordsToString ordering, including trailing spaces.
/// This API rejects dimensions that would make the original C read outside src.
pub fn convert(words: &[u16], columns: u16, rows: u16) -> Result<Vec<u8>, ConvertError> {
    if columns == 0 || rows == 0 { return Err(ConvertError::EmptyDimensions); }
    if words.len() != usize::from(columns) * usize::from(rows) {
        return Err(ConvertError::WordCountMismatch);
    }
    Ok(convert_with(words, columns, copy_word))
}

fn convert_with<'a>(words: &[u16], columns: u16, resolve: impl Fn(u16) -> &'a [u8]) -> Vec<u8> {
    let mut result = Vec::new();
    for row in words.chunks_exact(usize::from(columns)) {
        for (column, &word) in row.iter().enumerate() {
            let encoded = resolve(word);
            assert_eq!(encoded.last(), Some(&EOS));
            result.extend_from_slice(&encoded[..encoded.len() - 1]);
            if column + 1 < row.len() && word != UNDEFINED { result.push(0); }
        }
        result.push(0xfe);
    }
    *result.last_mut().unwrap() = EOS;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_u16_id_matches_independent_original_c_copy_and_validation() {
        let expected = include_bytes!("../../../../assets/recreation-mailbox/drafts/easy-chat-native/inputs-001/original-c-word-replay.bin");
        assert_eq!(expected.len(), 65536 * 68);
        for (number, record) in expected.chunks_exact(68).enumerate() {
            let word = u16::from_le_bytes([record[0], record[1]]);
            assert_eq!(usize::from(word), number);
            assert_eq!(is_invalid(word), record[2] != 0, "native ID{word:04x}");
            let raw = &record[3..];
            let length = raw.iter().position(|&byte| byte == EOS).unwrap() + 1;
            assert_eq!(copy_word(word), &raw[..length], "native ID{word:04x}");
        }
    }

    #[test]
    fn native_none_undefined_and_invalid_assembly_keep_original_trailing_space() {
        let expected = include_bytes!("../../../../assets/recreation-mailbox/drafts/easy-chat-native/inputs-001/original-c-convert-replay.bin");
        assert_eq!(expected.len(), 3 * 72);
        for record in expected.chunks_exact(72) {
            let words: Vec<_> = record[..6].chunks_exact(2).map(|pair|u16::from_le_bytes([pair[0],pair[1]])).collect();
            let raw = &record[8..];
            let length = raw.iter().position(|&byte| byte == EOS).unwrap() + 1;
            assert_eq!(convert(&words, u16::from(record[6]), u16::from(record[7])).unwrap(), raw[..length]);
        }
        assert!(!is_invalid(NONE));
        assert_ne!(copy_word(NONE), copy_word(UNDEFINED));
        assert!(!is_invalid(UNDEFINED));
        assert_eq!(convert(&[], 0, 1), Err(ConvertError::EmptyDimensions));
        assert_eq!(convert(&[], 1, 0), Err(ConvertError::EmptyDimensions));
        assert_eq!(convert(&[NONE], 2, 1), Err(ConvertError::WordCountMismatch));
    }
    #[test]
fn native_c_mail_masks_and_multirow_string_assembly_match() {
    let expected = include_bytes!("../../../../assets/recreation-mailbox/oracle/easy-chat-assembly-004/run-1.bin");
    let mut at = 0;
    let mut cases = 0;
    while at < expected.len() {
        let mut read_u16 = || {
            let value = u16::from_le_bytes([expected[at], expected[at + 1]]);
            at += 2;
            value
        };
        let columns = read_u16();
        let rows = read_u16();
        let count = read_u16();
        let length = read_u16();
        let words: Vec<_> = (0..count).map(|_| read_u16()).collect();
        assert_eq!(count, columns * rows);
        let text = &expected[at..at + usize::from(length)];
        at += usize::from(length);
        assert_eq!(text.last(), Some(&EOS));
        assert_eq!(convert(&words, columns, rows).unwrap(), text,
                   "C case{cases}, columns={columns}, rows={rows}, words={words:?}");
        cases += 1;
    }
    assert_eq!(at, expected.len());
    assert_eq!(cases, 6656);
}
}
