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

#[path = "ereader_trainer_tower.rs"]
pub mod ereader;
pub use ereader::EReaderTrainerTowerSet;

const TT_JSON: &str = include_str!("../../../assets/trainer_tower.json");

/// Challenge modes (constants/trainer_tower.h).
pub const CHALLENGE_SINGLE: usize = 0;
pub const CHALLENGE_DOUBLE: usize = 1;
pub const CHALLENGE_KNOCKOUT: usize = 2;
pub const CHALLENGE_MIXED: usize = 3;
pub const CHALLENGE_MODES: usize = 4;
pub const FLOORS: usize = 8;
/// Native TRAINER_TOWER_MAX_TIME, read/clamped by the timer specials.
pub const MAX_TIME: u32 = 215_999;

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

/// Facility identity is distinct from both trainer class and portrait ID.
/// GetTrainerTowerOpponentClass/GetTrainerTowerTrainerFrontSpriteId use the
/// two original gFacilityClassTo* tables, including their retail quirks.
#[derive(Deserialize)]
pub struct TrainerAppearance {
    id: u8,
    pub picture: String,
    pub class_display: String,
}

fn trainer_appearances() -> &'static std::collections::BTreeMap<String, TrainerAppearance> {
    static TABLE: OnceLock<std::collections::BTreeMap<String, TrainerAppearance>> = OnceLock::new();
    TABLE.get_or_init(|| {
        serde_json::from_str(include_str!("../../../assets/trainer_tower_appearance.json"))
            .expect("native facility appearance table")
    })
}

pub fn trainer_appearance(facility: &str) -> Option<&'static TrainerAppearance> {
    trainer_appearances().get(facility.trim_end_matches(','))
}

/// The Trainer House card stores the numeric facility class from trainers.h.
pub fn trainer_appearance_by_id(id: u8) -> Option<&'static TrainerAppearance> {
    trainer_appearances().values().find(|row| row.id == id)
}

pub fn facility_class_key_by_id(id: u8) -> Option<&'static str> {
    trainer_appearances()
        .iter()
        .find(|(_, row)| row.id == id)
        .map(|(k, _)| k.as_str())
}

/// GetPartyMaxLevel counts fainted mons but excludes Eggs and empty records.
/// Keep its SPECIES and SPECIES_OR_EGG reads distinct, including Bad Eggs.
pub fn party_max_level(party: &[Mon]) -> u8 {
    party.iter().take(6)
        .filter(|m| !m.species_data().is_empty() && m.species_data() != "NONE" && m.species_or_egg() != "EGG")
        .map(|m|m.level).max().unwrap_or(0)
}

#[derive(Debug, Clone, Deserialize)]
pub struct FloorSet {
    /// 1..=8 in the source; the unused tails sit at 8 too.
    pub challenge: String,
    pub prize: String,
    /// `struct TrainerTowerFloor.floorIdx` (`include/cereader_tool.h:19-30`):
    /// the floor's own index in the set — the unused tails repeat 8, which is
    /// what `TrainerTowerGetNumFloors` reads.
    #[serde(default)]
    pub floor_idx: u8,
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
///
/// The flags mirror `struct TrainerTower` (`include/global.h:693-704`), the
/// per-challenge record `CallTrainerTowerFunc`'s functions read and write.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TowerChallenge {
    pub mode: usize,
    pub floor: u8,
    /// Run clock in frames (60 fps), shown as time to the owner.
    pub clock_frames: u32,
    /// `TRAINER_TOWER.floorsCleared` — bumped by `ttower_clearedfloor`.
    #[serde(default)]
    pub floors_cleared: u8,
    /// `TRAINER_TOWER.spokeToOwner` (`GetOwnerState`).
    #[serde(default)]
    pub spoke_to_owner: bool,
    /// `TRAINER_TOWER.receivedPrize` (`GiveChallengePrize`).
    #[serde(default)]
    pub received_prize: bool,
    /// `TRAINER_TOWER.checkedFinalTime` (`CheckFinalTime`).
    #[serde(default)]
    pub checked_final_time: bool,
    /// `TRAINER_TOWER.hasLost` (`TrainerTowerSetPlayerLost`).
    #[serde(default)]
    pub has_lost: bool,
    /// `TRAINER_TOWER.validated` (`StartTrainerTowerChallenge`).
    #[serde(default)]
    pub validated: bool,
}

