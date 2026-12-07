//! The party screen (src/party_menu.c, PARTY_LAYOUT_SINGLE): the background
//! sheet and its 32x32 tilemap, the tilemaps each slot's box is blitted from,
//! and the layout tables the screen composes from.

pub mod objects;

/// The background sheet: 64 8x8 4bpp tiles, row-major (`bg.png`, built with
/// `-num_tiles 62`; the last two tiles are padding).
pub fn bg_tiles() -> &'static [u8] {
    crate::studio_ui_tiles::tiles("party").unwrap_or(include_bytes!("../../../assets/party_menu/bg_tiles.bin"))
}

/// The sheet's palette (`gPartyMenuBg_Pal`, 11 banks of 16 colours) as RGBA —
/// a tile pixel's visible colour is `pal[bank * 16 + nibble]`, with the bank
/// coming from the layer's own tilemap entry.
pub fn bg_pal() -> &'static [u8] {
    crate::studio_ui_tiles::palette("party").unwrap_or(include_bytes!("../../../assets/party_menu/bg_pal.bin"))
}

/// Bank count the ROM loads (BG_PLTT slots 0..10).
pub const BG_PAL_BANKS: usize = 11;

/// RGBA colour `index` of the party palette.
pub fn colour(index: usize) -> [u8; 3] {
    let p = bg_pal();
    let o = (index % (BG_PAL_BANKS * 16)) * 4;
    [p[o], p[o + 1], p[o + 2]]
}

/// The party background's 32x32 u16 tilemap (`bg.bin`, little-endian entries:
/// tile index, h/v flip bits, palette bank).
pub fn bg_map() -> &'static [u8] {
    crate::studio_ui_tiles::layout("party","bg_map").unwrap_or(include_bytes!("../../../assets/party_menu/bg_map.bin"))
}

/// The tilemap one box blits, `sSlotTilemap_*` (u8 tile indices into
/// `bg_tiles`, row-major).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SlotTilemap {
    /// 10x7: the left column's box (the "current" mon, with an HP bar).
    Main,
    /// 10x7: the same without the HP bar (eggs / descriptions).
    MainNoHp,
    /// 18x3: one list row.
    Wide,
    /// 18x3: the same without the HP bar.
    WideNoHp,
    /// 18x3: an empty slot.
    WideEmpty,
}

impl SlotTilemap {
    pub fn tiles(self) -> &'static [u8] {
        match self {
            SlotTilemap::Main => include_bytes!("../../../assets/party_menu/slot_main.bin"),
            SlotTilemap::MainNoHp => {
                include_bytes!("../../../assets/party_menu/slot_main_no_hp.bin")
            }
            SlotTilemap::Wide => include_bytes!("../../../assets/party_menu/slot_wide.bin"),
            SlotTilemap::WideNoHp => {
                include_bytes!("../../../assets/party_menu/slot_wide_no_hp.bin")
            }
            SlotTilemap::WideEmpty => {
                include_bytes!("../../../assets/party_menu/slot_wide_empty.bin")
            }
        }
    }

    /// (width, height) in tiles.
    pub fn size(self) -> (i32, i32) {
        match self {
            SlotTilemap::Main | SlotTilemap::MainNoHp => (10, 7),
            _ => (18, 3),
        }
    }
}

/// The box bank every slot uses by default (`PartyPaletteBufferCopy` copies
/// BG_PLTT bank 3 into every box's window palette; the special states — empty,
/// fainted, current selection — swap in banks 5/7 for the same slots).
pub const BOX_BANK: u8 = 3;

/// `sSinglePartyMenuWindowTemplate`, as (left, top, width, height) in tiles:
/// the left column's box, the five list rows, then the message window.
pub const WINDOWS: [(i32, i32, i32, i32); 7] = [
    (1, 3, 10, 7),
    (12, 1, 18, 3),
    (12, 4, 18, 3),
    (12, 7, 18, 3),
    (12, 10, 18, 3),
    (12, 13, 18, 3),
    (1, 15, 28, 4),
];

