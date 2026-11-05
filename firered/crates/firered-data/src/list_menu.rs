//! `special ListMenu` (M724): the scrollable list a script opens by name.
//!
//! `ListMenu` (`src/field_specials.c:1164-1255`) builds a `ListMenu` window
//! from a table keyed by `gSpecialVar_0x8004` and holds the script through its
//! `waitstate`; the chosen row lands in `gSpecialVar_Result`
//! (`Task_ListMenuHandleInput`, `:1385-1440`): the row's index, the *last*
//! row's index for a cancel row, or `0x7F` when B backs out. A real row
//! suspends the task instead of destroying it, so the script can describe the
//! thing and call `ReturnToListMenu` (`:1469-1478`) to resume the same list
//! with the cursor where it was.
//!
//! The badge list is the one an early-game script opens
//! (`CeruleanCity_House1_EventScript_BadgeGuy`): eight badges and an EXIT row.

/// `LISTMENU_BADGES` (`include/constants/menu.h:75`).
pub const LISTMENU_BADGES: u16 = 0;
/// Original field_specials.c Silph elevator list, eleven floors and EXIT.
pub const LISTMENU_SILPHCO_FLOORS: u16 = 1;
pub const SILPH_ROWS: [&str;12] = ["gText_11F","gText_10F","gText_9F","gText_8F",
    "gText_7F","gText_6F","gText_5F","gText_4F","gText_3F","gText_2F","gText_1F","gOtherText_Exit"];

/// `sListMenuLabels[LISTMENU_BADGES]` (`src/field_specials.c:1257-1269`).
pub const BADGE_ROWS: [&str; 9] = [
    "gText_BoulderBadge",
    "gText_CascadeBadge",
    "gText_ThunderBadge",
    "gText_RainbowBadge",
    "gText_SoulBadge",
    "gText_MarshBadge",
    "gText_VolcanoBadge",
    "gText_EarthBadge",
    "gOtherText_Exit",
];

/// `task->data[0]` for the badge list: four rows are shown at a time
/// (`src/field_specials.c:1177`), scrolling through the nine.
pub const BADGE_SHOWN: usize = 4;

/// The rows of one list id, or `None` for an id the port does not carry (the
/// ROM's `default:` case simply builds no list).
pub fn rows(id: u16) -> Option<(&'static [&'static str], usize)> {
    spec(id).map(|s| (s.rows, s.shown))
}

/// The whole list spec (rows, rows shown and the window) of one list id.
pub fn spec(id: u16) -> Option<ListSpec> {
    match id {
        LISTMENU_BADGES => Some(ListSpec {
            rows: &BADGE_ROWS,
            shown: BADGE_SHOWN,
            // `task->data[2..6]`: tile (1, 1), seven tiles tall, the width
            // computed from the widest row (`:1177-1183`).
            x: 1,
            y: 1,
            w: None,
            h: 7,
        }),
        LISTMENU_SILPHCO_FLOORS => Some(ListSpec {
            rows: &SILPH_ROWS, shown: 7, x: 1, y: 1, w: None, h: 12,
        }),
        LISTMENU_BERRY_POWDER => Some(ListSpec {
            rows: &POWDER_ROWS,
            shown: POWDER_SHOWN,
            // `:1227-1235`: seven rows at a time in a 17x12 window at (16, 1)
            // — the powder amount's own window sits at (1, 1) beside it.
            x: 16,
            y: 1,
            w: Some(17),
            h: 12,
        }),
        _ => None,
    }
}

/// `task->data[0]` for the powder list (`src/field_specials.c:1228`).
pub const POWDER_SHOWN: usize = 7;

/// `LISTMENU_BERRY_POWDER` (`include/constants/menu.h:80`).
pub const LISTMENU_BERRY_POWDER: u16 = 5;

