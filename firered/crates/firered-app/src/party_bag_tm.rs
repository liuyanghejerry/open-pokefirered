//! TM CASE leaf used by the Party held-item parent callbacks.
//!
//! Control follows tm_case.c's blocking init, graphics busy gate, list task,
//! error printer and close callback. Native assets, list navigation, palette
//! fade and sprite routines are reused; no PC storage callback is substituted.
use crate::fade::{FadeColor, PaletteFade};
use crate::mail_message::MailMessage;
use crate::party_bag_parent::Callback as ParentCallback;
use crate::storage_item_bag::{BagMessage, BagPosition, BagRow, BagScreen, BagView};
use crate::storage_item_bag_render::{self as render, BagSprites};
use dotzuki_engine::render::{FrameBuffer, Rgba};
use dotzuki_renderer::input::InputState;
use firered_data::{ItemDb, TextWindow};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Field,
    GiveParty,
    Sell,
    GivePc,
    Pokedude,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TmContext {
    pub mode: Mode,
    pub saved_callback: ParentCallback,
    pub allow_select_close: bool,
    pub position: BagPosition,
}
impl TmContext {
    pub fn give_party(saved_callback: ParentCallback, position: BagPosition) -> Self {
        Self {
            mode: Mode::GiveParty,
            saved_callback,
            allow_select_close: false,
            position,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Input {
    pub new_keys: u16,
    pub repeated_keys: u16,
    pub held_keys: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Selected(u16),
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Callback {
    Enter,
    Init,
    Run,
    Returned,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Task {
    None,
    ListInput,
    Selected,
    ErrorPrinter,
    WaitFade,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    AllocationFailed,
    InvalidTmItem(u16),
    Printer(String),
    UnsupportedMode(Mode),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Query {
    AllocDynamicResources,
    IsActiveOverworldLinkBusy,
    MenuHelpersIsLinkActive,
    FreeTempTileDataBuffersIfPossible,
    PlayerGender,
    TextSpeed,
    ItemCount,
    ItemAt(usize),
    QuantityAt(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    ResetBufferPointersNoFree,
    ResetDynamicResources,
    SetMainCallback(Callback),
    NullVideoCallbacks,
    ClearScheduledBgCopies,
    ScanlineEffectStop,
    FreeAllSpritePalettes,
    ResetPaletteFade,
    ResetSpriteData,
    ResetTasks,
    LoadBgTemplates,
    InitWindowTemplatesAndPals,
    ResetTempTileDataBuffers,
    DecompressTilesToVram,
    DecompressBackgroundTilemap,
    DecompressForegroundTilemap,
    LoadBgPalette {
        female: bool,
    },
    LoadDiscSpriteSheet,
    LoadDiscTypePalettes,
    SortPocketAndPlaceHmsFirst,
    CountTms,
    InitListPositions,
    UpdateVisualOffset,
    DrawMoveInfoLabels,
    CreateListBuffers,
    InitListItems,
    PrintTitle,
    CreateListInputTask,
    InitList {
        scroll: u16,
        row: u16,
    },
    CreateScrollArrows,
    RemoveScrollArrows,
    CreateDiscSprite(u16),
    BlendAllBlack,
    BeginPaletteFade {
        delay: i8,
        start: u8,
        end: u8,
    },
    SetVBlankCallback(bool),
    RunTasks,
    AnimateSprites,
    BuildOamBuffer,
    DoScheduledBgCopies,
    UpdatePaletteFade,
    LoadOam,
    ProcessSpriteCopyRequests,
    TransferPlttBuffer,
    PlaySelect,
    SetDescriptionShade(bool),
    PrintSelectedCursor,
    ChangeTask(Task),
    PrintErrorItemCantBeHeld(u16),
    DestroyListAndSavePosition,
    DestroyBuffers,
    DestroyTask,
    SetExitOverride(ParentCallback),
    SetParentCallback(ParentCallback),
    ClearMessageAndRestoreList,
    RunTextPrinters,
    /// Field/sell/tutorial policies are external owners, never silently run
    /// as GIVE_PARTY. The context is preserved for native REOPENING semantics.
    DelegateSelected {
        mode: Mode,
        item: u16,
    },
}

pub trait Services {
    fn effect(&mut self, effect: Effect);
    fn query(&mut self, query: Query) -> i32;
    /// True only while a real asynchronous transfer requires interrupt/VBlank
    /// progress; controlled synchronous leaves leave the native while intact.
    fn should_yield_init(&mut self) -> bool {
        false
    }
}

pub struct TmCaseLeaf {
    pub callback: Callback,
    pub main_state: u8,
    pub gfx_state: u8,
    pub task: Task,
    context: TmContext,
    rows: Vec<BagRow>,
    max_showed: u16,
    female: bool,
    text_speed: u8,
    selected_item: u16,
    selected_cursor: bool,
    arrows: bool,
    sprites: Option<BagSprites>,
    visible_sprites: Option<BagSprites>,
    fade: Option<PaletteFade>,
    visible_bg: u8,
    visible_obj: u8,
    visible_position: BagPosition,
    visible_selected_cursor: bool,
    visible_arrows: bool,
    visible_window: Option<TextWindow>,
    visible_ready: bool,
    vblank_enabled: bool,
    printer: Option<MailMessage>,
    error: Option<Error>,
    outcome: Option<Outcome>,
    exit_override: Option<ParentCallback>,
    frame: u32,
}

impl TmCaseLeaf {
    pub fn new(context: TmContext) -> Self {
        Self {
            callback: Callback::Enter,
            main_state: 0,
            gfx_state: 0,
            task: Task::None,
            context,
            rows: Vec::new(),
            max_showed: 1,
            female: false,
            text_speed: 1,
            selected_item: 0,
            selected_cursor: false,
            arrows: false,
            sprites: None,
            visible_sprites: None,
            fade: None,
            visible_bg: 16,
            visible_obj: 16,
            visible_position: context.position,
            visible_selected_cursor: false,
            visible_arrows: false,
            visible_window: None,
            visible_ready: false,
            vblank_enabled: false,
            printer: None,
            error: None,
            outcome: None,
            exit_override: None,
            frame: 0,
        }
    }
    pub fn context(&self) -> TmContext {
        self.context
    }
    /// Import gSpecialVar_ItemId: unlike Berry Pouch, InitTMCase preserves it.
    pub fn set_selected_item(&mut self, item: u16) {
        self.selected_item = item;
    }
    pub fn ready(&self) -> bool {
        self.callback == Callback::Run && self.task == Task::ListInput && !self.fade_active()
    }
    pub fn failure(&self) -> Option<&Error> {
        self.error.as_ref()
    }
    fn set_callback(&mut self, callback: Callback, s: &mut impl Services) {
        self.callback = callback;
        self.main_state = 0;
        s.effect(Effect::SetMainCallback(callback));
    }
    fn set_task(&mut self, task: Task, s: &mut impl Services) {
        self.task = task;
        s.effect(Effect::ChangeTask(task));
    }
    pub fn enter(&mut self, s: &mut impl Services) {
        s.effect(Effect::ResetBufferPointersNoFree);
        if s.query(Query::AllocDynamicResources) == 0 {
            // Original InitTMCase dereferences the unchecked allocation. The
            // cooperative host exposes that invalid-domain failure explicitly.
            self.error = Some(Error::AllocationFailed);
            self.set_callback(Callback::Failed, s);
            return;
        }
        s.effect(Effect::ResetDynamicResources);
        self.gfx_state = 0;
        self.task = Task::None;
        self.outcome = None;
        self.error = None;
        self.printer = None;
        self.arrows = false;
        self.selected_cursor = false;
        self.visible_ready = false;
        self.exit_override = None;
        self.set_callback(Callback::Init, s);
    }
    pub fn reopen(
        &mut self,
        mode: Option<Mode>,
        saved_callback: Option<ParentCallback>,
        allow_select_close: Option<bool>,
        s: &mut impl Services,
    ) {
        if let Some(mode) = mode {
            self.context.mode = mode;
        }
        if let Some(callback) = saved_callback {
            self.context.saved_callback = callback;
        }
        if let Some(allow) = allow_select_close {
            self.context.allow_select_close = allow;
        }
        // REOPENING/NULL/KEEP_PREV preserve all static data and selected item.
        self.enter(s);
    }
    fn fade_active(&self) -> bool {
        self.fade.as_ref().is_some_and(PaletteFade::active)
    }
    fn begin_fade(&mut self, delay: i8, start: u8, end: u8, s: &mut impl Services) {
        let obj_first = self.fade.as_ref().is_some_and(|fade| !fade.next_is_bg());
        self.fade = Some(PaletteFade::begin(
            i32::from(delay),
            start,
            end,
            FadeColor::Black,
            obj_first,
        ));
        s.effect(Effect::BeginPaletteFade { delay, start, end });
    }
    fn start_close(&mut self, s: &mut impl Services) {
        self.begin_fade(-2, 0, 16, s);
        self.set_task(Task::WaitFade, s);
    }
    fn selected(&self) -> u16 {
        self.rows
            .get(usize::from(
                self.context.position.scroll + self.context.position.row,
            ))
            .map_or(0, |row| row.item_id)
    }
    pub fn main_callback(&mut self, input: Input, s: &mut impl Services) -> Option<Outcome> {
        match self.callback {
            Callback::Enter => self.enter(s),
            Callback::Init => loop {
                if s.query(Query::IsActiveOverworldLinkBusy) != 0
                    || self.init_step(s)
                    || s.query(Query::MenuHelpersIsLinkActive) != 0
                    || s.should_yield_init()
                {
                    break;
                }
            },
            Callback::Run => {
                s.effect(Effect::RunTasks);
                self.run_task(input, s);
                s.effect(Effect::AnimateSprites);
                if let Some(sprites) = &mut self.sprites {
                    sprites.animate();
                }
                s.effect(Effect::BuildOamBuffer);
                s.effect(Effect::DoScheduledBgCopies);
                s.effect(Effect::UpdatePaletteFade);
                if let Some(fade) = &mut self.fade {
                    fade.tick();
                }
            }
            Callback::Returned | Callback::Failed => {}
        }
        self.frame = self.frame.wrapping_add(1);
        self.outcome.take()
    }
    pub fn vblank_callback(&mut self, s: &mut impl Services) {
        if !self.vblank_enabled {
            return;
        }
        s.effect(Effect::LoadOam);
        self.visible_sprites = self.sprites.clone();
        s.effect(Effect::ProcessSpriteCopyRequests);
        s.effect(Effect::TransferPlttBuffer);
        if let Some(fade) = &self.fade {
            self.visible_bg = fade.bg_coeff();
            self.visible_obj = fade.obj_coeff();
        }
        if let Some(printer) = &mut self.printer {
            printer.vblank();
        }
        self.visible_window = self
            .printer
            .as_ref()
            .and_then(MailMessage::visible)
            .cloned();
        self.visible_position = self.context.position;
        self.visible_selected_cursor = self.selected_cursor;
        self.visible_arrows = self.arrows;
        self.visible_ready = true;
    }
    fn init_step(&mut self, s: &mut impl Services) -> bool {
        use Effect::*;
        match self.main_state {
            0 => {
                self.vblank_enabled = false;
                s.effect(NullVideoCallbacks);
                s.effect(ClearScheduledBgCopies);
            }
            1 => s.effect(ScanlineEffectStop),
            2 => s.effect(FreeAllSpritePalettes),
            3 => {
                self.fade = None;
                s.effect(ResetPaletteFade);
            }
            4 => {
                self.sprites = None;
                s.effect(ResetSpriteData);
            }
            5 => s.effect(ResetTasks),
            6 => {
                s.effect(LoadBgTemplates);
                self.gfx_state = 0;
            }
            7 => s.effect(InitWindowTemplatesAndPals),
            8 => {
                if self.load_gfx(s) {
                    self.main_state += 1;
                }
                return false;
            }
            9 => s.effect(SortPocketAndPlaceHmsFirst),
            10 => {
                s.effect(CountTms);
                self.rows.clear();
                let count = s.query(Query::ItemCount).max(0) as usize;
                for index in 0..count {
                    let item = s.query(Query::ItemAt(index)) as u16;
                    if !(289..=346).contains(&item) {
                        self.error = Some(Error::InvalidTmItem(item));
                        self.set_callback(Callback::Failed, s);
                        return true;
                    }
                    self.rows.push(BagRow {
                        item_id: item,
                        quantity: s.query(Query::QuantityAt(index)) as u16,
                    });
                }
                self.max_showed = (self.rows.len() as u16 + 1).min(5);
                s.effect(InitListPositions);
                self.sanitize_position();
                s.effect(UpdateVisualOffset);
                self.update_visual_offset();
            }
            11 => s.effect(DrawMoveInfoLabels),
            12 => {
                s.effect(CreateListBuffers);
                s.effect(InitListItems);
            }
            13 => s.effect(PrintTitle),
            14 => {
                self.task = Task::ListInput;
                s.effect(CreateListInputTask);
                s.effect(InitList {
                    scroll: self.context.position.scroll,
                    row: self.context.position.row,
                });
                self.selected_cursor = false;
            }
            15 => {
                self.arrows = true;
                s.effect(CreateScrollArrows);
            }
            16 => {
                s.effect(CreateDiscSprite(self.selected()));
                self.sprites = Some(BagSprites::new(&self.view(false)));
            }
            17 => {
                self.visible_bg = 16;
                self.visible_obj = 16;
                s.effect(BlendAllBlack);
            }
            18 => self.begin_fade(0, 16, 0, s),
            _ => {
                self.vblank_enabled = true;
                s.effect(SetVBlankCallback(true));
                self.set_callback(Callback::Run, s);
                return true;
            }
        }
        self.main_state += 1;
        false
    }
    fn load_gfx(&mut self, s: &mut impl Services) -> bool {
        use Effect::*;
        match self.gfx_state {
            0 => {
                s.effect(ResetTempTileDataBuffers);
                s.effect(DecompressTilesToVram);
            }
            1 => {
                if s.query(Query::FreeTempTileDataBuffersIfPossible) != 0 {
                    return false;
                }
                s.effect(DecompressBackgroundTilemap);
            }
            2 => s.effect(DecompressForegroundTilemap),
            3 => {
                self.female = s.query(Query::PlayerGender) != 0;
                self.text_speed = s.query(Query::TextSpeed) as u8;
                s.effect(LoadBgPalette {
                    female: self.female,
                });
            }
            4 => s.effect(LoadDiscSpriteSheet),
            _ => {
                s.effect(LoadDiscTypePalettes);
                self.gfx_state = 0;
                return true;
            }
        }
        self.gfx_state += 1;
        false
    }
    fn sanitize_position(&mut self) {
        let total = self.rows.len() as u16 + 1;
        let position = &mut self.context.position;
        if position.scroll != 0 && position.scroll + self.max_showed > total {
            position.scroll = total - self.max_showed;
        }
        if position.scroll + position.row >= total {
            position.row = if total < 2 { 0 } else { total - 1 };
        }
    }
    fn update_visual_offset(&mut self) {
        let total = self.rows.len() as u16 + 1;
        let position = &mut self.context.position;
        if position.row > 3 {
            let mut i = 0;
            while i <= position.row - 3 && position.scroll + self.max_showed != total {
                position.row -= 1;
                position.scroll += 1;
                i += 1;
            }
        }
    }
    fn run_task(&mut self, input: Input, s: &mut impl Services) {
        use Effect::*;
        match self.task {
            Task::ListInput => {
                if self.fade_active() || s.query(Query::IsActiveOverworldLinkBusy) != 0 {
                    return;
                }
                let (result, changed) = self.context.position.process(
                    input.new_keys,
                    input.repeated_keys,
                    self.rows.len() as u16 + 1,
                    self.max_showed,
                    true,
                );
                if changed {
                    s.effect(PlaySelect);
                    let item = self.selected();
                    if let Some(sprites) = &mut self.sprites {
                        sprites.item_changed(item);
                    }
                }
                if input.new_keys & 4 != 0 && self.context.allow_select_close {
                    s.effect(PlaySelect);
                    self.selected_item = 0;
                    self.start_close(s);
                } else if result == -2 {
                    s.effect(PlaySelect);
                    self.selected_item = 0;
                    self.start_close(s);
                } else if result >= 0 {
                    s.effect(PlaySelect);
                    s.effect(SetDescriptionShade(true));
                    s.effect(RemoveScrollArrows);
                    s.effect(PrintSelectedCursor);
                    self.arrows = false;
                    self.selected_cursor = true;
                    if let Some(sprites) = &mut self.sprites {
                        sprites.scroll_arrows_removed();
                    }
                    self.selected_item = self.rows[result as usize].item_id;
                    self.set_task(Task::Selected, s);
                }
            }
            Task::Selected => match self.context.mode {
                Mode::GiveParty => {
                    if (339..=346).contains(&self.selected_item) {
                        self.print_error(s);
                    } else {
                        self.exit_override = Some(ParentCallback::GiveHoldItem);
                        s.effect(SetExitOverride(ParentCallback::GiveHoldItem));
                        self.start_close(s);
                    }
                }
                mode => {
                    s.effect(DelegateSelected {
                        mode,
                        item: self.selected_item,
                    });
                    self.error = Some(Error::UnsupportedMode(mode));
                }
            },
            Task::ErrorPrinter => {
                s.effect(RunTextPrinters);
                let keys = InputState::from_explicit_channels(input.held_keys, 0, input.new_keys);
                let result = self
                    .printer
                    .as_mut()
                    .map(|printer| printer.run(&keys, false));
                match result {
                    Some(Err(error)) => {
                        self.error = Some(Error::Printer(format!("{error:?}")));
                    }
                    Some(Ok(true)) if input.new_keys & 1 != 0 => {
                        s.effect(PlaySelect);
                        s.effect(DestroyListAndSavePosition);
                        s.effect(InitList {
                            scroll: self.context.position.scroll,
                            row: self.context.position.row,
                        });
                        s.effect(ClearMessageAndRestoreList);
                        self.printer = None;
                        self.selected_cursor = false;
                        s.effect(SetDescriptionShade(false));
                        self.arrows = true;
                        s.effect(CreateScrollArrows);
                        if let Some(sprites) = &mut self.sprites {
                            sprites.scroll_arrows_created();
                        }
                        self.set_task(Task::ListInput, s);
                    }
                    _ => {}
                }
            }
            Task::WaitFade => {
                if !self.fade_active() {
                    s.effect(DestroyListAndSavePosition);
                    s.effect(SetParentCallback(
                        self.exit_override.unwrap_or(self.context.saved_callback),
                    ));
                    s.effect(RemoveScrollArrows);
                    self.arrows = false;
                    s.effect(DestroyBuffers);
                    s.effect(DestroyTask);
                    self.task = Task::None;
                    self.outcome = Some(if self.selected_item == 0 {
                        Outcome::Cancelled
                    } else {
                        Outcome::Selected(self.selected_item)
                    });
                    self.set_callback(Callback::Returned, s);
                }
            }
            Task::None => {}
        }
    }
    fn print_error(&mut self, s: &mut impl Services) {
        s.effect(Effect::PrintErrorItemCantBeHeld(self.selected_item));
        match MailMessage::new(
            render::item_cant_be_held_text(self.selected_item),
            2,
            self.text_speed,
        ) {
            Ok(printer) => {
                self.printer = Some(printer);
                self.set_task(Task::ErrorPrinter, s);
            }
            Err(error) => {
                self.error = Some(Error::Printer(format!("{error:?}")));
                self.set_callback(Callback::Failed, s);
            }
        }
    }
    fn view(&self, visible: bool) -> BagView<'_> {
        let position = if visible {
            self.visible_position
        } else {
            self.context.position
        };
        let selected_item = self
            .rows
            .get(usize::from(position.scroll + position.row))
            .map_or(0, |row| row.item_id);
        BagView {
            screen: BagScreen::TmCase,
            rows: &self.rows,
            cursor: position.row,
            items_above: position.scroll,
            max_showed: self.max_showed,
            selected_item,
            female: self.female,
            frame: self.frame,
            pocket: 0,
            visual_pocket: 0,
            pocket_switch_revealed_rows: None,
            selected_cursor: if visible {
                self.visible_selected_cursor
            } else {
                self.selected_cursor
            },
            message: (if visible {
                self.visible_window.is_some()
            } else {
                self.printer.is_some()
            })
            .then_some(BagMessage::ItemCantBeHeld {
                item_id: self.selected_item,
            }),
            message_chars: Some(0),
            win0_v: 0,
            fade_bg: self.visible_bg,
            fade_obj: self.visible_obj,
            wobble_remaining: 0,
            scroll_arrows: if visible {
                self.visible_arrows
            } else {
                self.arrows
            },
            switch_arrows: false,
        }
    }
    pub fn draw(&self, fb: &mut FrameBuffer, items: &ItemDb) {
        if self.callback == Callback::Enter
            || self.callback == Callback::Init
            || !self.visible_ready
        {
            fb.clear(Rgba::BLACK);
            return;
        }
        if let Some(sprites) = &self.visible_sprites {
            render::draw(fb, &self.view(true), sprites, items);
            if let Some(window) = &self.visible_window {
                render::draw_message_pixels(fb, window, self.visible_bg);
            }
        }
    }
    pub fn debug(&self) -> serde_json::Value {
        serde_json::json!({"screen":"TmCase","callback":format!("{:?}",self.callback),
            "main_state":self.main_state,"gfx_state":self.gfx_state,"task":format!("{:?}",self.task),
            "mode":format!("{:?}",self.context.mode),"saved_callback":format!("{:?}",self.context.saved_callback),
            "allow_select_close":self.context.allow_select_close,"scroll":self.context.position.scroll,
            "row":self.context.position.row,"selected_item":self.selected_item,"displayed_item":self.selected(),
            "fade_active":self.fade_active(),"visible_bg":self.visible_bg,"visible_obj":self.visible_obj,
            "vblank_enabled":self.vblank_enabled,"failure":self.error.as_ref().map(|e|format!("{e:?}")),
            "printer":self.printer.as_ref().map(MailMessage::debug_snapshot)})
    }
}
