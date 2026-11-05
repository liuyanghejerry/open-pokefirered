//! Native Party / Bag / Berry Pouch callback ownership for held-item giving.
//!
//! This module owns control flow, not a substitute renderer or a frame-count
//! approximation. Graphics, allocations, list resources and the existing item
//! transaction task are explicit services. The init callbacks retain their C
//! while loops; a host may yield only to service actual pending interrupt work.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Party,
    Bag,
    BerryPouch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Callback {
    Host(u16),
    SelectBagItemToGive,
    GiveHoldItem,
    ChooseMonToGiveItem,
    ReturnToBag,
    ReturnToBerryPouch,
    ReturnToTmCase,
    GoToBerryPouchGive,
    GoToTmCaseGive,
    ReturnToSelectingBag,
    WriteMailToGiveMon,
    WriteMailToGiveMonFromBag,
    ReturnFromWritingMail,
    InitParty,
    RunParty,
    InitBag,
    RunBag,
    InitPouch,
    RunPouch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Task {
    None,
    TryCreateSelectionWindow,
    SelectionInput,
    GiveHoldItem,
    SwitchHoldItemsPrompt,
    ItemChild,
    WrittenMailReceipt,
    ChooseMon,
    GiveItemToSelectedMon,
    BagInput,
    BagPocketSwitch,
    BagContext,
    BagWaitMessage,
    PouchInput,
    PouchContext,
    PouchWaitMessage,
    CloseParty,
    ExitPartyFailure,
    StartBagExit,
    WaitBagExit,
    ExitBagFailure,
    StartPouchExit,
    WaitPouchExit,
    ExitPouchFailure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BagLocation {
    Field,
    Shop,
    Party,
    ItemPc,
    OldMan,
    Other(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PouchKind {
    Normal,
    FromPartyGive,
    Other(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartyContext {
    pub menu_type: u8,
    pub layout: u8,
    pub action: u8,
    pub slot: u8,
    pub exit_callback: Callback,
    pub bag_item: u16,
}
impl Default for PartyContext {
    fn default() -> Self {
        Self {
            menu_type: 0,
            layout: 0,
            action: 0,
            slot: 0,
            exit_callback: Callback::Host(0),
            bag_item: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BagContext {
    pub location: BagLocation,
    pub pocket: u8,
    /// Visible row (original itemsAbove); original cursorPos is the offset.
    pub cursor: [u16; 3],
    /// First visible item offset, original cursorPos.
    pub scroll: [u16; 3],
    pub bag_open: bool,
    pub callback: Callback,
}
impl Default for BagContext {
    fn default() -> Self {
        Self {
            location: BagLocation::Field,
            pocket: 0,
            cursor: [0; 3],
            scroll: [0; 3],
            bag_open: false,
            callback: Callback::Host(0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PouchContext {
    pub kind: PouchKind,
    pub allow_select: bool,
    pub saved_callback: Callback,
    pub scroll: u16,
    pub row: u16,
}
impl Default for PouchContext {
    fn default() -> Self {
        Self {
            kind: PouchKind::Normal,
            allow_select: true,
            saved_callback: Callback::Host(0),
            scroll: 0,
            row: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionSource {
    Bag,
    BerryPouch,
    TmCase,
}

/// The selected-Party route and a new give-picker route are different native
/// callbacks even when both happened to pass through a Berry Pouch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GiveOrigin {
    PartySelected {
        party: PartyContext,
        via: SelectionSource,
    },
    NormalBag {
        bag: BagContext,
    },
    NormalPouch {
        pouch: PouchContext,
    },
    NormalTmCase {
        callback: Callback,
    },
}
impl GiveOrigin {
    pub fn uses_new_party_picker(self) -> bool {
        !matches!(self, Self::PartySelected { .. })
    }
    pub fn return_callback(self) -> Callback {
        match self {
            Self::PartySelected { party, .. } => party.exit_callback,
            Self::NormalBag { .. } => Callback::ReturnToBag,
            Self::NormalPouch { .. } => Callback::ReturnToBerryPouch,
            Self::NormalTmCase { .. } => Callback::ReturnToTmCase,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Context {
    pub party: PartyContext,
    pub bag: BagContext,
    pub pouch: PouchContext,
    pub selected_item: u16,
    pub origin: Option<GiveOrigin>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Query {
    MenuHelpersShouldWaitForLinkRecv,
    MenuHelpersIsLinkActive,
    IsActiveOverworldLinkBusy,
    AllocPartyInternal,
    AllocPartyBg,
    AllocBagDisplay,
    AllocBagBg,
    AllocBagListBuffers,
    AllocPouchResources,
    AllocPouchListBuffers,
    IsDma3ManagerBusyWithBgCopy,
    FreeTempTileDataBuffersIfPossible,
    PaletteFadeActive,
    PartySlotHasSpecies(u8),
    HeldItem(u8),
    ItemIsMail(u16),
    ItemImportance(u16),
    ItemPocket(u16),
    IsWritingMailAllowed(u16),
    IsHoldingItemAllowed(u16),
    PartyCount,
    BagIsTutorial,
    PlayerGender,
    /// Berry count after native SortAndCountBerries, excluding CLOSE.
    PouchItemCount,
    BagItemCount(u8),
    BagListRow(u8),
    BagListScroll(u8),
    PouchListRow,
    PouchListScroll,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    SetMainCallback(Callback),
    SetVBlankCallback(Option<Screen>),
    NullVideoCallbacks,
    ResetVramOamAndBgCntRegs,
    ClearScheduledBgCopies,
    ScanlineEffectStop,
    ResetPaletteFade,
    SetPaletteTransferDisabled(bool),
    ResetSpriteData,
    FreeAllSpritePalettes,
    ResetTasks,
    SetPartyMonsAllowedInMinigame,
    ResetPartyMenu,
    ResetPartyInternal,
    SetTextAutoScroll(bool),
    CalculatePartyCount,
    PartyMallocDecompressBg,
    PartyLoadBgTiles,
    PartyDecompressTilemap,
    PartyLoadPalette,
    PartyCopyPaletteBuffer,
    PartyPaletteBufferCopy(u8),
    InitPartyWindows(u8),
    InitPartyBoxes(u8),
    LoadHeldItemIcons,
    LoadPartyPokeballGfx,
    LoadPartyAilmentGfx,
    LoadMonIconPalettes,
    CreatePartyMonSprites(u8),
    RenderPartyBox(u8),
    CreateCancelConfirmSprites,
    CreateCancelConfirmWindows(bool),
    SetHelpContext(Screen),
    CreateTask(Task),
    ChangeTask(Task),
    DestroyTask(Task),
    DisplayPartyMessage(u8),
    BlendAllBlack,
    BeginPaletteFade {
        delay: i8,
        start: u8,
        end: u8,
    },
    FreePartyPointers,
    UpdatePartyToFieldOrder,
    PlaySelect,
    NullBagBufferPointers,
    ResetBagDisplay,
    ResetItemMenuIconState,
    ResetTempTileDataBuffers,
    DecompressBgTiles(Screen),
    DecompressBgTilemap(Screen),
    BagDecompressPcTilemap,
    LoadBgPalette(Screen),
    LoadFemaleBgPalette(Screen),
    LoadBagSpriteSheet {
        female: bool,
    },
    LoadBagSpritePalette,
    LoadBagSwapSpriteSheet,
    LoadBagSwapSpritePalette,
    InitBagWindows,
    CalculateAllBagListSizes,
    CalculateInitialBagCursor,
    UpdateBagScrollPositions,
    BuildBagList(u8),
    PrintBagPocketName,
    BagDrawDepositItemTextBox,
    InitBagList {
        pocket: u8,
        cursor: u16,
        scroll: u16,
    },
    CreateBagSprite(u8),
    CreateBagPocketScrollArrows,
    CreateBagPocketSwitchArrows,
    CreateBagSwapLine,
    SetBackdropBlack,
    SetWinIn(u16),
    SetWinOut(u16),
    SetWin0H(u16),
    SetWin0V(u16),
    CreateWin0Task {
        position: i16,
        speed: i16,
    },
    DestroyWin0Task,
    SaveBagListPosition,
    DestroyBagList,
    DestroyBagScrollArrows,
    DestroyBagResources,
    RemoveBagInputArrows,
    SaveSelectedBagPosition,
    HideBagGiveWindows,
    RestoreBagWindowTilemaps,
    PrintBagCantWriteMail,
    PrintBagItemCantBeHeld,
    PrintBagNoPokemon,
    ResetPouchResources,
    InitPouchBgs,
    LoadPouchSpriteSheet,
    LoadPouchSpritePalette,
    InitPouchWindows,
    SortAndCountBerries,
    SanitizePouchSelection,
    UpdatePouchScrollOffset,
    BuildPouchList,
    PrintPouchHeader,
    InitPouchList {
        scroll: u16,
        row: u16,
    },
    CreatePouchSprite,
    CreatePouchScrollArrows,
    DestroyPouchScrollArrows,
    DestroyPouchList,
    SavePouchListPosition,
    DestroyPouchResources,
    HidePouchGiveWindows,
    RestorePouchWindowTilemaps,
    PrintPouchItemCantBeHeld,
    PrintPouchNoPokemon,
    RemoveOneSelectedPaper,
    GiveSelectedMailToMon(u8),
    EnterWriteMail {
        from_picker: bool,
    },
    /// This is the real host's existing task/input owner, not a synthetic ACK.
    RunReadyTask(Task),
    RunTasks,
    AnimateSprites,
    BuildOamBuffer,
    DoScheduledBgCopies,
    UpdatePaletteFade,
    LoadOam,
    ProcessSpriteCopyRequests,
    TransferPlttBuffer,
    /// TM graphics/loader is deliberately delegated, not mislabeled as Bag.
    EnterTmCaseGive,
    ReturnToTmCase,
    CallHost(u16),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Action {
    #[default]
    None,
    PartyItemGive,
    SelectBagItem(u16),
    CancelBag,
    NormalBagGive,
    BeginBagPocketSwitch,
    CompleteBagPocketSwitch,
    SelectPouchItem(u16),
    CancelPouch,
    NormalPouchGive,
    SelectMon(u8),
    CancelParty,
    ChildClose {
        writer: bool,
    },
    ChildReturnChoose,
    ChildContinue,
    SelectionWindowReady,
    ReturnBagInput,
    ReturnPouchInput,
    CloseParty,
}

pub trait Services {
    fn effect(&mut self, effect: Effect);
    fn query(&mut self, query: Query) -> i32;
    fn run_ready_task(&mut self, _task: Task) -> Action {
        Action::None
    }
    /// The original no-link loop keeps polling. Cooperative hosts may yield
    /// only while a real asynchronous service needs VBlank/interrupt progress.
    fn should_yield_init(&mut self) -> bool {
        false
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Win0 {
    pub position: i16,
    pub speed: i16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owner {
    pub callback: Callback,
    pub main_state: u8,
    pub sub_state: u8,
    pub task: Task,
    pub vblank: Option<Screen>,
    pub context: Context,
    pub win0: Option<Win0>,
    pub exit_override: Option<Callback>,
    pub party_message: u8,
    writer_entered: bool,
    writer_result: Option<bool>,
}

fn yes(s: &mut impl Services, q: Query) -> bool {
    s.query(q) != 0
}

impl Owner {
    pub fn new(context: Context, callback: Callback) -> Self {
        let (task, vblank) = match callback {
            Callback::RunParty => (Task::ChooseMon, Some(Screen::Party)),
            Callback::RunBag => (Task::BagInput, Some(Screen::Bag)),
            Callback::RunPouch => (Task::PouchInput, Some(Screen::BerryPouch)),
            _ => (Task::None, None),
        };
        Self {
            callback,
            main_state: 0,
            sub_state: 0,
            task,
            vblank,
            context,
            win0: None,
            exit_override: None,
            party_message: 0,
            writer_entered: false,
            writer_result: None,
        }
    }
    fn set_callback(&mut self, c: Callback, s: &mut impl Services) {
        self.callback = c;
        self.main_state = 0;
        self.writer_entered = false;
        s.effect(Effect::SetMainCallback(c));
    }
    fn set_vblank(&mut self, c: Option<Screen>, s: &mut impl Services) {
        self.vblank = c;
        s.effect(Effect::SetVBlankCallback(c));
    }
    fn set_task(&mut self, t: Task, s: &mut impl Services) {
        self.task = t;
        s.effect(Effect::ChangeTask(t));
    }
    fn create_task(&mut self, t: Task, s: &mut impl Services) {
        self.task = t;
        s.effect(Effect::CreateTask(t));
    }
    fn destroy_task(&mut self, s: &mut impl Services) {
        let old = self.task;
        self.task = Task::None;
        s.effect(Effect::DestroyTask(old));
    }
    fn fade(s: &mut impl Services, delay: i8, start: u8, end: u8) {
        s.effect(Effect::BeginPaletteFade { delay, start, end });
    }
    /// Corresponds to InitPartyMenu. None layout is KEEP_PARTY_LAYOUT.
    pub fn init_party(
        &mut self,
        menu_type: u8,
        layout: Option<u8>,
        action: u8,
        keep_cursor: bool,
        message: u8,
        task: Task,
        callback: Callback,
        s: &mut impl Services,
    ) {
        s.effect(Effect::ResetPartyMenu);
        if !yes(s, Query::AllocPartyInternal) {
            self.set_callback(callback, s);
            return;
        }
        self.context.party.menu_type = menu_type;
        self.context.party.action = action;
        self.context.party.exit_callback = callback;
        if let Some(layout) = layout {
            self.context.party.layout = layout;
        }
        self.party_message = message;
        self.task = task;
        self.exit_override = None;
        s.effect(Effect::ResetPartyInternal);
        let slot = self.context.party.slot;
        if !keep_cursor || slot > 5 || !yes(s, Query::PartySlotHasSpecies(slot)) {
            self.context.party.slot = 0;
        }
        s.effect(Effect::SetTextAutoScroll(false));
        s.effect(Effect::CalculatePartyCount);
        self.sub_state = 0;
        self.set_callback(Callback::InitParty, s);
    }
    /// None arguments are native LAST/NULL sentinels, not reset-to-default.
    pub fn init_bag(
        &mut self,
        location: Option<BagLocation>,
        pocket: Option<u8>,
        callback: Option<Callback>,
        s: &mut impl Services,
    ) {
        s.effect(Effect::NullBagBufferPointers);
        if !yes(s, Query::AllocBagDisplay) {
            // Native allocation failure uses the argument (possibly NULL),
            // rather than substituting the saved persistent Bag callback.
            self.set_callback(callback.unwrap_or(Callback::Host(0)), s);
            return;
        }
        if let Some(location) = location {
            self.context.bag.location = location;
        }
        if let Some(callback) = callback {
            self.context.bag.callback = callback;
        }
        if let Some(pocket) = pocket.filter(|p| *p < 3) {
            self.context.bag.pocket = pocket;
        }
        self.exit_override = None;
        self.sub_state = 0;
        s.effect(Effect::ResetBagDisplay);
        s.effect(Effect::SetTextAutoScroll(false));
        self.context.selected_item = 0;
        self.set_callback(Callback::InitBag, s);
    }
    pub fn init_pouch(
        &mut self,
        kind: Option<PouchKind>,
        callback: Option<Callback>,
        allow_select: Option<bool>,
        s: &mut impl Services,
    ) {
        if !yes(s, Query::AllocPouchResources) {
            self.set_callback(callback.unwrap_or(Callback::Host(0)), s);
            return;
        }
        if let Some(kind) = kind {
            self.context.pouch.kind = kind;
        }
        if let Some(callback) = callback {
            self.context.pouch.saved_callback = callback;
        }
        if let Some(allow) = allow_select {
            self.context.pouch.allow_select = allow;
        }
        self.exit_override = None;
        self.sub_state = 0;
        s.effect(Effect::ResetPouchResources);
        s.effect(Effect::SetTextAutoScroll(false));
        self.context.selected_item = 0;
        self.set_callback(Callback::InitPouch, s);
    }
    pub fn cursor_give(&mut self, s: &mut impl Services) {
        s.effect(Effect::PlaySelect);
        self.context.origin = Some(GiveOrigin::PartySelected {
            party: self.context.party,
            via: SelectionSource::Bag,
        });
        self.exit_override = Some(Callback::SelectBagItemToGive);
        self.close_party(s);
    }
    pub fn close_party(&mut self, s: &mut impl Services) {
        Self::fade(s, -2, 0, 16);
        self.set_task(Task::CloseParty, s);
    }
    fn start_win0(&mut self, position: i16, speed: i16, s: &mut impl Services) {
        self.win0 = Some(Win0 { position, speed });
        s.effect(Effect::CreateWin0Task { position, speed });
    }
    fn close_bag_win0(&mut self, s: &mut impl Services) {
        self.start_win0(-16, 16, s);
        self.context.bag.bag_open = false;
    }
    pub fn cancel_bag(&mut self, s: &mut impl Services) {
        s.effect(Effect::PlaySelect);
        self.context.selected_item = 0;
        self.close_bag_win0(s);
        self.set_task(Task::StartBagExit, s);
    }
    pub fn select_bag_item(&mut self, item: u16, s: &mut impl Services) {
        s.effect(Effect::PlaySelect);
        self.context.selected_item = item;
        s.effect(Effect::RemoveBagInputArrows);
        s.effect(Effect::SaveSelectedBagPosition);
        self.read_bag_list_position(s);
        self.set_task(Task::BagContext, s);
    }
    pub fn normal_bag_give(&mut self, s: &mut impl Services) {
        use Effect::*;
        let item = self.context.selected_item;
        s.effect(HideBagGiveWindows);
        s.effect(RestoreBagWindowTilemaps);
        if !yes(s, Query::IsWritingMailAllowed(item)) {
            s.effect(PrintBagCantWriteMail);
            self.set_task(Task::BagWaitMessage, s);
        } else if s.query(Query::ItemImportance(item)) != 0 {
            s.effect(PrintBagItemCantBeHeld);
            self.set_task(Task::BagWaitMessage, s);
        } else if s.query(Query::PartyCount) == 0 {
            s.effect(PrintBagNoPokemon);
            self.set_task(Task::BagWaitMessage, s);
        } else {
            self.context.origin = Some(GiveOrigin::NormalBag {
                bag: self.context.bag,
            });
            self.exit_override = Some(Callback::ChooseMonToGiveItem);
            self.set_task(Task::StartBagExit, s);
        }
    }
    pub fn normal_pouch_give(&mut self, s: &mut impl Services) {
        s.effect(Effect::HidePouchGiveWindows);
        s.effect(Effect::RestorePouchWindowTilemaps);
        if s.query(Query::PartyCount) == 0 {
            s.effect(Effect::PrintPouchNoPokemon);
            self.set_task(Task::PouchWaitMessage, s);
        } else {
            self.context.origin = Some(GiveOrigin::NormalPouch {
                pouch: self.context.pouch,
            });
            self.exit_override = Some(Callback::ChooseMonToGiveItem);
            self.set_task(Task::StartPouchExit, s);
        }
    }
    pub fn select_pouch_item(&mut self, item: u16, s: &mut impl Services) {
        s.effect(Effect::PlaySelect);
        s.effect(Effect::DestroyPouchScrollArrows);
        self.context.selected_item = item;
        self.read_pouch_list_position(s);
        self.set_task(Task::PouchContext, s);
    }
    pub fn cancel_pouch(&mut self, s: &mut impl Services) {
        s.effect(Effect::PlaySelect);
        self.context.selected_item = 0;
        self.start_pouch_exit(s);
    }
    fn field_give(&mut self, s: &mut impl Services) {
        let item = self.context.selected_item;
        if !yes(s, Query::IsWritingMailAllowed(item)) {
            s.effect(Effect::PrintBagCantWriteMail);
            self.set_task(Task::BagWaitMessage, s);
        } else if item == 364 || item == 365 {
            // Containers are identified by native item IDs, not merely pocket.
            match item {
                364 => {
                    self.exit_override = Some(Callback::GoToTmCaseGive);
                    self.start_bag_exit(s);
                }
                365 => {
                    self.exit_override = Some(Callback::GoToBerryPouchGive);
                    self.start_bag_exit(s);
                }
                _ => unreachable!("native container IDs checked above"),
            }
        } else if self.context.bag.pocket != 1 && s.query(Query::ItemImportance(item)) == 0 {
            self.close_bag_win0(s);
            self.set_task(Task::StartBagExit, s);
        } else {
            s.effect(Effect::PrintBagItemCantBeHeld);
            self.set_task(Task::BagWaitMessage, s);
        }
    }
    fn start_bag_exit(&mut self, s: &mut impl Services) {
        Self::fade(s, -2, 0, 16);
        self.set_task(Task::WaitBagExit, s);
    }
    fn start_pouch_exit(&mut self, s: &mut impl Services) {
        Self::fade(s, -2, 0, 16);
        self.set_task(Task::WaitPouchExit, s);
    }
    fn handle_action(&mut self, a: Action, s: &mut impl Services) {
        match a {
            Action::None => {}
            Action::PartyItemGive => self.cursor_give(s),
            Action::SelectBagItem(i) => self.select_bag_item(i, s),
            Action::CancelBag => self.cancel_bag(s),
            Action::NormalBagGive => self.normal_bag_give(s),
            Action::SelectPouchItem(i) => self.select_pouch_item(i, s),
            Action::CancelPouch => self.cancel_pouch(s),
            Action::NormalPouchGive => self.normal_pouch_give(s),
            Action::SelectMon(slot) => {
                self.context.party.slot = slot;
                s.effect(Effect::PlaySelect);
                self.set_task(Task::GiveItemToSelectedMon, s);
                // HandleChooseMonSelection directly calls the give child;
                // changing a task pointer alone would not run that new task.
                s.effect(Effect::RunReadyTask(Task::GiveItemToSelectedMon));
                let a = s.run_ready_task(Task::GiveItemToSelectedMon);
                self.handle_action(a, s);
            }
            Action::CancelParty => {
                self.context.party.slot = 7;
                s.effect(Effect::PlaySelect);
                self.close_party(s);
            }
            Action::ChildClose { writer } => {
                if writer {
                    self.exit_override = Some(
                        if self
                            .context
                            .origin
                            .is_some_and(GiveOrigin::uses_new_party_picker)
                        {
                            Callback::WriteMailToGiveMonFromBag
                        } else {
                            Callback::WriteMailToGiveMon
                        },
                    );
                }
                self.close_party(s);
            }
            Action::ChildReturnChoose => self.set_task(Task::ChooseMon, s),
            Action::ChildContinue => self.set_task(Task::ItemChild, s),
            Action::SelectionWindowReady => self.set_task(Task::SelectionInput, s),
            Action::ReturnBagInput => self.set_task(Task::BagInput, s),
            Action::BeginBagPocketSwitch => self.set_task(Task::BagPocketSwitch, s),
            Action::CompleteBagPocketSwitch => self.set_task(Task::BagInput, s),
            Action::ReturnPouchInput => self.set_task(Task::PouchInput, s),
            Action::CloseParty => self.close_party(s),
        }
    }

    /// One active callback2 invocation. SetMainCallback only changes the next
    /// invocation. Direct calls made by the original callback remain explicit.
    pub fn main_callback(&mut self, s: &mut impl Services) {
        use Callback::*;
        match self.callback {
            InitParty => loop {
                if yes(s, Query::MenuHelpersShouldWaitForLinkRecv)
                    || self.party_init_step(s)
                    || yes(s, Query::MenuHelpersIsLinkActive)
                    || s.should_yield_init()
                {
                    break;
                }
            },
            InitBag => loop {
                if yes(s, Query::IsActiveOverworldLinkBusy)
                    || self.bag_init_step(s)
                    || yes(s, Query::MenuHelpersIsLinkActive)
                    || s.should_yield_init()
                {
                    break;
                }
            },
            InitPouch => loop {
                if yes(s, Query::IsActiveOverworldLinkBusy)
                    || self.pouch_init_step(s)
                    || yes(s, Query::MenuHelpersIsLinkActive)
                    || s.should_yield_init()
                {
                    break;
                }
            },
            RunParty | RunBag | RunPouch => self.run_callback(s),
            SelectBagItemToGive | ReturnToSelectingBag => {
                self.init_bag(Some(BagLocation::Party), None, Some(GiveHoldItem), s);
            }
            ReturnToBag => self.init_bag(None, None, None, s),
            ReturnToBerryPouch => self.init_pouch(None, None, None, s),
            GoToBerryPouchGive => {
                if let Some(GiveOrigin::PartySelected { via, .. }) = &mut self.context.origin {
                    *via = SelectionSource::BerryPouch;
                }
                self.init_pouch(
                    Some(PouchKind::FromPartyGive),
                    Some(ReturnToSelectingBag),
                    Some(false),
                    s,
                );
            }
            GoToTmCaseGive => {
                if let Some(GiveOrigin::PartySelected { via, .. }) = &mut self.context.origin {
                    *via = SelectionSource::TmCase;
                }
                s.effect(Effect::EnterTmCaseGive);
            }
            ReturnToTmCase => s.effect(Effect::ReturnToTmCase),
            ChooseMonToGiveItem => {
                let item = self.context.selected_item;
                let callback = match s.query(Query::ItemPocket(item)) {
                    4 => ReturnToTmCase,
                    5 => ReturnToBerryPouch,
                    _ => ReturnToBag,
                };
                self.init_party(0, Some(0), 5, false, 6, Task::ChooseMon, callback, s);
                // This assignment follows InitPartyMenu even if allocation
                // failed and scheduled the parent's callback instead.
                self.context.party.bag_item = item;
            }
            GiveHoldItem => {
                let party = self.context.party;
                let item = self.context.selected_item;
                let task = if item == 0 {
                    Task::TryCreateSelectionWindow
                } else if s.query(Query::HeldItem(party.slot)) != 0 {
                    Task::SwitchHoldItemsPrompt
                } else if yes(s, Query::ItemIsMail(item)) {
                    s.effect(Effect::RemoveOneSelectedPaper);
                    s.effect(Effect::GiveSelectedMailToMon(party.slot));
                    // CB2_GiveHoldItem calls CB2_WriteMailToGiveMon directly.
                    // It neither reloads Party nor starts another close.
                    self.set_callback(WriteMailToGiveMon, s);
                    self.enter_writer(false, s);
                    return;
                } else {
                    Task::GiveHoldItem
                };
                self.init_party(
                    party.menu_type,
                    None,
                    party.action,
                    true,
                    127,
                    task,
                    party.exit_callback,
                    s,
                );
            }
            WriteMailToGiveMon | WriteMailToGiveMonFromBag => {
                if !self.writer_entered {
                    self.enter_writer(self.callback == WriteMailToGiveMonFromBag, s);
                }
            }
            ReturnFromWritingMail => {
                if let Some(wrote) = self.writer_result.take() {
                    let picker = self
                        .context
                        .origin
                        .is_some_and(GiveOrigin::uses_new_party_picker);
                    let party = self.context.party;
                    if !wrote && picker {
                        self.set_callback(party.exit_callback, s);
                    } else {
                        let task = if wrote {
                            Task::WrittenMailReceipt
                        } else {
                            Task::TryCreateSelectionWindow
                        };
                        let message = if picker { 127 } else { 0 };
                        self.init_party(
                            party.menu_type,
                            None,
                            party.action,
                            true,
                            message,
                            task,
                            party.exit_callback,
                            s,
                        );
                    }
                }
            }
            Host(id) => s.effect(Effect::CallHost(id)),
        }
    }

    pub fn vblank_callback(&mut self, s: &mut impl Services) {
        if self.vblank.is_some() {
            s.effect(Effect::LoadOam);
            s.effect(Effect::ProcessSpriteCopyRequests);
            s.effect(Effect::TransferPlttBuffer);
        }
    }

    fn enter_writer(&mut self, from_picker: bool, s: &mut impl Services) {
        self.writer_entered = true;
        if from_picker {
            s.effect(Effect::GiveSelectedMailToMon(self.context.party.slot));
        }
        s.effect(Effect::EnterWriteMail { from_picker });
    }

    /// Called after the real writer completed its native commit/cancel data
    /// operations. Only schedules the original return callback; its Party
    /// allocation or saved-parent callback occurs on the next CB2 invocation.
    pub fn written_mail_return(&mut self, wrote: bool, s: &mut impl Services) {
        self.writer_result = Some(wrote);
        self.set_callback(Callback::ReturnFromWritingMail, s);
    }

    fn run_callback(&mut self, s: &mut impl Services) {
        use Effect::*;
        s.effect(RunTasks);
        // The priority-0 menu task precedes a newly inserted WIN0 task. Its
        // pointer is sampled once: changing it never recursively calls it.
        self.run_task(s);
        if let Some(mut win) = self.win0 {
            win.position += win.speed;
            let value = if win.position > 160 {
                160
            } else {
                win.position
            };
            s.effect(SetWin0V(value as u16));
            if (win.speed == 16 && win.position == 160) || (win.speed == -16 && win.position == 0) {
                self.win0 = None;
                s.effect(DestroyWin0Task);
            } else {
                self.win0 = Some(win);
            }
        }
        // This is still the old active callback's tail after a task changes
        // callback2 and destroys its own screen resources.
        s.effect(AnimateSprites);
        s.effect(BuildOamBuffer);
        s.effect(DoScheduledBgCopies);
        s.effect(UpdatePaletteFade);
    }

    fn run_task(&mut self, s: &mut impl Services) {
        use Effect::*;
        match self.task {
            Task::CloseParty | Task::ExitPartyFailure => {
                if !yes(s, Query::PaletteFadeActive) {
                    if self.task == Task::CloseParty && self.context.party.menu_type == 1 {
                        s.effect(UpdatePartyToFieldOrder);
                    }
                    let callback = if self.task == Task::ExitPartyFailure {
                        self.context.party.exit_callback
                    } else {
                        self.exit_override
                            .unwrap_or(self.context.party.exit_callback)
                    };
                    self.set_callback(callback, s);
                    s.effect(FreePartyPointers);
                    self.destroy_task(s);
                }
            }
            Task::StartBagExit => self.start_bag_exit(s),
            Task::WaitBagExit => {
                if !yes(s, Query::PaletteFadeActive) && self.win0.is_none() {
                    s.effect(DestroyBagList);
                    s.effect(SaveBagListPosition);
                    self.read_bag_list_position(s);
                    self.set_callback(self.exit_override.unwrap_or(self.context.bag.callback), s);
                    s.effect(DestroyBagScrollArrows);
                    s.effect(DestroyBagResources);
                    self.destroy_task(s);
                }
            }
            Task::ExitBagFailure => {
                if !yes(s, Query::PaletteFadeActive) {
                    self.set_callback(self.context.bag.callback, s);
                    s.effect(DestroyBagResources);
                    self.destroy_task(s);
                }
            }
            Task::StartPouchExit => self.start_pouch_exit(s),
            Task::WaitPouchExit => {
                if !yes(s, Query::PaletteFadeActive) {
                    s.effect(DestroyPouchList);
                    s.effect(SavePouchListPosition);
                    self.read_pouch_list_position(s);
                    self.set_callback(
                        self.exit_override
                            .unwrap_or(self.context.pouch.saved_callback),
                        s,
                    );
                    s.effect(DestroyPouchScrollArrows);
                    s.effect(DestroyPouchResources);
                    self.destroy_task(s);
                }
            }
            Task::ExitPouchFailure => {
                if !yes(s, Query::PaletteFadeActive) {
                    self.set_callback(self.context.pouch.saved_callback, s);
                    s.effect(DestroyPouchResources);
                    self.destroy_task(s);
                }
            }
            Task::BagContext if self.context.bag.location == BagLocation::Party => {
                self.field_give(s)
            }
            Task::PouchContext if self.context.pouch.kind == PouchKind::FromPartyGive => {
                if yes(s, Query::IsHoldingItemAllowed(self.context.selected_item)) {
                    self.exit_override = Some(Callback::GiveHoldItem);
                    self.set_task(Task::StartPouchExit, s);
                } else {
                    s.effect(PrintPouchItemCantBeHeld);
                    self.set_task(Task::PouchWaitMessage, s);
                }
            }
            Task::None => {}
            task => {
                // Native owner gates precede input/child execution. Child
                // tasks additionally keep their own printer/link semantics.
                let blocked = match task {
                    Task::BagInput => {
                        yes(s, Query::PaletteFadeActive)
                            || self.win0.is_some()
                            || yes(s, Query::IsActiveOverworldLinkBusy)
                    }
                    Task::PouchInput => {
                        yes(s, Query::PaletteFadeActive) || yes(s, Query::IsActiveOverworldLinkBusy)
                    }
                    Task::ChooseMon | Task::SelectionInput => {
                        yes(s, Query::PaletteFadeActive)
                            || yes(s, Query::MenuHelpersShouldWaitForLinkRecv)
                    }
                    Task::GiveHoldItem | Task::SwitchHoldItemsPrompt | Task::WrittenMailReceipt => {
                        yes(s, Query::PaletteFadeActive)
                    }
                    _ => false,
                };
                if !blocked {
                    s.effect(RunReadyTask(task));
                    let action = s.run_ready_task(task);
                    self.handle_action(action, s);
                }
            }
        }
    }

    fn party_init_step(&mut self, s: &mut impl Services) -> bool {
        use Effect::*;
        match self.main_state {
            0 => {
                self.vblank = None;
                s.effect(NullVideoCallbacks);
                s.effect(ResetVramOamAndBgCntRegs);
                s.effect(ClearScheduledBgCopies);
            }
            1 => s.effect(ScanlineEffectStop),
            2 => {
                s.effect(ResetPaletteFade);
                s.effect(SetPaletteTransferDisabled(true));
            }
            3 => s.effect(ResetSpriteData),
            4 => s.effect(FreeAllSpritePalettes),
            5 => {
                if !yes(s, Query::MenuHelpersIsLinkActive) {
                    s.effect(ResetTasks);
                    self.win0 = None;
                }
            }
            6 => s.effect(SetPartyMonsAllowedInMinigame),
            7 => {
                if !yes(s, Query::AllocPartyBg) {
                    Self::fade(s, -2, 0, 16);
                    self.create_task(Task::ExitPartyFailure, s);
                    self.set_vblank(Some(Screen::Party), s);
                    self.set_callback(Callback::RunParty, s);
                    return true;
                }
                self.sub_state = 0;
            }
            8 => {
                if self.party_bg_gfx(s) {
                    self.main_state += 1;
                }
                return false;
            }
            9 => s.effect(InitPartyWindows(self.context.party.layout)),
            10 => {
                s.effect(InitPartyBoxes(self.context.party.layout));
                self.sub_state = 0;
            }
            11 => s.effect(LoadHeldItemIcons),
            12 => s.effect(LoadPartyPokeballGfx),
            13 => s.effect(LoadPartyAilmentGfx),
            14 => s.effect(LoadMonIconPalettes),
            15 | 16 => {
                s.effect(if self.main_state == 15 {
                    CreatePartyMonSprites(self.sub_state)
                } else {
                    RenderPartyBox(self.sub_state)
                });
                self.sub_state += 1;
                if self.sub_state == 6 {
                    self.sub_state = 0;
                    self.main_state += 1;
                }
                return false;
            }
            17 => s.effect(CreateCancelConfirmSprites),
            18 => s.effect(CreateCancelConfirmWindows(
                self.context.party.menu_type == 4,
            )),
            19 => s.effect(SetHelpContext(Screen::Party)),
            20 => {
                self.create_task(self.task, s);
                s.effect(DisplayPartyMessage(self.party_message));
            }
            21 => s.effect(BlendAllBlack),
            22 => {
                Self::fade(s, -2, 16, 0);
                s.effect(SetPaletteTransferDisabled(false));
            }
            _ => {
                self.set_vblank(Some(Screen::Party), s);
                self.set_callback(Callback::RunParty, s);
                return true;
            }
        }
        self.main_state += 1;
        false
    }

    fn party_bg_gfx(&mut self, s: &mut impl Services) -> bool {
        use Effect::*;
        match self.sub_state {
            0 => {
                s.effect(PartyMallocDecompressBg);
                s.effect(PartyLoadBgTiles);
            }
            1 => {
                if yes(s, Query::IsDma3ManagerBusyWithBgCopy) {
                    return false;
                }
                s.effect(PartyDecompressTilemap);
            }
            2 => {
                s.effect(PartyLoadPalette);
                s.effect(PartyCopyPaletteBuffer);
            }
            3..=7 => s.effect(PartyPaletteBufferCopy(self.sub_state + 1)),
            _ => return true,
        }
        self.sub_state += 1;
        false
    }

    fn bag_init_step(&mut self, s: &mut impl Services) -> bool {
        use Effect::*;
        match self.main_state {
            0 => {
                self.vblank = None;
                s.effect(NullVideoCallbacks);
                s.effect(ClearScheduledBgCopies);
            }
            1 => s.effect(ScanlineEffectStop),
            2 => s.effect(FreeAllSpritePalettes),
            3 => {
                s.effect(ResetPaletteFade);
                s.effect(SetPaletteTransferDisabled(true));
            }
            4 => s.effect(ResetSpriteData),
            5 => s.effect(ResetItemMenuIconState),
            6 => {
                if !yes(s, Query::MenuHelpersIsLinkActive) {
                    s.effect(ResetTasks);
                    self.win0 = None;
                }
            }
            7 => {
                if !yes(s, Query::AllocBagBg) {
                    self.abort_bag(s);
                    return true;
                }
                self.sub_state = 0;
            }
            8 => {
                if self.bag_bg_gfx(s) {
                    self.main_state += 1;
                }
                return false;
            }
            9 => s.effect(InitBagWindows),
            10 => {
                s.effect(CalculateAllBagListSizes);
                s.effect(CalculateInitialBagCursor);
                let mut totals = [0; 3];
                for pocket in 0..3 {
                    let total = s.query(Query::BagItemCount(pocket)) as u16 + 1;
                    totals[pocket as usize] = total;
                    let max = total.min(6);
                    let row = &mut self.context.bag.cursor[pocket as usize];
                    let scroll = &mut self.context.bag.scroll[pocket as usize];
                    sanitize_selection(row, scroll, total, max);
                }
                s.effect(UpdateBagScrollPositions);
                for pocket in 0..3 {
                    let total = totals[pocket];
                    update_scroll_offset(
                        &mut self.context.bag.cursor[pocket],
                        &mut self.context.bag.scroll[pocket],
                        total,
                        total.min(6),
                        3,
                    );
                }
            }
            11 => {
                if !yes(s, Query::AllocBagListBuffers) {
                    self.abort_bag(s);
                    return true;
                }
            }
            12 => s.effect(BuildBagList(self.context.bag.pocket)),
            13 => s.effect(if self.context.bag.location == BagLocation::ItemPc {
                BagDrawDepositItemTextBox
            } else {
                PrintBagPocketName
            }),
            14 => {
                self.create_task(Task::BagInput, s);
                let bag = self.context.bag;
                let pocket = bag.pocket as usize;
                s.effect(InitBagList {
                    pocket: bag.pocket,
                    cursor: bag.cursor[pocket],
                    scroll: bag.scroll[pocket],
                });
            }
            15 => s.effect(CreateBagSprite(self.context.bag.pocket)),
            16 => {
                s.effect(CreateBagPocketScrollArrows);
                s.effect(CreateBagPocketSwitchArrows);
            }
            17 => s.effect(CreateBagSwapLine),
            18 => {
                s.effect(SetBackdropBlack);
                s.effect(SetWinIn(0));
                s.effect(SetWinOut(63));
                s.effect(BlendAllBlack);
                Self::fade(s, 0, 16, 0);
                s.effect(SetWin0H(240));
                if self.context.bag.bag_open {
                    s.effect(SetWin0V(0));
                } else {
                    s.effect(SetWin0V(160));
                    self.start_win0(192, -16, s);
                    self.context.bag.bag_open = true;
                }
            }
            19 => {
                s.effect(SetHelpContext(Screen::Bag));
                s.effect(SetPaletteTransferDisabled(false));
            }
            _ => {
                self.set_vblank(Some(Screen::Bag), s);
                self.set_callback(Callback::RunBag, s);
                return true;
            }
        }
        self.main_state += 1;
        false
    }

    fn bag_bg_gfx(&mut self, s: &mut impl Services) -> bool {
        use Effect::*;
        match self.sub_state {
            0 => {
                s.effect(ResetTempTileDataBuffers);
                s.effect(DecompressBgTiles(Screen::Bag));
            }
            1 => {
                if yes(s, Query::FreeTempTileDataBuffersIfPossible) {
                    return false;
                }
                s.effect(if self.context.bag.location == BagLocation::ItemPc {
                    BagDecompressPcTilemap
                } else {
                    DecompressBgTilemap(Screen::Bag)
                });
            }
            2 => {
                s.effect(LoadBgPalette(Screen::Bag));
                if !yes(s, Query::BagIsTutorial) && s.query(Query::PlayerGender) != 0 {
                    s.effect(LoadFemaleBgPalette(Screen::Bag));
                }
            }
            3 => {
                let female = !yes(s, Query::BagIsTutorial) && s.query(Query::PlayerGender) != 0;
                s.effect(LoadBagSpriteSheet { female });
            }
            4 => s.effect(LoadBagSpritePalette),
            5 => s.effect(LoadBagSwapSpriteSheet),
            _ => {
                s.effect(LoadBagSwapSpritePalette);
                self.sub_state = 0;
                return true;
            }
        }
        self.sub_state += 1;
        false
    }

    fn abort_bag(&mut self, s: &mut impl Services) {
        Self::fade(s, -2, 0, 16);
        self.create_task(Task::ExitBagFailure, s);
        self.set_vblank(Some(Screen::Bag), s);
        self.set_callback(Callback::RunBag, s);
    }

    fn pouch_init_step(&mut self, s: &mut impl Services) -> bool {
        use Effect::*;
        match self.main_state {
            0 => {
                self.vblank = None;
                s.effect(NullVideoCallbacks);
                s.effect(ClearScheduledBgCopies);
            }
            1 => s.effect(ScanlineEffectStop),
            2 => s.effect(FreeAllSpritePalettes),
            3 => s.effect(ResetPaletteFade),
            4 => s.effect(ResetSpriteData),
            5 => s.effect(ResetItemMenuIconState),
            6 => {
                if !yes(s, Query::MenuHelpersIsLinkActive) {
                    s.effect(ResetTasks);
                    self.win0 = None;
                }
            }
            7 => {
                s.effect(InitPouchBgs);
                self.sub_state = 0;
            }
            8 => {
                if self.pouch_bg_gfx(s) {
                    self.main_state += 1;
                }
                return false;
            }
            9 => s.effect(InitPouchWindows),
            10 => {
                s.effect(SortAndCountBerries);
                s.effect(SanitizePouchSelection);
                let count = s.query(Query::PouchItemCount) as u16;
                let total = count + u16::from(self.context.pouch.kind != PouchKind::Other(5));
                let max = total.min(7);
                sanitize_selection(
                    &mut self.context.pouch.row,
                    &mut self.context.pouch.scroll,
                    total,
                    max,
                );
                s.effect(UpdatePouchScrollOffset);
                update_scroll_offset(
                    &mut self.context.pouch.row,
                    &mut self.context.pouch.scroll,
                    total,
                    max,
                    4,
                );
            }
            11 => {
                if !yes(s, Query::AllocPouchListBuffers) {
                    Self::fade(s, -2, 0, 16);
                    self.create_task(Task::ExitPouchFailure, s);
                    self.set_vblank(Some(Screen::BerryPouch), s);
                    self.set_callback(Callback::RunPouch, s);
                    return true;
                }
            }
            12 => s.effect(BuildPouchList),
            13 => s.effect(PrintPouchHeader),
            14 => {
                self.create_task(Task::PouchInput, s);
                s.effect(InitPouchList {
                    scroll: self.context.pouch.scroll,
                    row: self.context.pouch.row,
                });
            }
            15 => s.effect(CreatePouchSprite),
            16 => s.effect(CreatePouchScrollArrows),
            17 => s.effect(BlendAllBlack),
            18 => Self::fade(s, -2, 16, 0),
            _ => {
                self.set_vblank(Some(Screen::BerryPouch), s);
                self.set_callback(Callback::RunPouch, s);
                return true;
            }
        }
        self.main_state += 1;
        false
    }

    fn pouch_bg_gfx(&mut self, s: &mut impl Services) -> bool {
        use Effect::*;
        match self.sub_state {
            0 => {
                s.effect(ResetTempTileDataBuffers);
                s.effect(DecompressBgTiles(Screen::BerryPouch));
            }
            1 => {
                if yes(s, Query::FreeTempTileDataBuffersIfPossible) {
                    return false;
                }
                s.effect(DecompressBgTilemap(Screen::BerryPouch));
            }
            2 => {
                s.effect(LoadBgPalette(Screen::BerryPouch));
                if s.query(Query::PlayerGender) != 0 {
                    s.effect(LoadFemaleBgPalette(Screen::BerryPouch));
                }
            }
            3 => s.effect(LoadPouchSpriteSheet),
            _ => {
                s.effect(LoadPouchSpritePalette);
                self.sub_state = 0;
                return true;
            }
        }
        self.sub_state += 1;
        false
    }

    fn read_bag_list_position(&mut self, s: &mut impl Services) {
        let pocket = self.context.bag.pocket;
        self.context.bag.cursor[pocket as usize] = s.query(Query::BagListRow(pocket)) as u16;
        self.context.bag.scroll[pocket as usize] = s.query(Query::BagListScroll(pocket)) as u16;
    }
    fn read_pouch_list_position(&mut self, s: &mut impl Services) {
        self.context.pouch.row = s.query(Query::PouchListRow) as u16;
        self.context.pouch.scroll = s.query(Query::PouchListScroll) as u16;
    }
}

// Literal control of PocketCalculateInitialCursorPosAndItemsAbove and the
// analogous Berry Pouch sanitizer. The row assignment deliberately uses
// total - 1, rather than an invented absolute-index clamp.
pub(crate) fn sanitize_selection(row: &mut u16, scroll: &mut u16, total: u16, max: u16) {
    if *scroll != 0 && u32::from(*scroll) + u32::from(max) > u32::from(total) {
        *scroll = total - max;
    }
    if u32::from(*scroll) + u32::from(*row) >= u32::from(total) {
        *row = if total < 2 { 0 } else { total - 1 };
    }
}

// C re-evaluates the decreasing row in the loop condition. Replacing this
// with row=min(row,threshold) moves too many entries on returning to a list.
pub(crate) fn update_scroll_offset(
    row: &mut u16,
    scroll: &mut u16,
    total: u16,
    max: u16,
    threshold: u16,
) {
    if *row > threshold {
        let mut i = 0u16;
        while i <= *row - threshold {
            if u32::from(*scroll) + u32::from(max) == u32::from(total) {
                break;
            }
            *row -= 1;
            *scroll += 1;
            i += 1;
        }
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-mailbox/tests/party_bag_parent_original.rs"]
mod original_selection_tests;

#[cfg(test)]
#[path = "../../../../assets/recreation-mailbox/tests/party_bag_parent_control_original.rs"]
mod control_original_tests;
#[cfg(test)]
#[path = "../../../../assets/recreation-mailbox/tests/party_bag_parent_routes_original.rs"]
mod routes_original_tests;
