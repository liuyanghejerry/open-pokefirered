//! learn_move.c's list input, using the shared original ListMenu cursor.
//! The menu retains this position across confirmation and Summary callbacks.
use crate::storage_item_bag::BagPosition;

pub(crate) const VISIBLE_ROWS: u16 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Choice {
    Move(usize),
    GiveUp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct InputResult {
    pub choice: Option<Choice>,
    pub moved: bool,
}

pub(crate) fn input(
    position: &mut BagPosition,
    moves: usize,
    new: u16,
    repeated: u16,
) -> InputResult {
    let total = (moves + 1) as u16; // CANCEL is a real list row, index 0xFE.
    let (_, moved) = position.process(new, repeated, total, total.min(VISIBLE_ROWS), false);
    let index = usize::from(position.scroll + position.row);
    let choice = if new & 1 != 0 {
        Some(if index == moves {
            Choice::GiveUp
        } else {
            Choice::Move(index)
        })
    } else if new & 2 != 0 {
        Some(Choice::GiveUp)
    } else {
        None
    };
    InputResult { choice, moved }
}

#[cfg(test)]
mod tests;
