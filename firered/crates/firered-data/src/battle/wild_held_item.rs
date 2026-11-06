//! SetWildMonHeldItem, called by non-link CB2_InitBattleInternal.
//! A missing selection preserves a scripted held item; selecting NONE clears it.

use crate::battle_seen::{LEGENDARY, LINK, POKEDUDE, TRAINER};

pub fn select_slot(flags: u32, equal_items: bool, mut random: impl FnMut() -> u16) -> Option<usize> {
    // LINK belongs to the caller's gate; the other three are the function's.
    if flags & (LINK | POKEDUDE | LEGENDARY | TRAINER) != 0 {
        return None;
    }
    let roll = random() % 100;
    // Even identical entries (including NONE/NONE) consume the original draw.
    if equal_items || (45..=94).contains(&roll) {
        Some(0)
    } else if roll >= 95 {
        Some(1)
    } else {
        None
    }
}

#[cfg(test)]
mod tests;
