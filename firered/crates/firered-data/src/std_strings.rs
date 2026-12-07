//! The decomp's `STDSTRING_*` script strings (M574).
//!
//! `bufferstdstring STR_VAR_n, <index>` copies `gStdStringPtrs[index]` into a
//! script string buffer (`ScrCmd_bufferstdstring`, `src/scrcmd.c:1688-1695`).
//! The table (`src/script_menu.c:574-605`) points at `gText_*` literals that
//! live in **C source** (`src/strings.c`), which is why they are not part of
//! the port's text corpus — this module carries them
//! (`assets/std_strings.json`).

/// The index a `STDSTRING_*` name or a plain number token stands for.
pub fn id_of(token: &str) -> Option<usize> {
    if let Some(i) = crate::static_catalogs::std_string_id(token) {
        return Some(i);
    }
    token.parse().ok()
}

/// The text behind a `STDSTRING_*` index (`None` when the table has no such
/// entry — a script asking for one would print nothing).
pub fn get(index: usize) -> Option<&'static str> {
    crate::static_catalogs::STATIC_STD_STRINGS
        .get(index)
        .copied()
        .filter(|t| !t.is_empty())
}

/// How many entries the table carries (29).
pub fn count() -> usize {
    crate::static_catalogs::STATIC_STD_STRINGS
        .iter()
        .filter(|t| !t.is_empty())
        .count()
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
