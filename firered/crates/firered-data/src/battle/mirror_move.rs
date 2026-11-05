//! The incoming-move banks used by Cmd_trymirrormove. These are independent
//! of the opponent's last selected, printed or resulting move.
use crate::EncounterRng;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct History<const N: usize> {
    pub last: [Option<String>; N],
    pub from: [[Option<String>; N]; N],
}

impl<const N: usize> Default for History<N> {
    fn default() -> Self {
        Self {
            last: std::array::from_fn(|_| None),
            from: std::array::from_fn(|_| std::array::from_fn(|_| None)),
        }
    }
}

fn usable(name: &str) -> bool {
    !matches!(
        name,
        "NONE" | "MOVE_NONE" | "UNAVAILABLE" | "MOVE_UNAVAILABLE"
    )
}

impl<const N: usize> History<N> {
    /// SwitchInClearSetData and FaintClearSetData clear all last cells, but
    /// only the departing battler's row and column in the source matrix.
    pub fn clear(&mut self, id: usize) {
        self.last = std::array::from_fn(|_| None);
        self.from[id] = std::array::from_fn(|_| None);
        for row in &mut self.from {
            row[id] = None;
        }
    }

    pub fn choose(&self, id: usize, rng: &mut EncounterRng) -> Option<String> {
        if let Some(name) = self.last[id].as_ref().filter(|s| usable(s)) {
            return Some(name.clone());
        }
        // Preserve native source order and duplicates. Even a sole fallback
        // source consumes Random(); dead/absent sources remain eligible.
        let valid: Vec<_> = self.from[id]
            .iter()
            .enumerate()
            .filter(|(source, _)| *source != id)
            .filter_map(|(_, name)| name.as_ref().filter(|s| usable(s)))
            .collect();
        if valid.is_empty() {
            None
        } else {
            Some(valid[rng.next(valid.len() as u32) as usize].clone())
        }
    }
}