/// `sDoublePartyMenuWindowTemplate`: the two actives' boxes stack on the
/// left and four list rows sit on the right (a double battle uses this one —
/// `GetPartyLayoutFromBattleType`).
pub const WINDOWS_DOUBLE: [(i32, i32, i32, i32); 7] = [
    (1, 1, 10, 7),
    (1, 8, 10, 7),
    (12, 1, 18, 3),
    (12, 5, 18, 3),
    (12, 9, 18, 3),
    (12, 13, 18, 3),
    (1, 15, 28, 4),
];

/// A box window's pixel origin on screen.
pub fn window_origin(slot: usize) -> (i32, i32) {
    let (left, top, _, _) = WINDOWS[slot];
    (left * 8, top * 8)
}

/// `sPartyBoxInfoRects`, as (x, y, width, height) *within the box*: nickname,
/// level, gender, HP, max HP and the 48-px HP bar. The left column's box is
/// window 0, the list rows carry the right column's offsets.
pub const INFO_LEFT: [(i32, i32, i32, i32); 6] = [
    (24, 11, 40, 13),
    (32, 20, 32, 8),
    (64, 20, 8, 8),
    (38, 36, 24, 8),
    (53, 36, 24, 8),
    (24, 35, 48, 3),
];

pub const INFO_RIGHT: [(i32, i32, i32, i32); 6] = [
    (22, 3, 40, 13),
    (32, 12, 32, 8),
    (64, 12, 8, 8),
    (102, 12, 24, 8),
    (117, 12, 24, 8),
    (88, 10, 48, 3),
];

/// The info rects for a slot (window 0 is the left column's box).
pub fn info_rects(slot: usize) -> &'static [(i32, i32, i32, i32); 6] {
    if slot == 0 {
        &INFO_LEFT
    } else {
        &INFO_RIGHT
    }
}

/// `sPartyMenuSpriteCoords[PARTY_LAYOUT_SINGLE]`: per slot the mon icon, the
/// held-item mark, the status mark and the pokeball mark, each (x, y).
pub const SPRITE_COORDS: [[i32; 8]; 6] = [
    [16, 40, 20, 50, 56, 52, 16, 34],
    [104, 18, 108, 28, 144, 27, 102, 25],
    [104, 42, 108, 52, 144, 51, 102, 49],
    [104, 66, 108, 76, 144, 75, 102, 73],
    [104, 90, 108, 100, 144, 99, 102, 97],
    [104, 114, 108, 124, 144, 123, 102, 121],
];

/// `sPartyMenuSpriteCoords[PARTY_LAYOUT_DOUBLE]`: the two actives' icons in
/// the stacked left boxes, then the four rows.
pub const SPRITE_COORDS_DOUBLE: [[i32; 8]; 6] = [
    [16, 24, 20, 34, 56, 36, 16, 18],
    [16, 80, 20, 90, 56, 92, 16, 74],
    [104, 18, 108, 28, 144, 27, 102, 25],
    [104, 50, 108, 60, 144, 59, 102, 57],
    [104, 82, 108, 92, 144, 91, 102, 89],
    [104, 114, 108, 124, 144, 123, 102, 121],
];

/// The layout the screen composes (`GetPartyLayoutFromBattleType`: a single
/// battle uses the one-column sheet, a double battle the stacked one).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layout {
    Single,
    Double,
}

