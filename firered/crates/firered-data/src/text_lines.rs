//! Every text label the decomp ships (M565) — `assets/text/lines.json`,
//! extracted by `scripts/extract_texts.py` from `data/maps/*/text.inc` and
//! `data/text/*.inc`.
//!
//! Values are the decomp's own bytes: the fragments of a label concatenated
//! as the scanner would, with the control codes (`\n`, `\l`, `\p`), the
//! `{PLAYER}` / `{STR_VAR_n}` placeholders and the `$` terminator intact.
//! [`line`] drops the `$`, which is what the port's printer wants — the same
//! convention `story_text::Branch::line` uses for its hand-picked rows.

use std::collections::HashMap;
use std::sync::OnceLock;

const LINES_JSON: &str = include_str!("../../../assets/text/lines.json");

#[derive(serde::Deserialize)]
struct Raw {
    #[serde(default)]
    lines: HashMap<String, String>,
    #[serde(default)]
    braille: HashMap<String, String>,
}

struct Tables {
    lines: HashMap<String, &'static str>,
    braille: HashMap<String, &'static str>,
}

fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let raw: Raw = serde_json::from_str(LINES_JSON).expect("text lines parse");
        let leak = |m: HashMap<String, String>| -> HashMap<String, &'static str> {
            m.into_iter()
                .map(|(k, v)| (k, &*Box::leak(v.into_boxed_str())))
                .collect()
        };
        Tables { lines: leak(raw.lines), braille: leak(raw.braille) }
    })
}

/// The label's text exactly as the decomp writes it, `$` terminator included.
pub fn get(label: &str) -> Option<&'static str> {
    tables().lines.get(label).copied()
}

/// The label's text with the `$` terminator dropped (the port's printer wants
/// no terminator; see `story_text::Branch::line`).
pub fn line(label: &str) -> Option<&'static str> {
    get(label).map(|t| t.strip_suffix('$').unwrap_or(t))
}

/// A braille slab's glyph codes (`data/text/braille.inc`; not printable text).
pub fn braille(label: &str) -> Option<&'static str> {
    tables().braille.get(label).copied()
}

/// How many labels the table holds (audit/coverage numbers).
pub fn len() -> usize {
    tables().lines.len()
}

/// How many braille labels the table holds.
pub fn braille_len() -> usize {
    tables().braille.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A label comes back exactly as the decomp writes it — control codes,
    /// placeholders and the `$` all intact — and `line` only drops the `$`.
    #[test]
    fn labels_come_back_byte_for_byte() {
        assert_eq!(
            get("PewterCity_Text_ClefairyCameFromMoon"),
            Some(
                "CLEFAIRY came from the moon.\\nThat's what the rumor is.\\pThey appeared after MOON STONES\\nfell on MT. MOON.$"
            )
        );
        assert_eq!(
            line("PewterCity_Text_ClefairyCameFromMoon"),
            Some(
                "CLEFAIRY came from the moon.\\nThat's what the rumor is.\\pThey appeared after MOON STONES\\nfell on MT. MOON."
            )
        );
        // A `{PLAYER}` / `{STR_VAR_n}` placeholder and a `\l` control code
        // survive verbatim.
        let aide = get("Aide_Text_HaventCaughtEnoughMonsForItem").expect("an aide line");
        assert!(aide.contains("\\l{STR_VAR_3}"), "{aide}");
        let eevee = line("CeladonCity_Condominiums_RoofRoom_Text_ObtainedAnEevee")
            .expect("the EEVEE line");
        assert_eq!(eevee, "{PLAYER} obtained an EEVEE!");
        assert_eq!(get("No_Such_Label_Anywhere"), None);
    }

    /// The whole corpus is there, and the braille slabs sit in their own table.
    #[test]
    fn the_corpus_and_its_braille_are_both_present() {
        assert!(len() > 4000, "the decomp ships thousands of labels ({})", len());
        assert_eq!(braille_len(), 39, "the Sevii braille slabs");
        assert_eq!(braille("Braille_Text_Up"), Some("UP$"));
        // Braille slabs are not printable text: they stay out of `get`.
        assert_eq!(get("Braille_Text_Up"), None);
    }

    /// The hand-written table (`story_text.rs`, 192 rows) stays the source of
    /// truth for its own labels: every row's text must match this channel byte
    /// for byte. `scripts/verify_story_text.py` checks the same thing against
    /// the decomp; this catches a drift the moment the table changes.
    #[test]
    fn the_hand_written_rows_agree_with_the_corpus() {
        let mut checked = 0;
        for row in crate::story_text::BRANCHES {
            let Some(text) = get(row.label) else {
                continue; // a few rows are composed lines, not single labels
            };
            assert_eq!(text, row.text, "{} drifted from {}", row.label, row.script);
            checked += 1;
        }
        assert!(checked > 100, "most rows resolve to a label ({checked})");
    }
}
