//! Field menu for single battles and field menus.

use super::*;

/// One row of the field party menu's action window
/// (`SetPartyMonFieldSelectionActions`, src/party_menu.c:2963).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PartyAction {
    /// Open the mon's summary page (not built yet: choosing it leaves the
    /// window up, docs/regression-m452).
    Summary,
    /// Use one of the mon's field moves (the row prints in the field-move
    /// ink; the field flows are not wired to this list yet).
    FieldMove,
    /// Start the grab/reorder flow (`CursorCB_Switch`).
    Switch,
    /// Read the mon's mail (`CursorCB_ReadMail`).
    Mail,
    /// Give or take a held item (`CursorCB_Item`).
    Item,
    /// Confirm a Day-Care deposit; the field script owns the transaction.
    /// Close the window (`CursorCB_Cancel1`).
    Cancel,
}

/// `sPartyMenuAction_ReadTakeMailCancel` (src/data/party_menu.h:1101): the
/// rows a mon holding mail offers on MAIL.
pub(crate) const MAIL_ROWS: [&str; 3] = ["READ", "TAKE", "CANCEL"];

pub(crate) const ITEM_ROWS: [&str; 3] = ["GIVE", "TAKE", "CANCEL"];

pub(crate) const ITEM_WINDOW: (i32,i32,i32,i32) = (22*8,13*8,7*8,6*8);

/// `gText_DoWhatWithMail` (src/strings.c:329).
pub(crate) const MAIL_MSG: &str = "Do what with the MAIL?";

/// `sMailReadTakeWindowTemplate` (src/data/party_menu.h:486): bg 2, tiles
/// (19, 13), 10x6 — the same frame the action list uses, whatever its three
/// rows.
pub(crate) const MAIL_WINDOW: (i32, i32, i32, i32) = (19 * 8, 13 * 8, 10 * 8, 6 * 8);

/// What the party page hands over to once its exit fade lands (M849):
/// [`AfterFade::FlyMap`] carries the section the fly map's cursor starts on,
/// the other two the field effect the row armed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum AfterFade {
    /// Mailbox's saved party exit callback, after the actual party fade.
    MailboxReturn,
    /// `CB2_OpenFlyMap` (src/party_menu.c:3969-3972).
    FlyMap(Option<&'static str>),
    /// `FieldCallback_Surf` → `FLDEFF_USE_SURF` (:4056-4059).
    Surf,
    /// `FieldCallback_Waterfall` → `FLDEFF_USE_WATERFALL` (:4111-4115).
    Waterfall,
    /// FieldCallback_CutGrass opens the braille door after showing the mon.
    DottedHoleCut,
    /// `FieldCallback_CutGrass` → `FLDEFF_USE_CUT_ON_GRASS` → `FLDEFF_CUT_GRASS` (`src/fldeff_cut.c:138-252`).
    CutGrass,
}

/// Start-menu: POKéMON / BAG / POKéDEX / TRAINER CARD / SAVE / LOAD /
/// OPTION / EXIT.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuState {
    Root,
    Party,
    /// Per-mon action list over the party page
    /// (`SetPartyMonFieldSelectionActions`).
    MonMenu,
    /// The mail's own three rows over the party page (`CursorCB_Mail` →
    /// `sPartyMenuAction_ReadTakeMailCancel`: READ / TAKE / CANCEL in
    /// `sMailReadTakeWindowTemplate`).
    MailMenu { row: usize },
    ItemMenu { row: usize },
    /// The selected mon's summary page (INFO; src/pokemon_summary_screen.c).
    Summary,
    /// Holdable-item chooser (ITEMS pocket) for the selected member.
    PartyItem,
    Bag,
    Dex,
    DexDetail,
    DexArea,
    DexCategory,
    /// TRAINER CARD page (badges, money, dex count).
    Player,
    /// OPTION page (text speed / battle animation).
    Option,
    /// TOWN MAP (region_map layout): player marker + optional FLY cursor.
    TownMap,
    /// FAME CHECKER (fame_checker.c): notable-trainer flavor pages.
    Fame,
    /// Move chooser for Ether/PP-Up targets and the TM/HM forget flow
    /// (decomp FieldUseFunc_Ether's monMoveIndex menu + GetMoveSlotToReplace).
    MoveChoice,
}

#[derive(Clone, PartialEq, Eq, Debug)]
#[allow(unused)] // SAVE/LOAD are wired through the start menu; warning only in non-test builds
pub enum MenuAction {
    Save,
    SafariRetire,
    Load,
    /// Use a bag slot on the lead mon (stays open — the menu reports the
    /// result via its message line).
    BagUse(usize),
    /// Use a bag slot on the CHOSEN party member (the FRLG mon chooser).
    BagUseOn(usize, usize),
    /// TOSS the bag slot's own stack (`Task_TossItem_Yes` → the item goes).
    BagToss(usize, u16),
    /// The bag page's GIVE (`ITEMMENUACTION_GIVE` → `CB2_ChooseMonToGiveItem`):
    /// the party page picks the member to hand the slot's item to.
    BagGive(usize),
    /// The KEY ITEMS pocket's REGISTER / DESELECT (`ITEMMENUACTION_REGISTER`).
    BagRegister(usize, bool),
    /// Take the member's held item back into the bag.
    PartyTakeItem(usize),
    /// The party page's MAIL → READ (`CursorCB_Read` → `CB2_ReadHeldMail`):
    /// read the member's own mail.
    ReadMail(usize),
    MailboxReturn,
    /// Give the bag item at `bag_slot` to the member (swapping any held one).
    PartyGiveItem(usize, usize),
    /// CursorCB_Give closes Party, then opens the Bag in PARTY location.
    PartyOpenBag(usize),
    /// Reorder the party: move slot `from` to position `to` (insert).
    PartyMove(usize, usize),
    /// FLY to the map section id (the A confirm on the TOWN MAP).
    FlyTo(&'static str),
    /// The party page folded away onto the surf effect (`FieldCallback_Surf`,
    /// src/party_menu.c:4056-4059): the field runs `FLDEFF_USE_SURF`.
    SurfEffect,
    /// …and onto the waterfall climb (`FieldCallback_Waterfall`, :4111-4115).
    WaterfallEffect,
    DottedHoleCutEffect,
    CutGrassEffect,
    /// The field party page's own field-move row (`CursorCB_FieldMove`,
    /// src/party_menu.c:3905-3990): the move's name and the member whose page
    /// it came from. The field owns the badge gate and the move's setup; a
    /// refusal comes back as the page's message (`gText_CantUseUntilNewBadge`
    /// and friends).
    FieldMove(String, usize),
    /// The move-choice menu confirmed `slot` of party member `mon`
    /// (Ether/PP-Up slot pick or TM/HM forget pick).
    MoveChosen(usize, usize),
    /// A level-up learn placed its move: `slot` of party member `mon` is
    /// replaced (the summary's `PSS_MODE_SELECT_MOVE`).
    LearnMove(usize, usize),
    /// …or the player backed out of it: that move is not learned at all.
    SkipLearn(usize),
    /// The picked-move page swapped two of party member `mon`'s slots
    /// (`SwapMonMoveSlots`).
    SwapMoves(usize, usize, usize),
    /// A script's "which POKéMON?" step answered (`ChoosePartyMon`): the
    /// purpose the party page was opened for and the chosen slot — or
    /// `usize::MAX` when the player backed out (the script's own
    /// `gSpecialVar_0x8004 >= PARTY_SIZE` cancel).
    PartyPickChosen(PartyPick, usize),
    /// The MOVE DELETER's summary answered: `Some(slot)` is the move to
    /// forget, `None` the player backing out of the summary (back to the
    /// party step).
    DeleteMovePick(Option<usize>),
    /// The move chooser was backed out of: the flow that opened it decides
    /// where the player lands (the bag for an Ether, the party page for the
    /// MOVE MANIAC).
    MoveChoiceCancelled,
}

/// Which script's `ChoosePartyMon` step the field party page is serving
/// (`ChooseMonForMoveDeleter` / `ChooseMonForNameRater`): the page is the
/// ROM's own `ChoosePartyMon`, one routine for every caller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PartyPick {
    /// A saved PC mail record selected by ChooseMonToGiveMailFromMailbox.
    MailboxGive(u8),
    /// Fuchsia's MOVE DELETER (FuchsiaCity_House3_EventScript_MoveDeleter).
    MoveDeleter,
    /// Lavender's NAME RATER (LavenderTown_House2_EventScript_NameRater).
    NameRater,
    /// Two Island's MOVE MANIAC (TwoIsland_House_EventScript_MoveManiac).
    MoveManiac,
    /// The BERRY POUCH's USE (`Task_BerryPouch_Use` → the party menu): the
    /// chosen member eats the named berry, and the pouch's own row rides along
    /// so the screen can come back to it (`CB2_ReturnToBerryPouchMenu`).
    BerryUse(String, usize),
    /// …and its GIVE (`Task_BerryPouch_Give` → `CB2_ChooseMonToGiveItem`): the
    /// chosen member is handed the berry instead.
    BerryGive(String, usize),
    /// The bag page's GIVE (`ITEMMENUACTION_GIVE` → the same party give): the
    /// chosen member is handed the bag slot's item, and the bag stays open.
    BagGive(String, usize),
    /// The field's SELECT on a registered item that targets a member
    /// (`UseRegisteredItem` → the item's own `PARTY_MENU` use).
    RegisteredUse(String, usize),
    /// The field page's SOFTBOILED / MILK DRINK row (`ChooseMonForSoftboiled`,
    /// src/fldeff_softboiled.c:26-34): the payload is the *user*'s slot, and the
    /// member picked next is the one that gets the HP back.
    FieldMoveSoftBoiled(usize),
    /// A record keeper measuring the chosen member (`special ChoosePartyMon`
    /// + `CompareMagikarpSize` / `CompareHeracrossSize`): `true` is Six
    /// Island Water Path's HERACROSS, `false` the Route 12 fishing house's
    /// MAGIKARP.
    SizeRecord(bool),
    /// `special ChooseMonForMoveTutor` (M576): the tutor id from `VAR_0x8005`
    /// rides along, and the lesson answers in `VAR_RESULT` (`TRUE` taught,
    /// `FALSE` declined/cancelled).
    ScriptTutor(u8),
}