impl Layout {
    pub fn windows(self) -> &'static [(i32, i32, i32, i32); 7] {
        match self {
            Layout::Single => &WINDOWS,
            Layout::Double => &WINDOWS_DOUBLE,
        }
    }

    /// A box window's pixel origin on screen.
    pub fn window_origin(self, slot: usize) -> (i32, i32) {
        let (left, top, _, _) = self.windows()[slot];
        (left * 8, top * 8)
    }

    /// Whether a slot's box is one of the left column's two (`INFO_LEFT`);
    /// the rest are list rows (`INFO_RIGHT`).
    pub fn is_left_column(self, slot: usize) -> bool {
        match self {
            Layout::Single => slot == 0,
            Layout::Double => slot < 2,
        }
    }

    /// The info rects for a slot within its box.
    pub fn info_rects(self, slot: usize) -> &'static [(i32, i32, i32, i32); 6] {
        if self.is_left_column(slot) {
            &INFO_LEFT
        } else {
            &INFO_RIGHT
        }
    }

    /// The sprite-carrying positions (icon, held item, status, pokeball).
    pub fn sprite_coords(self, slot: usize) -> [i32; 8] {
        match self {
            Layout::Single => SPRITE_COORDS[slot],
            Layout::Double => SPRITE_COORDS_DOUBLE[slot],
        }
    }

    /// The slot tilemap a box blits (the left column's boxes are the big
    /// `SlotTilemap::Main`, the rows the wide one).
    pub fn slot_tilemap(self, slot: usize) -> SlotTilemap {
        if self.is_left_column(slot) {
            SlotTilemap::Main
        } else {
            SlotTilemap::Wide
        }
    }
}

/// What a box's palette shows: `LoadPartyBoxPalette` swaps the window
/// palette's slots 1/4/5/6/7/8 between banks — bank 3 by default (and for an
/// empty slot), bank 5 for a fainted mon, bank 6 for the mon an action is
/// being picked for, bank 7 for the slot the cursor is on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BoxState {
    Normal,
    Empty,
    Fainted,
    SelectedForAction,
    CurrentSelection,
}

impl BoxState {
    /// The palette bank a tile nibble reads in this state (only the slots the
    /// ROM actually swaps move off bank 3).
    pub fn bank_of(self, nibble: u8) -> u8 {
        let (bank_a, bank_b) = match self {
            BoxState::Normal | BoxState::Empty => return BOX_BANK,
            BoxState::Fainted => (5, 5),
            BoxState::SelectedForAction => (6, 6),
            BoxState::CurrentSelection => (7, 6),
        };
        match nibble {
            4 | 5 | 6 => bank_a,
            1 | 7 | 8 => bank_b,
            _ => BOX_BANK,
        }
    }
}

/// The ball mark: two 32x32 frames (`sSpriteAnimTable_MenuPokeball` — closed
/// then open; the cursor's slot shows the open one).
pub fn pokeball() -> &'static [u8] {
    if let Some(art)=crate::studio_ui_art::sheet("party_ball"){return art}
    include_bytes!("../../../assets/party_menu/pokeball.bin")
}

pub const POKEBALL_W: i32 = 32;
pub const POKEBALL_H: i32 = 32;

/// The held-item mark: two 8x8 frames.
pub fn hold_icons() -> &'static [u8] {
    if let Some(art)=crate::studio_ui_art::sheet("held_item"){return art}
    include_bytes!("../../../assets/party_menu/hold_icons.bin")
}

pub const HOLD_ICON_W: i32 = 8;
pub const HOLD_ICON_H: i32 = 8;

/// The ailment icons: eight 32x8 frames, `sSpriteTemplate_StatusCondition`'s
/// order — poison, paralysis, sleep, freeze, burn, pokerus, faint, blank.
/// `UpdatePartyMonAilmentGfx` starts frame `status - 1`.
pub fn status_icons() -> &'static [u8] {
    if let Some(art)=crate::studio_ui_art::sheet("status"){return art}
    include_bytes!("../../../assets/party_menu/status_icons.bin")
}

pub const STATUS_ICON_W: i32 = 32;
pub const STATUS_ICON_H: i32 = 8;

/// The gender symbol's colours: `sGenderPalOffsets {11, 12}` filled from
/// `sGenderMalePalIds {59, 60}` / `sGenderFemalePalIds {75, 76}` — the glyph
/// and its shadow (`sFontColorTable[2]`'s DYNAMIC_COLOR_2/3).
pub fn gender_colours(female: bool) -> ([u8; 3], [u8; 3]) {
    if female {
        (colour(75), colour(76))
    } else {
        (colour(59), colour(60))
    }
}

