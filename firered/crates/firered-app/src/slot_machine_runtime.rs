//! Original slot_machine.c callback and task scheduler. Drawing consumes the
//! VBlank-latched snapshot; it never advances tasks, reels or sprite clocks.
use super::*;
use crate::fade::{FadeBank, FadeColor, PaletteFade};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub(crate) enum SlotMessage {
    OutOfCoins,
    Quit,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub(crate) struct ReelIconVisual {
    pub icon: u8,
    pub y2: i16,
}
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub(crate) struct SlotsVisual {
    pub graphics_loaded: bool,
    pub bg_visible: [bool; 4],
    pub hblank_enabled: bool,
    pub reel_icons: [[ReelIconVisual; 5]; 3],
    pub digits_credit: [u8; 4],
    pub digits_payout: [u8; 4],
    pub clefairy_frame: u8,
    pub pressed: [bool; 3],
    pub line_palettes: [u8; 5],
    pub line_black_coeff: u8,
    pub line_preserve_entries: bool,
    pub payout_light_coeff: u8,
    pub payout_light_palette: Option<u8>,
    pub help_x: i32,
    pub win0_enabled: bool,
    pub message: Option<SlotMessage>,
    pub yes_no: Option<u8>,
    pub fade_bg: u8,
    pub fade_obj: u8,
}
impl Default for SlotsVisual {
    fn default() -> Self {
        Self {
            graphics_loaded: false,
            bg_visible: [false; 4],
            hblank_enabled: false,
            reel_icons: [[ReelIconVisual::default(); 5]; 3],
            digits_credit: [0; 4],
            digits_payout: [0; 4],
            clefairy_frame: 0,
            pressed: [false; 3],
            line_palettes: [4; 5],
            line_black_coeff: 0,
            line_preserve_entries: false,
            payout_light_coeff: 0,
            payout_light_palette: None,
            help_x: 0,
            win0_enabled: false,
            message: None,
            yes_no: None,
            fade_bg: 0,
            fade_obj: 0,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SlotsEffects {
    pub played_slots: bool,
    pub jackpots: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Callback {
    Init0,
    Init1,
    Run,
    Done,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MainTask {
    Game,
    NoCoins,
    Help,
    Quit,
    Lose,
    Win,
    Exit,
}
#[derive(Clone, Copy, Debug, Default)]
struct Setup {
    function: u8,
    state: u8,
    active: bool,
}
#[derive(Clone, Copy, Debug)]
struct Animation {
    number: u8,
    command: u8,
    delay: u8,
    beginning: bool,
    ended: bool,
}
impl Animation {
    fn new() -> Self {
        Self {
            number: 0,
            command: 0,
            delay: 0,
            beginning: true,
            ended: false,
        }
    }
    fn start(&mut self, n: u8) {
        self.number = n;
        self.beginning = true;
        self.ended = false;
    }
    fn tick(&mut self) -> u8 {
        let duration = match self.number {
            0 => 4,
            1 => 24,
            2 => 28,
            _ => 12,
        };
        if self.beginning {
            self.command = 0;
            self.delay = duration - 1;
            self.beginning = false;
            self.ended = false;
        } else if self.delay != 0 {
            self.delay -= 1;
        } else if self.number == 0 {
            self.ended = true;
        } else {
            self.command ^= 1;
            self.delay = duration - 1;
        }
        match self.number {
            0 => 0,
            1 => self.command,
            2 => 2 + self.command,
            _ => 4 + self.command,
        }
    }
}

/// DMA requests complete outside CB2. The normal host commits queued VRAM
/// copies at VBlank; independent original-C tests also exercise busy leaves.
/// There are no guessed fixed delays in a setup task's wait predicate.
pub struct SlotMachine {
    pub machine_idx: u8,
    pub bet: u8,
    pub reels: [Reel; 3],
    current_reel: usize,
    stop_order: [usize; 2],
    pub bias: Bias,
    pub reel2_bias_in_play: bool,
    pub last_eval: Evaluation,
    pub payout: u16,
    pub frame: u32,
    pub jackpots: u32,
    pub clefairy: Clefairy,
    callback: Callback,
    main: MainTask,
    data: [i16; 16],
    setup: [Setup; 8],
    gfx_task_exists: bool,
    reels_task_exists: bool,
    flash: Option<[i16; 16]>,
    reel_button: u8,
    yes_no_active: bool,
    cursor: u8,
    animation: Animation,
    fade: Option<PaletteFade>,
    palette_next_bg: bool,
    palette_pending: bool,
    dma_busy: bool,
    temp_busy: bool,
    vblank_installed: bool,
    fanfare: Option<u16>,
    cpu: SlotsVisual,
    shown: SlotsVisual,
    effects: SlotsEffects,
}
impl SlotMachine {
    pub fn new(machine_idx: u8) -> Self {
        Self::new_with_palette_toggle(machine_idx, false)
    }
    /// No ResetPaletteFade is performed by native GraphicsInit.
    pub fn new_with_palette_toggle(machine_idx: u8, obj_first: bool) -> Self {
        Self {
            machine_idx: if machine_idx < 6 { machine_idx } else { 0 },
            bet: 0,
            reels: [Reel::default(); 3],
            current_reel: 0,
            stop_order: [0; 2],
            bias: Bias::default(),
            reel2_bias_in_play: false,
            last_eval: Evaluation::default(),
            payout: 0,
            frame: 0,
            jackpots: 0,
            clefairy: Clefairy::Neutral,
            callback: Callback::Init0,
            main: MainTask::Game,
            data: [0; 16],
            setup: [Setup::default(); 8],
            gfx_task_exists: false,
            reels_task_exists: false,
            flash: None,
            reel_button: 0,
            yes_no_active: false,
            cursor: 0,
            animation: Animation::new(),
            fade: None,
            palette_next_bg: !obj_first,
            palette_pending: false,
            dma_busy: false,
            temp_busy: false,
            vblank_installed: false,
            fanfare: None,
            cpu: SlotsVisual::default(),
            shown: SlotsVisual::default(),
            effects: SlotsEffects::default(),
        }
    }
    pub(crate) fn visual_state(&self) -> &SlotsVisual {
        &self.shown
    }
    pub fn take_effects(&mut self) -> SlotsEffects {
        std::mem::take(&mut self.effects)
    }
    pub fn betting_input_ready(&self) -> bool {
        self.callback == Callback::Run && self.main == MainTask::Game && self.data[0] == 0
    }
    pub fn input_ready(&self) -> bool {
        self.callback == Callback::Run
            && match self.main {
                MainTask::Game => self.data[0] == 0 || (self.data[0] == 3 && !self.setup[0].active),
                MainTask::Quit | MainTask::NoCoins | MainTask::Help => self.data[0] == 2,
                _ => false,
            }
    }
    pub fn stage(&self) -> SlotsStage {
        if self.callback == Callback::Done {
            return SlotsStage::Done;
        }
        if self.callback != Callback::Run {
            return SlotsStage::Initializing;
        }
        match self.main {
            MainTask::Game => {
                if self.data[0] >= 2
                    || (self.data[0] == 1 && (self.bet == 3 || self.cpu.digits_credit == [0; 4]))
                {
                    SlotsStage::Spinning
                } else {
                    SlotsStage::Betting
                }
            }
            MainTask::NoCoins => SlotsStage::OutOfCoins,
            MainTask::Help => SlotsStage::Help,
            MainTask::Quit => SlotsStage::AskQuit,
            MainTask::Lose => SlotsStage::NoPayout,
            MainTask::Win => SlotsStage::WinPayout,
            MainTask::Exit => SlotsStage::Exiting,
        }
    }
    pub fn visible(&self) -> [u8; 9] {
        visible_icons(self.reels.map(|r| r.pos))
    }
    pub fn lit_lines(&self) -> [bool; 5] {
        std::array::from_fn(|i| self.bet >= ROW_ATTRIBUTES[i][3])
    }
    pub fn winning_lines(&self) -> [bool; 5] {
        if self.flash.is_some() {
            self.last_eval.win_lines
        } else {
            [false; 5]
        }
    }
    pub fn line_flash_level(&self) -> i32 {
        i32::from(self.cpu.line_black_coeff)
    }
    pub fn draw(&self, fb: &mut FrameBuffer, _coins: u32) {
        crate::slot_machine_render::draw(fb, self.visual_state());
    }
    /// The original callback has TransferPlttBuffer, LoadOam and sprite copies.
    /// Before it is installed the caller's field VBlank still transfers the
    /// initial all-black palette; old field geometry remains caller-owned.
    pub fn vblank(&mut self) {
        self.dma_busy = false;
        self.temp_busy = false;
        self.palette_pending = false;
        if self.vblank_installed {
            self.shown = self.cpu.clone();
        } else {
            self.shown.fade_bg = self.cpu.fade_bg;
            self.shown.fade_obj = self.cpu.fade_obj;
        }
    }
    fn gpu_registers(&mut self) {
        self.shown.bg_visible = self.cpu.bg_visible;
        self.shown.hblank_enabled = self.cpu.hblank_enabled;
        self.shown.help_x = self.cpu.help_x;
        self.shown.win0_enabled = self.cpu.win0_enabled;
    }
    fn request_copy(&mut self) {
        self.dma_busy = true;
    }
    fn begin_fade(&mut self, start: u8, target: u8) {
        if self.fade.as_ref().is_some_and(PaletteFade::active) {
            return;
        }
        let f = PaletteFade::begin(-1, start, target, FadeColor::Black, !self.palette_next_bg);
        self.palette_next_bg = f.next_is_bg();
        self.cpu.fade_bg = f.bg_coeff();
        self.cpu.fade_obj = f.obj_coeff();
        if !self.palette_next_bg {
            self.cpu.line_black_coeff = self.cpu.fade_bg;
            self.cpu.line_preserve_entries = false;
            self.cpu.payout_light_coeff = self.cpu.fade_bg;
        }
        // Begin's immediate CpuCopy32 publishes the faded palette, not OAM.
        self.shown.fade_bg = self.cpu.fade_bg;
        self.shown.fade_obj = self.cpu.fade_obj;
        self.palette_pending = false;
        self.fade = Some(f);
    }
    fn palette_tick(&mut self) {
        if self.palette_pending {
            return;
        }
        if let Some(f) = self.fade.as_mut() {
            if let Some((bank, n)) = f.tick() {
                match bank {
                    FadeBank::Bg => {
                        self.cpu.fade_bg = n;
                        self.cpu.line_black_coeff = n;
                        self.cpu.line_preserve_entries = false;
                        self.cpu.payout_light_coeff = n;
                    }
                    FadeBank::Obj => self.cpu.fade_obj = n,
                }
            }
            self.palette_next_bg = f.next_is_bg();
            self.palette_pending = f.active() && !f.finishing();
        }
    }
    fn fade_active(&self) -> bool {
        self.fade.as_ref().is_some_and(PaletteFade::active)
    }
    fn set_main(&mut self, task: MainTask) {
        self.main = task;
        self.data[0] = 0;
    }
    fn amounts(&mut self, coins: u32) {
        let digits = |mut n: u32| {
            let mut out = [0; 4];
            let mut divisor = 1000;
            for p in &mut out {
                *p = (n / divisor) as u8;
                n %= divisor;
                divisor /= 10;
            }
            out
        };
        self.cpu.digits_credit = digits(coins);
        self.cpu.digits_payout = digits(u32::from(self.payout));
    }
    fn set_anim(&mut self, n: u8) {
        self.animation.start(n);
        self.clefairy = match n {
            0 => Clefairy::Neutral,
            1 => Clefairy::Bounce,
            2 => Clefairy::Dance,
            _ => Clefairy::Fainted,
        };
    }
    /// Exactly SetSlotMachineSetupTask: state0 executes immediately, and a
    /// still-active slot can execute again later in this same RunTasks pass.
    fn set_setup(&mut self, function: u8, slot: usize, host: &mut SlotsHost) {
        self.setup[slot] = Setup {
            function,
            state: 0,
            active: true,
        };
        self.setup_step(slot, host);
    }
    fn setup_step(&mut self, slot: usize, host: &mut SlotsHost) {
        let Setup {
            function, state, ..
        } = self.setup[slot];
        let mut next = state;
        let mut active = true;
        match function {
            0 => match state {
                0 => {
                    self.cpu.fade_bg = 16;
                    self.cpu.fade_obj = 16;
                    self.cpu.line_black_coeff = 16;
                    self.cpu.line_preserve_entries = false;
                    self.cpu.payout_light_coeff = 16;
                    next = 1;
                }
                1 => {
                    self.vblank_installed = false;
                    self.cpu = SlotsVisual::default();
                    self.cpu.graphics_loaded = true;
                    self.cpu.hblank_enabled = true;
                    self.cpu.fade_bg = 16;
                    self.cpu.fade_obj = 16;
                    self.cpu.line_black_coeff = 16;
                    self.cpu.payout_light_coeff = 16;
                    self.cpu.reel_icons = std::array::from_fn(|i| {
                        std::array::from_fn(|j| ReelIconVisual {
                            icon: REEL_ICONS[i][j],
                            y2: 0,
                        })
                    });
                    self.animation = Animation::new();
                    self.amounts(*host.coins);
                    self.request_copy();
                    self.temp_busy = true;
                    self.vblank_installed = true;
                    next = 2;
                }
                2 => {
                    if !self.temp_busy {
                        self.cpu.bg_visible = [true, false, true, true];
                        self.cpu.hblank_enabled = true;
                        self.cpu.pressed = [false; 3];
                        self.cpu.fade_bg = 16;
                        self.cpu.fade_obj = 16;
                        self.begin_fade(16, 0);
                        next = 3;
                    }
                }
                3 => {
                    self.palette_tick();
                    if !self.fade_active() {
                        active = false;
                    }
                }
                _ => unreachable!(),
            },
            1 => {
                if state == 0 {
                    self.begin_fade(0, 16);
                    next = 1;
                } else if !self.fade_active() {
                    active = false;
                }
            }
            2 => {
                if state == 0 {
                    self.cpu.line_palettes = std::array::from_fn(|i| {
                        if self.bet >= ROW_ATTRIBUTES[i][3] {
                            5
                        } else {
                            4
                        }
                    });
                    self.request_copy();
                    next = 1;
                } else if !self.dma_busy {
                    active = false;
                }
            }
            3 => {
                self.set_anim(1);
                active = false;
            }
            4 => {
                self.set_anim(2);
                self.flash = Some([0; 16]);
                active = false;
            }
            5 => {
                if state == 0 {
                    if let Some(d) = self.flash.as_mut() {
                        d[0] = 2;
                    }
                    next = 1;
                } else if self.flash.is_none() {
                    self.set_anim(0);
                    active = false;
                }
            }
            6 => {
                self.set_anim(3);
                active = false;
            }
            7 => {
                self.set_anim(0);
                active = false;
            }
            8 => {
                self.amounts(*host.coins);
                active = false;
            }
            9 => {
                if state == 0 {
                    self.cpu.message = Some(SlotMessage::OutOfCoins);
                    self.request_copy();
                    next = 1;
                } else if !self.dma_busy {
                    active = false;
                }
            }
            10 => {
                if state == 0 {
                    self.cpu.message = Some(SlotMessage::Quit);
                    self.cursor = 0;
                    self.cpu.yes_no = Some(0);
                    self.yes_no_active = true;
                    self.request_copy();
                    next = 1;
                } else if !self.dma_busy {
                    active = false;
                }
            }
            11 => {
                if state == 0 {
                    self.cpu.message = None;
                    if self.yes_no_active {
                        self.cpu.yes_no = None;
                        self.yes_no_active = false;
                    }
                    self.request_copy();
                    next = 1;
                } else if !self.dma_busy {
                    active = false;
                }
            }
            12 => {
                if state == 0 {
                    if self.reel_button < 3 {
                        self.cpu.pressed[usize::from(self.reel_button)] = true;
                    }
                    self.request_copy();
                    next = 1;
                } else if !self.dma_busy {
                    active = false;
                }
            }
            13 => {
                if state == 0 {
                    self.cpu.pressed = [false; 3];
                    self.request_copy();
                    next = 1;
                } else if !self.dma_busy {
                    active = false;
                }
            }
            14 => match state {
                0 => {
                    self.cpu.win0_enabled = true;
                    self.cpu.bg_visible[1] = true;
                    self.cpu.help_x = 0;
                    host.sfx.play(sfx::SE_WIN_OPEN);
                    next = 1;
                }
                1 => {
                    self.cpu.help_x = (self.cpu.help_x + 16).min(256);
                    if self.cpu.help_x == 256 {
                        next = 2;
                    }
                }
                2 => active = false,
                _ => unreachable!(),
            },
            15 => match state {
                0 | 1 => {
                    if state == 0 {
                        host.sfx.play(sfx::SE_WIN_OPEN);
                    }
                    self.cpu.help_x = (self.cpu.help_x - 16).max(0);
                    next = if self.cpu.help_x == 0 { 2 } else { 1 };
                }
                2 => {
                    self.cpu.bg_visible[1] = false;
                    self.cpu.win0_enabled = false;
                    next = 3;
                }
                3 => active = false,
                _ => unreachable!(),
            },
            _ => unreachable!(),
        }
        self.setup[slot].state = next;
        self.setup[slot].active = active;
        self.gpu_registers();
    }
    fn fanfare_playing(&self, bus: &SfxBus) -> bool {
        self.fanfare.is_some() && bus.fanfare_task_active()
    }
    fn main_step(&mut self, input: &InputState, host: &mut SlotsHost) {
        match self.main {
            MainTask::Game => self.game_step(input, host),
            MainTask::NoCoins => match self.data[0] {
                0 => {
                    self.set_setup(9, 0, host);
                    self.data[0] = 1;
                }
                1 => {
                    if !self.setup[0].active {
                        self.data[0] = 2;
                    }
                }
                2 => {
                    if [
                        GbButton::A,
                        GbButton::B,
                        GbButton::Up,
                        GbButton::Down,
                        GbButton::Left,
                        GbButton::Right,
                    ]
                    .iter()
                    .any(|&b| input.is_just_pressed(b))
                    {
                        self.set_main(MainTask::Exit);
                    }
                }
                _ => unreachable!(),
            },
            MainTask::Help => match self.data[0] {
                0 => {
                    self.set_setup(14, 0, host);
                    self.data[0] = 1;
                }
                1 => {
                    if !self.setup[0].active {
                        self.data[0] = 2;
                    }
                }
                2 => {
                    if input.is_just_pressed(GbButton::Left) {
                        self.set_setup(15, 0, host);
                        self.data[0] = 3;
                    }
                }
                3 => {
                    if !self.setup[0].active {
                        self.set_main(MainTask::Game);
                    }
                }
                _ => unreachable!(),
            },
            MainTask::Quit => match self.data[0] {
                0 => {
                    self.set_setup(10, 0, host);
                    self.data[0] = 1;
                }
                1 => {
                    if !self.setup[0].active {
                        self.data[0] = 2;
                    }
                }
                2 => {
                    // Menu_ProcessInputNoWrapAround, A > B > UP > DOWN.
                    let answer = if input.is_just_pressed(GbButton::A) {
                        host.sfx.play(sfx::SE_SELECT);
                        Some(self.cursor as i8)
                    } else if input.is_just_pressed(GbButton::B) {
                        Some(-1)
                    } else {
                        let old = self.cursor;
                        if input.is_just_pressed(GbButton::Up) {
                            self.cursor = 0;
                        } else if input.is_just_pressed(GbButton::Down) {
                            self.cursor = 1;
                        }
                        if self.cursor != old {
                            host.sfx.play(sfx::SE_SELECT);
                            self.cpu.yes_no = Some(self.cursor);
                            self.request_copy();
                        }
                        None
                    };
                    if let Some(a) = answer {
                        self.cpu.yes_no = None;
                        self.request_copy();
                        if a == 0 {
                            add_coins(host.coins, u32::from(self.bet));
                            self.set_setup(8, 0, host);
                            self.data[0] = 3;
                        } else {
                            self.set_setup(11, 0, host);
                            self.data[0] = 4;
                        }
                    }
                }
                3 => {
                    if !self.setup[0].active {
                        self.set_main(MainTask::Exit);
                    }
                }
                4 => {
                    if !self.setup[0].active {
                        self.set_main(MainTask::Game);
                    }
                }
                _ => unreachable!(),
            },
            MainTask::Lose => match self.data[0] {
                0 => {
                    self.set_setup(6, 0, host);
                    self.data[1] = 0;
                    self.data[0] = 1;
                }
                1 => {
                    self.data[1] += 1;
                    if self.data[1] > 60 {
                        self.set_setup(7, 0, host);
                        self.set_setup(2, 1, host);
                        self.set_setup(13, 2, host);
                        self.data[0] = 2;
                    }
                }
                2 => {
                    if self.setup[..3].iter().all(|s| !s.active) {
                        self.set_main(MainTask::Game);
                    }
                }
                _ => unreachable!(),
            },
            MainTask::Win => match self.data[0] {
                0 => {
                    let song = if matches!(self.last_eval.best_match, PAYOUT_ROCKET | PAYOUT_7) {
                        sfx::MUS_SLOTS_JACKPOT
                    } else {
                        sfx::MUS_SLOTS_WIN
                    };
                    host.sfx.fanfare(song);
                    self.fanfare = Some(song);
                    self.set_setup(8, 0, host);
                    self.set_setup(4, 1, host);
                    self.data[1] = 8;
                    self.data[0] = 1;
                }
                1 => {
                    self.data[1] += 1;
                    if self.data[1] > 120 {
                        self.data[1] = if input.is_held(GbButton::A) { 2 } else { 8 };
                        self.data[0] = 2;
                    }
                }
                2 => {
                    if !self.setup[0].active {
                        let inactive = !self.fanfare_playing(host.sfx);
                        if inactive && input.is_just_pressed(GbButton::Start) {
                            add_coins(host.coins, u32::from(self.payout));
                            self.payout = 0;
                        } else {
                            self.data[1] -= 1;
                            if self.data[1] == 0 {
                                if inactive {
                                    host.sfx.play(sfx::SE_PIN);
                                }
                                if self.payout != 0 {
                                    add_coins(host.coins, 1);
                                    self.payout -= 1;
                                }
                                self.data[1] = if input.is_held(GbButton::A) { 2 } else { 8 };
                            }
                        }
                        self.set_setup(8, 0, host);
                        if self.payout == 0 {
                            self.data[0] = 3;
                        }
                    }
                }
                3 => {
                    if !self.fanfare_playing(host.sfx) && !self.setup[0].active {
                        self.set_setup(5, 0, host);
                        self.data[0] = 4;
                    }
                }
                4 => {
                    if !self.setup[0].active {
                        self.set_setup(2, 0, host);
                        self.set_setup(13, 1, host);
                        self.data[0] = 5;
                    }
                }
                5 => {
                    if self.setup[..2].iter().all(|s| !s.active) {
                        self.set_main(MainTask::Game);
                    }
                }
                _ => unreachable!(),
            },
            MainTask::Exit => match self.data[0] {
                0 => {
                    self.set_setup(1, 0, host);
                    self.data[0] = 1;
                }
                1 => {
                    if !self.setup[0].active {
                        self.callback = Callback::Done;
                        self.gfx_task_exists = false;
                    }
                }
                _ => unreachable!(),
            },
        }
    }
    fn game_step(&mut self, input: &InputState, host: &mut SlotsHost) {
        match self.data[0] {
            0 => {
                if *host.coins == 0 {
                    self.set_main(MainTask::NoCoins);
                } else if input.is_just_pressed(GbButton::Down) {
                    self.bet += 1;
                    remove_coins(host.coins, 1);
                    host.sfx.play(sfx::SE_RS_SHOP);
                    self.set_setup(8, 0, host);
                    self.set_setup(2, 1, host);
                    self.data[0] = 1;
                } else if input.is_just_pressed(GbButton::R) {
                    let n = 3 - u32::from(self.bet);
                    let debit = n.min(*host.coins);
                    self.bet += debit as u8;
                    remove_coins(host.coins, debit);
                    host.sfx.play(sfx::SE_RS_SHOP);
                    self.set_setup(8, 0, host);
                    self.set_setup(2, 1, host);
                    self.data[0] = 1;
                } else if input.is_just_pressed(GbButton::A) && self.bet != 0 {
                    self.data[0] = 2;
                } else if input.is_just_pressed(GbButton::B) {
                    self.set_main(MainTask::Quit);
                } else if input.is_just_pressed(GbButton::Right) {
                    self.set_main(MainTask::Help);
                }
            }
            1 => {
                if self.setup[..2].iter().all(|s| !s.active) {
                    self.data[0] = if self.bet == 3 || *host.coins == 0 {
                        2
                    } else {
                        0
                    };
                }
            }
            2 => {
                self.effects.played_slots = true;
                self.bias = calc_slot_bias(usize::from(self.machine_idx), &self.bias, host.rng);
                for r in &mut self.reels {
                    r.spinning = true;
                }
                self.current_reel = 0;
                self.set_setup(3, 0, host);
                self.data[0] = 3;
            }
            3 => {
                if !self.setup[0].active && input.is_just_pressed(GbButton::A) {
                    host.sfx.play(sfx::SE_CONTEST_PLACE);
                    let r = self.current_reel;
                    let decision = match r {
                        0 => stop_reel1(r, &self.reels, self.bias.machine_bias, host.rng),
                        1 => stop_reel2(
                            r,
                            &self.reels,
                            [self.stop_order[0], r],
                            self.bias.machine_bias,
                        ),
                        _ => stop_reel3(r, &self.reels, self.stop_order, self.bias.machine_bias),
                    };
                    self.reels[r].dest = decision.dest;
                    if r < 2 {
                        self.stop_order[r] = r;
                    }
                    if r == 1 {
                        self.reel2_bias_in_play = decision.bias_in_play;
                    }
                    self.reel_button = r as u8;
                    self.set_setup(12, 0, host);
                    self.data[0] = 4;
                }
            }
            4 => {
                if !self.reels[self.current_reel].spinning && !self.setup[0].active {
                    self.current_reel += 1;
                    if self.current_reel >= 3 {
                        self.last_eval = calc_payout(self.bet, &self.visible());
                        self.payout = self.last_eval.payout;
                        self.bet = 0;
                        self.current_reel = 0;
                        if self.last_eval.best_match == 0 {
                            self.set_main(MainTask::Lose);
                        } else {
                            if self.last_eval.best_match == PAYOUT_7 {
                                self.jackpots += 1;
                                self.effects.jackpots += 1;
                            }
                            self.bias.machine_bias = 0;
                            self.set_main(MainTask::Win);
                        }
                    } else {
                        self.data[0] = 3;
                    }
                }
            }
            _ => unreachable!(),
        }
    }
    fn reel_step(&mut self) {
        for r in &mut self.reels {
            r.step();
        }
        self.cpu.reel_icons = std::array::from_fn(|i| {
            std::array::from_fn(|j| ReelIconVisual {
                icon: icon_at(i, i32::from(self.reels[i].pos) + j as i32),
                y2: self.reels[i].subpixel * 8,
            })
        });
    }
    fn flash_step(&mut self) {
        let Some(mut d) = self.flash.take() else {
            return;
        };
        match d[0] {
            0 => {
                for i in 0..5 {
                    if self.last_eval.win_lines[i] {
                        self.cpu.line_palettes[i] = 6;
                    }
                }
                self.cpu.line_black_coeff = 0;
                self.cpu.line_preserve_entries = false;
                self.request_copy();
                d[0] = 1;
            }
            1 => {
                if d[1] == 0 {
                    self.cpu.payout_light_palette = Some((sine(d[2] as u8) >> 7) as u8);
                    self.cpu.payout_light_coeff = 0;
                    d[2] = (d[2] + 32) & 127;
                    d[1] = 8;
                } else {
                    d[1] -= 1;
                }
                if d[3] == 0 {
                    d[4] = (d[4] + 8) & 127;
                    d[5] = (sine(d[4] as u8) >> 5) as i16;
                } else {
                    d[4] += 1;
                    if d[4] > 1 {
                        d[4] = 0;
                        d[5] = (d[5] + 1) & 1;
                    }
                }
                self.cpu.line_preserve_entries = true;
                self.cpu.line_black_coeff = if d[3] == 0 {
                    d[5] as u8
                } else {
                    d[5] as u8 * 8
                };
            }
            2 => {
                for i in 0..5 {
                    if self.last_eval.win_lines[i] {
                        self.cpu.line_palettes[i] = 4;
                    }
                }
                self.cpu.payout_light_palette = None;
                self.cpu.payout_light_coeff = 0;
                self.request_copy();
                d[0] = 3;
            }
            3 => {
                if !self.dma_busy {
                    return;
                }
            }
            _ => unreachable!(),
        }
        self.flash = Some(d);
    }
    /// CB2_Init / CB2_Run, with task priorities 0,1,2,3. The caller separately
    /// delivers VBlank and its audio frame. Returns false only on saved CB2.
    pub fn update(&mut self, input: &InputState, host: &mut SlotsHost) -> bool {
        self.frame = self.frame.wrapping_add(1);
        let callback = self.callback;
        if callback == Callback::Run {
            self.main_step(input, host);
            if self.callback == Callback::Done {
                return false;
            }
        }
        if self.reels_task_exists {
            self.reel_step();
        }
        if self.gfx_task_exists {
            for i in 0..8 {
                if self.setup[i].active {
                    self.setup_step(i, host);
                }
            }
        }
        self.flash_step();
        if self.cpu.graphics_loaded {
            self.cpu.clefairy_frame = self.animation.tick();
        }
        match callback {
            Callback::Init0 => {
                self.gfx_task_exists = true;
                self.set_setup(0, 0, host);
                self.callback = Callback::Init1;
            }
            Callback::Init1 => {
                if !self.setup[0].active {
                    self.reels_task_exists = true;
                    self.callback = Callback::Run;
                }
            }
            Callback::Run => self.palette_tick(),
            Callback::Done => {}
        }
        self.gpu_registers();
        self.callback != Callback::Done
    }
    pub fn debug_state(&self) -> serde_json::Value {
        serde_json::json!({"stage":format!("{:?}",self.stage()),"callback":format!("{:?}",self.callback),"callback_count":self.frame,
            "main":format!("{:?}",self.main),"main_state":self.data[0],"main_counter":self.data[1],"betting_input_ready":self.betting_input_ready(),"input_ready":self.input_ready(),
            "machine_idx":self.machine_idx,"bet":self.bet,"coins_display":self.cpu.digits_credit,"payout":self.payout,
            "reels":self.reels.iter().map(|r|[r.pos,r.subpixel,r.spinning as i16,r.dest]).collect::<Vec<_>>(),
            "current_reel":self.current_reel,"stop_order":self.stop_order,"bias":self.bias.machine_bias,"cooldown":self.bias.cooldown,
            "reel2_bias_in_play":self.reel2_bias_in_play,"reward_class":self.last_eval.best_match,"win_flags":self.last_eval.win_lines,
            "jackpots":self.jackpots,"setup":self.setup.iter().map(|s|[u16::from(s.function),u16::from(s.state),u16::from(u8::from(s.active))]).collect::<Vec<_>>(),
            "flash":self.flash.map(|d|d[..6].to_vec()),"dma_busy":self.dma_busy,"temp_busy":self.temp_busy,
            "fade_active":self.fade_active(),"palette_pending":self.palette_pending,"palette_next_bg":self.palette_next_bg,
            "animation":[self.animation.number,self.animation.command,self.animation.delay,u8::from(self.animation.beginning),u8::from(self.animation.ended)],
            "cpu":self.cpu,"visible":self.shown})
    }
    // This old sealed input-contract test deliberately calls the betting leaf,
    // not CB2. Keep its leaf seam while the production entry owns full init.
    #[cfg(test)]
    pub(super) fn tick_betting(&mut self, input: &InputState, host: &mut SlotsHost) {
        self.callback = Callback::Run;
        self.main = MainTask::Game;
        self.data[0] = 0;
        self.game_step(input, host);
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-slot-machine/tests/controller.rs"]
mod tests;
