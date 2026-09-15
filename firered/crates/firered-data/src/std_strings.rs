//! The decomp's `STDSTRING_*` script strings (M574).
//!
//! `bufferstdstring STR_VAR_n, <index>` copies `gStdStringPtrs[index]` into a
//! script string buffer (`ScrCmd_bufferstdstring`, `src/scrcmd.c:1688-1695`).
//! The table (`src/script_menu.c:574-605`) points at `gText_*` literals that
//! live in **C source** (`src/strings.c`), which is why they are not part of
//! the port's text corpus — this module carries them
//! (`assets/std_strings.json`).

use std::sync::OnceLock;

const STD_JSON: &str = include_str!("../../../assets/std_strings.json");

#[derive(serde::Deserialize)]
struct Raw {
    strings: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    names: std::collections::BTreeMap<String, String>,
}

struct Table {
    /// `STDSTRING_*` id -> text.
    texts: Vec<&'static str>,
    /// `STDSTRING_*` name -> id (the scripts write the constant's spelling).
    ids: std::collections::HashMap<&'static str, usize>,
}

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        let raw: Raw = serde_json::from_str(STD_JSON).expect("std strings parse");
        let count = raw
            .strings
            .keys()
            .filter_map(|k| k.parse::<usize>().ok())
            .max()
            .map(|m| m + 1)
            .unwrap_or(0);
        let mut texts = vec![""; count];
        for (k, v) in raw.strings {
            if let Ok(i) = k.parse::<usize>() {
                if i < count {
                    texts[i] = Box::leak(v.into_boxed_str());
                }
            }
        }
        let ids = raw
            .names
            .iter()
            .filter_map(|(k, name)| {
                k.parse::<usize>().ok().map(|i| {
                    let name: &'static str = Box::leak(name.clone().into_boxed_str());
                    (name, i)
                })
            })
            .collect();
        Table { texts, ids }
    })
}

/// The index a `STDSTRING_*` name or a plain number token stands for.
pub fn id_of(token: &str) -> Option<usize> {
    if let Some(i) = table().ids.get(token) {
        return Some(*i);
    }
    token.parse().ok()
}

/// The text behind a `STDSTRING_*` index (`None` when the table has no such
/// entry — a script asking for one would print nothing).
pub fn get(index: usize) -> Option<&'static str> {
    table().texts.get(index).copied().filter(|t| !t.is_empty())
}

/// How many entries the table carries (29).
pub fn count() -> usize {
    table().texts.iter().filter(|t| !t.is_empty()).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_badge_and_pocket_strings_are_there() {
        assert_eq!(count(), 29);
        assert_eq!(get(0), Some("COOL"));
        assert_eq!(get(15), Some("BOULDERBADGE"));
        assert_eq!(get(28), Some("BERRY POUCH"));
        assert_eq!(get(99), None);
    }
}