/// The party window's own line (`PARTY_MSG_CHOOSE_MON`, swapped by
/// `ShouldUseChooseMonText`): with more than one usable mon (or when a mon
/// must be sent out) it asks for a choice; otherwise it spells out that
/// CANCEL is there too.
pub fn choose_mon_message(alive_or_egg: usize, send_out: bool) -> &'static str {
    if send_out || alive_or_egg > 1 {
        "Choose a POKéMON."
    } else {
        "Choose POKéMON or CANCEL."
    }
}

/// The item's target prompt (`PARTY_MSG_USE_ON_WHICH_MON`, party_menu.c:4232)
/// — `gText_UseOnWhichPokemon`, src/strings.c:312. The in-battle bag prints
/// it over the doubles layout whenever a `ITEM_TYPE_PARTY_MENU` row is used
/// (`BattleUseFunc_Medicine` → `ItemUse_SwitchToPartyMenuInBattle` →
/// `EnterPartyFromItemMenuInBattle`, item_use.c:788-800, party_menu.c:5868).
pub const USE_ON_WHICH_MON: &str = "Use on which POKéMON?";

/// The action window's message (`gText_DoWhatWithPokemon`, src/strings.c:314:
/// "Do what with this {PKMN}?"). The ROM prints the charmap's PK+MN ligature
/// (charmap.txt:51) as one glyph; this port spells {PKMN} out like its other
/// {PKMN} texts, so the line runs four pixels into the window's clip
/// (docs/regression-m452).
pub const DO_WHAT_WITH_MON: &str = "Do what with this PKMN?";

/// The moves the ROM lists as field actions (`sFieldMoves`, src/data/
/// party_menu.h:1156 — the cursor table's own order); a mon's rows come out
/// in *move-slot* order, which is the order `SetPartyMonFieldSelectionActions`
/// walks them in.
pub const FIELD_MOVES: [&str; 12] = [
    "FLASH",
    "CUT",
    "FLY",
    "STRENGTH",
    "SURF",
    "ROCK_SMASH",
    "WATERFALL",
    "TELEPORT",
    "DIG",
    "MILK_DRINK",
    "SOFT_BOILED",
    "SWEET_SCENT",
];

/// A field move's index in [`FIELD_MOVES`] — the ROM's own `fieldMove`
/// (`sPartyMenuInternal->actions[…] - CURSOR_OPTION_FIELD_MOVES`).
pub fn field_move_index(name: &str) -> Option<usize> {
    FIELD_MOVES.iter().position(|m| *m == name)
}

/// "All field moves before WATERFALL are HMs" (`CursorCB_FieldMove`,
/// src/party_menu.c:3924): the seven whose use is gated on a badge —
/// `FLAG_BADGE01_GET + fieldMove`.
pub const HM_FIELD_MOVES: usize = 7;

/// The badge flag one of those seven wants (`CursorCB_FieldMove`,
/// src/party_menu.c:3924-3928): FLASH → BADGE01, CUT → BADGE02, FLY →
/// BADGE03, STRENGTH → BADGE04, SURF → BADGE05, ROCK SMASH → BADGE06,
/// WATERFALL → BADGE07.
pub fn field_move_badge(move_index: usize) -> Option<String> {
    (move_index < HM_FIELD_MOVES).then(|| format!("FLAG_BADGE{:02}_GET", move_index + 1))
}

/// `gText_CantUseUntilNewBadge` (src/strings.c:262) — the line a field move
/// prints while its badge is missing. The ROM appends `{PAUSE_UNTIL_PRESS}`;
/// the port's party page waits for the button the same way.
pub const CANT_USE_UNTIL_BADGE: &str = "This can't be used until a new\nBADGE is obtained.";

