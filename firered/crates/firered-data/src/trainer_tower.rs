//! Trainer Tower (src/trainer_tower.c + trainer_tower_sets.c): the eight
//! floor challenge tables. `gTrainerTowerFloors` pins one floor set per
//! mode (SINGLE/DOUBLE/KNOCKOUT/MIXED) and floor (1..=8); each set lists
//! the floor trainer with their full team — species, held item, moves,
//! IVs, EVs and ability slot. Challenge progress, the run timer and the
//! floor prize items live in [`TowerChallenge`].
//!
//! Map/NPC wiring (placing the floor trainers in the tower rooms) is a
//! follow-up; this module is the headless challenge core.

use crate::encounters::EncounterRng;
use crate::growth::Growth;
use crate::pokedex::{Mon, Pokedex};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

const TT_JSON: &str = include_str!("../../../assets/trainer_tower.json");

/// Challenge modes (constants/trainer_tower.h).
pub const CHALLENGE_SINGLE: usize = 0;
pub const CHALLENGE_DOUBLE: usize = 1;
pub const CHALLENGE_KNOCKOUT: usize = 2;
pub const CHALLENGE_MIXED: usize = 3;
pub const CHALLENGE_MODES: usize = 4;
pub const FLOORS: usize = 8;

/// Mode index → registry key (definition order of CHALLENGE_TYPE_*).
const MODE_KEYS: [&str; CHALLENGE_MODES] = ["SINGLE", "DOUBLE", "KNOCKOUT", "MIXED"];

#[derive(Debug, Clone, Deserialize)]
pub struct TTMon {
    pub species: String,
    pub held_item: String,
    pub moves: Vec<String>,
    pub evs: [u8; 6],
    pub ivs: [u8; 6],
    pub ability_num: u8,
    #[serde(default)]
    pub nickname: String,
    #[serde(default)]
    pub friendship: u8,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TTTrainer {
    pub name: String,
    pub class: String,
    pub mons: Vec<TTMon>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FloorSet {
    /// 1..=8 in the source; the unused tails sit at 8 too.
    pub challenge: String,
    pub prize: String,
    pub trainers: Vec<TTTrainer>,
}

#[derive(Debug, Deserialize)]
pub struct TTFile {
    floors: std::collections::BTreeMap<String, FloorSet>,
    modes: std::collections::BTreeMap<String, Vec<String>>,
}

pub fn table() -> &'static TTFile {
    static TT: OnceLock<TTFile> = OnceLock::new();
    TT.get_or_init(|| serde_json::from_str(TT_JSON).expect("trainer_tower parse"))
}

/// The floor set for `mode` (0..4) and `floor` (1..=8).
pub fn floor_set(mode: usize, floor: usize) -> Option<&'static FloorSet> {
    if floor == 0 || floor > FLOORS {
        return None;
    }
    let t = table();
    let keys = t.modes.get(MODE_KEYS[mode])?;
    let key = keys.get(floor - 1)?;
    t.floors.get(key)
}

/// Prize item name for a mode/floor (the set's `prize` TTPRIZE id).
pub fn prize_item(mode: usize, floor: usize) -> Option<&'static str> {
    let set = floor_set(mode, floor)?;
    Some(match set.prize.as_str() {
        "HP_UP" => "HP_UP",
        "PROTEIN" => "PROTEIN",
        "IRON" => "IRON",
        "CARBOS" => "CARBOS",
        "CALCIUM" => "CALCIUM",
        "ZINC" => "ZINC",
        "BRIGHT_POWDER" => "BRIGHT_POWDER",
        "WHITE_HERB" => "WHITE_HERB",
        "MENTAL_HERB" => "MENTAL_HERB",
        "CHOICE_BAND" => "CHOICE_BAND",
        "KINGS_ROCK" => "KINGS_ROCK",
        "SCOPE_LENS" => "SCOPE_LENS",
        "DRAGON_SCALE" => "DRAGON_SCALE",
        "METAL_COAT" => "METAL_COAT",
        "UP_GRADE" => "UP_GRADE",
        _ => return None,
    })
}

/// Build a floor trainer's team: the set's IVs/EVs feed the Gen3 stat
/// formulas, the held item and ability slot land on the mon.
pub fn build_floor_mons(
    trainer: &TTTrainer,
    level: u8,
    dex: &Pokedex,
) -> Vec<Mon> {
    trainer
        .mons
        .iter()
        .filter_map(|tm| {
            let s = dex.species(&tm.species)?;
            let mut ivs = [0u8; 6];
            ivs.copy_from_slice(&tm.ivs);
            let moves: Vec<&str> = tm.moves.iter().map(String::as_str).collect();
            let mut mon = Mon::new_with_ivs(dex, &tm.species, level, &moves, ivs);
            mon.evs = tm.evs;
            growth_recalc(&mut mon, dex);
            if tm.held_item != "NONE" {
                mon.held_item = Some(tm.held_item.clone());
            }
            let usable: Vec<&str> = s
                .abilities
                .iter()
                .map(String::as_str)
                .filter(|a| *a != "NONE")
                .collect();
            if usable.len() > 1 {
                if let Some(slot) = usable.get(tm.ability_num as usize) {
                    mon.ability = Some((*slot).to_string());
                }
            }
            mon.friendship = tm.friendship;
            Some(mon)
        })
        .collect()
}

/// recalc without dragging the whole Growth loader into the hot path —
/// mirrors Growth::recalc_stats for fresh mons (EVs/IVs only).
fn growth_recalc(mon: &mut Mon, dex: &Pokedex) {
    let growth = Growth::load();
    growth.recalc_stats(mon, dex);
}