/// Frames the party screen's own loaders hold the screen black
/// (`AllocPartyMenuBgGfx`'s eight passes, `CreatePartyMonSpritesLoop`'s and
/// `RenderPartyMenuBoxes`' six each, plus the DMA waits): black from the end
/// of the START menu's fade-out through 28 counts, frame for frame on the ROM
/// (tools/mgba/party_probe.lua, docs/regression-m650).
pub(crate) const PARTY_LOAD_FRAMES: u32 = 28;

/// The same count for the bag: `CB2_OpenBagMenu`'s `LoadBagMenuGraphics` runs
/// (src/item_menu.c:384-521) — `BagMenuInitBgsAndAllocTilemapBuffer`,
/// `DoLoadBagGraphics`'s seven steps, the sprites and the list menu — hold the
/// screen black for 14 frames after the START menu's fade-out has landed, then
/// `ShowBagOrBeginWin0OpenTask` fades the page up from black
/// (tools/mgba/bag_probe.lua, docs/regression-m651).
pub(crate) const BAG_LOAD_FRAMES: u32 = 14;

/// The page a menu entry lands on: its own loaders' black hold and its own
/// fade-in rate, both measured frame for frame on the ROM (M650 for the party
/// screen, M651 for the bag).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum EntryPage {
    /// `ShowPartyMenu` (src/party_menu.c:484-608).
    Party,
    /// `CB2_BagMenuFromStartMenu` → `GoToBagMenu` → `CB2_OpenBagMenu`
    /// (src/item_menu.c:345-521).
    Bag,
    /// The Pokédex's own country (`CB2_OpenPokedexFromStartMenu`): the fade-out
    /// then the loaders, and — unlike the others — **no fade-in**: the ROM's
    /// state 4 runs with `startY == targetY == 0` because its buffer transfer
    /// is disabled, so the page is simply there once the black lifts
    /// (docs/regression-m653 §5).
    Pokedex,
    /// OPTION (`Task_OptionMenu`: the load states then
    /// `BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, RGB_BLACK)`,
    /// src/option_menu.c:369).
    Option,
}

/// Legacy measured holds for OPTION and Pokédex. Trainer Card now owns its
/// actual CB2 initialization and has no aggregate black-hold approximation.
pub(crate) const OPTION_LOAD_FRAMES: u32 = 34;

pub(crate) const POKEDEX_LOAD_FRAMES: u32 = 28;

impl EntryPage {
    /// The page's loaders' black hold, see the two constants above.
    pub(crate) fn load_frames(self) -> u32 {
        match self {
            EntryPage::Party => PARTY_LOAD_FRAMES,
            EntryPage::Bag => BAG_LOAD_FRAMES,
            EntryPage::Pokedex => POKEDEX_LOAD_FRAMES,
            EntryPage::Option => OPTION_LOAD_FRAMES,
        }
    }

    /// The page's own fade-in, as `(startY, delay)`: the party screen trades
    /// its delay for speed (`BeginNormalPaletteFade(PALETTES_ALL, -2, 16, 0,
    /// RGB_BLACK)`, src/party_menu.c:597 → `deltaY` 4, 16 frames), the bag and
    /// the rows M655 walked take the plain `(…, 0, 16, 0, …)` (`deltaY` 2,
    /// 16 frames), and the Pokédex has no fade at all — its own state runs
    /// with `startY == targetY == 0` because the buffer transfer is disabled,
    /// so the page is simply there once the black lifts
    /// (docs/regression-m653 §5).
    pub(crate) fn fade_in(self) -> (i32, i32) {
        match self {
            EntryPage::Party => (16, -2),
            EntryPage::Bag | EntryPage::Option => (16, 0),
            EntryPage::Pokedex => (0, 0),
        }
    }

    /// Where the entry lands once the loaders are done.
    pub(crate) fn state(self) -> MenuState {
        match self {
            EntryPage::Party => MenuState::Party,
            EntryPage::Bag => MenuState::Bag,
            EntryPage::Pokedex => MenuState::Dex,
            EntryPage::Option => MenuState::Option,
        }
    }
}