/// `PARTY_MSG_NOTHING_TO_CUT` → `gText_NothingToCut` (src/strings.c:315):
/// CUT's own "no tree in front" line.
pub const NOTHING_TO_CUT: &str = "There's nothing to CUT.";

/// `PARTY_MSG_CANT_USE_HERE` → `gText_CantUseHere` (src/strings.c:318): what
/// the other field moves print when their own setup refuses
/// (`sFieldMoveCursorCallbacks`, src/data/party_menu.h:1168-1182).
pub const CANT_USE_HERE: &str = "Can't use that here.";

/// `PARTY_MSG_ALREADY_IN_USE` → `gText_InUseAlready_PM` (src/strings.c:334):
/// FLASH's own line when `FLAG_SYS_FLASH_ACTIVE` is already up
/// (`DisplayCantUseFlashMessage`, src/party_menu.c:4047-4053).
pub const ALREADY_IN_USE: &str = "This is in use already.";

/// `sFieldMoveDescriptionTable` (src/data/party_menu.h:648-661) — the line the
/// party page shows in its own little window while the action list's cursor
/// sits on a field move (`ToggleFieldMoveDescriptionWindow`,
/// src/party_menu.c:2620-2646, called on every cursor move from
/// `Task_HandleSelectionMenuInput`, :3070-3077). Indexed by the move's
/// [`FIELD_MOVES`] position, exactly like the table.
pub const FIELD_MOVE_DESCRIPTIONS: [&str; 12] = [
    "Light up darkness.",        // gText_LightUpDarkness (strings.c:341)
    "Cut a tree or grass.",      // gText_CutATreeOrGrass
    "Fly to a known town.",      // gText_FlyToAKnownTown
    "Move heavy boulders.",      // gText_MoveHeavyBoulders
    "Travel on water.",          // gText_TravelOnWater (strings.c:349)
    "Shatter a cracked rock.",   // gText_ShatterACrackedRock
    "Climb a waterfall.",        // gText_ClimbAWaterfall
    "Return to a healing spot.", // gText_ReturnToAHealingSpot
    "Escape from here.",         // gText_EscapeFromHere
    "Share HP.",                 // gText_ShareHp (MILK DRINK)
    "Share HP.",                 // gText_ShareHp (SOFT BOILED)
    "Lure wild POKéMON.",        // gText_LureWildPokemon
];

/// The description of the field-move row labelled `label` — the ROM keys the
/// window on the *action* the cursor is on (`action - CURSOR_OPTION_FIELD_MOVES`
/// is the [`FIELD_MOVES`] index); the port's rows carry the move's own name,
/// which is the same thing.
pub fn field_move_description(label: &str) -> Option<&'static str> {
    field_move_index(label).map(|i| FIELD_MOVE_DESCRIPTIONS[i])
}

/// The description window (`sFieldMoveDescriptionWindowTemplate`, src/data/
/// party_menu.h:541-550: bg 2, tiles (0, 13), 18 x 3, palette 12) as
/// (left, top, width, height) in pixels — the help band's own art drawn 144
/// wide and 24 tall at the page's left edge.
pub const DESC_WINDOW: (i32, i32, i32, i32) = (0, 104, 144, 24);

/// The description text's offset inside that window (`AddTextPrinterParameterized4(
/// …, 3, 6, …)`, src/party_menu.c:2641) — drawn in `sFontColorTable[5]`'s
/// colours, which is white ink over the band's grey shadow.
pub const DESC_TEXT: (i32, i32) = (3, 6);


/// `PARTY_MSG_CANT_SURF_HERE` → `gText_CantSurfHere` (src/strings.c:316):
/// SURF's own last fallback (`DisplayCantUseSurfMessage`,
/// src/party_menu.c:4079-4096).
pub const CANT_SURF_HERE: &str = "No SURFING here!";

