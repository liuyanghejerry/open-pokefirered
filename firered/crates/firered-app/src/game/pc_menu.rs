//! PC state, selector data and shared state transitions.
use super::*;

/// Pokémon Center PC terminal: root + two pages (boxed monsters, item
/// storage). A deposits / withdraws; B backs out.
/// The PC storage screen's own turn-on (M654), frame for frame from the ROM
/// (docs/regression-m653): `Task_PCMainMenu`'s `FadeScreen(FADE_TO_BLACK, 0)`
/// dims the root menu over 16 frames, `Task_InitPokeStorage`'s loaders hold
/// the screen black for 28 (`ResetForPokeStorage`, the window/tile/box loads
/// and `BlendPalettes(PALETTES_ALL, 16, RGB_BLACK)`), and
/// `Task_PCScreenEffect_TurnOn`'s ten-frame CRT sweep opens the window over
/// it: five frames of a beam growing 20 px each way, one black frame while
/// the palettes swap, then four frames of the window opening 20 rows at a
/// time. The box page and its cursor arrive together on the last frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum PcEnter {
    FadeOut(u32),
    Load(u32),
    Crt(u32),
}

/// The storage screen's own turn-off (M654): `Task_OnBPressed` asks
/// 「Continue BOX?」 first (**YES keeps the boxes up, NO leaves** —
/// pokemon_storage_system_tasks.c), then `SE_PC_OFF` +
/// `BeginPCScreenEffect_TurnOff(20, 0, 1)` runs the CRT sweep backwards — four
/// frames of the window closing 20 rows a side, seven of the beam closing
/// 20 px a side (the ROM's own argument bug makes both directions 20,
/// src/pc_screen_effect.c:40) — a 26-frame black while `CB2_ExitPokeStorage`
/// reloads the field, and a fade back in. The ROM's frame is the **PC root
/// menu** again, not the overworld (`FieldTask_ReturnToPcMenu`); its own
/// frames add a 35-frame stall in the middle of the fade that the report
/// says not to copy (docs/regression-m653 §2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum PcExit {
    /// The window closing 20 rows a side: 121, 81, 41 and 1 row left.
    TurnOffV(u32),
    /// The beam closing 20 px a side, over black.
    TurnOffH(u32),
    /// `CB2_ExitPokeStorage`'s reload.
    Load(u32),
    /// The root menu fading back in, `y` 16 → 0 two every other frame.
    Fade(u32),
}

/// The three lengths above, in frames.
pub(super) const PC_FADE_OUT_FRAMES: u32 = 16;
pub(super) const PC_LOAD_FRAMES: u32 = 28;
pub(super) const PC_CRT_FRAMES: u32 = 10;
/// `BeginPCScreenEffect_TurnOff(20, 0, 1)`'s own two sweeps, and the black the
/// field's reload holds until the root menu fades back in.
pub(super) const PC_TURN_OFF_V_FRAMES: u32 = 4;
pub(super) const PC_TURN_OFF_H_FRAMES: u32 = 7;
pub(super) const PC_EXIT_LOAD_FRAMES: u32 = 26;
pub(super) const PC_EXIT_FADE_FRAMES: u32 = 16;

/// The row-80 beam, `half` px each side of the centre: the CRT sweeps' own
/// light line (`pc_screen_effect.c`'s two-pixel-high beam).
pub(super) fn pc_crt_beam(fb: &mut FrameBuffer, half: i32) {
    fb.clear(Rgba::BLACK);
    for x in (120 - half).max(0)..(120 + half).min(SCREEN_W as i32) {
        fb.set_pixel(x as u32, 80, Rgba::rgb(0xF8, 0xF8, 0xF8));
        fb.set_pixel(x as u32, 81, Rgba::rgb(0x58, 0x58, 0x58));
    }
}

/// Black out everything the row window does not cover (rows 80 ± `half`).
pub(super) fn pc_black_outside_rows(fb: &mut FrameBuffer, half: i32) {
    for y in 0..SCREEN_H as i32 {
        if y < 80 - half || y > 80 + half {
            for x in 0..SCREEN_W {
                fb.set_pixel(x as u32, y as u32, Rgba::BLACK);
            }
        }
    }
}