/// A page's own entry sequence: the START menu fades the screen to black
/// (`StartMenu_FadeScreenIfLeavingOverworld` → `FadeScreen(FADE_TO_BLACK, 0)`,
/// src/start_menu.c:444-455), the page's chunked loaders hold it black and
/// then the page fades back in from black. Input is dead for the whole
/// sequence — the ROM's own gate is `gPaletteFade.active`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum MenuEntry {
    /// The START menu dimming to black, `deltaY` 2 every other frame.
    FadeOut(EntryPage),
    /// The page's loaders' black hold, counting frames.
    Load(EntryPage, u32),
    /// The page fading in from black at its own rate.
    FadeIn(EntryPage),
    /// A page closing before CB2_ReturnToFieldWithOpenMenu.
    ReturnToRoot(usize),
}

/// `SwitchSelectedMons` -> `Task_SlideSelectedSlotsOffscreen` / `Onscreen`
/// (`src/party_menu.c:3141-3312`): slides the two chosen party boxes off their
/// respective screen edges at 8 px/frame, swaps their displayed mons, and
/// slides both boxes back into place before unlocking `Task_HandleChooseMonInput`.
#[derive(Clone, Debug)]
pub(crate) struct PartySlide {
    pub(crate) from: usize,
    pub(crate) to: usize,
    pub(crate) pre_from: Mon,
    pub(crate) pre_to: Mon,
    pub(crate) offset_1: i16,
    pub(crate) offset_2: i16,
    pub(crate) dir_1: i16,
    pub(crate) dir_2: i16,
    pub(crate) onscreen: bool,
}

impl PartySlide {
    fn left_of(slot: usize) -> i16 {
        if slot == 0 { 1 } else { 12 }
    }

    fn init_dir(slot: usize) -> i16 {
        if slot == 0 { -1 } else { 1 }
    }

    pub(crate) fn new(from: usize, to: usize, pre_from: Mon, pre_to: Mon) -> Self {
        let dir_1 = Self::init_dir(from);
        let dir_2 = Self::init_dir(to);
        Self {
            from,
            to,
            pre_from,
            pre_to,
            offset_1: dir_1,
            offset_2: dir_2,
            dir_1,
            dir_2,
            onscreen: false,
        }
    }

    /// Advances one `RunTasks` tick; returns `false` when `FinishTwoMonAction` completes.
    pub(crate) fn tick(&mut self) -> bool {
        if !self.onscreen {
            self.offset_1 += self.dir_1;
            self.offset_2 += self.dir_2;
            let p1 = (Self::left_of(self.from) + self.offset_1) as u16;
            let p2 = (Self::left_of(self.to) + self.offset_2) as u16;
            if p1 > 33 && p2 > 33 {
                self.dir_1 = -self.dir_1;
                self.dir_2 = -self.dir_2;
                self.onscreen = true;
            }
            true
        } else if self.dir_1 == 0 && self.dir_2 == 0 {
            false
        } else {
            self.offset_1 += self.dir_1;
            self.offset_2 += self.dir_2;
            if self.offset_1 == 0 {
                self.dir_1 = 0;
            }
            if self.offset_2 == 0 {
                self.dir_2 = 0;
            }
            true
        }
    }

    pub(crate) fn slot_x_offsets(&self) -> [i32; 6] {
        let mut out = [0; 6];
        if self.from < 6 {
            out[self.from] = i32::from(self.offset_1) * 8;
        }
        if self.to < 6 {
            out[self.to] = i32::from(self.offset_2) * 8;
        }
        out
    }
}

