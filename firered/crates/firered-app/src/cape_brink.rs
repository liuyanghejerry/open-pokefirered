//! Cape Brink's original field-special rules. The script owns the lesson,
//! success flag stamping, TEMP_2 and the all-three completion flag.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Candidate {
    pub species: u16,
    pub is_egg: bool,
    pub friendship: u8,
    pub moves: [u16; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Family {
    Venusaur,
    Charizard,
    Blastoise,
}

impl Family {
    pub(crate) fn index(self) -> usize {
        match self { Self::Venusaur => 0, Self::Charizard => 1, Self::Blastoise => 2 }
    }
    pub(crate) fn tutor(self) -> u16 { 15 + self.index() as u16 }
    pub(crate) fn move_name(self) -> &'static str {
        match self { Self::Venusaur => "FRENZY_PLANT", Self::Charizard => "BLAST_BURN", Self::Blastoise => "HYDRO_CANNON" }
    }
    pub(crate) fn flag(self) -> &'static str {
        match self {
            Self::Venusaur => "FLAG_TUTOR_FRENZY_PLANT",
            Self::Charizard => "FLAG_TUTOR_BLAST_BURN",
            Self::Blastoise => "FLAG_TUTOR_HYDRO_CANNON",
        }
    }
}

pub(crate) const FAMILIES: [Family; 3] = [Family::Venusaur, Family::Charizard, Family::Blastoise];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Eligibility {
    /// 8007 is always written, including both failure branches.
    pub lead: u8,
    /// A family means buffer STR_VAR_2 and write 8005, even on once-only refusal.
    pub family: Option<Family>,
    /// 8006 is written only when the special returns TRUE.
    pub moves_known: Option<u8>,
}

impl Eligibility {
    pub(crate) fn accepted(self) -> bool { self.moves_known.is_some() }
}

/// CalculatePlayerPartyCount stops at the first empty species. HP does not
/// participate in GetLeadMonIndex; an Egg is skipped, a fainted non-Egg is not.
pub(crate) fn lead_index(party: &[Candidate]) -> u8 {
    party.iter().take(6).take_while(|mon| mon.species != 0)
        .position(|mon| !mon.is_egg).unwrap_or(0) as u8
}

pub(crate) fn eligibility(party: &[Candidate], learned: [bool; 3]) -> Eligibility {
    let lead = lead_index(party);
    let rejected = Eligibility { lead, family: None, moves_known: None };
    let Some(mon) = party.get(usize::from(lead)) else { return rejected; };
    if mon.is_egg || mon.friendship != 255 { return rejected; }
    let family = match mon.species {
        3 => Family::Venusaur,
        6 => Family::Charizard,
        9 => Family::Blastoise,
        _ => return rejected,
    };
    Eligibility {
        lead,
        family: Some(family),
        moves_known: (!learned[family.index()]).then(|| mon.moves.iter().filter(|&&id| id != 0).count() as u8),
    }
}

/// HasLearnedAllMovesFromCapeBrinkTutor deliberately uses HYDRO_CANNON for
/// every tutor index other than 15/16. It does not set the script's 737 flag.
pub(crate) fn stamp(tutor: u16, learned: &mut [bool; 3]) -> bool {
    learned[match tutor { 15 => 0, 16 => 1, _ => 2 }] = true;
    learned.iter().all(|&value| value)
}

#[cfg(test)]
#[path = "../../../../assets/recreation-cape-brink/tests/rules_original.rs"]
mod rules_original;
