//! Task_InputHandler_SelectOrForgetMove (original source, states 0 through 7).
//! Palette activity and device work belong to the caller; events request that
//! work without inventing a fade duration or a completed graphics upload.
use crate::summary_move_details::Mode;
use dotzuki_renderer::input::{GbButton, InputState};

pub(crate) const HM_WARNING_TEXT: &str = "HM moves can't be\nforgotten now.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Phase {
    FadeInStart = 0,
    FadeInWait = 1,
    Input = 2,
    Buffer = 3,
    Upload = 4,
    HmWarning = 5,
    AnswerLatch = 6,
    FadeOutWait = 7,
    Done = 8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Lifecycle {
    #[default]
    Internal,
    /// Evolution already owns its entry and exit. Give it the answer at the
    /// decision callback rather than requesting a second internal fade.
    External,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum SelectionEvent {
    #[default]
    None,
    BeginFadeIn,
    PlayCry,
    Buffer,
    Upload,
    /// Original state 5 prints and requests the warning's uploads together.
    HmWarning,
    BeginFadeOut,
    Destroy,
    Answer,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct SelectionTick {
    pub event: SelectionEvent,
    pub select_sounds: u8,
    pub failure_sound: bool,
    /// Internal ownership delivers on Destroy; external ownership delivers
    /// on the decision callback. `SelectionTask.answer` is the earlier latch.
    pub answer: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SelectionTask {
    pub mode: Mode,
    pub phase: Phase,
    pub cursor: usize,
    pub picked: usize,
    /// Show initializes this false. Keep the original DOWN branch distinct
    /// from normal move swapping even for an explicitly supplied diagnostic.
    pub swapping: bool,
    pub answer: Option<usize>,
    pub lifecycle: Lifecycle,
}

impl SelectionTask {
    /// After Show/setup, the selected/forget task first begins its fade-in.
    pub fn new(mode: Mode) -> Self {
        Self {
            mode,
            phase: Phase::FadeInStart,
            cursor: 0,
            picked: 0,
            swapping: false,
            answer: None,
            lifecycle: Lifecycle::Internal,
        }
    }

    pub fn external(mode: Mode, cursor: usize, picked: usize) -> Self {
        Self {
            mode,
            phase: Phase::Input,
            cursor,
            picked,
            swapping: false,
            answer: None,
            lifecycle: Lifecycle::External,
        }
    }

    pub fn source_state(&self) -> Option<u8> {
        (self.phase != Phase::Done).then_some(self.phase as u8)
    }

    pub fn input_ready(&self) -> bool {
        self.phase == Phase::Input
    }

    fn latch(&mut self, slot: usize, result: &mut SelectionTick) {
        self.picked = slot;
        self.answer = Some(slot);
        if self.lifecycle == Lifecycle::External {
            self.phase = Phase::Done;
            result.event = SelectionEvent::Answer;
            result.answer = Some(slot);
        } else {
            self.phase = Phase::AnswerLatch;
        }
    }

    /// `moves` retains all five source indices, including the pending move /
    /// CANCEL row 4. `hm` classifies the four existing source move slots.
    /// Link busy gates only state 4, as in this task's original source; its
    /// state 2 input deliberately differs from the normal move handler.
    pub fn tick(
        &mut self,
        input: &InputState,
        moves: [bool; 5],
        hm: [bool; 4],
        palette_active: bool,
        link_busy: bool,
    ) -> SelectionTick {
        use GbButton::*;
        let mut result = SelectionTick::default();
        match self.phase {
            Phase::FadeInStart => {
                self.phase = Phase::FadeInWait;
                result.event = SelectionEvent::BeginFadeIn;
            }
            Phase::FadeInWait => {
                if !palette_active {
                    self.phase = Phase::Input;
                    result.event = SelectionEvent::PlayCry;
                }
            }
            Phase::Input => {
                if input.is_just_pressed(Up) {
                    self.phase = Phase::Buffer;
                    result.select_sounds = 1;
                    if self.cursor > 0 {
                        if let Some(slot) = (0..self.cursor.min(5)).rev().find(|&i| moves[i]) {
                            self.cursor = slot;
                            result.select_sounds += 1;
                        }
                    } else {
                        self.cursor = 4;
                    }
                } else if input.is_just_pressed(Down) {
                    if self.cursor < 4 {
                        self.phase = Phase::Buffer;
                        let limit = if self.swapping { 3 } else { 4 };
                        if let Some(slot) =
                            (self.cursor..limit).find_map(|i| moves[i + 1].then_some(i + 1))
                        {
                            self.cursor = slot;
                            result.select_sounds = 1;
                        } else if !self.swapping {
                            self.cursor = limit;
                            result.select_sounds = 1;
                        }
                    } else if self.cursor == 4 {
                        self.cursor = 0;
                        self.phase = Phase::Buffer;
                        result.select_sounds = 1;
                    }
                } else if input.is_just_pressed(A) {
                    if self.cursor == 4
                        || self.mode == Mode::ForgetMove
                        || !hm.get(self.cursor).copied().unwrap_or(false)
                    {
                        result.select_sounds = 1;
                        self.latch(self.cursor, &mut result);
                    } else {
                        self.phase = Phase::HmWarning;
                        result.failure_sound = true;
                    }
                } else if input.is_just_pressed(B) {
                    self.latch(4, &mut result);
                }
            }
            Phase::Buffer => {
                self.phase = Phase::Upload;
                result.event = SelectionEvent::Buffer;
            }
            Phase::Upload => {
                if !link_busy {
                    self.phase = Phase::Input;
                    result.event = SelectionEvent::Upload;
                }
            }
            Phase::HmWarning => {
                self.phase = Phase::Input;
                result.event = SelectionEvent::HmWarning;
            }
            Phase::AnswerLatch => {
                if self.lifecycle == Lifecycle::External {
                    // Also permit an external owner to adopt an existing
                    // latch without letting the internal fade begin.
                    self.phase = Phase::Done;
                    result.event = SelectionEvent::Answer;
                    result.answer = self.answer;
                } else {
                    self.phase = Phase::FadeOutWait;
                    result.event = SelectionEvent::BeginFadeOut;
                }
            }
            Phase::FadeOutWait => {
                if !palette_active {
                    self.phase = Phase::Done;
                    result.event = SelectionEvent::Destroy;
                    result.answer = self.answer;
                }
            }
            Phase::Done => {}
        }
        result
    }
}

#[cfg(test)]
#[path = "summary_selection_tests.rs"]
mod tests;
