//! NAMING_SCREEN_BOX's callback owner. NameEntry remains the shared keyboard;
//! loading, input locks, SaveInputText and return belong to this caller.
use crate::fade::PaletteFade;
use crate::game::NameEntry;
use crate::sfx::SfxBus;
use dotzuki_renderer::{FrameBuffer, Rgba};
use dotzuki_renderer::input::InputState;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Load(u8),
    FadeIn,
    WaitFadeIn,
    Input,
    PressedOk,
    FadeOut,
    Exit,
    Returned,
}

pub(super) struct NamingTick {
    pub commit: Option<String>,
    pub returned: bool,
}

pub(super) struct PcBoxNaming {
    phase: Phase,
    entry: Option<Box<NameEntry>>,
    fade: Option<PaletteFade>,
    destination: String,
}

impl PcBoxNaming {
    pub fn new(destination: &str) -> Self {
        Self { phase: Phase::Load(0), entry: None, fade: None,
            destination: destination.to_owned() }
    }

    pub fn input_ready(&self) -> bool { self.phase == Phase::Input }

    pub fn help_context(&self) -> Option<u8> {
        // CreateNamingScreenTask backs up/changes HELP only after all loader
        // states. RestoreHelpContext runs in MainState_Exit before CB2 return.
        (!matches!(self.phase, Phase::Load(_) | Phase::Returned)).then_some(3)
    }

    pub fn tick(&mut self, input: &InputState, sfx: &mut SfxBus) -> NamingTick {
        let mut result = NamingTick { commit: None, returned: false };
        let began_fade = matches!(self.phase, Phase::FadeIn | Phase::FadeOut);
        match self.phase {
            Phase::Load(0) => {
                // NamingScreen_Init owns the repeat16 poke and empty buffer.
                self.entry = Some(Box::new(NameEntry::new_box(&self.destination)));
                self.phase = Phase::Load(1);
                return result;
            }
            Phase::Load(state) => {
                // CB2_LoadNamingScreen does not AnimateSprites. Its default
                // state installs helpers/main; RunTasks begins next callback.
                self.phase = if state < 8 { Phase::Load(state + 1) } else { Phase::FadeIn };
                return result;
            }
            Phase::FadeIn => {
                self.fade = Some(NameEntry::begin_palette_fade(16, 0));
                self.phase = Phase::WaitFadeIn;
            }
            Phase::WaitFadeIn => {
                // Input's priority1 task already ran disabled in this callback.
                if !self.fade.as_ref().unwrap().active() { self.phase = Phase::Input; }
            }
            Phase::Input => {
                if self.entry.as_mut().unwrap().update_with_sound(input, sfx).is_some() {
                    self.phase = Phase::PressedOk;
                }
                // NameEntry updated every sprite/flash in the input callback.
                return result;
            }
            Phase::PressedOk => {
                let name = self.entry.as_ref().unwrap().confirmed_name(&self.destination);
                self.destination = name.clone();
                result.commit = Some(name);
                // MainState_PressedOKButton stops/restores the hovered OK
                // palette before the same CB2's sprite/button task tick.
                self.entry.as_mut().unwrap().finish_input();
                self.phase = Phase::FadeOut;
            }
            Phase::FadeOut => {
                self.fade = Some(NameEntry::begin_palette_fade(0, 16));
                self.phase = Phase::Exit;
            }
            Phase::Exit => {
                if !self.fade.as_ref().unwrap().active() {
                    self.phase = Phase::Returned;
                    result.returned = true;
                }
            }
            Phase::Returned => { result.returned = true; return result; }
        }
        self.entry.as_mut().unwrap().tick_locked();
        // BeginNormalPaletteFade and CB2's second call are already included
        // by begin_palette_fade; other CB2_NamingScreen callbacks call once.
        if !began_fade { if let Some(fade) = &mut self.fade { fade.tick(); } }
        result
    }

    pub fn draw(&self, fb: &mut FrameBuffer) {
        if matches!(self.phase, Phase::Load(_) | Phase::FadeIn | Phase::Returned) {
            fb.clear(Rgba::BLACK);
            return;
        }
        let entry = self.entry.as_ref().unwrap();
        entry.draw(fb);
        if let Some(fade) = &self.fade { entry.apply_naming_fade(fb, fade, false); }
    }

    pub fn debug(&self) -> serde_json::Value {
        serde_json::json!({"phase":format!("{:?}",self.phase),"ready":self.input_ready(),
            "name":self.entry.as_ref().map(|e|e.name()),
            "bg":self.fade.as_ref().map(|f|f.bg_coeff()),
            "obj":self.fade.as_ref().map(|f|f.obj_coeff()),
            "fade_active":self.fade.as_ref().is_some_and(PaletteFade::active)})
    }
}
