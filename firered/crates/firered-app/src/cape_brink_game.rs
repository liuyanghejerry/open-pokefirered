//! Actual script variable/flag bridge for Cape Brink's two original specials.
use super::*;
use super::cape_brink::{self, Candidate, FAMILIES};

impl FireRedGame {
    fn cape_brink_candidates(&self) -> Vec<Candidate> {
        self.party.iter().take(6).map(|mon| {
            // These specials inspect only MOVE_NONE versus a nonzero move;
            // the exact nonzero ID has no other effect on their result.
            let mut moves = [0; 4];
            for (slot, (name, _)) in mon.moves.iter().take(4).enumerate() {
                moves[slot] = u16::from(!name.is_empty() && name != "NONE");
            }
            // CalculatePlayerPartyCount reads MON_DATA_SPECIES; Bad Egg
            // masks this channel even when the stored species is NONE.
            let counted_species = mon.species_data();
            Candidate {
                species: if counted_species.is_empty() { 0 } else {
                    self.pokedex.native_species_id(counted_species).unwrap_or(u16::MAX)
                },
                // GetLeadMonIndex and eligibility use SPECIES_OR_EGG.
                // Preserve its Bad Egg and stored SPECIES_EGG projections.
                is_egg: mon.summary_is_egg() || mon.species_or_egg() == "EGG",
                friendship: mon.friendship,
                moves,
            }
        }).collect()
    }

    pub(super) fn native_lead_mon_index(&self) -> usize {
        usize::from(cape_brink::lead_index(&self.cape_brink_candidates()))
    }

    pub(super) fn cape_brink_can_teach(&mut self) -> u16 {
        let learned = FAMILIES.map(|family| self.has_flag(family.flag()));
        let answer = cape_brink::eligibility(&self.cape_brink_candidates(), learned);
        self.vars.set("VAR_0x8007", u16::from(answer.lead));
        if let Some(family) = answer.family {
            self.script_strings[1] = crate::battle::move_label(family.move_name()).to_string();
            self.vars.set("VAR_0x8005", family.tutor());
        }
        if let Some(count) = answer.moves_known {
            self.vars.set("VAR_0x8006", u16::from(count));
        }
        u16::from(answer.accepted())
    }

    pub(super) fn cape_brink_stamp_learned(&mut self) -> u16 {
        let mut learned = FAMILIES.map(|family| self.has_flag(family.flag()));
        let tutor = self.vars.get("VAR_0x8005");
        let result = cape_brink::stamp(tutor, &mut learned);
        // The original special calls FlagSet for exactly this family, even
        // when it was already set. The script stamps its all-three flag.
        let family = FAMILIES[match tutor { 15 => 0, 16 => 1, _ => 2 }];
        self.set_flag(family.flag());
        u16::from(result)
    }
}