/// `PARTY_MSG_ALREADY_SURFING` → `gText_AlreadySurfing` (src/strings.c:317):
/// `DisplayCantUseSurfMessage`'s first branch — the player already is on the
/// water (`TestPlayerAvatarFlags(PLAYER_AVATAR_FLAG_SURFING)`).
pub const ALREADY_SURFING: &str = "You're already SURFING.";

/// `PARTY_MSG_CURRENT_TOO_FAST` → `gText_CurrentIsTooFast` (src/strings.c:328):
/// the tile in front is `MB_FAST_WATER` — a current, which SURF refuses.
pub const CURRENT_TOO_FAST: &str = "The current is much too fast!";

/// `PARTY_MSG_ENJOY_CYCLING` → `gText_EnjoyCycling` (src/strings.c:333): the
/// cycling road's own line (Route 17 / Route 18, `DisplayCantUseSurfMessage`).
pub const ENJOY_CYCLING: &str = "Let's enjoy cycling!";

/// `gText_ReturnToHealingSpot` (src/strings.c:360, TELEPORT's ask) with the
/// place filled in — the ROM's `{STR_VAR_1}` is the heal spot's region-map
/// section name (`GetMapNameGeneric(gStringVar1, mapHeader->regionMapSectionId)`,
/// src/party_menu.c:3943-3947).
pub fn teleport_question(place: &str) -> String {
    format!("Want to return to the healing spot\nused last in {place}?")
}

/// `gText_EscapeFromHereAndReturnTo` (src/strings.c:359) — DIG's own ask.
pub fn dig_question(place: &str) -> String {
    format!("Want to escape from here and return\nto {place}?")
}

/// `PARTY_MSG_NOT_ENOUGH_HP` → `gText_NotEnoughHp` (src/strings.c:324):
/// SOFTBOILED / MILK DRINK refuse with it while the *user* is at or below a
/// fifth of its own HP (`SetUpFieldMove_SoftBoiled`,
/// src/fldeff_softboiled.c:16-24).
pub const NOT_ENOUGH_HP: &str = "Not enough HP\u{2025}";

/// `gText_CantBeUsedOnPkmn` (src/strings.c:255): the member chosen for
/// SOFTBOILED / MILK DRINK is fainted, is the user itself, or is already at
/// full HP (`Task_TryUseSoftboiledOnPartyMon`, src/fldeff_softboiled.c:36-63).
pub const CANT_BE_USED_ON_POKEMON: &str = "This can't be used on\nthat POKéMON.";

/// `gText_PkmnHPRestoredByVar2` (src/strings.c:287) with `{STR_VAR_1}` and
/// `{STR_VAR_2}` filled in: what the party page prints after a successful
/// SOFTBOILED / MILK DRINK (`Task_DisplayHPRestoredMessage`,
/// src/fldeff_softboiled.c:65-73).
pub fn hp_restored_message(nickname: &str, points: u16) -> String {
    format!("{nickname}'s HP was restored\nby {points} point(s).")
}

/// The action window's content rect as (left, top, width, height) in pixels
/// for `rows` actions (`DisplaySelectionWindow`: the (19, 19 - 2n) window of
/// 10 x 2n tiles on BG2).
pub fn action_window_rect(rows: usize) -> (i32, i32, i32, i32) {
    let rows = rows as i32;
    (19 * 8, (19 - rows * 2) * 8, 10 * 8, rows * 2 * 8)
}

/// The "Do what with this POKéMON?" window (`sDoWhatWithMonMsgWindowTemplate`:
/// bg 2, tiles (1, 17), 16 x 2) as (left, top, width, height) in pixels.
pub const DO_WHAT_WINDOW: (i32, i32, i32, i32) = (8, 136, 128, 16);

/// The move chooser's own window (`sMoveSelectWindowTemplate`, src/data/
/// party_menu.h:497: bg 2, tiles (18, 11), 11 x 8) as (left, top, width,
/// height) in pixels. `ShowMoveSelectWindow` (party_menu.c:4548-4571) prints
/// the mon's four move names in it, sixteen pixels a row, and the cursor
/// walks the non-empty ones.
pub const MOVE_SELECT_WINDOW: (i32, i32, i32, i32) = (18 * 8, 11 * 8, 11 * 8, 8 * 8);