pub struct StartMenu {
    pub(crate) trainer_card_back: bool,
    pub(crate) authored_root_cursor: usize,
    pub state: MenuState,
    pub(crate) cursor: usize,
    /// Party list cursor + grab mode (Some = a member is held for a move).
    pub(crate) party_cursor: usize,
    pub(crate) party_grab: Option<usize>,
    pub(crate) party_slide: Option<PartySlide>,
    /// Sub-list cursor (MonMenu action list / PartyItem chooser).
    pub(crate) sub_cursor: usize,
    /// The summary screen's current page (`curPageIndex`): INFO, SKILLS,
    /// KNOWN MOVES or the picked move's own page.
    pub(crate) summary_page: crate::summary::Page,
    pub(crate) summary_in_battle: bool,
    /// The picked-move page's cursor row (`sMoveSelectionCursorPos`).
    pub(crate) summary_cursor_row: usize,
    /// A page flip in flight (`PokeSum_FlipPages`).
    pub(crate) summary_flip: Option<SummaryFlip>,
    /// True when Summary opened via live `FieldSummaryFlow::Show`, where GBA
    /// `VBlankIntr` throttles `CopyWindowToVram` DMA3 transfers at `VCOUNT>224`.
    pub(crate) summary_vblank_dma_budget: bool,
    /// A script is waiting for a party member (its own "which POKéMON?"
    /// step, `ChoosePartyMon`): A picks the cursor's mon, B backs out.
    pub(crate) party_pick: Option<PartyPick>,
    pub(crate) party_layout_cursor: crate::mailbox_party_input::Cursor,
    /// The move the player has picked up on the picked-move page
    /// (`isSwappingMoves` + `sMoveSwapCursorPos`): A on another slot swaps
    /// them, B or A on the same slot drops the pick.
    pub(crate) summary_swap: Option<usize>,
    /// Frames since the pick: the cursor blinks while a move is held
    /// (`SpriteCB_MoveSelectionCursor`'s 60-frame toggle).
    pub(crate) summary_blink: u8,
    pub(crate) summary_pick_row: usize,
    pub(crate) summary_move_cursors: crate::summary_move_details::MoveCursors,
    pub(crate) summary_portrait_clock: Option<crate::summary::sprites::PortraitClock>,
    pub(crate) summary_details_transition: Option<crate::summary_move_details::DetailsTransition>,
    pub(crate) summary_details_view: Option<Box<crate::summary::DetailsView>>,
    pub(crate) summary_generic_view: Option<Box<crate::summary::GenericPageView>>,
    pub(crate) summary_selection_task: Option<crate::summary_selection::SelectionTask>,
    pub(crate) summary_selection_setup: Option<crate::summary_transition::SummarySetup>,
    pub(crate) summary_selection_external: bool,
    pub(crate) summary_selection_return: Option<(MoveSelect, usize)>,
    pub(crate) summary_queued_flip: Option<bool>,
    /// The summary opened in `PSS_MODE_SELECT_MOVE` (`moveIds[4]`), if any:
    /// the TM/HM forget flow and a level-up learn with four moves full both
    /// put the incoming move in the picked-move page's CANCEL row.
    pub(crate) move_select: Option<MoveSelect>,
    pub(crate) summary_hm_warning:u8,
    pub(crate) summary_move_refresh:u8,
    pub(crate) summary_detail_row:Option<usize>,
    pub(crate) summary_palette_fade:Option<crate::fade::PaletteFade>,
    pub(crate) field_summary_flow: Option<FieldSummaryFlow>,
    /// The move chooser's own rows when it is not showing a mon's moves:
    /// the MOVE MANIAC's relearnable list (`GetMoveRelearnerMoves`), and the
    /// member those rows belong to.
    pub(crate) move_choice_list: Vec<String>,
    pub(crate) move_choice_mon: Option<usize>,
    /// Relearner ListMenu scroll/visible row. sub_cursor is its absolute-row
    /// projection for the existing MenuAction bridge, not a second cursor.
    pub(crate) move_choice_position: crate::storage_item_bag::BagPosition,
    /// A bag slot awaiting a target mon (bag use → party chooser).
    pub(crate) target_bag_slot: Option<usize>,
    /// The party page's own clock, for the cursor's bouncing icon
    /// (`SpriteCB_BouncePartyMonIcon` over `UpdateMonIconFrame`: 7 frames at
    /// one pose, 8 at the other). The START menu's `age` only runs on the
    /// root page, and the ROM's icon sprite is created when the party page
    /// opens and ticks from then on — so this restarts on every entry.
    pub(crate) party_age: u32,
    /// Whether the page above was up last frame (the restart's own edge).
    pub(crate) party_page_open: bool,
    /// TOWN MAP fly cursor: index into fly_sections(); None = just viewing.
    pub fly_cursor: usize,
    pub(crate) native_fly_map: Option<crate::fly_map::FlyMap>,
    pub world_region: String,
    pub(crate) fly_unlocked: Vec<String>,
    /// The party page's own band is showing a *refusal* that waits for A or B
    /// (`Task_CancelAfterAorBPress`, src/party_menu.c:3985-3989): either
    /// button takes it back to the page's cursor handler with
    /// `PARTY_MSG_CHOOSE_MON` (`CursorCB_Cancel1` → `Task_DisplayChooseMon
    /// MessageAndReturnToCursor`).
    pub(crate) party_msg_ack: bool,
    /// The fly map was opened by the party page's FLY row
    /// (`CursorCB_FieldMove`'s `exitCallback = CB2_OpenFlyMap`,
    /// src/party_menu.c:3970-3972): B there goes back to the party page
    /// (`CB2_ReturnToPartyMenuFromFlyMap`, :4109-4112) instead of the START
    /// menu the TOWN MAP item returns to.
    pub(crate) fly_map_from_party: bool,
    /// What the party page's exit fade hands over to when it lands
    /// (`Task_ClosePartyMenuAndSetCB2`, src/party_menu.c:1094-1106): FLY opens
    /// the fly map with the section its cursor starts on (`CB2_OpenFlyMap`,
    /// :3969-3972) and SURF/WATERFALL start the field effect their
    /// `SetUpFieldMove_*` armed (`gPartyMenu.exitCallback = CB2_ReturnToField`
    /// — the effect's own `FieldEffectStart` runs on the field).
    pub(crate) after_fade: Option<AfterFade>,
    /// FAME CHECKER cursor: which person is highlighted.
    pub fame_cursor: usize,
    /// FAME CHECKER detail page (0-5) of the highlighted person.
    pub fame_page: usize,
    /// Active bag pocket tab (0..4: ITEMS/POKE_BALLS/TM_CASE/
    /// BERRY_POUCH/KEY_ITEMS — decomp POCKET_* order).
    pub bag_pocket: usize,
    pub(crate) bag_first: usize,
    /// The bag page's A menu (`OpenContextMenu`) and its toss chain.
    pub(crate) bag_menu: Option<BagMenu>,
    pub pending: Option<MenuAction>,
    /// A one-shot action consumed while the menu stays open (BagUse).
    pub request: Option<MenuAction>,
    /// StartMenuPlayerCallback hands CB2 to the dedicated card owner after
    /// the field's native palette fade, rather than a guessed black hold.
    pub(crate) trainer_card_requested: bool,
    pub(crate) pokedex_requested: bool,
    /// Move-choice context: the bag item driving the chooser, the party
    /// member it targets, and whether a consume-on-confirm teach follows
    /// (TM) or the item stays (HM).
    pub move_ctx: Option<(String, usize)>,
    /// Feedback line (bag use results) shown on the Bag page.
    pub message: String,
    /// The species the dex's mon page is showing (`MenuState::DexDetail`).
    pub(crate) detail_species: Option<String>,
    /// Which of the dex's ordered lists is open (`MenuState::Dex` with
    /// `dex_list`): NUMERICAL MODE or one of the four characteristic lists
    /// the table of contents' other rows open (M670).
    pub(crate) dex_order: firered_data::pokedex_orders::DexOrder,
    /// The habitat page's own state (`MenuState::DexCategory`, M671): which
    /// of `gDexCategories`' nine habitats and which of its pages.
    pub(crate) dex_category: usize,
    pub(crate) dex_page: usize,
    /// The page's own slot cursor (`categoryCursorPosInPage`).
    pub(crate) dex_slot: usize,
    /// The habitat page's flip animation, while it runs (M672).
    pub(crate) dex_flip: Option<DexFlip>,
    /// The registration screen (`Task_DexScreen_RegisterMonToPokedex`): the
    /// beats the catch chain's new species walks through, M846. While it is
    /// up the habitat page's own navigation is dead — the ROM's task only
    /// reads A or B, and only once the mon page is up.
    pub(crate) dex_registration: Option<DexRegistration>,
    /// OPTION's button mode and battle style stay local until the
    /// `CloseAndSaveOptionMenu` handoff; use `take_completed_options`.
    pub text_speed: u8,
    pub battle_anim: bool,
    /// The OPTION page's other four settings, in the save block's own
    /// encoding (`optionsBattleStyle`, `optionsSound`, `optionsButtonMode`,
    /// `optionsWindowFrameType` — src/option_menu.c:243-249).
    pub battle_style_set: bool,
    pub sound_stereo: bool,
    pub button_mode: u8,
    pub frame_type: u8,
    /// OPTION page row cursor, the ROM's `sOptionMenuPtr->cursorPos`: the
    /// seven rows of `sOptionMenuItemCounts` (TEXT SPEED … CANCEL).
    pub(crate) opt_cursor: usize,
    pub(crate) option_close: Option<OptionCloseStage>,
    pub(crate) completed_options: Option<super::options::CompletedOptions>,
    /// The page's own software palette fade (`BeginNormalPaletteFade`): the
    /// OPTION screen fades in from black and back out (src/option_menu.c:
    /// 369/397, `delay` 0), the BAG twice as fast (`delay` -2 → `deltaY` 4,
    /// src/item_menu.c:510/924). Input is dead while it runs, and a closing
    /// page only hands back to the START menu once the fade has landed.
    pub(crate) fade: crate::game::PaletteFade,
    pub(crate) fade_closing: bool,
    /// Return callback: redraw under black, then FadeInFromBlack.
    pub(crate) root_return: Option<bool>,
    /// A page's own entry is running (`None` once it is up and taking input).
    /// See [`MenuEntry`].
    pub(crate) menu_entry: Option<MenuEntry>,
    /// The Pokédex's own page: `false` = the table of contents (its entry, the
    /// ROM's own screen), `true` = the caught list its NUMERICAL MODE row opens
    /// (the port's list until the numerical mode itself is built,
    /// docs/regression-m658).
    pub(crate) dex_list: bool,
    /// Frames since the table of contents was built: the scroll indicator
    /// pair's own clock (`AddScrollIndicatorArrowPair` at
    /// `DexScreen_InitGfxForTopMenu`, src/pokedex_screen.c:1029-1036, drives
    /// `SpriteCallback_ScrollIndicatorArrow`'s `tSinePos` — the arrow bobs ±2
    /// px over 32 frames). It restarts every time the page is entered, since
    /// the pair is removed and re-added each time (`Task_PokedexScreen` case
    /// 1/2).
    pub(crate) dex_age: u32,
    /// Frames since the root list opened (decomp DoDrawStartMenu draws
    /// progressively: nothing f0-1, window f2, items 2/frame from f4,
    /// cursor at f8; input is dead until the draw finishes).
    pub(crate) age: u32,
    /// The menu's own clock: the learn_move screen's scroll indicators ride it
    /// (`SpriteCB_ListMenuScrollIndicators`' `data[1]`).
    pub(crate) frame: u32,
    /// Legacy viewport offset. The native root lists all active entries.
    pub root_first: usize,
    pub safari_menu: bool,
    pub has_pokedex: bool,
    pub has_pokemon: bool,
    pub safari_stats: Option<(u32, u16)>,
    /// Frames this screen still ignores input after being put up: the ROM's
    /// own prompts wait for a *fresh* press, so the button that opened a
    /// screen must not answer it too (M823 — the evolution scene's confirming
    /// A would otherwise pick the learn prompt's first slot).
    pub(crate) swallow_input: u8,
}