/// `Task_PCScreenEffect_TurnOn`'s window: `k` counts the sweep's own frames.
pub(super) fn pc_crt_window(fb: &mut FrameBuffer, k: u32) {
    if k < 5 {
        // The beam: a light line on the row-80 pair, `20 * (k + 1)` px each
        // side of centre (the ROM's 1-2 px bright line, mean 0.3 → 1.3).
        pc_crt_beam(fb, 20 * (k as i32 + 1));
        return;
    }
    if k == 5 {
        // The palettes swap under this one (the ROM's own black frame).
        fb.clear(Rgba::BLACK);
        return;
    }
    // Rows 80 ± 20 * (k - 5): 41, 81, 121 and then the whole screen.
    pc_black_outside_rows(fb, 20 * (k as i32 - 5));
}

/// What the field terminal runs once its `msgbox` pages are through (M891) —
/// the script's own next beat after each `waitbuttonpress`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum PcAfter {
    /// `EventScript_PCMainMenu`'s `special CreatePCMenu`: M890's selector.
    Selector,
    /// `EventScript_AccessPokemonStorage`'s `special
    /// ShowPokemonStorageSystemPC`: M889's root menu.
    StorageMenu,
    /// `EventScript_AccessPlayersPC`'s `special PlayerPC`: M883's menu.
    PlayerPc,
}

pub(crate) struct PcMenu {
    pub(super) page: u8,
    /// The machine this terminal is (M889) — which root menu page 0 draws.
    /// The field terminal's own selector switches it: its second row opens
    /// the *player* PC's menu (M890).
    pub(super) kind: PcKind,
    /// `CreatePCMenu`'s selector is up (M890): the field terminal's first
    /// screen, and the one every screen it opens comes back to
    /// (`EventScript_PCMainMenu` loops).
    pub(super) selecting: bool,
    /// HOF's waitstate resumes only when the rebuilt selector is answered.
    pub(super) hof_return_wait: bool,
    /// The page-0 menu under the field terminal is the *player* PC's (the
    /// selector's second row): its own close goes back to the selector
    /// instead of ending the terminal (`EventScript_AccessPlayersPC`'s
    /// `goto EventScript_PCMainMenu`).
    pub(super) nested: bool,
    /// `sPreviousBoxOption` (src/pokemon_storage_system_menu.c:18): the root
    /// menu's own row, held while the boxes are up — `FieldTask_ReturnToPcMenu`
    /// (:362-370) hands it back as the cursor when the storage screen closes.
    pub(super) box_option: usize,
    /// The field terminal's `msgbox` pages (M891), the first one up: each is a
    /// `Std_MsgboxDefault` of `EventScript_PC`'s chain — `message` +
    /// `waitmessage` + `waitbuttonpress` — so A *or* B takes it down and the
    /// next beat runs.  `EventScript_PC`:4's boot line is the first, the
    /// "Accessed…" ones follow a row.
    pub(super) msgs: Vec<String>,
    /// What runs when `msgs` runs out (`PcAfter`).
    pub(super) msg_after: PcAfter,
    /// The turn-on in flight (`M654`); `None` once the screen is up.
    pub(super) enter: Option<PcEnter>,
    /// The turn-off in flight (`M654`); `None` when the screen is settled.
    pub(super) exit: Option<PcExit>,
    /// `Task_OnBPressed`'s 「Continue BOX?」 is up: `Some(row)` with row 0 =
    /// YES (stay), 1 = NO (leave).
    pub(super) leaving: Option<usize>,
    pub(super) cursor: usize,
    pub(super) message: String,
    /// START-toggled summary overlay (decomp INFO panel).
    pub(super) summary: bool,
    /// Normal original storage tasks (WITHDRAW / DEPOSIT / MOVE).
    pub(super) storage: Option<Box<crate::storage_core::StorageRuntime>>,
    /// Active free-text naming keyboard (SELECT on the storage page).
    pub(super) renaming: Option<NameEntry>,
    /// The item screen's WITHDRAW / GIVE / CANCEL submenu
    /// (`sItemPcSubmenuOptions`), when it is up.
    pub(super) submenu: Option<u8>,
    /// The item a GIVE is carrying to the party page.
    pub(super) give_item: Option<String>,
    /// The withdraw/deposit quantity prompt (`Task_ItemPcHandleWithdraw
    /// Multiple`): the item, its stack size and the number picked so far.
    pub(super) quantity: Option<(String, u16, u16)>,
    /// Frames since the screen opened — the scroll arrows' sine clock
    /// (`SpriteCallback_ScrollIndicatorArrow`).
    pub(super) frame: u32,
    /// Frames since the *storage* page came up (M886): the clock the ROM's
    /// `CB2_PokeStorage` runs — the BG3 plane's `ScrollBackground()` offset and
    /// the hand cursor's 30-frame bounce poses both hang off it.
    pub(super) storage_frame: u32,
    /// The item held in the SELECT move mode (`ItemPc_MoveItemModeInit`'s
    /// `data[1]`): the slot it came from, while the swap line is up.
    pub(super) move_mode: Option<usize>,
}