impl TowerChallenge {
    pub fn start(mode: usize) -> Self {
        Self {
            mode: if mode < CHALLENGE_MODES { mode } else { CHALLENGE_SINGLE },
            floor: 1,
            clock_frames: 0,
            floors_cleared: 0,
            spoke_to_owner: false,
            received_prize: false,
            checked_final_time: false,
            has_lost: false,
            validated: false,
        }
    }

    /// Advance the per-frame clock.
    pub fn tick(&mut self, frames: u32) {
        self.clock_frames = self.clock_frames.wrapping_add(frames);
    }

    pub fn seconds(&self) -> u32 {
        self.clock_frames / 60
    }

    /// `PRINT_TOWER_TIME` (`src/trainer_tower.c:868-880`): minutes, seconds
    /// and the frame remainder as hundredths (`frames * 168 / 100`).
    pub fn clock_text(&self) -> (u32, u32, u32) {
        tower_time(self.clock_frames)
    }

    /// `TrainerTowerAddFloorCleared` (`:747-750`): the floor the player is on
    /// advances with the count.
    pub fn clear_floor(&mut self) {
        self.floors_cleared = self.floors_cleared.saturating_add(1);
        self.floor = (self.floors_cleared + 1).min(FLOORS as u8 + 1);
    }

    pub fn finished(&self) -> bool {
        self.floor > FLOORS as u8
    }
}

/// `PRINT_TOWER_TIME(src)` (`src/trainer_tower.c:868-880`): `(minutes,
/// seconds, centiseconds)`. The third is `frames * 168 / 100` — the ROM's own
/// 60-frame-to-100 tick conversion.
pub fn tower_time(frames: u32) -> (u32, u32, u32) {
    let minutes = frames / (60 * 60);
    let rest = frames % (60 * 60);
    (minutes, rest / 60, (rest % 60) * 168 / 100)
}

/// `TRAINER_TOWER_TEXT_*` (`include/constants/trainer_tower.h:58-61`).
pub const TEXT_INTRO: u16 = 2;
pub const TEXT_PLAYER_LOST: u16 = 3;
pub const TEXT_PLAYER_WON: u16 = 4;
pub const TEXT_AFTER: u16 = 5;

/// `TRAINER_TOWER_FUNC_*` (`include/constants/trainer_tower.h:36-56`) — the
/// index into `sTrainerTowerFunctions` that `CallTrainerTowerFunc` dispatches
/// on (`src/trainer_tower.c:441-446`).
pub const FUNC_INIT_FLOOR: u16 = 0;
pub const FUNC_GET_SPEECH: u16 = 1;
pub const FUNC_DO_BATTLE: u16 = 2;
pub const FUNC_GET_CHALLENGE_TYPE: u16 = 3;
pub const FUNC_CLEARED_FLOOR: u16 = 4;
pub const FUNC_GET_FLOOR_CLEARED: u16 = 5;
pub const FUNC_START_CHALLENGE: u16 = 6;
pub const FUNC_GET_OWNER_STATE: u16 = 7;
pub const FUNC_GIVE_PRIZE: u16 = 8;
pub const FUNC_CHECK_FINAL_TIME: u16 = 9;
pub const FUNC_RESUME_TIMER: u16 = 10;
pub const FUNC_SET_LOST: u16 = 11;
pub const FUNC_GET_CHALLENGE_STATUS: u16 = 12;
pub const FUNC_GET_TIME: u16 = 13;
pub const FUNC_SHOW_RESULTS: u16 = 14;
pub const FUNC_CLOSE_RESULTS: u16 = 15;
pub const FUNC_CHECK_DOUBLES: u16 = 16;
pub const FUNC_GET_NUM_FLOORS: u16 = 17;
pub const FUNC_SHOULD_WARP_TO_COUNTER: u16 = 18;
pub const FUNC_ENCOUNTER_MUSIC: u16 = 19;
pub const FUNC_GET_BEAT_CHALLENGE: u16 = 20;

/// One floor trainer's four easy-chat speeches, decoded (`BufferTowerOpponentSpeech`,
/// `src/trainer_tower.c:626-663`): `before` is the intro, `win` what they say
/// when the player loses, `lose` when the player wins, `after` the line when
/// talked to again.
#[derive(Debug, Clone, Deserialize)]
pub struct TowerSpeech {
    pub name: String,
    pub before: String,
    pub win: String,
    pub lose: String,
    pub after: String,
}

#[derive(Debug, Deserialize)]
struct SpeechFile {
    floors: std::collections::BTreeMap<String, Vec<TowerSpeech>>,
}

