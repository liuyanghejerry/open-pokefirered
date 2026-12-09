//! Box/party-mon naming callbacks. NameEntry owns the shared keyboard;
//! this owner schedules loading, palette publication, input locks and return.
use crate::fade::PaletteFade;
use crate::game::NameEntry;
use crate::mail_message::{MailMessage, Sound, TextFlags};
use crate::sfx::SfxBus;
use dotzuki_renderer::input::{GbButton, InputState};
use dotzuki_renderer::{FrameBuffer, Rgba};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Load(u8),
    InitBackgrounds,
    FadeIn,
    InitialDraw(u8),
    WaitFadeIn,
    Input,
    DeckRedraw(u8),
    PressedOk,
    PcMessage,
    FadeOut,
    Exit,
    Returned,
}

#[cfg(test)]
#[path = "naming_screen/tests.rs"]
mod tests;

pub(super) struct NamingTick {
    pub commit: Option<String>,
    pub returned: bool,
}

enum Subject {
    Box,
    Mon { species: String, personality: u32 },
}

pub(crate) struct NamingScreen {
    phase: Phase,
    subject: Subject,
    entry: Option<Box<NameEntry>>,
    fade: Option<PaletteFade>,
    destination: String,
    video: Option<(NameEntry, Option<PaletteFade>)>,
    pc_message: Option<MailMessage>,
}

impl NamingScreen {
    pub fn new_box(destination: &str) -> Self {
        Self {
            phase: Phase::Load(0),
            subject: Subject::Box,
            entry: None,
            fade: None,
            destination: destination.to_owned(),
            video: None,
            pc_message: None,
        }
    }

    pub fn new_mon_nickname(mon: &firered_data::Mon) -> Self {
        Self {
            phase: Phase::Load(0),
            subject: Subject::Mon {
                species: mon.species.clone(),
                personality: mon.personality,
            },
            entry: None,
            fade: None,
            destination: mon.display_name().to_owned(),
            video: None,
            pc_message: None,
        }
    }

    pub fn input_ready(&self) -> bool {
        self.phase == Phase::Input
            && self
                .entry
                .as_ref()
                .is_some_and(|entry| entry.keyboard_ready())
    }

    pub fn loading_stage(&self) -> Option<u8> {
        if let Phase::Load(stage) = self.phase {
            Some(stage)
        } else {
            None
        }
    }

    pub fn entry(&self) -> Option<&NameEntry> {
        self.entry.as_deref()
    }

    #[cfg(test)]
    pub fn entry_for_test(&self) -> Option<&NameEntry> {
        self.entry()
    }

    #[cfg(test)]
    pub fn video_for_test(&self) -> Option<(&NameEntry, Option<&PaletteFade>)> {
        self.video
            .as_ref()
            .map(|(entry, fade)| (entry, fade.as_ref()))
    }

    /// DisplaySentToPCMessage is called by the caught-mon owner immediately
    /// after SaveInputText. Its window is queued now; RunTextPrinters starts
    /// in the following naming callback, and final dismissal requires A.
    pub fn show_pc_transfer_message(&mut self, raw: Vec<u8>, option: u8, flags: TextFlags) {
        assert_eq!(self.phase, Phase::FadeOut);
        let mut printer = MailMessage::new(raw, 2, option).expect("original PC transfer text");
        printer.inherited_flags(flags, false);
        self.pc_message = Some(printer);
        self.phase = Phase::PcMessage;
    }

    /// Synchronous graphics work is still inside the previous CB2. AgbMain
    /// must not ReadKeys or run HELP again until that callback has returned.
    pub fn callback_in_progress(&self) -> bool {
        matches!(
            self.phase,
            Phase::InitBackgrounds | Phase::InitialDraw(_) | Phase::DeckRedraw(_)
        )
    }

    /// DoNamingScreen and NamingScreen_Init leave the old graphics intact;
    /// the next loader callback (NamingScreen_InitBGs) disables display.
    pub fn shows_previous_screen(&self) -> bool {
        matches!(self.phase, Phase::Load(0 | 1))
    }

