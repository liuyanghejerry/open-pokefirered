//! The Cable Club selection rules used by Seven Island's visiting trainer.
//! `party_menu.c` accepts one to three conscious, non-Egg party members here;
//! Battle Tower level, species and held-item clauses do not apply.

use crate::Mon;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SelectedPartyOrder([u8; 3]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryError {
    MissingSlot,
    Ineligible,
    AlreadySelected,
    Full,
}

impl SelectedPartyOrder {
    pub fn native_indices(self) -> [u8; 3] {
        self.0
    }

    pub fn eligible(mon: &Mon) -> bool {
        !mon.is_egg && mon.hp != 0
    }

    pub fn enter(&mut self, party: &[Mon], slot: usize) -> Result<(), EntryError> {
        let mon = party.get(slot).filter(|_| slot < 6).ok_or(EntryError::MissingSlot)?;
        if !Self::eligible(mon) {
            return Err(EntryError::Ineligible);
        }
        let native = slot as u8 + 1;
        if self.0.contains(&native) {
            return Err(EntryError::AlreadySelected);
        }
        let entry = self.0.iter_mut().find(|entry| **entry == 0).ok_or(EntryError::Full)?;
        *entry = native;
        Ok(())
    }

    /// CursorCB_NoEntry removes the chosen physical slot, then renumbers the
    /// remaining First/Second/Third labels without sorting by party position.
    pub fn remove(&mut self, slot: usize) {
        if slot >= 6 {
            return;
        }
        if let Some(index) = self.0.iter().position(|entry| *entry == slot as u8 + 1) {
            self.0.copy_within(index + 1..3, index);
            self.0[2] = 0;
        }
    }

    /// Task_ValidateChosenMonsForBattle / CB2_ReturnFromChooseHalfParty.
    pub fn can_confirm(self) -> bool {
        self.0[0] != 0
    }

    /// Called on the confirmed YES of "Cancel battle?", not on the B press
    /// which opens that question.
    pub fn clear(&mut self) {
        self.0 = [0; 3];
    }

    /// ReducePlayerPartyToThree copies whole Pokemon records in selected order.
    /// Slots are one-based; zero means an unused physical slot. Invalid live
    /// party changes are reported before replacing any part of the party.
    pub fn reduced_party(self, party: &[Mon]) -> Result<Vec<Mon>, EntryError> {
        self.0.iter().filter(|&&slot| slot != 0)
            .map(|&slot| party.get(slot as usize - 1).cloned().ok_or(EntryError::MissingSlot))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_and_eligibility_replay_all_original_c_callbacks() {
        #[derive(serde::Deserialize)]
        struct Member { egg: bool, hp: u16, level: u8 }
        #[derive(serde::Deserialize)]
        struct Step { op: String, slot: usize, order: [u8; 3], can_confirm: bool, eligible: [bool; 6] }
        #[derive(serde::Deserialize)]
        struct Case { party: Vec<Member>, steps: Vec<Step> }
        let cases: Vec<Case> = serde_json::from_str(include_str!("../../../assets/party_selection_native/cases.json")).unwrap();
        assert_eq!(cases.len(), 173);
        let dex = crate::Pokedex::load();
        let mut callbacks = 0;
        for (case_index, case) in cases.into_iter().enumerate() {
            let party: Vec<_> = case.party.into_iter().map(|row| {
                let mut mon = Mon::new(&dex, "MEWTWO", row.level, &["PSYCHIC"]);
                mon.held_item = Some("LEFTOVERS".into());
                mon.is_egg = row.egg;
                mon.hp = row.hp;
                mon
            }).collect();
            let mut selected = SelectedPartyOrder::default();
            for (step_index, step) in case.steps.into_iter().enumerate() {
                match step.op.as_str() {
                    "X" | "Y" => selected.clear(),
                    "E" => { let _ = selected.enter(&party, step.slot); }
                    "D" => selected.remove(step.slot),
                    "C" | "N" | "B" => {},
                    other => panic!("unknown original callback {other}"),
                }
                assert_eq!(selected.native_indices(), step.order, "order case {case_index} step {step_index}");
                assert_eq!(selected.can_confirm(), step.can_confirm, "confirm case {case_index} step {step_index}");
                for (slot, mon) in party.iter().enumerate() {
                    assert_eq!(SelectedPartyOrder::eligible(mon), step.eligible[slot], "eligibility case {case_index} slot {slot}");
                }
                callbacks += 1;
            }
        }
        assert_eq!(callbacks, 2991);
    }

    #[test]
    fn cable_selection_has_no_tower_species_level_or_held_item_clause() {
        let dex = crate::Pokedex::load();
        let mut mon = Mon::new(&dex, "MEWTWO", 100, &["PSYCHIC"]);
        mon.held_item = Some("LEFTOVERS".into());
        let party = vec![mon; 6];
        let mut order = SelectedPartyOrder::default();
        assert!(!order.can_confirm());
        for (slot, expected) in [(5, [6, 0, 0]), (0, [6, 1, 0]), (3, [6, 1, 4])] {
            order.enter(&party, slot).unwrap();
            assert_eq!(order.native_indices(), expected);
            assert!(order.can_confirm());
        }
        assert_eq!(order.enter(&party, 1), Err(EntryError::Full));
        assert_eq!(order.enter(&party, 0), Err(EntryError::AlreadySelected));
        order.remove(0);
        assert_eq!(order.native_indices(), [6, 4, 0]);
        order.enter(&party, 2).unwrap();
        assert_eq!(order.native_indices(), [6, 4, 3]);
        order.clear();
        assert!(!order.can_confirm());
    }

    #[test]
    fn egg_and_fainted_rejection_leaves_existing_selection_intact() {
        let dex = crate::Pokedex::load();
        let mon = Mon::new(&dex, "CHARMANDER", 5, &["SCRATCH"]);
        let mut party = vec![mon; 6];
        party[1].is_egg = true;
        party[2].hp = 0;
        let mut order = SelectedPartyOrder::default();
        order.enter(&party, 4).unwrap();
        for slot in [1, 2] {
            assert_eq!(order.enter(&party, slot), Err(EntryError::Ineligible));
        }
        assert_eq!(order.enter(&party, 6), Err(EntryError::MissingSlot));
        assert_eq!(order.native_indices(), [5, 0, 0]);
        assert_eq!(order.reduced_party(&party).unwrap(), vec![party[4].clone()]);
        assert_eq!(order.reduced_party(&[]), Err(EntryError::MissingSlot));
    }
}
