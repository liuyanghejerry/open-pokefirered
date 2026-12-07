//! Live battle learning prompts shared by single and double battles.
//!
//! The script command runs in CB1 before its text controller; RunTextPrinters
//! belongs to BattleMainCB2 and pixels/choice changes publish at VBlank.
//! Summary loading/return and the actual move write remain the caller's job.
use crate::battle_text::{learning, Message, Policy};
use crate::mail_message::Sound;
use dotzuki_engine::render::FrameBuffer;
use dotzuki_renderer::input::{GbButton, InputState};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    BufferMove,
    PrintIntro,
    PrintFull,
    PrintReplace,
    WaitDelete,
    ResetDelete,
    CreateDelete,
    DeleteInput,
    Decline,
    PrintStop,
    WaitStop,
    ResetStop,
    CreateStop,
    StopInput,
    Stop,
    WaitSummaryFade,
    Summary,
    WaitHm,
    ReopenSummary,
    Poof,
    Forgot,
    And,
    BufferLearned,
    Fanfare,
    Learned,
    WaitLearned,
    UpdateChoice,
    Declined,
    NextMove,
    Finish,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Request {
    BeginSummaryFade,
    Summary,
    Stop,
    Fanfare,
    UpdateChoice,
    Complete,
}

#[derive(Default)]
pub(crate) struct Effects {
    pub request: Option<Request>,
    pub selections: u8,
}

pub(crate) struct Prompt {
    mon: String,
    move_name: String,
    policy: Policy,
    phase: Phase,
    text: Option<Message>,
    choice: Option<usize>,
    visible_choice: Option<usize>,
    forgotten: Option<String>,
    wait: u16,
}

impl Prompt {
    pub(crate) fn new(
        mon: String,
        move_name: String,
        policy: Policy,
        previous: Option<Message>,
    ) -> Self {
        Self {
            mon,
            move_name,
            policy,
            phase: Phase::BufferMove,
            text: previous,
            choice: None,
            visible_choice: None,
            forgotten: None,
            wait: 0,
        }
    }

    fn print(&mut self, id: u16) {
        let mut next = learning::message(id, &self.mon, &self.move_name, self.policy);
        if let Some(previous) = &self.text {
            next.reuse_window(previous);
        }
        self.text = Some(next);
    }

    /// One script instruction/state, then the player text controller. An EOS
    /// in CB2 cannot release this callback's waitstate or create its choice.
    pub(crate) fn cb1(&mut self, input: &InputState, palette_active: bool) -> Effects {
        use Phase::*;
        let ready = self.text.as_ref().is_none_or(Message::complete);
        let mut effects = Effects::default();
        match self.phase {
            BufferMove => self.phase = PrintIntro,
            PrintIntro if ready => {
                self.print(16);
                self.phase = PrintFull;
            }
            PrintFull if ready => {
                self.print(17);
                self.phase = PrintReplace;
            }
            PrintReplace if ready => {
                self.print(18);
                self.phase = WaitDelete;
            }
            WaitDelete if ready => self.phase = ResetDelete,
            ResetDelete => self.phase = CreateDelete,
            CreateDelete => {
                self.choice = Some(0);
                self.phase = DeleteInput;
            }
            DeleteInput => {
                if let Some(yes) = self.answer(input, &mut effects) {
                    if yes {
                        self.choice = None;
                        self.phase = WaitSummaryFade;
                        effects.request = Some(Request::BeginSummaryFade);
                    } else {
                        // Cmd_yesnoboxlearnmove state4 clears/branches on the
                        // following CB1; the NO/B frame retains the window.
                        self.phase = Decline;
                    }
                }
            }
            Decline => {
                self.choice = None;
                self.phase = PrintStop;
            }
            PrintStop if ready => {
                self.print(20);
                self.phase = WaitStop;
            }
            WaitStop if ready => self.phase = ResetStop,
            ResetStop => self.phase = CreateStop,
            CreateStop => {
                self.choice = Some(0);
                self.phase = StopInput;
            }
            StopInput => {
                if let Some(stop) = self.answer(input, &mut effects) {
                    self.choice = None;
                    self.phase = if stop { Stop } else { BufferMove };
                }
            }
            Stop => effects.request = Some(Request::Stop),
            WaitSummaryFade if !palette_active => {
                self.phase = Summary;
                effects.request = Some(Request::Summary);
            }
            WaitHm if ready => self.phase = ReopenSummary,
            ReopenSummary if !palette_active => {
                self.phase = Summary;
                effects.request = Some(Request::Summary);
            }
            Poof if ready => {
                self.print(219);
                self.phase = Forgot;
            }
            Forgot if ready => {
                let mut text = learning::message(
                    19,
                    &self.mon,
                    self.forgotten.as_deref().expect("committed old move"),
                    self.policy,
                );
                if let Some(previous) = &self.text {
                    text.reuse_window(previous);
                }
                self.text = Some(text);
                self.phase = And;
            }
            And if ready => {
                self.print(220);
                self.phase = BufferLearned;
            }
            BufferLearned if ready => self.phase = Fanfare,
            Fanfare if ready => {
                effects.request = Some(Request::Fanfare);
                self.phase = Learned;
            }
            Learned if ready => {
                self.print(15);
                self.wait = 0;
                self.phase = WaitLearned;
            }
            WaitLearned if ready => {
                self.wait += 1;
                if self.wait == 64 {
                    self.wait = 0;
                    self.phase = UpdateChoice;
                }
            }
            UpdateChoice => {
                effects.request = Some(Request::UpdateChoice);
                self.phase = NextMove;
            }
            Declined if ready => {
                self.print(21);
                self.phase = NextMove;
            }
            NextMove if ready => self.phase = Finish, // goto TryLearnMoveLoop
            Finish => effects.request = Some(Request::Complete),
            _ => {}
        }
        if let Some(text) = &mut self.text {
            text.controller();
        }
        effects
    }