/// The message that window comes with (`PARTY_MSG_RESTORE_WHICH_MOVE` →
/// `gText_RestoreWhichMove`, src/strings.c:319; its window is
/// `sWhichMoveMsgWindowTemplate` at (1, 17) 15x2).
pub const RESTORE_WHICH_MOVE: &str = "Restore which move?";

/// `PARTY_MSG_BOOST_PP_WHICH_MOVE` (`ItemUseCB_PPUp`, party_menu.c:4718-4724)
/// — the PP UP / PP MAX prompt.
pub const BOOST_PP_WHICH_MOVE: &str = "Boost which move's PP?";

/// The CANCEL button's own ball (`CreatePokeballButtonSprite(198, 148)`).
pub const CANCEL_BALL: (i32, i32) = (198, 148);

/// The CANCEL button's window (`sCancelButtonWindowTemplate`) as
/// (left, top, width, height) in tiles, and the tilemap it blits.
pub const CANCEL_WINDOW: (i32, i32, i32, i32) = (24, 17, 6, 2);
/// The cancel button's 7x2 tilemap (`sCancelButton_Tilemap`).
pub fn cancel_button_tiles() -> &'static [u8] {
    include_bytes!("../../../assets/party_menu/cancel_button.bin")
}

pub fn confirm_button_tiles() -> &'static [u8] {
    include_bytes!("../../../assets/party_menu/confirm_button.bin")
}

pub fn small_pokeball() -> &'static [u8] {
    include_bytes!("../../../assets/party_menu/pokeball_small.bin")
}

/// The HP bar's three rows (`DisplayPartyPokemonHPBar`): the filled part's
/// *single top row* takes the second id of the pair (palette offset 10) and
/// the two rows under it the first (offset 9) — so the top row is the darker
/// shade; the empty part is palette offset 0x0D on top and 0x02 below. The
/// returned tuple is (top, lower, empty top, empty lower).
pub fn hp_bar_colours(hp: u16, max_hp: u16) -> ([u8; 3], [u8; 3], [u8; 3], [u8; 3]) {
    let hp32 = u32::from(hp);
    let max32 = u32::from(max_hp);
    let (lower, top) = if max32 > 0 && hp32 * 2 > max32 {
        (colour(57), colour(58)) // green
    } else if max32 > 0 && hp32 * 5 > max32 {
        (colour(73), colour(74)) // yellow
    } else {
        (colour(89), colour(90)) // red
    };
    let empty_top = colour(BOX_BANK as usize * 16 + 13);
    let empty_lo = colour(BOX_BANK as usize * 16 + 2);
    (top, lower, empty_top, empty_lo)
}

