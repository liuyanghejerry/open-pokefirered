//! Original SUMMARY move-selection task state and the four cursor callbacks.
use dotzuki_renderer::input::{GbButton, InputState};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Normal,
    SelectMove,
    ForgetMove,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MoveAction {
    None,
    Refresh,
    Return,
    Swap { from: usize, to: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MoveInput {
    pub action: MoveAction,
    pub select_sounds: u8,
}

/// sMoveSelectionCursorPos, sMoveSwapCursorPos and isSwappingMoves. Keeping
/// the source cursor separate matters when dropping a pick without a swap.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct NormalSelection {
    pub cursor: usize,
    pub picked: usize,
    pub swapping: bool,
}

impl NormalSelection {
    /// Task_HandleInput_SelectMove's state0. D-pad has UP > DOWN > A > B
    /// precedence; slots are tested for nonzero moves, not Vec length.
    pub fn input(&mut self, moves: [bool; 5], input: &InputState,
        can_swap: bool, link_busy: bool) -> MoveInput {
        use GbButton::*;
        use MoveAction::*;
        let mut result = MoveInput { action: None, select_sounds: 0 };
        if link_busy { return result; }
        if input.is_just_pressed(Up) {
            result.action = Refresh;
            result.select_sounds = 1;
            if self.cursor > 0 {
                if let Some(row) = (0..self.cursor.min(5)).rev().find(|&row| moves[row]) {
                    self.cursor = row;
                    result.select_sounds += 1;
                }
            } else {
                self.cursor = 4;
                if self.swapping {
                    if let Some(row) = (0..4).rev().find(|&row| moves[row]) {
                        self.cursor = row;
                        result.select_sounds += 1;
                    }
                }
            }
        } else if input.is_just_pressed(Down) {
            result.action = Refresh;
            result.select_sounds = 1;
            if self.cursor < 4 {
                if self.swapping && self.cursor == 3 {
                    self.cursor = 0;
                } else {
                    let limit = if self.swapping {3} else {4};
                    self.cursor = ((self.cursor+1)..=limit).find(|&row| moves[row])
                        .unwrap_or(if self.swapping {0} else {4});
                }
            } else { self.cursor = 0; }
        } else if input.is_just_pressed(A) {
            result.select_sounds = 1;
            if self.cursor == 4 {
                self.cursor = 0;
                self.picked = 0;
                self.swapping = false;
                result.action = Return;
            } else if !self.swapping {
                if can_swap {
                    self.picked = self.cursor;
                    self.swapping = true;
                }
            } else {
                self.swapping = false;
                if self.cursor != self.picked {
                    result.action = Swap {from:self.picked, to:self.cursor};
                }
            }
        } else if input.is_just_pressed(B) {
            if self.swapping {
                self.picked = self.cursor;
                self.swapping = false;
            } else {
                if self.cursor == 4 { self.cursor = 0; self.picked = 0; }
                result.action = Return;
            }
        }
        result
    }
}

/// Each of the four original OBJ callbacks updates both red cursors. Thus
/// their counter advances four times per AnimateSprites, including input-
/// locked callbacks. It is retained across pick/drop cycles, not reset by A.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct MoveCursors {
    pub red_row: usize,
    pub blue_row: usize,
    pub red_visible: bool,
    pub blue_visible: bool,
    pub red_counter: i16,
}

impl MoveCursors {
    pub fn show(&mut self, visible: bool) {
        self.red_visible = visible;
        self.blue_visible = visible;
    }

    pub fn animate(&mut self, details_page: bool, selection: NormalSelection) {
        for _ in 0..4 {
            self.red_row = selection.cursor;
            if !selection.swapping { self.blue_row = selection.cursor; }
            if !selection.swapping {
                if details_page { self.red_visible = true; }
            } else {
                self.red_counter += 1;
                if self.red_counter > 60 {
                    self.red_visible = !self.red_visible;
                    self.red_counter = 0;
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TransitionEvent { Wait, Step(u8), Done }

/// Task_InputHandler_Info's function-change callback followed by the full
/// Task_FlipPages_FromInfo / Task_BackOutOfSelectMove progression. Scrolling
/// occurs in VBlank after the task, so completion observes last frame's HOFS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DetailsTransition {
    pub entering: bool,
    pub pending: bool,
    pub step: u8,
    pub hofs: u16,
    pub flipping: bool,
    pub locked: bool,
    pub inhibited: bool,
    pub layer: u8,
}

impl DetailsTransition {
    pub fn new(entering: bool, layer: u8) -> Self {
        Self { entering, pending:true, step:0, hofs:0, flipping:false,
            locked:false, inhibited:false, layer }
    }

    pub fn tick(&mut self, dma_busy: bool) -> TransitionEvent {
        if self.pending { self.pending=false; return TransitionEvent::Wait; }
        let step=self.step;
        if self.entering {
            if matches!(step,5|7|11) && dma_busy { return TransitionEvent::Wait; }
            match step {
                0 => { self.locked=true; self.inhibited=true; }
                7 => { self.hofs=240; self.flipping=true; }
                8 if self.hofs>0 => return TransitionEvent::Wait,
                8 => { self.flipping=false; self.layer^=1; }
                12.. => { self.locked=false; self.inhibited=false; return TransitionEvent::Done; }
                _ => {},
            }
        } else {
            match step {
                0 => { self.locked=true; self.inhibited=true; }
                6 => { self.hofs=0; self.flipping=true; }
                8 if self.hofs<240 => return TransitionEvent::Wait,
                8 => { self.flipping=false; self.layer^=1; }
                11.. => { self.locked=false; self.inhibited=false; return TransitionEvent::Done; }
                _ => {},
            }
        }
        self.step+=1;
        TransitionEvent::Step(step)
    }

    pub fn vblank(&mut self) -> Option<u16> {
        if !self.flipping { return None; }
        self.hofs=if self.entering { self.hofs.saturating_sub(60) }
            else { (self.hofs+60).min(240) };
        Some(self.hofs)
    }
}

/// Exchange the move/remaining-PP pair and its PP-Up field as one operation.
/// The original input task drops a same-slot pick before its swap helper.
/// An invalid request must not swap only PP-Ups when a move slot is absent.
pub(crate) fn swap_move_slots<T>(moves: &mut [T], pp_ups: &mut [u8],
    from: usize, to: usize) -> bool {
    if from == to || from >= moves.len() || to >= moves.len()
        || from >= pp_ups.len() || to >= pp_ups.len() {
        return false;
    }
    moves.swap(from, to);
    pp_ups.swap(from, to);
    true
}