/// The floor set's trainers' speeches (`assets/trainer_tower_speech.json`,
/// `scripts/extract_tower_data.py`).
pub fn floor_speeches(mode: usize, floor: usize) -> Option<&'static [TowerSpeech]> {
    static SPEECHES: OnceLock<SpeechFile> = OnceLock::new();
    let file = SPEECHES.get_or_init(|| {
        serde_json::from_str(include_str!("../../../assets/trainer_tower_speech.json"))
            .expect("trainer tower speech parse")
    });
    let key = mode_key(mode, floor)?;
    file.floors.get(&key).map(|v| v.as_slice())
}

/// `PlayTrainerTowerEncounterMusic` (`src/trainer_tower.c:958-980`): the
/// facility class through `gFacilityClassToTrainerClass` +
/// `sTrainerEncounterMusicLUT` + `sTrainerTowerEncounterMusic` to a `MUS_*`
/// (the chain is pre-resolved in `assets/trainer_tower_music.json`); a class
/// the LUT misses is `idx = 0`, `MUS_ENCOUNTER_BOY`.
pub fn encounter_music(facility_class: &str) -> &'static str {
    static MUSIC: OnceLock<std::collections::BTreeMap<String, String>> = OnceLock::new();
    let table = MUSIC.get_or_init(|| {
        #[derive(Deserialize)]
        struct File {
            classes: std::collections::BTreeMap<String, String>,
        }
        let f: File = serde_json::from_str(include_str!(
            "../../../assets/trainer_tower_music.json"
        ))
        .expect("trainer tower music parse");
        f.classes
    });
    let key = format!("FACILITY_CLASS_{}", facility_class.trim_end_matches(','));
    match table.get(&key) {
        Some(m) => Box::leak(m.clone().into_boxed_str()),
        None => "MUS_ENCOUNTER_BOY",
    }
}

/// The set key a mode/floor resolves to (`assets/trainer_tower.json`'s own
/// naming).
fn mode_key(mode: usize, floor: usize) -> Option<String> {
    if floor == 0 || floor > FLOORS {
        return None;
    }
    table().modes.get(MODE_KEYS[mode])?.get(floor - 1).cloned()
}

/// The mon a set's trainer fields on this floor, straight off
/// `sSingleBattleChallengeMonIdxs` / the double and knockout twins
/// (`src/trainer_tower.c:411-437`). `BuildEnemyParty` (`:1000-1040`) picks by
/// `floorIdx = TRAINER_TOWER.floorsCleared` and the challenge type.
pub(crate) const SINGLE_MON_IDX: [[u8; 2]; FLOORS] = [
    [0, 2],
    [1, 3],
    [2, 4],
    [3, 5],
    [4, 1],
    [5, 2],
    [0, 3],
    [1, 4],
];

pub(crate) const DOUBLE_MON_IDX: [[u8; 2]; FLOORS] = [
    [0, 1],
    [1, 3],
    [2, 0],
    [3, 4],
    [4, 2],
    [5, 2],
    [0, 3],
    [1, 5],
];

pub(crate) const KNOCKOUT_MON_IDX: [[u8; 3]; FLOORS] = [
    [0, 2, 4],
    [1, 3, 5],
    [2, 3, 1],
    [3, 4, 0],
    [4, 1, 2],
    [5, 0, 3],
    [0, 5, 2],
    [1, 4, 5],
];