impl StartMenu {
    /// Root list entries in FRLG's order (`sStartMenuItems` /
    /// `sStartMenuOrder`): POKéDEX, POKéMON, BAG, the TRAINER CARD row, SAVE,
    /// OPTION, EXIT. The fourth row prints the player's name (`gText_MenuPlayer`
    /// is `{PLAYER}`), so the label is filled in at draw time.
    pub const ROOT_ITEMS: [&str; 7] =
        ["POKéDEX", "POKéMON", "BAG", "PLAYER", "SAVE", "OPTION", "EXIT"];
    pub const SAFARI_ITEMS: [&str; 7] =
        ["RETIRE", "POKéDEX", "POKéMON", "BAG", "PLAYER", "OPTION", "EXIT"];

    pub fn root_items(&self) -> &[&str] {
        if self.safari_menu { return &Self::SAFARI_ITEMS; }
        match (self.has_pokedex, self.has_pokemon) {
            (true, true) => &Self::ROOT_ITEMS,
            (false, true) => &Self::ROOT_ITEMS[1..],
            (true, false) => &["POKéDEX", "BAG", "PLAYER", "SAVE", "OPTION", "EXIT"],
            (false, false) => &Self::ROOT_ITEMS[2..],
        }
    }

    pub(crate) fn root_action_index(&self) -> usize {
        let item = self.root_items()[self.cursor];
        if item == "RETIRE" { 7 }
        else { Self::ROOT_ITEMS.iter().position(|label| *label == item).unwrap() }
    }
    pub(crate) fn root_row(&self, item: &str) -> usize {
        self.root_items().iter().position(|label| *label == item).unwrap()
    }
    pub(crate) fn root_draw_frames(&self) -> u32 {
        let rows = crate::studio_ui::start_menu().map_or_else(|| self.root_items().len(), |style| style.entries().count());
        4 + (rows as u32 + 1) / 2 + 1
    }
    /// Maximum root item count; CreateStartMenuWindow shows the full list.
    pub const ROOT_ROWS: usize = 7;
    /// Item rows the bag's list shows at once (item_menu.c's ListMenu window).
    pub const BAG_ROWS: usize = 6;
    /// Frames the root draw takes: states 0-3 (4) + items 2/frame (4 for
    /// 8 items) + cursor (1) — DoDrawStartMenu via task50_startmenu.
    pub const ROOT_DRAW_FRAMES: u32 = 4 + (8 + 1) as u32 / 2 + 1;

    /// The page's software fade for the tests: its `y` is what the draw
    /// blends the screen by (16 = black).
    pub(crate) fn fade_y(&self) -> i32 {
        self.fade.y()
    }

    /// Advance the existing parent loader while a native child owns input.
    pub(crate) fn advance_owned_entry(&mut self) -> bool {
        let Some(entry) = self.menu_entry else { return false; };
        self.fade.tick();
        self.menu_entry = match entry {
            MenuEntry::FadeOut(page) => {
                if self.fade.active {
                    Some(entry)
                } else {
                    // The page's loaders take over the black screen; their
                    // own lengths are the two constants above.
                    self.fade = crate::game::PaletteFade::begin(16, 16);
                    Some(MenuEntry::Load(page, 0))
                }
            }
            MenuEntry::Load(page, n) => {
                if n + 1 >= page.load_frames() {
                    // The page's own last state hands over to its fade-in.
                    let (start_y, delay) = page.fade_in();
                    self.fade = crate::game::PaletteFade::begin_with_delay(start_y, 0, delay);
                    self.state = page.state();
                    if page == EntryPage::Pokedex {
                        // `ListMenuInit(..., modeSelectCursorPos, ...)` lands
                        // on the first *item*: row 0 is the POKéMON LIST
                        // heading, so the ▶ starts on NUMERICAL MODE
                        // (docs/regression-m659).
                        self.cursor = 1;
                        self.dex_age = 0;
                    }
                    Some(MenuEntry::FadeIn(page))
                } else {
                    Some(MenuEntry::Load(page, n + 1))
                }
            }
            MenuEntry::FadeIn(_) => self.fade.active.then_some(entry),
            MenuEntry::ReturnToRoot(row) => {
                if self.fade.active { Some(entry) }
                else { self.finish_return_to_root(row); None }
            },
        };
        true
    }

    pub(crate) fn owned_party_fade_ready(&self) -> bool { !self.fade.active }

    /// Party has already closed/freed under its native callback owner. Enter
    /// the normal Summary setup directly; the external owner intercepts the
    /// PartyReturn callback before the ordinary Party loader runs.
    pub(crate) fn begin_external_party_summary(&mut self, slot: usize) {
        self.party_cursor=slot;
        self.summary_in_battle=false;
        self.summary_palette_fade=None;
        self.field_summary_flow=Some(FieldSummaryFlow::Show);
    }

    pub(crate) fn take_external_party_summary_return(&mut self) -> Option<usize> {
        if !matches!(self.field_summary_flow,Some(FieldSummaryFlow::PartyReturn)) {return None;}
        self.field_summary_flow=None;
        self.summary_palette_fade=None;
        self.summary_generic_view=None;
        self.summary_details_view=None;
        self.summary_details_transition=None;
        self.state=MenuState::Party;
        Some(self.party_cursor)
    }

    /// The independent Give parent owns initialization, palette and callback
    /// gates. Its screen renderer must not start the older aggregate entry.
    pub(crate) fn adopt_give_parent_screen(&mut self, state: MenuState) {
        self.state = state;
        self.menu_entry = None;
        self.fade = crate::game::PaletteFade::settled(0);
        self.fade_closing = false;
        self.after_fade = None;
        self.root_return = None;
        self.party_msg_ack = false;
        self.swallow_input = 0;
    }

    pub(crate) fn reset_give_picker_cursor(&mut self) {
        self.party_layout_cursor = crate::mailbox_party_input::Cursor::new();
        self.party_cursor = 0;
    }

    pub(crate) fn advance_owned_party_fade(&mut self) {
        self.fade.tick();
    }

    pub(crate) fn begin_owned_return(&mut self, page: EntryPage) {
        self.fade_closing = false;
        self.after_fade = None;
        self.party_msg_ack = false;
        self.swallow_input = 0;
        self.begin_entry(page);
    }

