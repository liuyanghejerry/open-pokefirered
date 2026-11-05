//! Cmd_forcerandomswitch's non-link single/double and wild branches.
//! Party order, controllers and entry effects remain with the battle caller.

pub struct Party<'a> {
    pub usable: &'a [bool; 6],
    pub active: &'a [u8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Failed,
    Wild,
    Party(u8),
}

pub fn select(
    attacker_level: u8,
    target_level: u8,
    party: Option<Party<'_>>,
    mut random: impl FnMut() -> u16,
) -> Outcome {
    if let Some(party) = &party {
        assert!(matches!(party.active.len(), 1 | 2));
        // Count the whole target party before the level check consumes RNG.
        if party.usable.iter().filter(|&&usable| usable).count() <= party.active.len() {
            return Outcome::Failed;
        }
    }
    if attacker_level < target_level {
        let draw = u32::from(random() & 255);
        let total = u32::from(attacker_level) + u32::from(target_level);
        if ((draw * total >> 8) + 1) <= u32::from(target_level / 4) {
            return Outcome::Failed;
        }
    }
    let Some(party) = party else {
        return Outcome::Wild;
    };
    Outcome::Party(sample_reserve(party, random).expect("valid count guarantees a reserve"))
}

/// The rejection sampler also serves callers that already admitted a switch.
pub fn sample_reserve(party: Party<'_>, mut random: impl FnMut() -> u16) -> Option<u8> {
    if !(0..6).any(|i| party.usable[i] && !party.active.contains(&(i as u8))) {
        return None;
    }
    // Sampling the eligible list directly changes both the choice and RNG.
    loop {
        let slot = (random() % 6) as u8;
        if !party.active.contains(&slot) && party.usable[usize::from(slot)] {
            return Some(slot);
        }
    }
}

#[cfg(test)]
mod tests;
