//! Initial non-link battle party IDs and the field's double-battle admission.
//! Physical slots are never sorted or removed. Eggs and Bad Eggs retain their
//! distinct native GetMonData views; fainted mons remain in the party.
use crate::Mon;

/// The non-MULTI side's battle-menu permutation. Both partners share it.
/// Empty physical slots participate too; opening a menu must not rebuild it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order([u8; 6]);

impl Order {
    /// BufferBattlePartyOrderBySide: left, right, then remaining physical IDs.
    pub fn double(active: [usize; 2]) -> Self {
        assert!(active[0] < 6 && active[1] < 6 && active[0] != active[1]);
        let mut ids = [0; 6];
        ids[0] = active[0] as u8;
        ids[1] = active[1] as u8;
        let mut next = 2;
        for id in 0..6 {
            if !active.contains(&id) {
                ids[next] = id as u8;
                next += 1;
            }
        }
        Self(ids)
    }

    pub fn slots(&self) -> [usize; 6] {
        self.0.map(usize::from)
    }

    /// UpdatePartyOwnerOnSwitch_NonMulti / SwitchPartyMonSlots swap the two
    /// physical IDs wherever they occur in the *previous* permutation.
    pub fn switch(&mut self, outgoing: usize, incoming: usize) {
        let from = self.0.iter().position(|&id| usize::from(id) == outgoing)
            .expect("outgoing physical party ID");
        let to = self.0.iter().position(|&id| usize::from(id) == incoming)
            .expect("incoming physical party ID");
        self.0.swap(from, to);
    }
}

fn none(species: &str) -> bool {
    species.is_empty() || species == "NONE"
}

fn usable(mon: &Mon) -> bool {
    let species = mon.species_or_egg();
    mon.hp != 0 && !none(species) && species != "EGG"
}

/// SetBattlePartyIds, restricted to a non-MULTI double side. An unavailable
/// position is reported instead of fabricating a mon or overwriting a slot.
pub fn initial_double(party: &[Mon], player_side: bool) -> [Option<usize>; 2] {
    let left = party
        .iter()
        .take(6)
        .position(|mon| usable(mon) && !mon.is_egg);
    let right = party.iter().take(6).enumerate().find_map(|(index, mon)| {
        let species2 = mon.species_or_egg();
        // The original player-right branch checks SPECIES against NONE;
        // the other three branches use SPECIES_OR_EGG. Preserve that quirk.
        let species = if player_side {
            mon.species_data()
        } else {
            species2
        };
        (mon.hp != 0 && !none(species) && species2 != "EGG" && !mon.is_egg && Some(index) != left)
            .then_some(index)
    });
    [left, right]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum DoublesState {
    TwoUsable = 0,
    OneMon = 1,
    OneUsable = 2,
}

/// GetMonsStateToDoubles / CalculatePlayerPartyCount. ONE_MON means a physical
/// party count of one (even an Egg), not zero usable mons. An empty party or
/// multiple unusable records return ONE_USABLE, exactly as in the original.
pub fn doubles_state(party: &[Mon]) -> DoublesState {
    let count = party
        .iter()
        .take(6)
        .take_while(|m| !none(m.species_data()))
        .count();
    if count == 1 {
        DoublesState::OneMon
    } else if party[..count].iter().filter(|m| usable(m)).count() > 1 {
        DoublesState::TwoUsable
    } else {
        DoublesState::OneUsable
    }
}

/// GetSumOfPlayerPartyLevel: the transition uses the first eligible mons,
/// with the original u8 accumulator even though its return type is u16.
pub fn player_level_sum(party: &[Mon], mut num_mons: u8) -> u16 {
    let mut sum = 0u8;
    for mon in party.iter().take(6).filter(|m| usable(m)) {
        sum = sum.wrapping_add(mon.level);
        num_mons = num_mons.wrapping_sub(1);
        if num_mons == 0 {
            break;
        }
    }
    u16::from(sum)
}

#[cfg(test)]
#[path = "party_tests.rs"]
mod tests;
