//! Original VS SEEKER rematch data and local-ID state.
//!
//! `NativeRematches` preserves all six sRematches slots, including SKIP and
//! zero terminators. Party selection uses individual defeated-trainer flags
//! and the selected tier's story gate. `TrainerRematches` is the 100-byte
//! SaveBlock1 array; Quest Log backs up only its first 64 local IDs.
//!
//! `RematchTable` retains the older flattened table API for existing callers;
//! it cannot represent native slot indices or progression gates.

use serde::Deserialize;

include!(concat!(env!("OUT_DIR"), "/static_rematches.rs"));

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
#[derive(Clone, Default)]
pub struct RematchTable {
    overrides: Option<std::collections::BTreeMap<String, (String, Vec<String>)>>,
}

impl RematchTable {
    pub fn load() -> Self {
        Self { overrides: None }
    }

    fn materialize(&mut self) -> &mut std::collections::BTreeMap<String, (String, Vec<String>)> {
        self.overrides.get_or_insert_with(|| {
            STATIC_REMATCHES
                .iter()
                .map(|&(k, map, stages)| {
                    (
                        k.to_string(),
                        (
                            map.to_string(),
                            stages.iter().map(|s| (*s).to_string()).collect(),
                        ),
                    )
                })
                .collect()
        })
    }

    /// Apply an isolated Studio patch. None disables a saved chain in this instance.
    pub fn with_overrides(records: &std::collections::BTreeMap<String, Option<RematchEntry>>, trainers: &crate::TrainerDb) -> Result<Self, String> {
        if records.len() > 256 { return Err("再战草稿最多256项".into()); }
        if records.is_empty() {
            return Ok(Self::load());
        }
        let mut table = Self::load();
        let entries = table.materialize();
        for (id, record) in records {
            if let Some(record) = record {
                if trainers.get(id).is_none() || record.map.is_empty() || record.map.len()>128 || !(2..=64).contains(&record.stages.len()) || record.stages.first()!=Some(id) || record.stages.iter().any(|s| trainers.get(s).is_none()) {
                    return Err(format!("再战草稿阶段或训练师无效：{id}"));
                }
                entries.insert(id.clone(), (record.map.clone(), record.stages.clone()));
            } else { entries.remove(id); }
        }
        Ok(table)
    }

    /// Is this trainer rematchable at all?
    pub fn is_rematchable(&self, trainer_id: &str) -> bool {
        match &self.overrides {
            Some(ov) => ov.contains_key(trainer_id),
            None => STATIC_REMATCHES
                .binary_search_by_key(&trainer_id, |&(k, _, _)| k)
                .is_ok(),
        }
    }

    /// The trainer id of the NEXT rematch for `trainer_id` given how many
    /// rematches were already won (`rematches_won`). None = the chain is
    /// exhausted (the decomp's GetNextAvailableRematchTrainer returns 0).
    pub fn next_stage(&self, trainer_id: &str, rematches_won: u32) -> Option<String> {
        let idx = (rematches_won as usize).saturating_add(1);
        match &self.overrides {
            Some(ov) => {
                let (_, stages) = ov.get(trainer_id)?;
                stages.get(idx).cloned().or_else(|| stages.last().cloned())
            }
            None => {
                let pos = STATIC_REMATCHES
                    .binary_search_by_key(&trainer_id, |&(k, _, _)| k)
                    .ok()?;
                let stages = STATIC_REMATCHES[pos].2;
                stages
                    .get(idx)
                    .or_else(|| stages.last())
                    .map(|s| (*s).to_string())
            }
        }
    }

    /// The map the rematchable trainer stands on (vs_seeker.c MAP column).
    pub fn map_of(&self, trainer_id: &str) -> Option<&str> {
        match &self.overrides {
            Some(ov) => ov.get(trainer_id).map(|(m, _)| m.as_str()),
            None => STATIC_REMATCHES
                .binary_search_by_key(&trainer_id, |&(k, _, _)| k)
                .ok()
                .map(|i| STATIC_REMATCHES[i].1),
        }
    }

    /// Every rematchable base trainer id (for the overworld marking pass).
    pub fn all_ids(&self) -> Vec<String> {
        match &self.overrides {
            Some(ov) => ov.keys().cloned().collect(),
            None => STATIC_REMATCHES.iter().map(|&(k, _, _)| k.to_string()).collect(),
        }
    }

