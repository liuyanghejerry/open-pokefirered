//! The `multichoice` lists (M575): `MULTICHOICE_*` -> its rows of text.
//!
//! `ScrCmd_multichoice` reads `left`, `top`, a `MULTICHOICE_*` id and an
//! `ignoreBPress` flag and hands them to `ScriptMenu_Multichoice`
//! (`src/scrcmd.c`), which looks the id up in `sMultichoiceLists`
//! (`src/script_menu.c:505-570`). The ids are `include/constants/menu.h`'s
//! constants, the rows the `sMultichoiceList_*` arrays right above the table —
//! their texts are `gText_*` literals from `src/strings.c`, so the extractor
//! resolves them into `assets/multichoice.json`.

use std::sync::OnceLock;

const MC_JSON: &str = include_str!("../../../assets/multichoice.json");

/// The cancel answer `ScriptMenu_Multichoice` writes for a B press
/// (`SCR_MENU_CANCEL`, `include/constants/menu.h:4`).
pub const SCR_MENU_CANCEL: u16 = 127;

/// What `ScriptMenu_Multichoice` clears `gSpecialVar_Result` to as the window
/// opens (`SCR_MENU_UNSET`, `include/constants/menu.h:5`).
pub const SCR_MENU_UNSET: u16 = 255;

#[derive(serde::Deserialize)]
struct Raw {
    lists: std::collections::BTreeMap<String, Entry>,
}

#[derive(serde::Deserialize)]
struct Entry {
    name: String,
    items: Vec<String>,
}

struct Table {
    /// id -> (constant name, rows).
    lists: Vec<Option<(&'static str, Vec<&'static str>)>>,
    by_name: std::collections::HashMap<&'static str, usize>,
}

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        let raw: Raw = serde_json::from_str(MC_JSON).expect("multichoice table parse");
        let max = raw
            .lists
            .keys()
            .filter_map(|k| k.parse::<usize>().ok())
            .max()
            .unwrap_or(0);
        let mut lists: Vec<Option<(&'static str, Vec<&'static str>)>> = vec![None; max + 1];
        let mut by_name = std::collections::HashMap::new();
        for (k, entry) in raw.lists {
            let Ok(id) = k.parse::<usize>() else { continue };
            let name: &'static str = Box::leak(entry.name.into_boxed_str());
            let items: Vec<&'static str> =
                entry.items.into_iter().map(|s| -> &'static str { Box::leak(s.into_boxed_str()) }).collect();
            by_name.insert(name, id);
            lists[id] = Some((name, items));
        }
        Table { lists, by_name }
    })
}

/// The rows of a list, or an empty slice for a name/id the table does not
/// carry (the caller refuses to open an empty menu).
pub fn items_of_id(id: usize) -> &'static [&'static str] {
    table()
        .lists
        .get(id)
        .and_then(|e| e.as_ref())
        .map(|(_, items)| items.as_slice())
        .unwrap_or(&[])
}

/// The id behind a `MULTICHOICE_*` name (how the scripts spell it).
pub fn id_of(name: &str) -> Option<usize> {
    table().by_name.get(name).copied()
}

/// The rows a `MULTICHOICE_*` name stands for.
pub fn items_of_name(name: &str) -> &'static [&'static str] {
    match id_of(name) {
        Some(id) => items_of_id(id),
        None => &[],
    }
}

/// How many lists the table carries (65).
pub fn count() -> usize {
    table().lists.iter().filter(|e| e.is_some()).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_firered_prize_rows_exclude_leafgreen_and_keep_all_five_prices() {
        assert_eq!(items_of_name("MULTICHOICE_GAME_CORNER_POKEMON_PRIZES"), [
            "ABRA{CLEAR_TO 0x55}{FONT_SMALL} 180 COINS",
            "CLEFAIRY{CLEAR_TO 0x55}{FONT_SMALL} 500 COINS",
            "DRATINI{CLEAR_TO 0x4B}{FONT_SMALL} 2,800 COINS",
            "SCYTHER{CLEAR_TO 0x4B}{FONT_SMALL} 5,500 COINS",
            "PORYGON{CLEAR_TO 0x4B}{FONT_SMALL} 9,999 COINS",
            "NO THANKS",
        ]);
    }

    #[test]
    fn the_yes_no_list_and_the_counts_are_there() {
        assert_eq!(count(), 65);
        assert_eq!(items_of_id(0), ["YES", "NO"]);
        assert_eq!(items_of_name("MULTICHOICE_YES_NO"), ["YES", "NO"]);
        assert_eq!(id_of("MULTICHOICE_YES_NO"), Some(0));
        assert!(items_of_name("MULTICHOICE_NOPE").is_empty());
        assert_eq!(SCR_MENU_CANCEL, 127);
        assert_eq!(SCR_MENU_UNSET, 255);
        // Every list has at least one row (the extractor would report a
        // missing text label instead).
        for id in 0..count() {
            assert!(!items_of_id(id).is_empty(), "list {id} is empty");
        }
    }
}