/// The terminal's own opening line (`PcMenu::new`): the screens that take the
/// ROM's backdrop (M885's storage page) leave it undrawn, its own message
/// window being empty there.
pub(super) const WELCOME_PC_LINE: &str = "Welcome to the POKéMON PC!";

/// `sMainMenuTexts` (src/pokemon_storage_system_menu.c:36-45): the storage
/// system's root menu — the five rows and the description each one prints in
/// the message box under it (src/strings.c:672-681).  The ROM reaches it
/// through `EventScript_PCMainMenu` → "SOMEONE'S PC" → `Task_PCMainMenu`;
/// this port's field terminal opens straight on it (M889).
pub(super) const PC_MAIN_MENU: [(&str, &str); 5] = [
    (
        "WITHDRAW POKéMON",
        "You can withdraw a POKéMON if you\nhave any in a BOX.",
    ),
    (
        "DEPOSIT POKéMON",
        "You can deposit your party\nPOKéMON in any BOX.",
    ),
    (
        "MOVE POKéMON",
        "You can move POKéMON that are\nstored in any BOX.",
    ),
    (
        "MOVE ITEMS",
        "You can move items held by any\nPOKéMON in a BOX or your party.",
    ),
    ("SEE YA!", "See you later!"),
];

/// Which machine a `PcMenu` is (M889).  The ROM's two terminals run different
/// roots: the field's `MB_PC` tile (`EventScript_PC`) ends on `Task_PCMainMenu`
/// — the storage system's five rows over the field — while the bedroom's own
/// PC (`BedroomPC`, `PalletTown_PlayersHouse_2F`) opens the player PC's
/// three-item menu, which this port still draws as M883's panel stand-in
/// (`POKéMON STORAGE` / `ITEM STORAGE` / `HEAL POKéMON` / `CLOSE`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum PcKind {
    Field,
    Bedroom,
}

/// The field terminal's selector rows (`CreatePCMenuWindow`,
/// src/script_menu.c:986-1034), in the order the ROM prints them at pen
/// x = the cursor's 8 px and y = 2 + 16i: row 0 is `gText_SomeoneSPc` or
/// `gText_BillSPc` (`FLAG_SYS_NOT_SOMEONES_PC`), row 1 the player's own name
/// (`gText_SPc` = "{PLAYER}'s PC" through `Menu_PrintFormatIntlPlayerName`,
/// menu2.c:495), then `gText_ProfOakSPc` if `FLAG_SYS_POKEDEX_GET`, then
/// `gText_HallOfFame_2` if `FLAG_SYS_GAME_CLEAR`, and `gText_LogOff` last.
/// The window is 13 tiles wide (14 with the dex — the `windowWidth` switch's
/// default arm) and two tiles per row.
pub(super) struct PcSelector {
    pub(super) rows: Vec<String>,
    pub(super) width: i32,
}

/// What `CreatePCMenuWindow` reads out of the save — the selector's own rows
/// and the width of its window (`PcMenu::draw` gets the screen's data through
/// its arguments, so the caller hands this in with them).
pub(super) fn pc_selector(game: &FireRedGame) -> PcSelector {
    PcSelector {
        rows: pc_selector_rows(game),
        width: pc_selector_width(game),
    }
}

pub(super) fn pc_selector_rows(game: &FireRedGame) -> Vec<String> {
    let mut rows = Vec::new();
    rows.push(if game.has_flag("FLAG_SYS_NOT_SOMEONES_PC") {
        "BILL'S PC".to_string()
    } else {
        "SOMEONE'S PC".to_string()
    });
    rows.push(format!("{}'s PC", game.player_name));
    if game.has_flag("FLAG_SYS_POKEDEX_GET") || game.has_flag("FLAG_SYS_GAME_CLEAR") {
        rows.push("PROF. OAK's PC".to_string());
    }
    if game.has_flag("FLAG_SYS_GAME_CLEAR") {
        rows.push("HALL OF FAME".to_string());
    }
    rows.push("LOG OFF".to_string());
    rows
}

/// The selector's window width in tiles: `CreatePCMenuWindow`'s switch over
/// `GetStringTilesWide(gText_SPc)` takes the `default` arm for this port's
/// strings, which is 14 with `FLAG_SYS_POKEDEX_GET` and 13 without.
pub(super) fn pc_selector_width(game: &FireRedGame) -> i32 {
    if game.has_flag("FLAG_SYS_POKEDEX_GET") {
        14
    } else {
        13
    }
}