/// The box text's colours: `sFontColorTable[0]` = {transparent, LIGHT_GRAY,
/// DARK_GRAY} mapped into the box's own bank — white ink with a grey shadow.
pub fn box_ink() -> ([u8; 3], [u8; 3]) {
    let bank = BOX_BANK as usize * 16;
    (colour(bank + 3), colour(bank + 2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sheet_and_its_tilemaps_are_the_roms() {
        // 64 tiles of 64 pixels, and the 11-bank palette.
        assert_eq!(bg_tiles().len(), 64 * 64);
        assert_eq!(bg_pal().len(), BG_PAL_BANKS * 16 * 4);
        // The 32x32 map's entries stay inside the sheet.
        assert_eq!(bg_map().len(), 32 * 32 * 2);
        let tiles = (0..bg_map().len() / 2)
            .map(|i| u16::from_le_bytes([bg_map()[i * 2], bg_map()[i * 2 + 1]]) & 0x3FF)
            .max()
            .unwrap();
        assert!(tiles as usize <= 61, "map indexes tile {tiles}");
        // The slot tilemaps are the sizes the templates blit.
        for (kind, (w, h)) in [
            (SlotTilemap::Main, (10, 7)),
            (SlotTilemap::MainNoHp, (10, 7)),
            (SlotTilemap::Wide, (18, 3)),
            (SlotTilemap::WideNoHp, (18, 3)),
            (SlotTilemap::WideEmpty, (18, 3)),
        ] {
            assert_eq!(kind.size(), (w, h));
            assert_eq!(kind.tiles().len(), (w * h) as usize);
            assert!(
                kind.tiles().iter().all(|&t| t <= 61),
                "{kind:?} indexes past the sheet"
            );
        }
    }

    #[test]
    fn the_boxes_banks_carry_the_measured_colours() {
        // Bank 3 is the default box palette: slot 3 white ink, slot 2 grey
        // shadow, and the HP bar's own ids land on banks 3/4/5.
        let (ink, shadow) = box_ink();
        assert_eq!(ink, [255, 255, 255]);
        assert_eq!(shadow, [115, 115, 115]);
        let (top, lower, empty_top, empty_lo) = hp_bar_colours(50, 50);
        assert_eq!(top, [90, 213, 131], "green bar's darker top row");
        assert_eq!(lower, [115, 255, 172], "green bar's bright lower rows");
        assert_eq!(empty_top, [82, 82, 82], "the empty bar's top row");
        assert_eq!(empty_lo, [115, 115, 115], "the empty bar's lower rows");
        let (top, lower, ..) = hp_bar_colours(15, 50);
        assert_eq!((top, lower), ([205, 172, 8], [255, 230, 57]), "yellow");
        let (top, lower, ..) = hp_bar_colours(5, 50);
        assert_eq!((top, lower), ([197, 57, 0], [255, 115, 49]), "red");
    }

    #[test]
    fn the_choose_mon_message_follows_should_use_choose_mon_text() {
        // ShouldUseChooseMonText: more than one usable mon (or a send-out)
        // asks for a choice; otherwise the window names CANCEL too.
        assert_eq!(choose_mon_message(2, false), "Choose a POKéMON.");
        assert_eq!(choose_mon_message(1, false), "Choose POKéMON or CANCEL.");
        assert_eq!(choose_mon_message(0, false), "Choose POKéMON or CANCEL.");
        assert_eq!(choose_mon_message(1, true), "Choose a POKéMON.");
    }

    #[test]
    fn the_layout_matches_the_window_templates() {
        assert_eq!(Layout::Single.window_origin(0), (8, 24), "the left column's box");
        assert_eq!(Layout::Single.window_origin(1), (96, 8), "the first list row");
        assert_eq!(Layout::Single.window_origin(5), (96, 104), "the last list row");
        assert_eq!(Layout::Single.window_origin(6), (8, 120), "the message window");
        assert_eq!(Layout::Single.info_rects(0)[5], (24, 35, 48, 3), "left HP bar");
        assert_eq!(Layout::Single.info_rects(3)[5], (88, 10, 48, 3), "row HP bar");
        // The double layout stacks the two actives' boxes and keeps four rows
        // (GetPartyLayoutFromBattleType: a double battle uses this one).
        assert_eq!(Layout::Double.window_origin(0), (8, 8), "the first active's box");
        assert_eq!(Layout::Double.window_origin(1), (8, 64), "the second active's box");
        assert_eq!(Layout::Double.window_origin(2), (96, 8), "the first bench row");
        assert_eq!(Layout::Double.window_origin(5), (96, 104), "the last bench row");
        assert!(Layout::Double.is_left_column(1), "slot 1 is the second box");
        assert!(!Layout::Double.is_left_column(2), "slot 2 is a row");
        assert_eq!(Layout::Double.sprite_coords(1)[0..2], [16, 80], "second box icon");
        assert_eq!(SPRITE_COORDS[0][0..2], [16, 40], "the current mon's icon");
        assert_eq!(SPRITE_COORDS[1][0..2], [104, 18], "the first row's icon");
    }
}