    fn answer(&mut self, input: &InputState, effects: &mut Effects) -> Option<bool> {
        let cursor = self.choice.as_mut().expect("created learning choice");
        // The original has two independent direction checks, then A before B.
        if input.is_just_pressed(GbButton::Up) && *cursor != 0 {
            *cursor = 0;
            effects.selections += 1;
        }
        if input.is_just_pressed(GbButton::Down) && *cursor == 0 {
            *cursor = 1;
            effects.selections += 1;
        }
        if input.is_just_pressed(GbButton::A) {
            effects.selections += 1;
            Some(*cursor == 0)
        } else if input.is_just_pressed(GbButton::B) {
            effects.selections += 1;
            Some(false)
        } else {
            None
        }
    }

    pub(crate) fn summary_cancelled(&mut self) {
        assert_eq!(self.phase, Phase::Summary);
        self.phase = Phase::Decline;
    }

    /// yesnoboxlearnmove has committed the replacement, or the stop choice
    /// has branched. Keep CB1 suspended through the original result script.
    pub(crate) fn begin_result(&mut self, forgotten: Option<String>) {
        assert!(matches!(self.phase, Phase::Summary | Phase::Stop));
        self.phase = if forgotten.is_some() {
            Phase::Poof
        } else {
            Phase::Declined
        };
        self.forgotten = forgotten;
        self.choice = None;
    }

    pub(crate) fn release_window_for_summary(&mut self) {
        assert_eq!(self.phase, Phase::Summary);
        if let Some(mut text) = self.text.take() {
            text.free_window_buffer();
        }
        self.visible_choice = None;
    }

    pub(crate) fn fading_to_summary(&self) -> bool {
        self.phase == Phase::WaitSummaryFade
    }

    pub(crate) fn summary_rejected_hm(&mut self) {
        assert_eq!(self.phase, Phase::Summary);
        self.print(319);
        self.phase = Phase::WaitHm;
    }

    pub(crate) fn printer(&mut self, input: &InputState, se_playing: bool) -> Vec<Sound> {
        self.text
            .as_mut()
            .map_or_else(Vec::new, |text| text.printer(input, se_playing))
    }

    pub(crate) fn vblank(&mut self) {
        if let Some(text) = &mut self.text {
            text.vblank();
        }
        self.visible_choice = self.choice;
    }

    pub(crate) fn draw(&self, fb: &mut FrameBuffer, fade: Option<crate::fade::PaletteFade>) {
        if self.text.is_none() && matches!(self.phase, Phase::BufferMove | Phase::PrintIntro) {
            return;
        }
        let mix = |color| {
            fade.map_or(color, |f| {
                crate::fade::blend_rgb(color, f.color(), f.bg_coeff())
            })
        };
        #[cfg(target_os = "none")]
        {
            let frame = firered_data::battle_bg::textbox_frame_packed();
            for py in 112..160usize {
                for px in 0..240usize {
                    let c_px = frame.rgba_at(py * 240 + px);
                    if c_px[3] != 0 {
                        fb.set_pixel(
                            px as u32,
                            py as u32,
                            mix(dotzuki_renderer::Rgba::new(c_px[0], c_px[1], c_px[2], 255)),
                        );
                    }
                }
            }
        }
        #[cfg(not(target_os = "none"))]
        crate::battle::blit_rgba_faded(
            fb,
            firered_data::battle_bg::textbox_frame(),
            240,
            160,
            0,
            0,
            mix,
        );
        if let Some(text) = &self.text {
            text.draw(fb, mix);
        }
        if let Some(cursor) = self.visible_choice {
            crate::battle::draw_battle_yes_no_choice(fb, cursor, mix);
        }
    }

    #[cfg(test)]
    pub(crate) fn projection(&self) -> serde_json::Value {
        serde_json::json!({
            "phase": format!("{:?}", self.phase),
            "choice": self.choice,
            "visible_choice": self.visible_choice,
            "text": self.text.as_ref().map(Message::projection),
            "raw": self.text.as_ref().map(Message::debug_original_bytes_for_name_test),
            "wait": self.wait,
        })
    }
}

#[cfg(test)]
mod tests;