/// `ScriptMenu_DisplayPCStartupPrompt` / `EventScript_PCMainMenu`'s
/// `message Text_AccessWhichPC` (data/text/pc.inc:6): the prompt the selector
/// keeps up in the field's message window while its rows take the input.
pub(super) const PC_SELECT_PROMPT: &str = "Which PC should be accessed?";

impl PcMenu {
    pub(super) fn new(kind: PcKind) -> Self {
        Self {
            page: 0,
            kind,
            // The field terminal boots on `CreatePCMenu`'s selector (M890);
            // the bedroom's own machine keeps M883's menu.
            selecting: kind == PcKind::Field,
            hof_return_wait: false,
            nested: false,
            box_option: 0,
            msgs: Vec::new(),
            msg_after: PcAfter::Selector,
            enter: None,
            exit: None,
            leaving: None,
            cursor: 0,
            message: WELCOME_PC_LINE.into(),
            summary: false,
            storage: None,
            submenu: None,
            give_item: None,
            quantity: None,
            renaming: None,
            frame: 0,
            storage_frame: 0,
            move_mode: None,
        }
    }

    /// `MoveItemSlotInList` (item_menu.c:967): lift `from` and insert it at
    /// `to`, shifting the rest — moving *down* lands the item one slot above
    /// the target (`to--`), which is why dropping it on the slot below its own
    /// is a no-op the caller already guards.
    pub(super) fn move_slot(list: &mut firered_data::Bag, from: usize, to: usize) {
        if from == to || from >= list.slots.len() || to >= list.slots.len() {
            return;
        }
        let item = list.slots.remove(from);
        let at = if to > from { to - 1 } else { to };
        list.slots.insert(at.min(list.slots.len()), item);
    }

    /// Whether this frame is the field terminal's root menu *settled* on the
    /// running map (M889) — the one PC frame the world shows through, so the
    /// draw dispatch holds it back until the field has been drawn.  Its own
    /// turn-on and turn-off still take the whole frame.  M890's selector is
    /// the same kind of screen (it is `CreatePCMenu`'s own window over the
    /// field), so it rides the same rule.
    pub(super) fn over_the_field(&self) -> bool {
        matches!(self.page, 0 | 2)
            && self.enter.is_none()
            && self.exit.is_none()
    }

    /// The beat after the last `msgbox` page (M891) — the script's own next
    /// statement once `waitbuttonpress` lets it run on: another `EventScript_PC`
    /// message, `CreatePCMenu`, or one of the two `special`s a selector row
    /// starts.  (The selector's `waitstate` resumes here too: what it waited on
    /// is the menu task that just finished.)
    pub(super) fn run_msg_after(&mut self) {
        match self.msg_after {
            PcAfter::Selector => {
                self.kind = PcKind::Field;
                self.nested = false;
                self.selecting = true;
                self.cursor = 0;
            }
            PcAfter::StorageMenu => {
                self.kind = PcKind::Field;
                self.nested = false;
                self.selecting = false;
                self.page = 0;
                self.cursor = 0;
            }
            PcAfter::PlayerPc => {
                self.kind = PcKind::Bedroom;
                self.nested = true;
                self.selecting = false;
                self.page = 0;
                self.cursor = 0;
            }
        }
    }

    /// `EventScript_PCMainMenu`'s loop (M890): a screen the selector opened
    /// hands the frame back to the selector rather than ending the terminal.
    /// Returns whether the menu is still up.
    pub(super) fn back_to_selector(&mut self) -> bool {
        if !self.nested {
            return false;
        }
        self.kind = PcKind::Field;
        self.nested = false;
        self.selecting = true;
        self.cursor = 0;
        true
    }

    pub(super) fn clamp_cursor(&mut self, rows: usize) {
        if rows == 0 {
            self.page = 0;
            self.cursor = 0;
        } else if self.cursor >= rows {
            self.cursor = rows - 1;
        }
    }

    /// Pixel slot for a *party* row (M346): the 2x3 block at the lower left.
    /// Returns the top-left of the 16x16 icon cell.  The box grid is drawn
    /// straight from the ROM's own formula since M887 (`84 + 24c`, `28 + 24r`,
    /// 32x32 icons), so this no longer carries a box branch.
    pub(super) fn party_slot_pos(i: usize) -> (i32, i32) {
        (10 + (i % 2) as i32 * 26, 78 + (i / 2) as i32 * 20)
    }

}