    pub fn len(&self) -> usize {
        match &self.overrides {
            Some(ov) => ov.len(),
            None => STATIC_REMATCHES.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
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
        assert!(
            !t.is_rematchable("LEADER_BROCK"),
            "gym leaders don't rematch"
        );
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
        assert_eq!(
            t.next_stage("YOUNGSTER_CALVIN", 0).unwrap(),
            "YOUNGSTER_CALVIN"
        );
        assert_eq!(
            t.next_stage("YOUNGSTER_CALVIN", 5).unwrap(),
            "YOUNGSTER_CALVIN"
        );
    }

    #[test]
    fn charge_reaches_100_steps() {
        assert_eq!(VS_SEEKER_CHARGE_STEPS, 100);
    }
}

/// SaveBlock1.trainerRematches, indexed by local ID, not ObjectEvent slot or
/// trainer database ID. Quest Log backs up only slots 0..63 of these 100 bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrainerRematches([u8; 100]);
impl Default for TrainerRematches {
    fn default() -> Self {
        Self([0; 100])
    }
}
impl TrainerRematches {
    pub fn from_bytes(bytes: [u8; 100]) -> Self {
        Self(bytes)
    }
    pub fn bytes(&self) -> &[u8; 100] {
        &self.0
    }
    pub fn get(&self, local_id: usize) -> u8 {
        self.0.get(local_id).copied().unwrap_or(0)
    }
    pub fn set(&mut self, local_id: usize, value: u8) -> bool {
        let Some(slot) = self.0.get_mut(local_id) else {
            return false;
        };
        *slot = value;
        true
    }
    pub fn clear(&mut self) {
        self.0.fill(0);
    }
}
impl serde::Serialize for TrainerRematches {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        serde::Serialize::serialize(self.0.as_slice(), s)
    }
}
impl<'de> serde::Deserialize<'de> for TrainerRematches {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let bytes = Vec::<u8>::deserialize(d)?;
        Ok(Self(bytes.try_into().map_err(|_| {
            serde::de::Error::custom("trainerRematches requires exactly 100 bytes")
        })?))
    }
}

