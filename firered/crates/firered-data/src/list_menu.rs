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
    match id {
        LISTMENU_BADGES => Some((&BADGE_ROWS, BADGE_SHOWN)),
        _ => None,
    }
}

/// `0x7F`: the answer a B press leaves in `gSpecialVar_Result`
/// (`Task_ListMenuHandleInput`, `:1384`).
pub const ANSWER_CANCEL: u16 = 0x7F;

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
    }
}
