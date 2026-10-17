//! `Cmd_displaydexinfo` when a non-Kanto catch precedes National unlock.
//!
//! Registration still sets flags and runs one disposable task. It never
//! installs the Pokédex callback or draws a page. The battle CB1 command and
//! CB2 palette/tasks run in their original order, without an aggregate hold.

use crate::fade::{FadeBank, FadeColor, PaletteFade};

#[derive(Clone, Debug)]
pub(crate) struct RegistrationGate {
    pub state: u8,
    fade: Option<PaletteFade>,
    selected: u32,
    pending: u32,
    cpu_bg: u8,
    cpu_obj: u8,
    visible_bg: u8,
    visible_obj: u8,
    color: FadeColor,
    obj_first: bool,
    task_active: bool,
    register_requested: bool,
    pub registrations: u8,
    pub dummy_callbacks: u8,
    pub windows_freed: bool,
    pub cleared_vram: bool,
    pub backgrounds_loaded: bool,
    mon_created: bool,
    mon_visible: bool,
    pub done: bool,
}

impl RegistrationGate {
    /// Includes the creation callback's Cmd state0 and BattleMainCB2 tail.
    pub fn new(obj_first: bool) -> Self {
        let mut gate = Self {
            state: 0,
            fade: None,
            selected: 0,
            pending: 0,
            cpu_bg: 0,
            cpu_obj: 0,
            visible_bg: 0,
            visible_obj: 0,
            color: FadeColor::White,
            obj_first,
            task_active: false,
            register_requested: false,
            registrations: 0,
            dummy_callbacks: 0,
            windows_freed: false,
            cleared_vram: false,
            backgrounds_loaded: false,
            mon_created: false,
            mon_visible: false,
            done: false,
        };
        gate.advance(false, false, true);
        gate
    }

    fn begin(&mut self, y: u8, target: u8, color: FadeColor, selected: u32) {
        self.color = color;
        self.selected = selected;
        self.fade = Some(PaletteFade::begin(0, y, target, color, self.obj_first));
        // BeginNormalPaletteFade blends one bank immediately, then copies the
        // complete faded palette to hardware and clears transfer pending.
        if self.obj_first {
            self.cpu_obj = y;
        } else {
            self.cpu_bg = y;
        }
        self.obj_first = !self.obj_first;
        self.visible_bg = self.cpu_bg;
        self.visible_obj = self.cpu_obj;
        self.pending = 0;
    }

    fn update_palette(&mut self) {
        if self.pending != 0 {
            return;
        }
        if let Some(fade) = &mut self.fade {
            if let Some((bank, coeff)) = fade.tick() {
                match bank {
                    FadeBank::Bg => self.cpu_bg = coeff,
                    FadeBank::Obj => self.cpu_obj = coeff,
                }
            }
            self.obj_first = !fade.next_is_bg();
            if fade.finishing() {
                self.selected = 0;
            }
        }
        self.pending = self.selected;
    }

    /// The real battle VBlank is outside CallCallbacks. In particular it runs
    /// before HELP opens, stays null while HELP owns video, and is restored
    /// only after the closing HELP callback has already missed that VBlank.
    pub fn vblank(&mut self) {
        // TransferPlttBuffer copies every enabled VBlank, even after the
        // finishing pass cleared selected/pending to zero.
        self.visible_bg = self.cpu_bg;
        self.visible_obj = self.cpu_obj;
        self.pending = 0;
        self.mon_visible = self.mon_created;
    }

    /// One granted battle callback, without synthesizing a VBlank. CB2
    /// updates palettes before running the disposable task created by CB1.
    /// `dma_busy` is the renderer copy leaf, not a fixed loading duration.
    pub fn tick(&mut self, dma_busy: bool) -> bool {
        self.advance(false, dma_busy, true)
    }

    /// Controlled source inputs also exercise a blocked VBlank/callback in
    /// the independent original-C oracle. Production Battle uses `tick`.
    pub fn advance(&mut self, vblank: bool, dma_busy: bool, battle_callback: bool) -> bool {
        if self.done {
            return true;
        }
        if vblank {
            self.vblank();
        }
        match self.state {
            0 => {
                self.begin(0, 16, FadeColor::White, u32::MAX);
                self.state = 1;
            }
            1 if !self.active() => {
                // FreeAllWindowBuffers; Register sets seen/caught and creates
                // Task_DexScreen_RegisterNonKantoMonBeforeNationalDex.
                self.register_requested = true;
                self.windows_freed = true;
                self.registrations += 1;
                self.task_active = true;
                self.state = 2;
            }
            2 if !self.active() && battle_callback && !self.task_active => {
                self.cleared_vram = true;
                self.state = 3;
            }
            3 => {
                self.backgrounds_loaded = true;
                // LoadBattleTextboxAndBackground replaces the BG0 palette;
                // BG display remains off until Cmd state4.
                self.cpu_bg = 0;
                self.state = 4;
            }
            4 if !dma_busy => {
                // CreateMonPic loads its normal/shiny object palette. BG
                // faded entries are explicitly cleared before the black fade.
                self.mon_created = true;
                self.cpu_obj = 0;
                self.cpu_bg = 16;
                self.begin(16, 0, FadeColor::Black, 0x1ffff);
                self.state = 5;
            }
            5 if !self.active() => {
                self.done = true;
            }
            _ => {}
        }
        self.update_palette();
        if self.task_active {
            self.dummy_callbacks += 1;
            self.task_active = false;
        }
        self.done
    }

    pub fn take_registration(&mut self) -> bool {
        std::mem::take(&mut self.register_requested)
    }
    pub fn active(&self) -> bool {
        self.fade.as_ref().is_some_and(PaletteFade::active)
    }
    pub fn bg_coeff(&self) -> u8 {
        self.visible_bg
    }
    pub fn obj_coeff(&self) -> u8 {
        self.visible_obj
    }
    pub fn color(&self) -> FadeColor {
        self.color
    }
    pub fn rebuilt(&self) -> bool {
        self.mon_created
    }
    pub fn mon_visible(&self) -> bool {
        self.mon_visible
    }
    pub fn cleared_frame(&self) -> bool {
        self.cleared_vram && !self.mon_created
    }
    pub fn debug_state(&self) -> serde_json::Value {
        serde_json::json!({
            "state":self.state,"active":self.active(),"selected":self.selected,"pending":self.pending,
            "cpu_bg":self.cpu_bg,"cpu_obj":self.cpu_obj,
            "visible_bg":self.visible_bg,"visible_obj":self.visible_obj,
            "color":if self.color==FadeColor::White { 32767 } else { 0 },
            "obj_toggle":u8::from(self.obj_first),"registrations":self.registrations,
            "dummy_callbacks":self.dummy_callbacks,"task_active":self.task_active,
            "windows_freed":self.windows_freed,
            "cleared_vram":self.cleared_vram,"backgrounds_loaded":self.backgrounds_loaded,
            "mon_created":self.mon_created,"mon_visible":self.mon_visible,"done":self.done,
        })
    }
}

#[cfg(test)]
#[path = "../../../../assets/recreation-pokedex-native/tests/registration_gate.rs"]
mod tests;