    /// Start a page's own entry *without* the START menu's fade-out — the
    /// script and bag paths (`ChoosePartyMon`, "use on which") reach the page
    /// directly, so only the loaders' black hold and the fade-in run
    /// (src/party_menu.c:484-608's states 21-22).
    pub(crate) fn begin_entry(&mut self, page: EntryPage) {
        self.menu_entry = Some(MenuEntry::Load(page, 0));
        self.fade = crate::game::PaletteFade::begin(16, 16);
    }

    /// True while the progressive root draw still owns the frame (input
    /// dead), mirroring the hardware task switch to the input handler.
    pub fn root_locked(&self) -> bool {
        self.field_summary_flow.is_some() || (matches!(self.state, MenuState::Root)
            && (self.age <= self.root_draw_frames() || self.root_return.is_some())
        )
    }

    pub(crate) fn finish_return_to_root(&mut self, row: usize) {
        self.message.clear(); // Page-only prompts do not belong to START.
        self.state = MenuState::Root;
        self.cursor = row;
        self.root_first = 0;
        self.age = 0;
        self.fade = crate::game::PaletteFade::begin(16, 16);
        self.root_return = Some(false);
    }

    /// FieldCB_ReturnToFieldOpenStartMenu / SetUpReturnToStartMenu. The
    /// dedicated card owner runs Local3's progressive draw under black.
    pub(crate) fn begin_trainer_card_return(&mut self) {
        self.finish_return_to_root(self.root_row("PLAYER"));
        self.root_return = None;
        self.menu_entry = None;
    }

    pub(crate) fn begin_pokedex_return(&mut self) {
        self.finish_return_to_root(self.root_row("POKéDEX"));
        self.root_return = None;
        self.menu_entry = None;
    }

    pub(crate) fn trainer_card_return_draw_step(&mut self) -> bool {
        self.age += 1;
        self.age >= self.root_draw_frames()
    }

    /// The native field palette walk supplies the fade, once, to BG/OBJ.
    pub(crate) fn finish_trainer_card_return_draw(&mut self) {
        self.age = self.root_draw_frames() + 1;
        self.root_return = None;
        self.fade = crate::game::PaletteFade::begin(0, 0);
    }

    pub(crate) fn return_to_root(&mut self, item: &str) {
        let row = self.root_row(item);
        if self.fade.y() < 16 {
            self.fade = crate::game::PaletteFade::begin(self.fade.y(), 16);
            self.menu_entry = Some(MenuEntry::ReturnToRoot(row));
        } else {
            self.finish_return_to_root(row);
        }
    }

    /// Frames since the root list opened (debug traces).
    pub fn root_age(&self) -> u32 {
        self.age
    }

