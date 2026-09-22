//! `GetInteractedMetatileScript` (src/field_control_avatar.c:515-599) — what the
//! map's own furniture says. Every interior in the game is built out of
//! metatiles whose *behavior* names an interaction: the bookshelf, the kitchen
//! counter, the dresser, the mart's shelves, the town's two sign boards. The
//! player presses A facing one and the dispatcher hands back a standard script
//! — nearly all of them `msgbox Text_…, MSGBOX_SIGN` (`data/scripts/
//! flavor_text.inc`), which is why the texts land in `text_lines` by label.
//!
//! Rows are `(behavior, north_only, signpost, text)`, extracted from the
//! dispatcher and its `MetatileBehavior_Is*` predicates
//! (`src/metatile_behavior.c`):
//!
//! * `behavior` — the `MB_*` id (`constants/metatile_behaviors.h`).
//! * `north_only` — the ROM's predicate also checks `DIR_NORTH` (the
//!   television and the two boards are read from the front only).
//! * `signpost` — the dispatcher calls `MsgSetSignpost()` for it, so the box
//!   is the grey plaque rather than the blue dialogue frame.
//! * `text` — the flavor script's own `Text_*` label.
//!
//! The five rows the dispatcher sends to real *scripts* rather than flavor
//! text (`MB_PC`, the cable-club monitors, the Trainer Tower monitor, the
//! questionnaire and the battle records) are not here: they open screens this
//! port has not built yet, and the field falls through as if the tile had no
//! interaction.  (`MB_PC` is the one exception since M884 — it is handled in
//! `game.rs`'s own interaction chain, which opens `PcMenu`.)

/// One behavior's flavor text.
pub struct MetatileText {
    pub behavior: u16,
    pub north_only: bool,
    pub signpost: bool,
    pub text: &'static str,
}

/// The flavor-text half of `GetInteractedMetatileScript`, in behavior order.
pub static METATILE_TEXTS: &[MetatileText] = &[
    MetatileText { behavior: 0x82, north_only: false, signpost: false, text: "Text_PokeMartShelf" },
    MetatileText { behavior: 0x86, north_only: true, signpost: false, text: "Text_PlayerFacingTVScreen" },
    MetatileText { behavior: 0x87, north_only: true, signpost: true, text: "Text_PokecenterSign" },
    MetatileText { behavior: 0x88, north_only: true, signpost: true, text: "Text_PokemartSign" },
    MetatileText { behavior: 0x89, north_only: false, signpost: false, text: "Text_DishesPlatesNeatlyLinedUp" },
    MetatileText { behavior: 0x8a, north_only: false, signpost: false, text: "Text_Kitchen" },
    MetatileText { behavior: 0x8b, north_only: false, signpost: false, text: "Text_Dresser" },
    MetatileText { behavior: 0x8c, north_only: false, signpost: false, text: "Text_Snacks" },
    MetatileText { behavior: 0x90, north_only: false, signpost: false, text: "Text_Food" },
    MetatileText { behavior: 0x91, north_only: false, signpost: true, text: "Text_Indigo_UltimateGoal" },
    MetatileText { behavior: 0x92, north_only: false, signpost: true, text: "Text_Indigo_HighestAuthority" },
    MetatileText { behavior: 0x93, north_only: false, signpost: false, text: "Text_Blueprints" },
    MetatileText { behavior: 0x94, north_only: false, signpost: false, text: "Text_Painting" },
    MetatileText { behavior: 0x95, north_only: false, signpost: false, text: "Text_PowerPlantMachine" },
    MetatileText { behavior: 0x96, north_only: false, signpost: false, text: "Text_Telephone" },
    MetatileText { behavior: 0x97, north_only: false, signpost: false, text: "Text_Computer" },
    MetatileText { behavior: 0x98, north_only: false, signpost: false, text: "Text_AdvertisingPoster" },
    MetatileText { behavior: 0x99, north_only: false, signpost: false, text: "Text_TastyFood" },
    MetatileText { behavior: 0x9a, north_only: false, signpost: false, text: "Text_TrashBin" },
    MetatileText { behavior: 0x9b, north_only: false, signpost: false, text: "Text_Cup" },
    MetatileText { behavior: 0x9e, north_only: false, signpost: false, text: "Text_PolishedWindow" },
    MetatileText { behavior: 0x9f, north_only: false, signpost: false, text: "Text_NeatlyLinedUpTools" },
    MetatileText { behavior: 0xa0, north_only: false, signpost: false, text: "Text_ImpressiveMachine" },
    MetatileText { behavior: 0xa1, north_only: false, signpost: false, text: "Text_VideoGame" },
    MetatileText { behavior: 0xa2, north_only: false, signpost: false, text: "Text_Burglary" },
];

/// The row for `behavior`, if the player may read it from where he stands.
pub fn for_behavior(behavior: u16, facing_north: bool) -> Option<&'static MetatileText> {
    METATILE_TEXTS
        .iter()
        .find(|t| t.behavior == behavior && (!t.north_only || facing_north))
}
