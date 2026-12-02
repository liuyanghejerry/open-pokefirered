//! Local FRLG `trainer_card.c` callback/task owner. Rendering never advances it.
//! The caller grants one CB2 tick and then one explicit VBlank; asynchronous
//! ARM/PPU phase and DMA duration are separate from this software callback model.
use crate::fade::{FadeBank, FadeColor, PaletteFade};
use crate::trainer_card_data::{CardData, PlayTime};
use crate::trainer_card_render::{self, Bg3Content, Side, TextVisual, VisualState};
use dotzuki_engine::render::FrameBuffer;
use dotzuki_renderer::input::{GbButton, InputState};

// include/constants/songs.h:248-250; shared SfxBus resolves the native ids.
const SE_CARD_FLIP: u16 = 242;
const SE_CARD_FLIPPING: u16 = 243;
const SE_CARD_OPEN: u16 = 244;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Effect {
    HelpContext(u16),
    PlaySe(u16),
    ReturnToField,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Callback {
    Init(u8),
    Main,
    Done,
}

#[derive(Clone, Copy, Debug, Default)]
struct Flip {
    state: u8,
    top: u16,
}

pub(crate) struct TrainerCard {
    card: CardData,
    callback: Callback,
    callbacks: u64,
    main_state: u8,
    print_state: u8,
    gfx_load_state: u8,
    bg_pal_load_state: u8,
    flip_draw_state: u8,
    on_back: bool,
    flip: Option<Flip>,
    card_top: u16,
    flip_blend_y: u8,
    win0_v: [u16; 2],
    gpu_enabled: bool,
    bg_visible: [bool; 4],
    body: Option<Side>,
    background: bool,
    bg3: Bg3Content,
    pending_time: TextVisual,
    text: Option<TextVisual>,
    vblank_enabled: bool,
    hblank_enabled: bool,
    allow_dma_copy: bool,
    scanlines_cpu: [u16; 160],
    scanlines_displayed: [u16; 160],
    colon_timer: u8,
    colon_invisible: bool,
    colon_need_draw: bool,
    vblanks: u64,
    fade: Option<PaletteFade>,
    next_obj: bool,
    palette_selected: bool,
    palette_transfer_pending: bool,
    fade_target: u8,
    visible_palette: u8,
    palette_calls: u64,
    dma_queries: u64,
    effects: Vec<Effect>,
    #[cfg(test)]
    controlled_dma_busy: u8,
}

impl TrainerCard {
    pub(crate) fn new(card: CardData) -> Self {
        Self {
            card,
            callback: Callback::Init(0),
            callbacks: 0,
            main_state: 0,
            print_state: 0,
            gfx_load_state: 0,
            bg_pal_load_state: 0,
            flip_draw_state: 0,
            on_back: false,
            flip: None,
            card_top: 0,
            flip_blend_y: 0,
            win0_v: [0, 160],
            gpu_enabled: false,
            bg_visible: [false; 4],
            body: None,
            background: false,
            bg3: Bg3Content::Empty,
            pending_time: TextVisual {
                side: Side::Front,
                hours: 0,
                minutes: 0,
                colon_visible: true,
            },
            text: None,
            vblank_enabled: false,
            hblank_enabled: false,
            allow_dma_copy: false,
            scanlines_cpu: [0; 160],
            scanlines_displayed: [0; 160],
            colon_timer: 0,
            colon_invisible: false,
            colon_need_draw: false,
            vblanks: 0,
            fade: None,
            next_obj: false,
            palette_selected: false,
            palette_transfer_pending: false,
            fade_target: 0,
            // DmaClearPltt clears hardware PLTT. LoadPalette later updates
            // RAM only while VBlank remains NULL; it cannot reveal the card.
            visible_palette: 16,
            palette_calls: 0,
            dma_queries: 0,
            effects: Vec::new(),
            #[cfg(test)]
            controlled_dma_busy: 0,
        }
    }

    /// Exactly one granted main callback, not a guessed aggregate load time.
    pub(crate) fn tick(&mut self, input: &InputState, live_play_frames: u64) -> bool {
        if self.callback == Callback::Done {
            return false;
        }
        self.callbacks += 1;
        let time = PlayTime::from_frames(live_play_frames);
        match self.callback {
            Callback::Init(state) => self.init(state, live_play_frames),
            Callback::Main => {
                self.run_main_task(input, time);
                // The original linked RunTasks visits the newly inserted
                // priority0 flip task after main task0 in the SAME callback.
                if let Some(mut flip) = self.flip.take() {
                    if self.run_flip_task(&mut flip, time) {
                        self.flip = Some(flip);
                    }
                }
                self.update_fade(); // CB2_TrainerCard's unconditional tail.
            }
            Callback::Done => unreachable!(),
        }
        self.callback != Callback::Done
    }

    /// Original VBlankCB_TrainerCard, explicitly separate from CB2/RunTasks.
    pub(crate) fn vblank(&mut self) {
        if !self.vblank_enabled || self.callback == Callback::Done {
            return;
        }
        self.vblanks += 1;
        // TransferPlttBuffer precedes BlinkTimeColon and the scanline copy.
        self.visible_palette = self.fade.as_ref().map_or(0, PaletteFade::bg_coeff);
        self.palette_transfer_pending = false;
        self.colon_timer += 1;
        if self.colon_timer > 60 {
            self.colon_timer = 0;
            self.colon_invisible = !self.colon_invisible;
            self.colon_need_draw = true;
        }
        if self.allow_dma_copy {
            self.scanlines_displayed = self.scanlines_cpu;
        }
    }

    fn init(&mut self, state: u8, live_frames: u64) {
        let next = match state {
            0 => {
                self.gpu_enabled = false;
                self.vblank_enabled = false;
                self.hblank_enabled = false;
                self.main_state = 0;
                self.colon_timer = (live_frames % 60) as u8;
                self.colon_invisible = false;
                self.on_back = false;
                self.flip_blend_y = 0;
                1
            }
            1 => 2, // TrainerCardNull.
            2 => 3, // DmaClearOam.
            3 | 4 => {
                if state == 3 {
                    self.visible_palette = 16;
                }
                // Source case3 deliberately falls through case4 in this CB.
                5
            }
            5 => {
                self.fade = None;
                self.next_obj = false;
                self.palette_selected = false;
                self.bg_visible = [false; 4];
                6
            }
            6 => 7, // LoadStdWindowFrameGfx.
            7 => 8, // LoadMonIconGfx into CPU tiles/palettes.
            8 => {
                if self.gfx_load_state < 6 {
                    self.gfx_load_state += 1;
                    8
                } else {
                    self.gfx_load_state = 0;
                    9
                }
            }
            9 => 10, // LoadStickerGfx.
            10 => {
                self.gpu_enabled = true;
                self.bg_visible = [true; 4];
                self.flip_blend_y = 0;
                self.win0_v = [0, 160];
                11
            }
            11 => 12, // BufferTextForCardBack: snapshot-only, no window commit.
            12 => {
                if self.bg_pal_load_state < 7 {
                    self.bg_pal_load_state += 1;
                    12
                } else {
                    self.body = None;
                    self.background = false;
                    self.bg3 = Bg3Content::Empty;
                    13
                }
            }
            13 => 14,
            _ => {
                self.callback = Callback::Main;
                self.effects.push(Effect::HelpContext(10));
                return;
            }
        };
        self.callback = Callback::Init(next);
    }

    fn dma_busy(&mut self) -> bool {
        self.dma_queries += 1;
        #[cfg(test)]
        if self.controlled_dma_busy > 0 {
            self.controlled_dma_busy -= 1;
            return true;
        }
        // Software renderer asset/window copies are synchronous. Controlled
        // C-oracle busy leaves exercise the actual original wait branches.
        false
    }

    fn begin_fade(&mut self, start: u8, target: u8) {
        self.fade = Some(PaletteFade::begin(
            0,
            start,
            target,
            FadeColor::Black,
            self.next_obj,
        ));
        self.palette_calls += 1; // BeginNormalPaletteFade calls Update itself.
        self.palette_selected = !(self.next_obj && start == target);
        self.fade_target = target;
        self.next_obj = !self.next_obj;
        // BeginNormalPaletteFade immediately copies the faded RAM palette to
        // PLTT and clears the pending flag after its own first Update call.
        self.visible_palette = self.fade.as_ref().unwrap().bg_coeff();
        self.palette_transfer_pending = false;
    }

    fn update_fade(&mut self) -> bool {
        self.palette_calls += 1;
        // A second Update in the same callback may report LOADING(255), not
        // another blend. VBlank's TransferPlttBuffer owns clearing this flag.
        if self.palette_transfer_pending {
            return true;
        }
        if let Some(fade) = self.fade.as_mut() {
            if let Some((bank, coefficient)) = fade.tick() {
                self.next_obj = !self.next_obj;
                if bank == FadeBank::Obj && coefficient == self.fade_target {
                    self.palette_selected = false;
                }
            }
            self.palette_transfer_pending = self.palette_selected;
            fade.active()
        } else {
            false
        }
    }

    fn print_front(&mut self, time: PlayTime) -> bool {
        if self.print_state > 5 {
            self.print_state = 0;
            return true;
        }
        if self.print_state == 4 {
            self.pending_time = TextVisual {
                side: Side::Front,
                hours: time.hours,
                minutes: time.minutes,
                colon_visible: !self.colon_invisible,
            };
        }
        self.print_state += 1;
        false
    }

    fn print_back(&mut self) -> bool {
        if self.print_state > 7 {
            self.print_state = 0;
            return true;
        }
        self.print_state += 1;
        false
    }

    fn commit_text(&mut self, side: Side) {
        self.text = Some(TextVisual {
            side,
            ..self.pending_time
        });
    }

    fn sound(&mut self, id: u16) {
        self.effects.push(Effect::PlaySe(id));
    }

    fn start_flip(&mut self) {
        let mut flip = Flip::default();
        self.run_flip_task(&mut flip, PlayTime::from_frames(0)); // immediate Task_BeginCardFlip.
        self.flip = Some(flip);
        self.hblank_enabled = true;
    }

    fn run_main_task(&mut self, input: &InputState, time: PlayTime) {
        match self.main_state {
            0 => {
                if !self.dma_busy() {
                    self.main_state = 1;
                }
            }
            1 => {
                if self.print_front(time) {
                    self.main_state = 2;
                }
            }
            2 => {
                self.commit_text(Side::Front);
                self.main_state = 3;
            }
            3 => {
                self.bg3 = Bg3Content::Front {
                    portrait: true,
                    stars_badges: false,
                };
                self.main_state = 4;
            }
            4 => {
                self.background = true;
                self.main_state = 5;
            }
            5 => {
                self.body = Some(Side::Front);
                self.main_state = 6;
            }
            6 => {
                self.bg3 = Bg3Content::Front {
                    portrait: true,
                    stars_badges: true,
                };
                self.main_state = 7;
            }
            7 => {
                self.begin_fade(16, 0);
                self.vblank_enabled = true;
                self.main_state = 8;
            }
            8 => {
                if !self.update_fade() && !self.dma_busy() {
                    self.sound(SE_CARD_OPEN);
                    self.main_state = 10;
                }
            }
            10 => {
                if self.colon_need_draw {
                    self.pending_time = TextVisual {
                        side: Side::Front,
                        hours: time.hours,
                        minutes: time.minutes,
                        colon_visible: !self.colon_invisible,
                    };
                    self.commit_text(Side::Front);
                    self.colon_need_draw = false;
                }
                if input.is_just_pressed(GbButton::A) {
                    self.effects.push(Effect::HelpContext(11));
                    self.start_flip();
                    self.sound(SE_CARD_FLIP);
                    self.main_state = 12;
                } else if input.is_just_pressed(GbButton::B) {
                    self.begin_fade(0, 16);
                    self.main_state = 14;
                }
            }
            11 => {
                if input.is_just_pressed(GbButton::B) {
                    self.effects.push(Effect::HelpContext(10));
                    self.start_flip();
                    self.main_state = 13;
                    self.sound(SE_CARD_FLIP);
                } else if input.is_just_pressed(GbButton::A) {
                    self.begin_fade(0, 16);
                    self.main_state = 14;
                }
            }
            12 | 13 => {
                if self.flip.is_none() {
                    self.sound(SE_CARD_OPEN);
                    self.main_state = if self.main_state == 12 { 11 } else { 10 };
                }
            }
            14 => {
                if !self.update_fade() {
                    self.callback = Callback::Done;
                    self.effects.push(Effect::ReturnToField);
                }
            }
            // Source state9 and15/16 are unreachable in the local non-link
            // path. Remote handshake/link capability is outside this owner.
            _ => unreachable!("local trainer-card task state {}", self.main_state),
        }
    }

    fn set_flip_regs(&mut self, top: u16) {
        self.card_top = top;
        let amount = ((top + 40) / 10) as u8;
        self.flip_blend_y = if amount <= 4 { 0 } else { amount };
        self.win0_v = [top, 160 - top];
    }

    /// Original unsigned fixed-point scanline arithmetic, including wraps.
    fn calculate_scanlines(&mut self, top: u16, down: bool) {
        let top = u32::from(top);
        let bottom = 160 - top;
        let height = bottom - top;
        let mut position = top.wrapping_neg().wrapping_shl(16);
        let mut step = (0x00a0_0000u32 / height).wrapping_add(0xffff_0000);
        let end = position.wrapping_add(step.wrapping_mul(height));
        let acceleration = step / height;
        step = if down { step.wrapping_mul(2) } else { step / 2 };
        for y in 0..160u32 {
            self.scanlines_cpu[y as usize] = if y < top {
                (-(y as i32)) as u16
            } else if y < bottom {
                let value = (position >> 16) as u16;
                position = position.wrapping_add(step);
                step = if down {
                    step.wrapping_sub(acceleration)
                } else {
                    step.wrapping_add(acceleration)
                };
                value
            } else {
                (end >> 16) as u16
            };
        }
    }

    fn run_flip_task(&mut self, flip: &mut Flip, time: PlayTime) -> bool {
        match flip.state {
            0 => {
                self.bg_visible[1] = false;
                self.bg_visible[3] = false;
                self.scanlines_cpu = [0; 160];
                self.scanlines_displayed = [0; 160];
                flip.state = 1;
            }
            1 => {
                self.allow_dma_copy = false;
                flip.top = if flip.top >= 77 { 77 } else { flip.top + 7 };
                self.set_flip_regs(flip.top);
                self.calculate_scanlines(flip.top, true);
                self.allow_dma_copy = true;
                if flip.top >= 77 {
                    flip.state = 2;
                }
            }
            2 => {
                self.allow_dma_copy = false;
                loop {
                    match self.flip_draw_state {
                        0 => {} // CPU window1 and BG3 tilemap clear, hidden.
                        1 => {
                            let ready = if self.on_back {
                                self.print_front(time)
                            } else {
                                self.print_back()
                            };
                            if !ready {
                                return true;
                            }
                        }
                        2 => {
                            if !self.on_back {
                                self.body = Some(Side::Back);
                            } else {
                                self.commit_text(Side::Front);
                            }
                        }
                        3 => {
                            if !self.on_back {
                                self.bg3 = Bg3Content::Back;
                            }
                        }
                        4 => {} // Trainer picture prepared into CPU window2.
                        _ => {
                            flip.state = 3;
                            self.allow_dma_copy = true;
                            self.flip_draw_state = 0;
                            return true;
                        }
                    }
                    self.flip_draw_state += 1;
                }
            }
            3 => {
                self.allow_dma_copy = false;
                if self.on_back {
                    self.bg3 = Bg3Content::Front {
                        portrait: true,
                        stars_badges: true,
                    };
                    self.background = true;
                    self.body = Some(Side::Front);
                }
                self.commit_text(if self.on_back {
                    Side::Front
                } else {
                    Side::Back
                });
                self.on_back = !self.on_back;
                flip.state = 4;
                self.allow_dma_copy = true;
                self.sound(SE_CARD_FLIPPING);
            }
            4 => {
                self.allow_dma_copy = false;
                flip.top = if flip.top <= 5 { 0 } else { flip.top - 5 };
                self.set_flip_regs(flip.top);
                self.calculate_scanlines(flip.top, false);
                self.allow_dma_copy = true;
                if flip.top == 0 {
                    flip.state = 5;
                }
            }
            5 => {
                self.bg_visible[1] = true;
                self.bg_visible[3] = true;
                self.hblank_enabled = false;
                return false;
            }
            _ => unreachable!(),
        }
        true
    }

    pub(crate) fn take_effects(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.effects)
    }

    pub(crate) fn input_ready(&self) -> bool {
        self.callback == Callback::Main
            && matches!(self.main_state, 10 | 11)
            && self.flip.is_none()
            && !self.fade.as_ref().is_some_and(PaletteFade::active)
    }

    pub(crate) fn on_back(&self) -> bool {
        self.on_back
    }

    pub(crate) fn visual_state(&self) -> VisualState<'_> {
        VisualState {
            card: &self.card,
            bg_visible: if self.gpu_enabled {
                self.bg_visible
            } else {
                [false; 4]
            },
            body: self.body,
            background: self.background,
            bg3: self.bg3,
            text: self.text,
            scanline_offsets: &self.scanlines_displayed,
            win0_v: self.win0_v,
            bldy: self.flip_blend_y,
            palette_fade: self.visible_palette,
        }
    }

    pub(crate) fn draw(&self, fb: &mut FrameBuffer) {
        trainer_card_render::draw(fb, &self.visual_state());
    }

    pub(crate) fn draw_with_custom(&self, fb: &mut FrameBuffer, assets: Option<&firered_data::studio_graphics::PreviewSprites>, layout: Option<&crate::studio_ui::CardLayout>) {
        trainer_card_render::draw_with_custom(fb, &self.visual_state(), assets, layout);
    }

    pub(crate) fn debug_state(&self) -> serde_json::Value {
        serde_json::json!({"callback":self.callbacks,"phase":match self.callback {Callback::Init(_)=>"Init",Callback::Main=>"Main",Callback::Done=>"Done"},"init_state":if let Callback::Init(n)=self.callback {Some(n)} else {None},"main_state":self.main_state,"print_state":self.print_state,"gfx_load_state":self.gfx_load_state,"bg_pal_load_state":self.bg_pal_load_state,"flip_draw_state":self.flip_draw_state,"on_back":self.on_back,"flip_state":self.flip.map(|f|f.state),"flip_top":self.flip.map(|f|f.top),"card_top":self.card_top,"bldy":self.flip_blend_y,"win0_v":self.win0_v,"allow_dma_copy":self.allow_dma_copy,"bg_visible":self.bg_visible,"body":self.body.map(|s|if s==Side::Front {"Front"} else {"Back"}),"text":self.text.map(|t|serde_json::json!({"side":if t.side==Side::Front {"Front"} else {"Back"},"hours":t.hours,"minutes":t.minutes,"colon_visible":t.colon_visible})),"colon_timer":self.colon_timer,"colon_invisible":self.colon_invisible,"colon_need_draw":self.colon_need_draw,"vblank_enabled":self.vblank_enabled,"hblank_enabled":self.hblank_enabled,"vblanks":self.vblanks,"palette_calls":self.palette_calls,"palette_active":self.fade.as_ref().is_some_and(PaletteFade::active),"palette_bg":self.fade.as_ref().map_or(0,PaletteFade::bg_coeff),"palette_obj":self.fade.as_ref().map_or(0,PaletteFade::obj_coeff),"palette_visible":self.visible_palette,"dma_queries":self.dma_queries,"scanline_offsets":self.scanlines_displayed.as_slice(),"stamps":self.card.stamps.iter().map(|&(sp,tid)|serde_json::json!({"species":sp,"trainer_id":tid})).collect::<Vec<_>>(),"max_stamps":self.card.max_stamps})
    }
}

#[cfg(test)]
#[path = "tests/trainer_card_tests.rs"]
mod tests;