    /// Bag pocket tabs in decomp POCKET_* order.
    pub const POCKETS: [&'static str; 5] =
        ["ITEMS", "POKE_BALLS", "TM_CASE", "BERRY_POUCH", "KEY_ITEMS"];

    /// Pocket tab index of an item (unknown/missing pocket data -> ITEMS).
    pub fn pocket_of(items: &firered_data::ItemDb, name: &str) -> usize {
        match items.get(name).and_then(|d| d.pocket.as_deref()) {
            Some("POKE_BALLS") => 1,
            Some("TM_CASE") => 2,
            Some("BERRY_POUCH") => 3,
            Some("KEY_ITEMS") => 4,
            _ => 0,
        }
    }

    /// The field party menu's action rows (`SetPartyMonFieldSelectionActions`,
    /// src/party_menu.c:2963): SUMMARY; the mon's field moves in *move-slot*
    /// order; SWITCH once the party has a second member; MAIL when the mon
    /// holds mail, else ITEM; and CANCEL.
    pub(crate) fn field_party_actions(
        &self,
        party: &[&firered_data::pokedex::Mon],
    ) -> Vec<(String, PartyAction)> {
        if party.get(self.party_cursor).is_some_and(|mon| mon.is_egg) {
            // ACTIONS_SWITCH uses the static Summary/Switch/Cancel table,
            // including a singleton egg; no field moves, item or mail row.
            return vec![("SUMMARY".into(), PartyAction::Summary),
                ("SWITCH".into(), PartyAction::Switch), ("CANCEL".into(), PartyAction::Cancel)];
        }
        let mut rows = vec![("SUMMARY".to_string(), PartyAction::Summary)];
        if let Some(mon) = party.get(self.party_cursor) {
            for mv in &mon.moves {
                if firered_data::party_menu::FIELD_MOVES.contains(&mv.0.as_str()) {
                    rows.push((mv.0.clone(), PartyAction::FieldMove));
                }
            }
        }
        if party.len() > 1 {
            rows.push(("SWITCH".to_string(), PartyAction::Switch));
        }
        let mail = party
            .get(self.party_cursor)
            .and_then(|m| m.held_item.as_deref())
            .is_some_and(|item| item.contains("MAIL"));
        rows.push((
            if mail { "MAIL" } else { "ITEM" }.to_string(),
            if mail { PartyAction::Mail } else { PartyAction::Item },
        ));
        rows.push(("CANCEL".to_string(), PartyAction::Cancel));
        rows
    }

    /// Bag slots whose pocket matches `pocket` (tab order preserved).
    pub fn pocket_items<'a>(
        bag: &'a firered_data::Bag,
        items: &firered_data::ItemDb,
        pocket: usize,
    ) -> Vec<&'a (String, u16)> {
        bag.slots
            .iter()
            .filter(|(n, _)| Self::pocket_of(items, n) == pocket)
            .collect()
    }

    /// Real index into `bag.slots` for the `in_list`-th item of a pocket.
    pub(crate) fn real_slot_index(
        bag: &firered_data::Bag,
        items: &firered_data::ItemDb,
        pocket: usize,
        in_list: usize,
    ) -> usize {
        let mut k = 0;
        for (i, (n, _)) in bag.slots.iter().enumerate() {
            if Self::pocket_of(items, n) == pocket {
                if k == in_list {
                    return i;
                }
                k += 1;
            }
        }
        in_list
    }

    /// Items whose field use targets one party member (heals, status cures,
    /// revives, evolution stones, TMs/HMs): the bag routes them through the
    /// party chooser. Field items (flute, itemfinder, repels, rods) act at
    /// once.
    pub(crate) fn item_needs_target(items: &firered_data::ItemDb, name: &str) -> bool {
        // The field-use callback decides the screen. Black/White Flute
        // carries PARTY_MENU metadata but runs its task inside the bag, and
        // Yellow/Red Flute carry PARTY_MENU for BattleUseFunc_Medicine while
        // FieldUseFunc_OakStopsYou rejects them inside the bag.
        items
            .get(name)
            .map(|d| {
                d.item_type.as_deref() == Some("PARTY_MENU")
                    && !matches!(
                        d.field_use_func.as_deref(),
                        Some("FieldUseFunc_BlackWhiteFlute" | "FieldUseFunc_OakStopsYou")
                    )
            })
            .unwrap_or(false)
    }

    pub fn new(text_speed: u8, battle_anim: bool) -> Self {
        Self {
            trainer_card_back: false,
            state: MenuState::Root,
            root_first: 0,
            authored_root_cursor: 0,
            safari_menu: false,
            // Direct page constructors have no field flag context. The field
            // START path supplies both native unlock flags before drawing.
            has_pokedex: true,
            has_pokemon: true,
            safari_stats: None,
            cursor: 0,
            party_cursor: 0,
            party_grab: None,
            party_slide: None,
            sub_cursor: 0,
            summary_page: crate::summary::Page::Info,
            summary_in_battle: false,
            summary_cursor_row: 0,
            summary_flip: None,
            summary_vblank_dma_budget: false,
            party_pick: None,
            party_layout_cursor: crate::mailbox_party_input::Cursor::new(),
            summary_swap: None,
            summary_blink: 0,
            summary_pick_row: 0,
            summary_move_cursors: crate::summary_move_details::MoveCursors {
                red_visible:true, blue_visible:true, ..Default::default()
            },
            summary_portrait_clock: None,
            summary_details_transition: None,
            summary_details_view: None,
            summary_generic_view: None,
            summary_selection_task: None,
            summary_selection_setup: None,
            summary_selection_external: false,
            summary_selection_return: None,
            summary_queued_flip: None,
            move_select: None,
            summary_hm_warning:0,
            summary_move_refresh:0,summary_detail_row:None,
            summary_palette_fade:None,
            field_summary_flow: None,
            move_choice_list: Vec::new(),
            frame: 0,
            move_choice_mon: None,
            move_choice_position: crate::storage_item_bag::BagPosition::default(),
            target_bag_slot: None,
            fly_cursor: 0,
            native_fly_map: None,
            world_region: "kanto".into(),
            fly_unlocked: Vec::new(),
            party_age: 0,
            party_page_open: false,
            party_msg_ack: false,
            fly_map_from_party: false,
            after_fade: None,
            fame_cursor: 0,
            fame_page: 0,
            bag_pocket: 0,
            bag_first: 0,
            bag_menu: None,
            pending: None,
            request: None,
            trainer_card_requested: false,
            pokedex_requested: false,
            move_ctx: None,
            message: String::new(),
            detail_species: None,
            dex_order: firered_data::pokedex_orders::DexOrder::default(),
            dex_category: 0,
            dex_page: 0,
            dex_slot: 0,
            dex_flip: None,
            dex_registration: None,
            text_speed,
            battle_anim,
            battle_style_set: false,
            sound_stereo: false,
            button_mode: 0,
            frame_type: crate::battle::user_frame_type(),
            opt_cursor: 0,
            option_close: None,
            completed_options: None,
            fade: crate::game::PaletteFade::begin(0, 0),
            fade_closing: false,
            root_return: None,
            menu_entry: None,
            dex_list: false,
            dex_age: 0,
            age: 0,
            swallow_input: 0,
        }
    }

    pub fn set_message(&mut self, m: String) {
        self.message = m;
    }

    /// Initialize OPTION's local `optionsButtonMode` copy from the save block.
    /// `CB2_OptionsMenuFromStartMenu` resets invalid values to HELP locally;
    /// opening the screen alone does not write that correction to the save.
    pub fn set_button_mode(&mut self, saved: u8) {
        self.button_mode = if saved < OPTION_BUTTON_MODE_LABELS.len() as u8 { saved } else { 0 };
    }

    /// Returns false when the menu should close.
    pub fn update(
        &mut self,
        input: &InputState,
        bag: &firered_data::Bag,
        items: &firered_data::ItemDb,
        dex_seen: &[String],
        // The characteristic lists are picks of the caught (M670's
        // `DexOrder::species`).
        dex_caught: &[String],
        dex_got: bool,
        party_len: usize,
        party_held: &[bool],
        party: &[&firered_data::pokedex::Mon],
        registered: Option<&str>,
        // `can_ride`: a bicycle the player can actually ride
        // (`TestPlayerAvatarFlags`'s rideable check for the KEY ITEMS pocket's
        // WALK row).
        can_ride: bool,
        // The sound-event bus (M510): every screen in here is a `PlaySE(SE_*)`
        // call site in the ROM (see each line's cite).
        sfx: &mut crate::sfx::SfxBus,
    ) -> bool {
        self.update_with_catalog(Pokedex::shared(),&firered_data::DexEntries::load(),input,bag,items,dex_seen,dex_caught,dex_got,party_len,party_held,party,registered,can_ride,sfx)
    }

    pub fn update_with_catalog(
        &mut self,
        dex: &Pokedex,
        dex_entries: &firered_data::DexEntries,
        input: &InputState,
        bag: &firered_data::Bag,
        items: &firered_data::ItemDb,
        dex_seen: &[String],
        // The characteristic lists are picks of the caught (M670's
        // `DexOrder::species`).
        dex_caught: &[String],
        dex_got: bool,
        party_len: usize,
        party_held: &[bool],
        party: &[&firered_data::pokedex::Mon],
        registered: Option<&str>,
        // `can_ride`: a bicycle the player can actually ride
        // (`TestPlayerAvatarFlags`'s rideable check for the KEY ITEMS pocket's
        // WALK row).
        can_ride: bool,
        // The sound-event bus (M510): every screen in here is a `PlaySE(SE_*)`
        // call site in the ROM (see each line's cite).
        sfx: &mut crate::sfx::SfxBus,
    ) -> bool {
        self.frame = self.frame.wrapping_add(1);
        if self.update_field_summary_flow_with_catalog(dex, party, sfx) {
            self.age = 0;
            return true;
        }
        // A screen that was just put up takes its first input on the frame
        // *after* the one it opened on: the ROM's prompts (`WaitForAButtonPress`
        // and friends) watch for a new press, so the button that opened a
        // screen cannot also answer it (M823: the evolution scene's confirming
        // A used to land on the learn prompt it then opened).
        if self.swallow_input > 0 {
            self.swallow_input -= 1;
            return true;
        }
        if self.state == MenuState::Dex && !self.dex_list && self.menu_entry.is_none() {
            self.dex_age = self.dex_age.wrapping_add(1);
        }
        // Progressive open (DoDrawStartMenu, one state per frame): the
        // hardware task only takes input after the list finishes drawing.
        if matches!(self.state, MenuState::Root) {
            if self.age == 0 && crate::studio_ui::start_menu().is_some() {self.cursor=self.authored_root_cursor;}
            self.age = self.age.saturating_add(1);
            if self.age <= self.root_draw_frames() {
                return true; // menu stays open; input locked
            }
            if let Some(started) = self.root_return {
                // FieldCB2_DrawStartMenu draws under black, then
                // FadeTransition_FadeInOnReturnToStartMenu waits for the
                // field fade before installing its input task.
                if !started {
                    self.fade = crate::game::PaletteFade::begin(16, 0);
                    self.root_return = Some(true);
                }
                self.fade.tick();
                if !self.fade.active { self.root_return = None; }
                return true;
            }
        } else {
            self.age = 0; // returning to Root restarts the draw ritual
        }
        // The party page's own clock (the bouncing icon above all): the ROM's
        // sprite is created with the page (`CreatePartyMonIconSprite`) and the
        // bounce runs off its animation counter from there on, so this
        // restarts whenever the page comes up.
        let on_party_page = matches!(
            self.state,
            MenuState::Party | MenuState::MonMenu | MenuState::MailMenu { .. } | MenuState::ItemMenu { .. } | MenuState::PartyItem
        );
        if on_party_page {
            if !self.party_page_open {
                self.party_age = 0;
            }
            self.party_age = self.party_age.wrapping_add(1);
        }
        self.party_page_open = on_party_page;
        // A page's own load (M650 party, M651 bag): the START menu dims to
        // black, the page's loaders hold it there, then the page fades in.
        // Nothing else gets to run until it lands — the ROM's own input gate
        // is the fade itself.
        if self.advance_owned_entry() { return true; }
        self.update_menu_input_with_catalog(dex, dex_entries, input, bag, items, dex_seen, dex_caught, dex_got,
            party_len, party_held, party, registered, can_ride, sfx)
    }

    /// Native parent callbacks run animation, loading and palette work in
    /// their own tail. This entry only dispatches the current input task.
    pub(crate) fn update_menu_input(
        &mut self,
        input: &InputState,
        bag: &firered_data::Bag,
        items: &firered_data::ItemDb,
        dex_seen: &[String],
        dex_caught: &[String],
        dex_got: bool,
        party_len: usize,
        party_held: &[bool],
        party: &[&firered_data::pokedex::Mon],
        registered: Option<&str>,
        can_ride: bool,
        sfx: &mut crate::sfx::SfxBus,
    ) -> bool {
        self.update_menu_input_with_catalog(Pokedex::shared(), &firered_data::DexEntries::load(), input, bag, items, dex_seen, dex_caught, dex_got, party_len, party_held, party, registered, can_ride, sfx)
    }

    /// `CursorCB_FieldMove`'s own refusal shape (src/party_menu.c:3929-3940,
    /// :3980-3990): the two windows are removed *before* the line prints
    /// (`PartyMenuRemoveWindow(&windowId[0])` — the action list's — and
    /// `[1]`), so what stays is the page with the refusal in its own message
    /// band, waiting for A or B (`Task_CancelAfterAorBPress`).
    pub(crate) fn show_party_refusal(&mut self, text: String) {
        self.state = MenuState::Party;
        self.message = text;
        self.party_msg_ack = true;
    }

    /// Leave the party page through `ExitPartyMenu`'s own fade
    /// (src/party_menu.c:611): the page stays up, dimming, and only hands
    /// back to the START menu once it lands.
    pub(crate) fn close_party(&mut self) {
        self.begin_exit_fade();
    }

    /// `Task_ClosePartyMenu`'s own first act (src/party_menu.c:1088-1092) and
    /// `ExitPartyMenu`'s (:609-614) are the same call:
    /// `BeginNormalPaletteFade(PALETTES_ALL, -2, 0, 16, RGB_BLACK)` — the page
    /// stays up and dims to black before anything takes over.
    pub(crate) fn begin_exit_fade(&mut self) {
        self.fade = crate::game::PaletteFade::begin_with_delay(0, 16, -2);
        self.fade_closing = true;
    }

    pub(crate) fn begin_mailbox_exit(&mut self) {
        self.after_fade = Some(AfterFade::MailboxReturn);
        self.state = MenuState::Party;
        self.begin_exit_fade();
    }

    pub(crate) fn animate_mailbox_party(&mut self) {
        self.party_age = self.party_age.wrapping_add(1);
        self.party_page_open = true;
    }

    /// `CursorCB_FieldMove`'s FLY arm (src/party_menu.c:3969-3972):
    /// `gPartyMenu.exitCallback = CB2_OpenFlyMap` + `Task_ClosePartyMenu` —
    /// the page folds away and the fly map comes up
    /// (`CB2_OpenFlyMap` → `InitRegionMap(REGIONMAP_TYPE_FLY)`,
    /// src/region_map.c:3873-3875). The port's fly map is its own TOWN MAP
    /// page on the same menu handle, opened with its cursor on the player's
    /// own section (`CreateMapCursor` starts from
    /// `GetPlayerPositionOnRegionMap`, src/region_map.c:2695-2698); its B
    /// lands back on this page, the way `CB2_ReturnToPartyMenuFromFlyMap`
    /// re-inits it with the cursor kept and the page's own
    /// `PARTY_MSG_CHOOSE_MON` line.
    pub(crate) fn open_fly_map_from_party(&mut self, current_section: Option<&str>) {
        self.world_region = current_section.map(firered_data::region_map::region_of_section).unwrap_or("kanto").into();
        let list: Vec<&str> = self.fly_destinations().iter().map(|s| s.id).collect();
        self.fly_cursor = current_section
            .and_then(|id| list.iter().position(|s| *s == id))
            .unwrap_or(0);
        self.fly_map_from_party = true;
        // A fresh page: whatever the party page was saying is gone with it.
        self.message.clear();
        // …and the map fades *in* from the black the page's exit left
        // (`Task_FlyMap`'s first state: `BeginNormalPaletteFade(PALETTES_ALL,
        // 0, 16, 0, RGB_BLACK)`, src/region_map.c:3879-3897).
        self.fade = crate::game::PaletteFade::begin(16, 0);
        self.fade_closing = false;
        self.state = MenuState::TownMap;
    }

    /// Rendering, input and observation share the live visited-destination list.
    pub(crate) fn fly_destinations(&self) -> Vec<&'static firered_data::region_map::MapSection> {
        firered_data::region_map::fly_sections_in(&self.world_region)
            .filter(|s| self.fly_unlocked.iter().any(|id| id == s.id))
            .filter(|s| self.native_fly_map.as_ref().is_none_or(|m| crate::fly_map::region_of(s.id)==Some(m.region)))
            .collect()
    }

    pub(crate) fn draw_authored_root(&self,fb:&mut FrameBuffer,s:&crate::studio_ui::StartMenuStyle,player_name:&str) {
        let rect=|fb:&mut FrameBuffer,x:i32,y:i32,w:i32,h:i32,c:Rgba| {
            for py in y.max(0)..(y+h).min(160) {for px in x.max(0)..(x+w).min(240) {fb.set_pixel(px as u32,py as u32,c);}}
        };
        let height=16+s.rows as i32*s.row_height;
        if self.age>=3 {
            rect(fb,s.x,s.y,s.width,height,s.color("border"));
            rect(fb,s.x+2,s.y+2,s.width-4,height-4,s.color("background"));
            rect(fb,0,120,240,40,s.color("help_background"));
        }
        let entries:Vec<_>=s.entries().collect();
        if self.age>=4 {
            let shown=((self.age-4)*2) as usize;
            for (i,e) in entries.iter().enumerate().skip(self.root_first).take(s.rows) {
                if i>=shown {break;}
                let label=if e.label=="{PLAYER}" {player_name}else{&e.label};
                draw_text_shadow_ls(fb,s.x+16,s.y+6+(i-self.root_first) as i32*s.row_height,label,s.color("ink"),s.color("shadow"),0);
            }
        }
        if self.age>=Self::ROOT_DRAW_FRAMES {
            if let Some(e)=entries.get(self.cursor) {
                for (i,line) in e.description.split('\n').take(2).enumerate() {
                    draw_text_shadow_ls(fb,2,125+i as i32*15,line,s.color("help_ink"),s.color("shadow"),0);
                }
                draw_field_menu_cursor(fb,s.x+5,s.y+8+self.cursor.saturating_sub(self.root_first) as i32*s.row_height,s.color("ink"),s.color("shadow"));
            }
            if !self.message.is_empty(){
                rect(fb,0,120,240,40,s.color("help_background"));
                draw_text_shadow_ls(fb,2,125,&self.message,s.color("help_ink"),s.color("shadow"),0);
            }
        }
    }
}