    pub fn destination(&self) -> &str {
        &self.destination
    }

    pub fn help_context(&self) -> Option<u8> {
        // CreateNamingScreenTask backs up/changes HELP only after all loader
        // states. RestoreHelpContext runs in MainState_Exit before CB2 return.
        (!matches!(
            self.phase,
            Phase::Load(_) | Phase::InitBackgrounds | Phase::Returned
        ))
        .then_some(3)
    }

    pub fn tick(&mut self, input: &InputState, sfx: &mut SfxBus) -> NamingTick {
        // Publish the preceding CB2's OAM/windows/palette before RunTasks.
        // Drawing remains independent of the number of host redraws.
        if !matches!(
            self.phase,
            Phase::Load(_)
                | Phase::InitBackgrounds
                | Phase::FadeIn
                | Phase::InitialDraw(_)
                | Phase::Returned
        ) {
            if let Some(message) = &mut self.pc_message {
                message.vblank();
            }
            self.video = self
                .entry
                .as_ref()
                .map(|entry| ((**entry).clone(), self.fade.clone()));
        }
        let mut result = NamingTick {
            commit: None,
            returned: false,
        };
        let began_fade = matches!(self.phase, Phase::InitialDraw(1) | Phase::FadeOut);
        match self.phase {
            Phase::Load(0) => {
                // NamingScreen_Init owns the repeat16 poke and empty buffer.
                self.entry = Some(Box::new(match &self.subject {
                    Subject::Box => NameEntry::new_box(&self.destination),
                    Subject::Mon {
                        species,
                        personality,
                    } => NameEntry::new_mon_identity(species, *personality),
                }));
                self.entry.as_mut().unwrap().set_cursor_flashing(false);
                self.phase = Phase::Load(1);
                return result;
            }
            Phase::Load(1) => {
                // NamingScreen_InitBGs clears hardware VRAM/OAM/PLTT and
                // allocates windows. Retail BPRE spans one extra VBlank;
                // PLTT is already black, but this CB2 has not returned.
                self.phase = Phase::InitBackgrounds;
                return result;
            }
            Phase::InitBackgrounds => {
                self.phase = Phase::Load(2);
                return result;
            }
            Phase::Load(state) => {
                // CB2_LoadNamingScreen does not AnimateSprites. Its default
                // state installs helpers/main; RunTasks begins next callback.
                self.phase = if state < 8 {
                    Phase::Load(state + 1)
                } else {
                    Phase::FadeIn
                };
                return result;
            }
            Phase::FadeIn => {
                // MainState_FadeIn synchronously prints both keyboard pages,
                // the entry box and controls before enabling the VBlank CB.
                // Seven extra VBlanks are shared by every sampled retail
                // entry. Some full hatch entries cross one further VBlank;
                // that sub-frame CPU phase remains separate fidelity work.
                self.phase = Phase::InitialDraw(7);
                return result;
            }
            Phase::InitialDraw(remaining) if remaining > 1 => {
                self.phase = Phase::InitialDraw(remaining - 1);
                return result;
            }
            Phase::InitialDraw(_) => {
                self.fade = Some(NameEntry::begin_palette_fade(16, 0));
                self.phase = Phase::WaitFadeIn;
            }
            Phase::WaitFadeIn => {
                // Input's priority1 task already ran disabled in this callback.
                if !self.fade.as_ref().unwrap().active() {
                    self.entry.as_mut().unwrap().set_cursor_flashing(true);
                    self.phase = Phase::Input;
                }
            }
            Phase::Input => {
                if let Some(page) = self.entry.as_ref().unwrap().page_on_deck_to_redraw() {
                    // Retail BPRE's fixed keyboard strings: letters span two
                    // additional VBlanks, symbols one. All four naming icon
                    // templates have the same measured service cost. This is
                    // CPU text rendering, not an animation or DMA timer.
                    const REDRAW_VBLANKS: [u8; 3] = [2, 2, 1];
                    self.phase = Phase::DeckRedraw(REDRAW_VBLANKS[page]);
                    return result;
                }
                if self
                    .entry
                    .as_mut()
                    .unwrap()
                    .update_with_sound(input, sfx)
                    .is_some()
                {
                    self.phase = Phase::PressedOk;
                }
                // NameEntry updated every sprite/flash in the input callback.
                return result;
            }
            Phase::DeckRedraw(remaining) => {
                if remaining > 1 {
                    self.phase = Phase::DeckRedraw(remaining - 1);
                } else {
                    // Resume MainState_WaitPageSwap after its synchronous
                    // draw, then run the remaining button/sprite callbacks.
                    // The input task already ran disabled before the draw.
                    self.entry
                        .as_mut()
                        .unwrap()
                        .update_with_sound(&InputState::new(), sfx);
                    self.phase = Phase::Input;
                }
                return result;
            }
            Phase::PressedOk => {
                let name = self
                    .entry
                    .as_ref()
                    .unwrap()
                    .confirmed_name(&self.destination);
                self.destination = name.clone();
                result.commit = Some(name);
                // MainState_PressedOKButton stops/restores the hovered OK
                // palette before the same CB2's sprite/button task tick.
                self.entry.as_mut().unwrap().finish_input();
                self.phase = Phase::FadeOut;
            }
            Phase::PcMessage => {
                let message = self.pc_message.as_mut().unwrap();
                message
                    .run(input, sfx.native_se_playing())
                    .expect("original PC transfer printer");
                for sound in message.take_sounds() {
                    match sound {
                        Sound::Bgm(id) => {
                            sfx.bgm(id);
                        }
                        Sound::Se(id) => {
                            sfx.play(id);
                        }
                        Sound::PauseMusic => {
                            sfx.pause_bgm();
                        }
                        Sound::ResumeMusic => {
                            sfx.resume_bgm();
                        }
                    }
                }
                if !message.active() && input.is_just_pressed(GbButton::A) {
                    self.phase = Phase::FadeOut;
                }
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
            Phase::Returned => {
                result.returned = true;
                return result;
            }
        }
        self.entry.as_mut().unwrap().tick_locked();
        // BeginNormalPaletteFade and CB2's second call are already included
        // by begin_palette_fade; other CB2_NamingScreen callbacks call once.
        if !began_fade {
            if let Some(fade) = &mut self.fade {
                fade.tick();
            }
        }
        result
    }

    pub fn draw(&self, fb: &mut FrameBuffer) {
        if matches!(
            self.phase,
            Phase::Load(_)
                | Phase::InitBackgrounds
                | Phase::FadeIn
                | Phase::InitialDraw(_)
                | Phase::Returned
        ) {
            fb.clear(Rgba::BLACK);
            return;
        }
        let Some((entry, fade)) = &self.video else {
            fb.clear(Rgba::BLACK);
            return;
        };
        entry.draw(fb);
        let message = self.pc_message.as_ref().and_then(MailMessage::visible);
        if let Some(window) = message {
            crate::game::draw_field_message_frame(fb, false);
            for y in 0..32 {
                for x in 0..208 {
                    let color =
                        firered_data::text_codes::WINDOW_PALETTE[usize::from(window.at(x, y))];
                    fb.set_pixel(
                        16 + x as u32,
                        120 + y as u32,
                        Rgba::rgb(color[0], color[1], color[2]),
                    );
                }
            }
        }
        if let Some(fade) = fade
            .as_ref()
            .filter(|fade| fade.bg_coeff() != 0 || fade.obj_coeff() != 0)
        {
            entry.apply_naming_fade(fb, fade, message.is_some());
        }
    }

    pub fn debug(&self) -> serde_json::Value {
        serde_json::json!({"phase":format!("{:?}",self.phase),"ready":self.input_ready(),
            "name":self.entry.as_ref().map(|e|e.name()),
            "bg":self.fade.as_ref().map(|f|f.bg_coeff()),
            "obj":self.fade.as_ref().map(|f|f.obj_coeff()),
            "fade_active":self.fade.as_ref().is_some_and(PaletteFade::active),
            "pc_message":self.pc_message.as_ref().map(MailMessage::debug_snapshot)})
    }
}
