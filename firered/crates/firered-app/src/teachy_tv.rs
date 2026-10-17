//! `src/teachy_tv.c`: callback/task owner of all six Teachy TV programs.
//!
//! Leaf services (the native text printer, decompressor and battle transition)
//! report their real completion status. They are never represented by guessed
//! delays here. `callback` and `vblank` remain separate entry points.

use crate::fade::{FadeColor, PaletteFade};

pub(crate) const A: u16 = 1;
pub(crate) const B: u16 = 2;
pub(crate) const SELECT: u16 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Course {
    Battle,
    Status,
    Matchups,
    Catching,
    Tms,
    Register,
}
impl Course {
    pub(crate) fn from_u8(n: u8) -> Option<Self> {
        Some(match n {
            0 => Self::Battle,
            1 => Self::Status,
            2 => Self::Matchups,
            3 => Self::Catching,
            4 => Self::Tms,
            5 => Self::Register,
            _ => return None,
        })
    }
    pub(crate) fn is_battle(self) -> bool {
        (self as u8) < 4
    }
    pub(crate) fn intro(self) -> &'static str {
        [
            "gTeachyTvText_BattleScript1",
            "gTeachyTvText_StatusScript1",
            "gTeachyTvText_MatchupsScript1",
            "gTeachyTvText_CatchingScript1",
            "gTeachyTvText_TMsScript1",
            "gTeachyTvText_RegisterScript1",
        ][self as usize]
    }
    pub(crate) fn outro(self) -> &'static str {
        [
            "gTeachyTvText_BattleScript2",
            "gTeachyTvText_StatusScript2",
            "gTeachyTvText_MatchupsScript2",
            "gTeachyTvText_CatchingScript2",
            "gTeachyTvText_TMsScript2",
            "gTeachyTvText_RegisterScript2",
        ][self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReturnTo {
    Bag,
    Field,
}

/// Direct graphics leaves called by the original owner. Noise consumes exactly
/// 312 calls to the shared Random service, in row-major order, at dispatch time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GraphicsOp {
    ResetResources,
    LoadAssets,
    SetupWindows,
    Menu {
        has_tm_case: bool,
        scroll: u16,
        row: u16,
    },
    HideMenu,
    WindowRegs {
        menu: bool,
    },
    StaticNoise,
    ShowTitle,
    ClearTitle,
    Host {
        x: i16,
        y: i16,
        anim: u8,
        visible: bool,
        restart_anim: bool,
    },
    MapScroll {
        x: i16,
        y: i16,
    },
    ClearText,
    EndGraphic {
        shown: bool,
    },
    SpawnGrass {
        x: i16,
        y: i16,
        mode: bool,
    },
    GrassMotion {
        dx: i16,
        dy: i16,
        disabled: bool,
    },
    ScheduleBgCopy(u8),
    AnimateSprites,
    BuildOamBuffer,
    ScheduledBgCopies,
    VBlankLoadOam,
    VBlankSpriteCopies,
    VBlankTransferPalette,
    FreeResources,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BattleTransition {
    WhiteBarsFade,
    Slice,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Effect {
    Graphics(GraphicsOp),
    StartText(&'static str),
    /// A single source `RunTextPrinters_CheckActive(0)` call. The integration
    /// runs the leaf once before dispatch using `wants_text_printer` and feeds
    /// its returned status through Inputs; this marker documents its position.
    RunTextPrinters,
    PlayMusic(u16),
    PlayMapMusic,
    /// Native PlayMapChosenOrBattleBGM(MUS_DUMMY) before the field transition.
    PlayBattleMusic(u16),
    PlaySe(u16),
    HelpContextBag,
    PrepareBattle(Course),
    StartBattleTransition(BattleTransition),
    StartBattle(Course),
    StartBagDemo(Course),
    Return(ReturnTo),
    RestorePlayerParty,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Inputs {
    pub new_keys: u16,
    pub repeated_keys: u16,
    pub temp_tile_buffers_busy: bool,
    pub text_printer_active: bool,
    pub battle_transition_done: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Callback {
    Init0,
    Init1,
    Active,
    External,
    Finished,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Task {
    Menu,
    Cluster,
    End,
    Quit,
    PostBattle,
    PreBattle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Snapshot {
    pub callback: Callback,
    pub task: Task,
    pub mode: u8,
    pub course: Course,
    pub scroll: u16,
    pub row: u16,
    pub command: u16,
    pub timer: i16,
    pub transition_state: u8,
    pub host_x: i16,
    pub host_y: i16,
    pub host_anim: u8,
    pub host_visible: bool,
    pub map_x: i16,
    pub map_y: i16,
    pub grass_lo: u8,
    pub grass_hi: u8,
    pub grass_dx: i16,
    pub grass_dy: i16,
    pub grass_disabled: bool,
    pub fade_active: bool,
    pub fade_bg: u8,
    pub fade_obj: u8,
    pub visible_fade_bg: u8,
    pub visible_fade_obj: u8,
}

pub(crate) struct TeachyTv {
    pub(crate) state: Snapshot,
    has_tm_case: bool,
    return_to: ReturnTo,
    saved_bag_callback: bool,
    fade: Option<PaletteFade>,
    /// `sPlttBufferTransferPending`: UpdatePaletteFade waits for the VBlank copy.
    transfer_pending: bool,
}

impl TeachyTv {
    pub(crate) fn new(has_tm_case: bool, return_to: ReturnTo) -> Self {
        Self {
            state: Snapshot {
                callback: Callback::Init0,
                task: Task::Menu,
                mode: 0,
                course: Course::Battle,
                scroll: 0,
                row: 0,
                command: 0,
                timer: 0,
                transition_state: 0,
                host_x: 0,
                host_y: 0,
                host_anim: 0,
                host_visible: false,
                map_x: -16,
                map_y: 40,
                grass_lo: 0,
                grass_hi: 3,
                grass_dx: 0,
                grass_dy: 0,
                grass_disabled: false,
                fade_active: false,
                fade_bg: 0,
                fade_obj: 0,
                visible_fade_bg: 0,
                visible_fade_obj: 0,
            },
            has_tm_case,
            return_to,
            saved_bag_callback: false,
            fade: None,
            transfer_pending: false,
        }
    }
    pub(crate) fn snapshot(&self) -> Snapshot {
        self.state
    }
    pub(crate) fn return_to(&self) -> ReturnTo {
        self.return_to
    }
    pub(crate) fn has_tm_case(&self) -> bool {
        self.has_tm_case
    }
    pub(crate) fn set_has_tm_case(&mut self, has: bool) {
        self.has_tm_case = has;
    }

    /// `CB2_ReturnToTeachyTV`: cancelled demonstration selects mode1, which
    /// Init immediately normalizes to mode0 without resetting the cursor.
    pub(crate) fn resume(&mut self, cancelled: bool) -> Vec<Effect> {
        let mut effects = Vec::new();
        if self.state.course.is_battle() {
            effects.push(Effect::RestorePlayerParty);
            if !cancelled {
                effects.push(Effect::PlayMusic(272));
            }
        }
        self.state.mode = if cancelled { 0 } else { 2 };
        self.state.callback = Callback::Init0;
        effects
    }

    /// Query before dispatch: text-printer advancement belongs to this command
    /// only; B cancellation takes priority and never advances the old printer.
    pub(crate) fn wants_text_printer(&self, new_keys: u16) -> bool {
        self.state.callback == Callback::Active
            && self.state.task == Task::Cluster
            && new_keys & B == 0
            && matches!(self.command_kind(), Command::WaitText)
    }

    pub(crate) fn callback(&mut self, input: Inputs) -> Vec<Effect> {
        let mut effects = Vec::new();
        match self.state.callback {
            Callback::Init0 => {
                self.saved_bag_callback = false;
                self.fade = None;
                self.transfer_pending = false;
                self.state.fade_active = false;
                self.state.fade_bg = 0;
                self.state.fade_obj = 0;
                self.state.timer = 0;
                self.state.command = 0;
                self.state.transition_state = 0;
                self.state.grass_dx = 0;
                self.state.grass_dy = 0;
                self.state.grass_disabled = false;
                self.state.grass_lo = 0;
                self.state.grass_hi = 3;
                self.state.map_x = -16;
                self.state.map_y = 40;
                self.state.host_x = 0;
                self.state.host_y = 0;
                self.state.host_anim = 0;
                self.state.host_visible = false;
                self.g(&mut effects, GraphicsOp::ResetResources);
                self.g(&mut effects, GraphicsOp::LoadAssets);
                self.g(&mut effects, GraphicsOp::MapScroll { x: -16, y: 40 });
                self.state.callback = Callback::Init1;
            }
            Callback::Init1 => {
                if input.temp_tile_buffers_busy {
                    return effects;
                }
                self.g(&mut effects, GraphicsOp::SetupWindows);
                self.host(&mut effects, 0, 0, 0, false);
                if self.state.mode == 2 {
                    self.state.task = Task::PostBattle;
                    self.g(&mut effects, GraphicsOp::HideMenu);
                    self.g(&mut effects, GraphicsOp::WindowRegs { menu: false });
                    self.host(&mut effects, 120, 56, 0, true);
                    if self.state.course.is_battle() {
                        self.state.map_x += 48;
                        self.state.map_y -= 48;
                        self.state.grass_lo = self.state.grass_lo.wrapping_add(3);
                        self.state.grass_hi = self.state.grass_hi.wrapping_sub(3);
                        self.map(&mut effects);
                    }
                    self.motion(&mut effects, 0, 0, false);
                    self.grass(&mut effects, 120, 56, true);
                } else {
                    self.state.task = Task::Menu;
                    self.menu(&mut effects);
                    effects.push(Effect::PlayMusic(346));
                    self.g(&mut effects, GraphicsOp::WindowRegs { menu: true });
                }
                for bg in 0..4 {
                    self.g(&mut effects, GraphicsOp::ScheduleBgCopy(bg));
                }
                effects.push(Effect::HelpContextBag);
                self.begin_fade(16, 0);
                self.state.callback = Callback::Active;
            }
            Callback::Active => {
                self.run_task(input, &mut effects);
                self.g(&mut effects, GraphicsOp::AnimateSprites);
                self.g(&mut effects, GraphicsOp::BuildOamBuffer);
                self.g(&mut effects, GraphicsOp::ScheduledBgCopies);
                if !self.transfer_pending {
                    if let Some(fade) = self.fade.as_mut() {
                        fade.tick();
                        // The original clears selectedPalettes on the landing OBJ pass.
                        self.transfer_pending = fade.active() && !fade.finishing();
                    }
                }
                self.sync_fade();
            }
            Callback::External | Callback::Finished => {}
        }
        effects
    }

    /// `TeachyTvVblankHandler`, independently of task dispatch. The original
    /// transfers CPU palette buffers here, so visible coefficients are latched
    /// here rather than in `callback` or `draw`.
    pub(crate) fn vblank(&mut self) -> Vec<Effect> {
        if !matches!(self.state.callback, Callback::Active | Callback::External) {
            return vec![];
        }
        self.state.visible_fade_bg = self.state.fade_bg;
        self.state.visible_fade_obj = self.state.fade_obj;
        self.transfer_pending = false;
        [
            GraphicsOp::VBlankLoadOam,
            GraphicsOp::VBlankSpriteCopies,
            GraphicsOp::VBlankTransferPalette,
        ]
        .into_iter()
        .map(Effect::Graphics)
        .collect()
    }

    fn g(&self, effects: &mut Vec<Effect>, op: GraphicsOp) {
        effects.push(Effect::Graphics(op));
    }
    fn menu(&self, effects: &mut Vec<Effect>) {
        self.g(
            effects,
            GraphicsOp::Menu {
                has_tm_case: self.has_tm_case,
                scroll: self.state.scroll,
                row: self.state.row,
            },
        );
    }
    fn host(&mut self, effects: &mut Vec<Effect>, x: i16, y: i16, anim: u8, visible: bool) {
        self.state.host_x = x;
        self.state.host_y = y;
        self.state.host_anim = anim;
        self.state.host_visible = visible;
        self.g(
            effects,
            GraphicsOp::Host {
                x,
                y,
                anim,
                visible,
                restart_anim: true,
            },
        );
    }
    fn position(&mut self, effects: &mut Vec<Effect>, x: i16, y: i16) {
        self.state.host_x = x;
        self.state.host_y = y;
        self.g(
            effects,
            GraphicsOp::Host {
                x,
                y,
                anim: self.state.host_anim,
                visible: self.state.host_visible,
                restart_anim: false,
            },
        );
    }
    fn anim(&mut self, effects: &mut Vec<Effect>, anim: u8) {
        self.host(effects, self.state.host_x, self.state.host_y, anim, true);
    }
    fn map(&self, effects: &mut Vec<Effect>) {
        self.g(
            effects,
            GraphicsOp::MapScroll {
                x: self.state.map_x,
                y: self.state.map_y,
            },
        );
    }
    fn motion(&mut self, effects: &mut Vec<Effect>, dx: i16, dy: i16, disabled: bool) {
        self.state.grass_dx = dx;
        self.state.grass_dy = dy;
        self.state.grass_disabled = disabled;
        self.g(effects, GraphicsOp::GrassMotion { dx, dy, disabled });
    }
    fn grass(&self, effects: &mut Vec<Effect>, x: i16, y: i16, mode: bool) {
        let check_x = x - 16;
        if self.state.grass_disabled || check_x < 0 || y < 0 {
            return;
        }
        let high = ((y >> 4) + i16::from(self.state.grass_hi)) << 4;
        let low = (check_x >> 4) + i16::from(self.state.grass_lo);
        if GRASS.get((high + low) as usize).copied().unwrap_or(0) != 0 {
            self.g(effects, GraphicsOp::SpawnGrass { x, y: y + 8, mode });
        }
    }
    fn begin_fade(&mut self, from: u8, to: u8) {
        let obj_first = self.fade.as_ref().is_some_and(|f| !f.next_is_bg());
        self.fade = Some(PaletteFade::begin(0, from, to, FadeColor::Black, obj_first));
        self.sync_fade();
        // BeginNormalPaletteFade synchronously copies both palette banks to PLTT.
        self.state.visible_fade_bg = self.state.fade_bg;
        self.state.visible_fade_obj = self.state.fade_obj;
        self.transfer_pending = false;
    }
    fn sync_fade(&mut self) {
        if let Some(f) = self.fade.as_ref() {
            self.state.fade_active = f.active();
            self.state.fade_bg = f.bg_coeff();
            self.state.fade_obj = f.obj_coeff();
        }
    }
    fn quit(&mut self) {
        self.begin_fade(0, 16);
        self.state.task = Task::Quit;
    }

    fn run_task(&mut self, input: Inputs, effects: &mut Vec<Effect>) {
        match self.state.task {
            Task::Menu => {
                self.g(effects, GraphicsOp::StaticNoise);
                if self.state.fade_active {
                    return;
                }
                let (selection, changed) = self.list_input(input.new_keys, input.repeated_keys);
                if changed {
                    effects.push(Effect::PlaySe(5));
                    self.menu(effects);
                }
                // ListMenu has already processed input, including simultaneous
                // movement/A/B, before the SELECT exit test.
                if (input.new_keys & SELECT != 0 && self.return_to != ReturnTo::Bag)
                    || selection == -2
                {
                    effects.push(Effect::PlaySe(5));
                    self.quit();
                } else if selection >= 0 {
                    effects.push(Effect::PlaySe(5));
                    self.state.course = Course::from_u8(selection as u8).unwrap();
                    self.g(effects, GraphicsOp::WindowRegs { menu: false });
                    self.g(effects, GraphicsOp::HideMenu);
                    self.g(effects, GraphicsOp::ScheduleBgCopy(0));
                    self.state.command = 0;
                    self.state.timer = 0;
                    self.state.task = Task::Cluster;
                }
            }
            Task::Cluster => {
                if input.new_keys & B != 0 {
                    self.motion(effects, self.state.grass_dx, self.state.grass_dy, true);
                    self.host(effects, 0, 0, 0, true);
                    self.g(effects, GraphicsOp::ClearText);
                    self.g(effects, GraphicsOp::EndGraphic { shown: false });
                    self.state.timer = 0;
                    self.state.command = 0;
                    self.state.task = Task::End;
                } else {
                    self.run_command(input, effects);
                }
            }
            Task::End => self.end(effects),
            Task::Quit => {
                if !self.state.fade_active {
                    if self.saved_bag_callback {
                        effects.push(Effect::StartBagDemo(self.state.course));
                        self.state.callback = Callback::External;
                    } else {
                        effects.push(Effect::PlayMapMusic);
                        effects.push(Effect::Return(self.return_to));
                        self.state.callback = Callback::Finished;
                    }
                    self.g(effects, GraphicsOp::FreeResources);
                }
            }
            Task::PostBattle => {
                if !self.state.fade_active {
                    self.state.command = if self.state.course.is_battle() { 12 } else { 9 };
                    self.state.task = Task::Cluster;
                }
            }
            Task::PreBattle => {
                if self.state.transition_state == 0 {
                    effects.push(Effect::StartBattleTransition(
                        if self.state.course == Course::Battle {
                            BattleTransition::WhiteBarsFade
                        } else {
                            BattleTransition::Slice
                        },
                    ));
                    self.state.transition_state = 1;
                } else if input.battle_transition_done {
                    effects.push(Effect::StartBattle(self.state.course));
                    self.state.callback = Callback::External;
                }
            }
        }
    }

    fn command_kind(&self) -> Command {
        if self.state.course.is_battle() {
            BATTLE_SCRIPT.get(self.state.command as usize).copied()
        } else {
            BAG_SCRIPT.get(self.state.command as usize).copied()
        }
        .unwrap_or(Command::End)
    }
    fn run_command(&mut self, input: Inputs, effects: &mut Vec<Effect>) {
        match self.command_kind() {
            Command::Snow => {
                self.g(effects, GraphicsOp::StaticNoise);
                self.state.timer += 1;
                if self.state.timer > 63 {
                    self.g(effects, GraphicsOp::ShowTitle);
                    self.host(effects, 8, 56, 7, true);
                    self.g(effects, GraphicsOp::ScheduleBgCopy(2));
                    self.state.timer = 0;
                    self.state.command += 1;
                    effects.push(Effect::PlayMusic(272));
                }
            }
            Command::Title => {
                self.state.timer += 1;
                if self.state.timer == 134 {
                    self.g(effects, GraphicsOp::ClearTitle);
                    self.g(effects, GraphicsOp::ScheduleBgCopy(2));
                    self.state.timer = 0;
                    self.state.command += 1;
                }
            }
            Command::Enter => {
                if self.state.timer != 35 {
                    self.state.timer += 1;
                } else if self.state.host_x == 120 {
                    self.anim(effects, 0);
                    effects.push(Effect::StartText("gTeachyTvText_PokedudeSaysHello"));
                    self.state.timer = 0;
                    self.state.command += 1;
                } else {
                    self.position(effects, self.state.host_x + 1, self.state.host_y);
                }
            }
            Command::WaitText => {
                effects.push(Effect::RunTextPrinters);
                if !input.text_printer_active {
                    self.state.command += 1;
                }
            }
            Command::Intro => {
                effects.push(Effect::StartText(self.state.course.intro()));
                self.state.command += 1;
            }
            Command::Outro => {
                effects.push(Effect::StartText(self.state.course.outro()));
                self.state.command += 1;
            }
            Command::Erase => {
                if input.new_keys & (A | B) != 0 {
                    self.g(effects, GraphicsOp::ClearText);
                    self.state.command += 1;
                }
            }
            Command::Walk => {
                self.anim(effects, 5);
                self.state.timer = 0;
                self.motion(effects, 0, 1, false);
                self.state.command += 1;
            }
            Command::Up => {
                self.state.map_y -= 1;
                self.map(effects);
                self.state.timer += 1;
                if self.state.timer & 15 == 0 {
                    self.state.grass_hi = self.state.grass_hi.wrapping_sub(1);
                    self.grass(effects, self.state.host_x, self.state.host_y, false);
                }
                if self.state.timer == 48 {
                    self.state.timer = 0;
                    self.motion(effects, -1, 0, false);
                    self.anim(effects, 7);
                    self.state.command += 1;
                }
            }
            Command::Right => {
                self.state.map_x += 1;
                self.map(effects);
                self.state.timer += 1;
                if self.state.timer & 15 == 0 {
                    self.state.grass_lo = self.state.grass_lo.wrapping_add(1);
                }
                if (self.state.timer + 8) & 15 == 0 {
                    self.grass(effects, self.state.host_x + 8, self.state.host_y, false);
                }
                if self.state.timer == 48 {
                    self.state.timer = 0;
                    self.motion(effects, 0, 0, false);
                    self.anim(effects, 3);
                    self.state.command += 1;
                }
            }
            Command::Demo => {
                if self.state.course.is_battle() {
                    self.g(effects, GraphicsOp::FreeResources);
                    effects.push(Effect::PrepareBattle(self.state.course));
                    effects.push(Effect::PlayBattleMusic(0));
                    self.state.transition_state = 0;
                    self.state.task = Task::PreBattle;
                } else {
                    self.saved_bag_callback = true;
                    self.quit();
                }
            }
            Command::Turn => {
                self.anim(effects, 6);
                self.state.command += 1;
                self.motion(effects, 0, 0, false);
                self.grass(effects, self.state.host_x, self.state.host_y, false);
            }
            Command::Left => {
                if self.state.host_x & 15 == 0 {
                    self.grass(effects, self.state.host_x - 8, self.state.host_y, false);
                }
                if self.state.host_x == 8 {
                    self.state.command += 1;
                } else {
                    self.position(effects, self.state.host_x - 1, self.state.host_y);
                }
            }
            Command::EndGraphic => {
                if self.state.timer == 0 {
                    self.g(effects, GraphicsOp::EndGraphic { shown: true });
                }
                self.state.timer += 1;
                if self.state.timer > 126 {
                    self.g(effects, GraphicsOp::EndGraphic { shown: false });
                    self.state.timer = 0;
                    self.state.command += 1;
                }
            }
            Command::End => self.end(effects),
        }
    }
    fn end(&mut self, effects: &mut Vec<Effect>) {
        if self.state.timer == 0 {
            effects.push(Effect::PlayMusic(346));
        }
        self.g(effects, GraphicsOp::StaticNoise);
        self.state.timer += 1;
        if self.state.timer > 63 {
            self.state.timer = 0;
            self.state.command = 0;
            self.state.task = Task::Menu;
            self.menu(effects);
            self.g(effects, GraphicsOp::WindowRegs { menu: true });
            self.g(effects, GraphicsOp::ScheduleBgCopy(0));
            self.state.map_x = -16;
            self.state.map_y = 40;
            self.map(effects);
            self.state.grass_lo = 0;
            self.state.grass_hi = 3;
            self.motion(effects, self.state.grass_dx, self.state.grass_dy, false);
        }
    }

    /// ListMenu_ProcessInput + the no-header branch of
    /// ListMenuUpdateSelectedRowIndexAndScrollOffset; scrollMultiple=DPAD.
    fn list_input(&mut self, new: u16, repeated: u16) -> (i32, bool) {
        let total: u16 = if self.has_tm_case { 7 } else { 5 };
        let max: u16 = if self.has_tm_case { 6 } else { 5 };
        if new & A != 0 {
            let idx = self.state.scroll + self.state.row;
            return (if idx == total - 1 { -2 } else { i32::from(idx) }, false);
        }
        if new & B != 0 {
            return (-2, false);
        }
        let movement = if repeated & 64 != 0 {
            Some((false, 1))
        } else if repeated & 128 != 0 {
            Some((true, 1))
        } else if repeated & 32 != 0 {
            Some((false, max))
        } else if repeated & 16 != 0 {
            Some((true, max))
        } else {
            None
        };
        let before = (self.state.scroll, self.state.row);
        if let Some((down, count)) = movement {
            for _ in 0..count {
                if !down {
                    let edge = max - max.div_ceil(2) - 1;
                    if self.state.scroll == 0 {
                        self.state.row = self.state.row.saturating_sub(1);
                    } else if self.state.row > edge {
                        self.state.row -= 1;
                    } else {
                        self.state.scroll -= 1;
                        self.state.row = edge;
                    }
                } else {
                    let edge = max.div_ceil(2);
                    if self.state.scroll == total - max {
                        self.state.row = (self.state.row + 1).min(max - 1);
                    } else if self.state.row < edge {
                        self.state.row += 1;
                    } else {
                        self.state.scroll += 1;
                        self.state.row = edge;
                    }
                }
            }
        }
        (-1, before != (self.state.scroll, self.state.row))
    }
}

#[derive(Clone, Copy)]
enum Command {
    Snow,
    Title,
    Enter,
    WaitText,
    Intro,
    Outro,
    Erase,
    Walk,
    Up,
    Right,
    Demo,
    Turn,
    Left,
    EndGraphic,
    End,
}
const BATTLE_SCRIPT: [Command; 19] = [
    Command::Snow,
    Command::Title,
    Command::Enter,
    Command::WaitText,
    Command::WaitText,
    Command::Intro,
    Command::WaitText,
    Command::Erase,
    Command::Walk,
    Command::Up,
    Command::Right,
    Command::Demo,
    Command::Outro,
    Command::WaitText,
    Command::Erase,
    Command::Turn,
    Command::Left,
    Command::EndGraphic,
    Command::End,
];
const BAG_SCRIPT: [Command; 16] = [
    Command::Snow,
    Command::Title,
    Command::Enter,
    Command::WaitText,
    Command::WaitText,
    Command::Intro,
    Command::WaitText,
    Command::Erase,
    Command::Demo,
    Command::Outro,
    Command::WaitText,
    Command::Erase,
    Command::Turn,
    Command::Left,
    Command::EndGraphic,
    Command::End,
];
const GRASS: [u8; 144] = [
    0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0,
    0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0,
    0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 0, 0,
];

#[cfg(test)]
#[path = "../../../../assets/recreation-teachy-tv/tests/controller.rs"]
mod original_tests;