/// Headless challenge run: mode, current floor (1..=8) and the run timer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TowerChallenge {
    pub mode: usize,
    pub floor: u8,
    /// Run clock in frames (60 fps), shown as time to the owner.
    pub clock_frames: u32,
}

impl TowerChallenge {
    pub fn start(mode: usize) -> Self {
        Self {
            mode: mode % CHALLENGE_MODES,
            floor: 1,
            clock_frames: 0,
        }
    }

    /// Advance the per-frame clock.
    pub fn tick(&mut self, frames: u32) {
        self.clock_frames = self.clock_frames.saturating_add(frames);
    }

    pub fn seconds(&self) -> u32 {
        self.clock_frames / 60
    }

    /// The floor's prize item; the floor advances after collection.
    pub fn claim_floor(&mut self) -> Option<&'static str> {
        if self.floor > FLOORS as u8 {
            return None;
        }
        let prize = prize_item(self.mode, self.floor as usize);
        if prize.is_some() {
            self.floor += 1;
        }
        prize
    }

    pub fn finished(&self) -> bool {
        self.floor > FLOORS as u8
    }
}

/// Convenience for tests/later wiring: roll the floor's first trainer
/// team at `level` against the run's rng.
pub fn floor_team(
    mode: usize,
    floor: usize,
    trainer_idx: usize,
    level: u8,
    dex: &Pokedex,
    rng: &mut EncounterRng,
) -> Option<Vec<Mon>> {
    let set = floor_set(mode, floor)?;
    let trainer = set.trainers.get(trainer_idx % set.trainers.len())?;
    let _ = rng;
    Some(build_floor_mons(trainer, level, dex))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sets_table_matches_decomp_shape() {
        let t = table();
        assert_eq!(t.floors.len(), 32, "8 floors × 4 modes (incl. unused)");
        for (mode, keys) in &t.modes {
            assert_eq!(keys.len(), FLOORS, "{mode} has eight floors");
        }
        assert_eq!(t.modes.len(), CHALLENGE_MODES);
        // Every set carries a real prize and at least one trainer.
        for set in t.floors.values() {
            assert!(matches!(
                set.prize.as_str(),
                "HP_UP" | "PROTEIN" | "IRON" | "CARBOS" | "CALCIUM" | "ZINC"
                    | "BRIGHT_POWDER" | "WHITE_HERB" | "MENTAL_HERB" | "CHOICE_BAND"
                    | "KINGS_ROCK" | "SCOPE_LENS" | "DRAGON_SCALE" | "METAL_COAT"
                    | "UP_GRADE"
            ));
            assert!(!set.trainers.is_empty());
            for tr in &set.trainers {
                assert!(!tr.mons.is_empty(), "trainer {} has mons", tr.name);
                for m in &tr.mons {
                    assert!(m.moves.len() <= 4);
                    assert!(m.ivs.iter().all(|&v| v <= 31));
                }
            }
        }
    }

    /// Floor lookups: SINGLE floor 1..=8 walk the mode's set list; the
    /// prize names map to items.json entries.
    #[test]
    fn floor_lookup_and_prizes() {
        let set = floor_set(CHALLENGE_SINGLE, 4).expect("single floor 4");
        assert_eq!(set.prize, "WHITE_HERB");
        assert!(set.trainers.iter().any(|t| t.name == "COLE"));
        assert_eq!(prize_item(CHALLENGE_SINGLE, 4), Some("WHITE_HERB"));
        assert_eq!(prize_item(CHALLENGE_SINGLE, 9), None, "past floor 8");
        assert!(floor_set(CHALLENGE_MIXED, 8).is_some(), "mixed floor 8");
    }

    /// Floor teams build with real stat math: EVs/IVs/held item/ability
    /// slot land on the mon.
    #[test]
    fn floor_mons_build_with_sets_stats() {
        let d = Pokedex::load();
        let set = floor_set(CHALLENGE_SINGLE, 4).unwrap();
        let tr = &set.trainers[0];
        let mons = build_floor_mons(tr, 50, &d);
        assert_eq!(mons.len(), tr.mons.len());
        let raticate = &mons[0];
        // Source: hpIV 20 + hpEV 110 — the EV quarter feeds the formula.
        let mut expect = Mon::new_with_ivs(&d, "RATICATE", 50, &["TACKLE"], [20; 6]);
        expect.evs = [110, 0, 200, 0, 0, 200];
        crate::growth::Growth::load().recalc_stats(&mut expect, &d);
        assert_eq!(raticate.max_hp, expect.max_hp, "EV/4 + IV in HP");
        assert!(raticate.held_item.as_deref() == Some("SITRUS_BERRY"));
        assert_eq!(raticate.friendship, 255);
    }

    /// The challenge run: floor advance + prize claim + clock, eight
    /// times through.
    #[test]
    fn challenge_run_walks_eight_floors() {
        let mut run = TowerChallenge::start(CHALLENGE_SINGLE);
        run.tick(60 * 30); // 30 seconds
        let mut prizes = Vec::new();
        for _ in 0..8 {
            prizes.push(run.claim_floor().unwrap().to_string());
            run.tick(60 * 10);
        }
        assert_eq!(prizes.len(), 8);
        assert!(prizes.contains(&"WHITE_HERB".to_string()));
        assert!(run.finished());
        assert_eq!(run.seconds(), 30 + 80);
        assert!(run.claim_floor().is_none(), "nothing past floor 8");
        // Mixed mode reuses other modes' floor sets — still resolvable.
        assert!(floor_set(CHALLENGE_MIXED, 5).is_some());
        // Team builder via the convenience path.
        let d = Pokedex::load();
        let mut rng = EncounterRng::new(1);
        assert!(floor_team(CHALLENGE_KNOCKOUT, 1, 0, 40, &d, &mut rng).is_some());
    }
}