/// `BuildEnemyParty` (`src/trainer_tower.c:1000-1040`): the floor's own mon
/// list, two mons on a SINGLE floor, one a trainer on DOUBLE (one from each of
/// the first two trainers) and one for the trainer fought on KNOCKOUT. The
/// level is `GetPartyMaxLevel()` — the player's highest.
pub fn enemy_party(
    mode: usize,
    floor: usize,
    trainer_idx: usize,
    level: u8,
    dex: &Pokedex,
) -> Vec<Mon> {
    let Some(set) = floor_set(mode, floor) else {
        return Vec::new();
    };
    let Some(mons) = set.trainers.get(trainer_idx).map(|t| &t.mons) else {
        return Vec::new();
    };
    let row = floor.saturating_sub(1).min(FLOORS - 1);
    let pick = |trainer: usize, idx: u8| -> Option<Vec<Mon>> {
        let tr = set.trainers.get(trainer)?;
        let tm = tr.mons.get(idx as usize)?;
        Some(build_floor_mons(
            &TTTrainer {
                name: tr.name.clone(),
                class: tr.class.clone(),
                mons: vec![tm.clone()],
            },
            level,
            dex,
        ))
    };
    let _ = mons;
    match set.challenge.as_str() {
        "DOUBLE" => {
            let mut out = Vec::new();
            out.extend(pick(0, DOUBLE_MON_IDX[row][0]).unwrap_or_default());
            out.extend(pick(1, DOUBLE_MON_IDX[row][1]).unwrap_or_default());
            out
        }
        "KNOCKOUT" => pick(trainer_idx, KNOCKOUT_MON_IDX[row][trainer_idx % 3]).unwrap_or_default(),
        _ => {
            let mut out = Vec::new();
            out.extend(pick(trainer_idx, SINGLE_MON_IDX[row][0]).unwrap_or_default());
            out.extend(pick(trainer_idx, SINGLE_MON_IDX[row][1]).unwrap_or_default());
            out
        }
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
    fn invalid_native_challenge_ids_select_single_instead_of_modulo() {
        for mode in [CHALLENGE_MODES, 7, 99, usize::MAX] {
            assert_eq!(TowerChallenge::start(mode).mode, CHALLENGE_SINGLE);
        }
    }

    #[test]
    fn native_vblank_counter_wraps_without_implicit_time_cap() {
        let mut run = TowerChallenge::start(CHALLENGE_SINGLE);
        run.clock_frames = u32::MAX;
        run.tick(1);
        assert_eq!(run.clock_frames, 0);
        run.clock_frames = MAX_TIME;
        run.tick(1);
        assert_eq!(run.clock_frames, MAX_TIME + 1);
    }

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

    /// The challenge run: floor advance + clock, eight times through, plus
    /// the `struct TrainerTower` flags the tower's functions drive.
    #[test]
    fn challenge_run_walks_eight_floors() {
        let mut run = TowerChallenge::start(CHALLENGE_SINGLE);
        run.tick(60 * 30); // 30 seconds
        for _ in 0..8 {
            run.clear_floor();
            run.tick(60 * 10);
        }
        assert_eq!(run.floors_cleared, 8);
        assert!(run.finished());
        assert_eq!(run.seconds(), 30 + 80);
        // `PRINT_TOWER_TIME` (`src/trainer_tower.c:868-880`): minutes,
        // seconds and `frames * 168 / 100` hundredths.
        assert_eq!(tower_time(60 * 110), (1, 50, 0));
        assert_eq!(tower_time(30), (0, 0, 50), "30 frames is half a second");
        // The prize the owner hands out is the set's first-floor one.
        assert_eq!(prize_item(CHALLENGE_SINGLE, 1), Some("UP_GRADE"));
        // The four speeches come off the same floor set, decoded.
        let speeches = floor_speeches(CHALLENGE_SINGLE, 4).expect("floor 4 speech");
        assert_eq!(speeches[0].name, "COLE");
        assert!(speeches[0].before.contains("AHAHA"), "{:?}", speeches[0].before);
        // The encounter music chain (`PlayTrainerTowerEncounterMusic`).
        assert_eq!(encounter_music("YOUNGSTER,"), "MUS_ENCOUNTER_BOY");
        assert_eq!(encounter_music("TWINS,"), "MUS_ENCOUNTER_GIRL");
        // `BuildEnemyParty` picks: a SINGLE floor fields two of the trainer's
        // own mons (`sSingleBattleChallengeMonIdxs[0]` = {0, 2}).
        let d = Pokedex::load();
        let set = floor_set(CHALLENGE_SINGLE, 1).unwrap();
        let party = enemy_party(CHALLENGE_SINGLE, 1, 0, 50, &d);
        assert_eq!(party.len(), 2, "two mons on a single floor");
        assert_eq!(party[0].species, set.trainers[0].mons[0].species);
        assert_eq!(party[1].species, set.trainers[0].mons[2].species);
        // A KNOCKOUT floor fields one, from the trainer the script picked.
        let ko = enemy_party(CHALLENGE_KNOCKOUT, 1, 1, 50, &d);
        assert_eq!(ko.len(), 1);
        // Mixed mode reuses other modes' floor sets — still resolvable.
        assert!(floor_set(CHALLENGE_MIXED, 5).is_some());
        // Team builder via the convenience path.
        let mut rng = EncounterRng::new(1);
        assert!(floor_team(CHALLENGE_KNOCKOUT, 1, 0, 40, &d, &mut rng).is_some());
    }
}