#[derive(Debug)]
pub struct NativeRematchRow {
    pub map: &'static str,
    pub slots: [Option<&'static str>; 6],
}
pub struct NativeRematches(&'static [NativeRematchRow]);
static SHARED_NATIVE_REMATCHES: NativeRematches = NativeRematches(STATIC_NATIVE_REMATCHES);
impl NativeRematches {
    pub fn shared() -> &'static Self {
        &SHARED_NATIVE_REMATCHES
    }
    pub fn row(&self, base: &str) -> Option<&NativeRematchRow> {
        self.0.iter().find(|r| r.slots[0].as_deref() == Some(base))
    }
    pub fn row_containing(&self, trainer: &str) -> Option<&NativeRematchRow> {
        self.0.iter().find(|r| {
            r.slots
                .iter()
                .flatten()
                .any(|&name| name == trainer && name != "SKIP")
        })
    }
    pub fn rows(&self) -> &[NativeRematchRow] {
        &self.0
    }
    /// GetNextAvailableRematchTrainer: retain SKIP slots and use individual
    /// trainer flags. Winning the same base team does not increment a tier.
    pub fn next_index(&self, base: &str, mut fought: impl FnMut(&str) -> bool) -> u8 {
        let Some(row) = self.row(base) else {
            return 0;
        };
        for index in 1..6 {
            let Some(name) = row.slots[index].as_deref() else {
                return index as u8 - 1;
            };
            if name == "SKIP" || fought(name) {
                continue;
            }
            return index as u8;
        }
        5
    }
    /// Native progression gate checks the selected tier once, then falls back
    /// to the previous non-SKIP entry. It does not recheck every lower gate.
    pub fn opponent(
        &self,
        base: &str,
        fought: impl FnMut(&str) -> bool,
        gates: [bool; 5],
    ) -> Option<&str> {
        let row = self.row(base)?;
        let mut index = self.next_index(base, fought) as usize;
        if index > 0 && !gates[index - 1] {
            loop {
                index -= 1;
                if index == 0 || row.slots[index].as_deref() != Some("SKIP") {
                    break;
                }
            }
        }
        row.slots[index].as_deref().filter(|name| *name != "SKIP")
    }
}

#[cfg(test)]
mod native_tests {
    use super::*;
    #[test]
    fn native_slots_preserve_skip_flags_and_single_tier_progression_gate() {
        let t = NativeRematches::shared();
        assert_eq!(t.rows().len(), 221);
        let ben = t.row("YOUNGSTER_BEN").unwrap();
        assert_eq!(ben.slots[2].as_deref(), Some("SKIP"));
        assert_eq!(ben.slots[5], None);
        assert_eq!(t.next_index("YOUNGSTER_BEN", |n| n == "YOUNGSTER_BEN"), 1);
        assert_eq!(
            t.next_index("YOUNGSTER_BEN", |n| matches!(
                n,
                "YOUNGSTER_BEN" | "YOUNGSTER_BEN_2"
            )),
            3
        );
        assert_eq!(
            t.opponent(
                "YOUNGSTER_BEN",
                |n| matches!(n, "YOUNGSTER_BEN" | "YOUNGSTER_BEN_2"),
                [true, true, false, true, true]
            ),
            Some("YOUNGSTER_BEN_2")
        );
        assert_eq!(
            t.opponent(
                "YOUNGSTER_BEN",
                |n| matches!(n, "YOUNGSTER_BEN" | "YOUNGSTER_BEN_2"),
                [false, false, true, false, false]
            ),
            Some("YOUNGSTER_BEN_3")
        );
        assert_eq!(
            t.next_index("YOUNGSTER_CALVIN", |_| true),
            1,
            "same team stays at its native tier"
        );
        assert_eq!(t.next_index("LEADER_BROCK", |_| true), 0);
        assert_eq!(
            t.next_index("BUG_CATCHER_COLTON", |_| true),
            5,
            "all six native slots, including skips"
        );
        assert_eq!(
            t.row_containing("YOUNGSTER_BEN_4").unwrap().slots[0].as_deref(),
            Some("YOUNGSTER_BEN")
        );
    }
    #[test]
    fn all_hundred_local_slots_roundtrip_and_wrong_length_is_rejected() {
        let mut state = TrainerRematches::default();
        state.set(0, 1);
        state.set(63, 5);
        state.set(64, 30);
        state.set(99, 255);
        assert!(!state.set(100, 1));
        assert_eq!(state.get(100), 0);
        let bytes = serde_json::to_string(&state).unwrap();
        assert_eq!(
            serde_json::from_str::<TrainerRematches>(&bytes).unwrap(),
            state
        );
        assert!(serde_json::from_str::<TrainerRematches>("[0,1]").is_err());
        state.clear();
        assert_eq!(state.bytes(), &[0; 100]);
    }
}

/// GetTrainerFlagFromScript uses +2/+3 of the current template's script.
/// Preserve native pointer identity even when no live NPC was spawned.
#[derive(Deserialize)]
struct TrainerScriptId {
    script: u32,
    trainer_id: u16,
    trainer: Option<String>,
}
pub fn trainer_for_native_script(pointer: u32) -> Option<&'static str> {
    static SCRIPTS: std::sync::OnceLock<Vec<TrainerScriptId>> = std::sync::OnceLock::new();
    let scripts = SCRIPTS.get_or_init(|| {
        serde_json::from_str(include_str!("../../../assets/trainer_script_ids.json"))
            .expect("trainer script IDs")
    });
    scripts
        .iter()
        .find(|entry| entry.script == pointer && entry.trainer_id != 0)
        .and_then(|entry| entry.trainer.as_deref())
}

#[cfg(test)]
mod native_script_tests {
    use super::*;
    #[test]
    fn native_script_pointer_flags_keep_original_local_trainer_identity() {
        assert_eq!(
            trainer_for_native_script(0x081a9407),
            Some("YOUNGSTER_CALVIN")
        );
        assert_eq!(trainer_for_native_script(0), None);
        assert_eq!(
            trainer_for_native_script(0x081a9408),
            None,
            "do not round unaligned script pointers"
        );
        let mut bank = crate::object_templates::ObjectTemplates::default();
        assert!(bank.load_header("Route3"));
        assert_eq!(
            trainer_for_native_script(bank.slots()[5].script()),
            Some("YOUNGSTER_CALVIN")
        );
    }
}