/// `sListMenuLabels[LISTMENU_BERRY_POWDER]` (`src/field_specials.c:1308-1322`):
/// the powder vendor's exchange list — eleven items with their powder price
/// and an EXIT row.
pub const POWDER_ROWS: [&str; 12] = [
    "gText_Energypowder_50",
    "gText_EnergyRoot_80",
    "gText_HealPowder_50",
    "gText_RevivalHerb_300",
    "gText_Protein_1000",
    "gText_Iron_1000",
    "gText_Carbos_1000",
    "gText_Calcium_1000",
    "gText_Zinc_1000",
    "gText_HpUp_1000",
    "gText_PpUp_3000",
    "gOtherText_Exit",
];

/// One list's rows and the window it draws them in: `shown` rows at a time,
/// the window at tile `(x, y)`, `w` tiles wide (`None` = the ROM computes it
/// from the widest row) and `h` tiles tall — `Task_CreateScriptListMenu`'s
/// `data[0..6]` (`src/field_specials.c:1174-1255`).
pub struct ListSpec {
    pub rows: &'static [&'static str],
    pub shown: usize,
    pub x: i32,
    pub y: i32,
    pub w: Option<i32>,
    pub h: i32,
}

/// `0x7F`: the answer a B press leaves in `gSpecialVar_Result`
/// (`Task_ListMenuHandleInput`, `:1384`).
pub const ANSWER_CANCEL: u16 = 0x7F;

/// A row's own two halves. The ROM's powder rows carry the price in the same
/// string — `gText_Energypowder_50` is
/// `"ENERGYPOWDER{CLEAR_TO 0x74}{FONT_SMALL}50"` — so the printer wipes to the
/// window's right and switches to the small font for it. The port's printer
/// has no `CLEAR_TO`, so the row is split and the price right-aligned by the
/// drawer (M726).
pub fn split_row(label: &str) -> (&str, Option<&str>) {
    let Some(cut) = label.find("{CLEAR_TO") else {
        return (label, None);
    };
    let name = &label[..cut];
    // Skip the code and its argument, then the `{FONT_SMALL}` switch.
    let rest = &label[cut..];
    let Some(close) = rest.find('}') else {
        return (name, None);
    };
    let price = rest[close + 1..].trim_start_matches("{FONT_SMALL}");
    (name, (!price.is_empty()).then_some(price))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_badge_list_carries_nine_rows() {
        let (list, shown) = rows(LISTMENU_BADGES).expect("the badge list");
        assert_eq!(list.len(), 9, "eight badges + EXIT");
        assert_eq!(shown, 4);
        assert_eq!(list[0], "gText_BoulderBadge");
        assert_eq!(list[8], "gOtherText_Exit", "the cancel row");
        assert!(rows(99).is_none(), "an unknown id builds no list");
        let spec = spec(LISTMENU_BADGES).unwrap();
        assert_eq!((spec.x, spec.y, spec.w, spec.h), (1, 1, None, 7));
    }

    #[test]
    fn the_powder_list_sits_beside_the_amount_window() {
        let spec = spec(LISTMENU_BERRY_POWDER).expect("the powder list");
        assert_eq!(spec.rows.len(), 12, "eleven items + EXIT");
        assert_eq!(spec.shown, 7);
        assert_eq!((spec.x, spec.y, spec.w, spec.h), (16, 1, Some(17), 12));
        assert_eq!(spec.rows[0], "gText_Energypowder_50");
        assert_eq!(spec.rows[11], "gOtherText_Exit");
    }

    #[test]
    fn a_row_splits_into_its_name_and_its_price() {
        assert_eq!(split_row("ENERGYPOWDER"), ("ENERGYPOWDER", None));
        assert_eq!(
            split_row("ENERGYPOWDER{CLEAR_TO 0x74}{FONT_SMALL}50"),
            ("ENERGYPOWDER", Some("50"))
        );
        assert_eq!(
            split_row("PP UP{CLEAR_TO 0x65}{FONT_SMALL}3,000"),
            ("PP UP", Some("3,000"))
        );
        assert_eq!(split_row("EXIT"), ("EXIT", None));
    }
}
