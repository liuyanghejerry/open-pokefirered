//! VS SEEKER rematch pairs (vs_seeker.c sRematches): 221 trainers who can
//! be re-battled via the VS SEEKER key item, each with a stage chain
//! (progressively stronger parties, TRAINER_*_2/_3/_4 in trainers.json)
//! and the map the trainer stands on.
//!
//! Charge rules (vs_seeker.c UpdateVsSeekerStepCounter): with the VS
//! SEEKER in the bag the charge counter (0..=100) grows one per player
//! step; a use costs the charge (resets to 0) and marks every rematchable
//! trainer on-screen as ready; a defeated ready trainer drops back to its
//! next stage and loses its ready mark.

use serde::Deserialize;

const REMATCHES_JSON: &str = include_str!("../../../assets/rematches.json");

#[derive(Deserialize)]
struct RematchFile {
    #[serde(flatten)]
    entries: std::collections::BTreeMap<String, RematchEntry>,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RematchEntry {
    pub map: String,
    pub stages: Vec<String>,
}

/// base trainer id -> (map, stage chain). The chain's slot 0 is the
/// original trainer; the stage to fight next is `stages[rematch_state]`
/// where rematch_state counts completed rematches (0 = the base row is
/// beaten, fight stages[1]).
#[derive(Clone)]
pub struct RematchTable {
    entries: std::collections::BTreeMap<String, (String, Vec<String>)>,
}

impl RematchTable {
    pub fn load() -> Self {
        let f: RematchFile = serde_json::from_str(REMATCHES_JSON).expect("rematches parse");
        Self {
            entries: f
                .entries
                .into_iter()
                .map(|(k, v)| (k, (v.map, v.stages)))
                .collect(),
        }
    }

    /// Apply an isolated Studio patch. None disables a saved chain in this instance.
    pub fn with_overrides(records: &std::collections::BTreeMap<String, Option<RematchEntry>>, trainers: &crate::TrainerDb) -> Result<Self, String> {
        if records.len() > 256 { return Err("再战草稿最多256项".into()); }
        let mut table = Self::load();
        for (id, record) in records {
            if let Some(record) = record {
                if trainers.get(id).is_none() || record.map.is_empty() || record.map.len()>128 || !(2..=64).contains(&record.stages.len()) || record.stages.first()!=Some(id) || record.stages.iter().any(|s| trainers.get(s).is_none()) {
                    return Err(format!("再战草稿阶段或训练师无效：{id}"));
                }
                table.entries.insert(id.clone(), (record.map.clone(), record.stages.clone()));
            } else { table.entries.remove(id); }
        }
        Ok(table)
    }

    /// Is this trainer rematchable at all?
    pub fn is_rematchable(&self, trainer_id: &str) -> bool {
        self.entries.contains_key(trainer_id)
    }

    /// The trainer id of the NEXT rematch for `trainer_id` given how many
    /// rematches were already won (`rematches_won`). None = the chain is
    /// exhausted (the decomp's GetNextAvailableRematchTrainer returns 0).
    pub fn next_stage(&self, trainer_id: &str, rematches_won: u32) -> Option<String> {
        let (_, stages) = self.entries.get(trainer_id)?;
        stages
            .get((rematches_won as usize).saturating_add(1))
            .cloned()
            .or_else(|| stages.last().cloned())
    }

    /// The map the rematchable trainer stands on (vs_seeker.c MAP column).
    pub fn map_of(&self, trainer_id: &str) -> Option<&str> {
        self.entries.get(trainer_id).map(|(m, _)| m.as_str())
    }

    /// Every rematchable base trainer id (for the overworld marking pass).
    pub fn all_ids(&self) -> Vec<String> {
        self.entries.keys().cloned().collect()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// The VS SEEKER charge: 100 steps to fill (vs_seeker.c CanUseVsSeeker).
pub const VS_SEEKER_CHARGE_STEPS: u32 = 100;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_loads_and_covers_the_decomp_rows() {
        let t = RematchTable::load();
        assert_eq!(t.len(), 221, "sRematches has 221 rows");
        assert!(t.is_rematchable("YOUNGSTER_BEN"));
        assert!(!t.is_rematchable("LEADER_BROCK"), "gym leaders don't rematch");
        assert_eq!(t.map_of("YOUNGSTER_BEN"), Some("ROUTE3"));
    }

    #[test]
    fn stage_chain_walks_and_tops_out() {
        let t = RematchTable::load();
        // BEN's chain: BEN, BEN_2, BEN_3, BEN_4 — four stages, then stuck
        // at the strongest (the decomp replays the last stage forever).
        assert_eq!(t.next_stage("YOUNGSTER_BEN", 0).unwrap(), "YOUNGSTER_BEN_2");
        assert_eq!(t.next_stage("YOUNGSTER_BEN", 1).unwrap(), "YOUNGSTER_BEN_3");
        assert_eq!(t.next_stage("YOUNGSTER_BEN", 2).unwrap(), "YOUNGSTER_BEN_4");
        assert_eq!(t.next_stage("YOUNGSTER_BEN", 3).unwrap(), "YOUNGSTER_BEN_4");
        assert_eq!(t.next_stage("YOUNGSTER_BEN", u32::MAX).unwrap(), "YOUNGSTER_BEN_4");
        // CALVIN's chain is three copies of the same id (no stronger team
        // was added): every stage replays the base row.
        assert_eq!(t.next_stage("YOUNGSTER_CALVIN", 0).unwrap(), "YOUNGSTER_CALVIN");
        assert_eq!(t.next_stage("YOUNGSTER_CALVIN", 5).unwrap(), "YOUNGSTER_CALVIN");
    }

    #[test]
    fn charge_reaches_100_steps() {
        assert_eq!(VS_SEEKER_CHARGE_STEPS, 100);
    }
}
